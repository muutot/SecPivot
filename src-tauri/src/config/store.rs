//! Atomic persistence of the normalized `AppConfig` to
//! `<project_dir>/conf/config.json`, plus the managed `ConfigStore`
//! (extracted from config.rs).

use super::{normalize_config, AppConfig, ProxySettings, RemoteSettings};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// Nonserialized tray flags copied without remote credentials.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TrayPreferences {
    pub single_click_default: bool,
    pub gray_icon: bool,
    pub show_only_if_trayed: bool,
}

const CONFIG_SUBDIR: &str = "conf";

const CONFIG_FILE: &str = "config.json";

/// Marker file shipped in the portable ZIP: its presence beside the
/// executable forces portable mode even before the first config write.
const PORTABLE_MARKER: &str = "portable.flag";

/// Resolve the data root ("project dir") and the portable flag. Portable mode
/// keeps everything (config, remote mirrors) beside the executable so a
/// directory copied to a USB stick travels as one unit; it is active when a
/// `portable.flag` marker or a legacy `conf/config.json` sits beside the
/// executable. Otherwise the standard per-user app-data directory is used
/// (installed builds must not write into `Program Files`). When neither
/// location is available the executable dir (or `.`, dev fallback) is used.
pub fn resolve_data_dir(exe_dir: Option<&Path>, app_data_dir: Option<PathBuf>) -> (PathBuf, bool) {
    if let Some(dir) = exe_dir {
        if dir.join(PORTABLE_MARKER).is_file()
            || dir.join(CONFIG_SUBDIR).join(CONFIG_FILE).is_file()
        {
            return (dir.to_path_buf(), true);
        }
    }
    match app_data_dir {
        Some(dir) => (dir, false),
        None => (
            exe_dir
                .map(Path::to_path_buf)
                .unwrap_or_else(|| PathBuf::from(".")),
            false,
        ),
    }
}

fn config_path(project_dir: &Path) -> PathBuf {
    project_dir.join(CONFIG_SUBDIR).join(CONFIG_FILE)
}

/// Returns the normalized config, the profile names whose stored credential
/// reference this machine could not resolve, and whether the stored proxy
/// password reference could not be resolved.
fn read_config(project_dir: &Path) -> Result<(AppConfig, Vec<String>, bool), String> {
    let path = config_path(project_dir);
    if path.exists() {
        let text = fs::read_to_string(&path).map_err(|e| format!("读取配置失败: {e}"))?;
        // A hand-edited or half-written file with wrong-typed scalars (e.g. a
        // fraction where an integer is expected) fails the strict parse and
        // used to abort the setup hook, bricking startup until the file was
        // deleted by hand. Salvage instead: keep the corrupt file for
        // inspection and start on defaults.
        let value: AppConfig = match serde_json::from_str(&text) {
            Ok(value) => value,
            Err(e) => {
                let backup = path.with_extension("json.bak");
                let renamed = fs::rename(&path, &backup).is_ok();
                // Typed category/offsets are safe; Display/Debug of the full
                // error may echo credential values on a type mismatch.
                crate::diagnostics::global().record_config_parse(
                    e.classify(),
                    e.line(),
                    e.column(),
                    renamed,
                );
                return Ok((normalize_config(AppConfig::default()), Vec::new(), false));
            }
        };
        let mut value = value;
        let mut unreadable = Vec::new();
        for profile in &mut value.remote_profiles {
            let namespace = credential_namespace(project_dir, &profile.path());
            if decrypt_profile_creds(&namespace, &mut profile.settings) {
                unreadable.push(profile.name.clone());
            }
        }
        let proxy_unreadable = decrypt_proxy_password(project_dir, &mut value.integration.proxy);
        Ok((normalize_config(value), unreadable, proxy_unreadable))
    } else {
        Ok((normalize_config(AppConfig::default()), Vec::new(), false))
    }
}

fn write_config(project_dir: &Path, config: &AppConfig) -> Result<(), String> {
    let dir = project_dir.join(CONFIG_SUBDIR);
    fs::create_dir_all(&dir).map_err(|e| format!("创建配置目录失败: {e}"))?;
    let path = dir.join(CONFIG_FILE);
    let mut persisted = config.clone();
    for profile in &mut persisted.remote_profiles {
        let namespace = credential_namespace(project_dir, &profile.path());
        encrypt_profile_creds(&namespace, &mut profile.settings)?;
    }
    persisted.integration.proxy.password = crate::platform::remote_secret::store(
        &persisted.integration.proxy.password,
        &proxy_secret_field_key(project_dir),
    )?;
    let text =
        serde_json::to_string_pretty(&persisted).map_err(|e| format!("序列化配置失败: {e}"))?;
    crate::util::atomic_write(&path, text.as_bytes(), "配置")?;
    // The config carries remote credentials, protected per platform:
    // DPAPI-encrypted inline on Windows, OS-keyring references on desktop
    // non-Windows. Never leave it group/world-readable on unix.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("设置配置文件权限失败: {e}"))?;
    }
    Ok(())
}

/// Separate transports and installations; legacy keyring references carry
/// their own old address and remain readable until the next successful save.
fn credential_namespace(project_dir: &Path, profile_path: &str) -> String {
    let absolute = project_dir
        .canonicalize()
        .unwrap_or_else(|_| project_dir.to_path_buf());
    let root_hash = crate::crypto::hex(&crate::crypto::sha256_bytes(
        absolute.as_os_str().as_encoded_bytes(),
    ));
    format!("remote-v2/{root_hash}/{profile_path}")
}

/// Separate installations and the proxy password from remote profile keys.
fn proxy_secret_field_key(project_dir: &Path) -> String {
    let absolute = project_dir
        .canonicalize()
        .unwrap_or_else(|_| project_dir.to_path_buf());
    let root_hash = crate::crypto::hex(&crate::crypto::sha256_bytes(
        absolute.as_os_str().as_encoded_bytes(),
    ));
    format!("proxy-v1/{root_hash}/password")
}

/// Resolve the stored proxy password. Returns `true` when a reference existed
/// but this machine could not read it, leaving the field empty and marked so
/// the UI can explain why it is not shown as "never saved".
fn decrypt_proxy_password(project_dir: &Path, proxy: &mut ProxySettings) -> bool {
    match crate::platform::remote_secret::load(
        &proxy.password,
        &proxy_secret_field_key(project_dir),
    ) {
        Some(value) => {
            proxy.password = value;
            false
        }
        None => {
            proxy.password.clear();
            true
        }
    }
}

/// Resolve both stored secrets. Returns `true` when a reference existed but
/// this machine could not read it, so the caller can tell the user why the
/// field came back empty instead of silently presenting a blank credential.
fn decrypt_profile_creds(name: &str, settings: &mut RemoteSettings) -> bool {
    let access =
        crate::platform::remote_secret::load(&settings.access_key, &format!("{name}/accessKey"));
    let secret =
        crate::platform::remote_secret::load(&settings.secret_key, &format!("{name}/secretKey"));
    let unreadable = access.is_none() || secret.is_none();
    settings.access_key = access.unwrap_or_default();
    settings.secret_key = secret.unwrap_or_default();
    unreadable
}

fn encrypt_profile_creds(name: &str, settings: &mut RemoteSettings) -> Result<(), String> {
    settings.access_key =
        crate::platform::remote_secret::store(&settings.access_key, &format!("{name}/accessKey"))?;
    settings.secret_key =
        crate::platform::remote_secret::store(&settings.secret_key, &format!("{name}/secretKey"))?;
    Ok(())
}

/// Managed state: the in-memory normalized config plus its data root.
pub struct ConfigStore {
    project_dir: PathBuf,
    portable: bool,
    config: Mutex<AppConfig>,
    autotype_revision: AtomicU64,
    /// Remote profiles whose stored credential reference could not be resolved
    /// on this machine. Runtime state only; never written to `config.json`.
    unreadable_credentials: Vec<String>,
    /// Whether the stored proxy password reference could not be resolved on
    /// this machine. Runtime state only; never written to `config.json`.
    proxy_password_unreadable: std::sync::atomic::AtomicBool,
}

impl ConfigStore {
    pub fn load(project_dir: PathBuf) -> Result<Self, String> {
        Self::load_with_mode(project_dir, false)
    }

    pub fn load_with_mode(project_dir: PathBuf, portable: bool) -> Result<Self, String> {
        let (config, unreadable_credentials, proxy_password_unreadable) =
            read_config(&project_dir)?;
        Ok(Self {
            project_dir,
            portable,
            config: Mutex::new(config),
            autotype_revision: AtomicU64::new(0),
            unreadable_credentials,
            proxy_password_unreadable: std::sync::atomic::AtomicBool::new(
                proxy_password_unreadable,
            ),
        })
    }

    /// Remote profiles whose stored credential could not be read on this
    /// machine, so the settings UI can explain an empty password field.
    pub fn unreadable_credentials(&self) -> &[String] {
        &self.unreadable_credentials
    }

    /// Whether the stored proxy password reference could not be resolved on
    /// this machine, so an empty field means "unreadable", not "never saved".
    pub fn proxy_password_unreadable(&self) -> bool {
        self.proxy_password_unreadable.load(Ordering::Acquire)
    }

    /// Data root for everything that travels with the installation:
    /// `conf/config.json` and the remote mirror hierarchy live under it.
    pub fn data_dir(&self) -> &Path {
        &self.project_dir
    }

    /// Whether the app runs in portable mode (data beside the executable).
    pub fn is_portable(&self) -> bool {
        self.portable
    }

    pub fn config_path(&self) -> PathBuf {
        config_path(&self.project_dir)
    }

    pub fn get(&self) -> Result<AppConfig, String> {
        self.config
            .lock()
            .map(|guard| guard.clone())
            .map_err(|_| "配置锁已损坏".to_owned())
    }

    /// Clipboard writes copy only policy scalars, never saved credentials.
    pub(crate) fn clipboard_preferences(
        &self,
    ) -> Result<(crate::platform::clipboard::ClipboardPrivacy, u64), String> {
        let settings = self
            .config
            .lock()
            .map_err(|_| "CLIPBOARD_SETTINGS_UNAVAILABLE")?;
        Ok((
            crate::platform::clipboard::ClipboardPrivacy {
                no_persist: settings.security.clipboard_no_persist,
                viewer_ignore: settings.security.use_clipboard_viewer_ignore_format,
            },
            settings.security.clipboard_clear_seconds.max(0) as u64,
        ))
    }

    /// Copy only the three nonsecret tray flags; never clone remote credentials
    /// from the main-window visibility observer or a tray click.
    pub(crate) fn tray_preferences(&self) -> Result<TrayPreferences, String> {
        let guard = self
            .config
            .lock()
            .map_err(|_| "TRAY_PREFERENCES_UNAVAILABLE")?;
        Ok(TrayPreferences {
            single_click_default: guard.general.tray_single_click_default,
            gray_icon: guard.general.tray_gray_icon,
            show_only_if_trayed: guard.general.tray_show_only_if_trayed,
        })
    }

    pub(crate) fn entry_list_deref_settings(
        &self,
    ) -> Result<crate::vault::EntryListDerefOptions, String> {
        let guard = self.config.lock().map_err(|_| "ENTRY_LIST_UNAVAILABLE")?;
        Ok(crate::vault::EntryListDerefOptions {
            enabled: guard.general.entry_list_show_deref_data,
            asynchronous: guard.general.entry_list_show_deref_data_async,
            and_refs: guard.general.entry_list_show_deref_data_and_refs,
        })
    }

    /// Export actions read only two saved flags, never remote credentials.
    pub(crate) fn export_post_preferences(&self) -> Result<(bool, bool), String> {
        self.config
            .lock()
            .map(|settings| {
                (
                    settings.database.export_post_open,
                    settings.database.export_post_show,
                )
            })
            .map_err(|_| "EXPORT_SETTINGS_UNAVAILABLE".to_owned())
    }

    /// Scope projection reads one saved flag without cloning credentials.
    pub(crate) fn export_parent_groups(&self) -> Result<bool, String> {
        self.config
            .lock()
            .map(|settings| settings.database.export_parent_groups)
            .map_err(|_| "EXPORT_SETTINGS_UNAVAILABLE".to_owned())
    }

    /// Encrypted export reads only policies, never saved provider credentials.
    pub(crate) fn encrypted_export_preferences(&self) -> Result<(bool, bool, bool, bool), String> {
        self.config
            .lock()
            .map(|settings| {
                (
                    settings.database.export_parent_groups,
                    settings.database.export_master_key_spec,
                    settings.database.export_post_open,
                    settings.database.export_post_show,
                )
            })
            .map_err(|_| "EXPORT_SETTINGS_UNAVAILABLE".to_owned())
    }

    /// Idle/exit observers copy only three nonsecret policy scalars.
    pub(crate) fn idle_lock_preferences(&self) -> Result<(u32, bool, bool), String> {
        let settings = self.config.lock().map_err(|_| "IDLE_LOCK_UNAVAILABLE")?;
        Ok((
            settings.security.lock_after_global_seconds,
            settings.security.exit_instead_of_locking_after_time,
            settings.security.always_exit_instead_of_locking,
        ))
    }

    /// Application activity does not clone remote profiles or credential settings.
    #[cfg(desktop)]
    pub(crate) fn application_idle_seconds(&self) -> Result<u32, String> {
        let settings = self.config.lock().map_err(|_| "IDLE_LOCK_UNAVAILABLE")?;
        Ok(settings.security.auto_lock_minutes.clamp(0, 240) as u32 * 60)
    }

    /// Native lock cleanup reads a single nonsecret flag without cloning profiles.
    #[cfg(desktop)]
    pub(crate) fn clipboard_lock_enabled(&self) -> Result<bool, String> {
        let settings = self.config.lock().map_err(|_| "IDLE_LOCK_UNAVAILABLE")?;
        Ok(settings.security.clear_on_lock)
    }

    /// System observers copy only four nonsecret policy flags.
    pub(crate) fn system_lock_preferences(&self) -> Result<u8, String> {
        let settings = self.config.lock().map_err(|_| "SYSTEM_LOCK_UNAVAILABLE")?;
        Ok(u8::from(settings.security.lock_on_session_switch)
            | (u8::from(settings.security.lock_on_suspend) << 1)
            | (u8::from(settings.security.lock_on_remote_control_change) << 2)
            | (u8::from(settings.security.lock_on_window_minimize) << 3))
    }

    /// The main-thread message observer never waits for a configuration writer.
    #[cfg(target_os = "windows")]
    pub(crate) fn try_system_lock_preferences(&self) -> Option<u8> {
        let settings = self.config.try_lock().ok()?;
        Some(
            u8::from(settings.security.lock_on_session_switch)
                | (u8::from(settings.security.lock_on_suspend) << 1)
                | (u8::from(settings.security.lock_on_remote_control_change) << 2)
                | (u8::from(settings.security.lock_on_window_minimize) << 3),
        )
    }

    /// Native lock workflows copy policy scalars, never AppConfig or remote keys.
    /// Tuple: auto-save, retain RPC, remember password, minimize after locking.
    pub(crate) fn native_lock_preferences(
        &self,
        timed: bool,
    ) -> Result<(bool, bool, bool, bool), String> {
        let settings = self
            .config
            .lock()
            .map_err(|_| "LOCK_SETTINGS_UNAVAILABLE")?;
        let exiting = settings.security.always_exit_instead_of_locking
            || timed && settings.security.exit_instead_of_locking_after_time;
        Ok((
            settings.security.auto_save_on_close,
            !exiting && settings.rpc.keep_session_after_lock,
            settings.security.remember_password,
            settings.security.minimize_after_locking,
        ))
    }

    pub(crate) fn native_dialog_english(&self) -> Result<bool, String> {
        self.config
            .lock()
            .map(|settings| settings.general.language == "en")
            .map_err(|_| "LOCK_SETTINGS_UNAVAILABLE".to_owned())
    }

    /// Each input boundary copies only the current keyboard layout policy flag.
    pub(crate) fn autotype_adjust_keyboard_layout(&self) -> Result<bool, String> {
        self.config
            .lock()
            .map(|settings| settings.integration.auto_type_adjust_keyboard_layout)
            .map_err(|_| "AUTOTYPE_POLICY_UNAVAILABLE".to_owned())
    }

    /// Window execution reads only two nonsecret flags, never remote credentials.
    pub(crate) fn autotype_window_preferences(&self) -> Result<(bool, bool), String> {
        self.config
            .lock()
            .map(|settings| {
                (
                    settings.general.minimize_after_auto_type,
                    settings.general.always_on_top,
                )
            })
            .map_err(|_| "AUTOTYPE_WINDOW_UNAVAILABLE".to_owned())
    }

    /// Copy one saved timing scalar; replay never clones remote credentials.
    pub(crate) fn autotype_inter_key_delay(&self) -> Result<i32, String> {
        self.config
            .lock()
            .map(|settings| settings.integration.auto_type_inter_key_delay)
            .map_err(|_| "AUTOTYPE_POLICY_UNAVAILABLE".to_owned())
    }

    /// Replay checks borrow no remote credential settings. Unchanged policies
    /// need no configuration lock or full AppConfig clone per character.
    pub(crate) fn autotype_policy_after(
        &self,
        previous: Option<u64>,
    ) -> Result<Option<(u64, super::AutoTypeSafetySettings, bool)>, String> {
        if previous == Some(self.autotype_revision.load(Ordering::Acquire)) {
            return Ok(None);
        }
        let guard = self
            .config
            .lock()
            .map_err(|_| "AUTOTYPE_POLICY_UNAVAILABLE")?;
        let revision = self.autotype_revision.load(Ordering::Acquire);
        if previous == Some(revision) {
            return Ok(None);
        }
        Ok(Some((
            revision,
            guard.integration.auto_type_safety.clone(),
            guard.integration.auto_type_matching.normalize_dashes,
        )))
    }

    /// Active reference confirmation reads one nonsecret saved policy scalar.
    #[cfg(desktop)]
    pub(crate) fn password_reference_confirmation(&self) -> Result<bool, String> {
        self.config
            .lock()
            .map(|settings| settings.general.show_ref_p_plh_confirm_dialog)
            .map_err(|_| "AUTOTYPE_POLICY_UNAVAILABLE".to_owned())
    }

    /// Character selection reads only visibility flags and column presence;
    /// never clone the full configuration or any remote credentials.
    #[cfg(desktop)]
    pub(crate) fn char_picker_preferences(&self) -> Result<(bool, bool), String> {
        self.config
            .lock()
            .map(|config| {
                (
                    config.security.hide_passwords_main
                        || !config
                            .general
                            .entry_columns
                            .iter()
                            .any(|column| column.id == "password" && column.visible),
                    config.security.unhide_button_also_unhides_source,
                )
            })
            .map_err(|_| "AUTOTYPE_CHARACTER_CONFIG_UNAVAILABLE".into())
    }

    /// Hotkey warning queries never clone remote credentials or the full config.
    #[cfg(desktop)]
    pub(crate) fn hotkey_warning_settings(&self) -> Result<(bool, String), String> {
        self.config
            .lock()
            .map(|guard| {
                (
                    guard.integration.check_hot_keys,
                    guard.keyboard.auto_type_global.clone(),
                )
            })
            .map_err(|_| "HOTKEY_CHECK_CONFIG_UNAVAILABLE".to_owned())
    }

    /// Quick Find only needs these nonsecret flags, never transport credentials.
    pub(crate) fn quick_find_settings(&self) -> Result<crate::vault::QuickFindOptions, String> {
        self.config
            .lock()
            .map(|guard| crate::vault::QuickFindOptions {
                search_in_passwords: guard.general.quick_find_search_in_passwords,
                deref_data: guard.general.quick_find_deref_data,
                exclude_expired: guard.general.quick_find_exclude_expired,
            })
            .map_err(|_| "QUICK_FIND_CONFIG_UNAVAILABLE".to_owned())
    }

    pub(crate) fn copy_window_preferences(&self) -> Result<(bool, bool), String> {
        self.config
            .lock()
            .map(|config| {
                (
                    config.general.drop_to_back_after_clipboard_copy,
                    config.general.minimize_after_clipboard_copy,
                )
            })
            .map_err(|_| "WINDOW_ACTION_UNAVAILABLE".to_owned())
    }

    pub(crate) fn clipboard_exit_enabled(&self) -> Result<bool, String> {
        self.config
            .lock()
            .map(|config| config.security.clipboard_clear_on_exit)
            .map_err(|_| "CLIPBOARD_CONFIG_UNAVAILABLE".to_owned())
    }

    /// Renderer-facing snapshot: remote credentials are blanked so stored
    /// secrets never cross the IPC boundary (the Transports resolve them
    /// server-side by profile path; the UI edits through placeholder
    /// semantics below). Use [`Self::get`] for backend-internal access.
    pub fn get_masked(&self) -> Result<AppConfig, String> {
        self.config
            .lock()
            .map(|guard| {
                let mut masked = guard.clone();
                for profile in &mut masked.remote_profiles {
                    profile.settings.access_key.clear();
                    profile.settings.secret_key.clear();
                }
                masked.integration.proxy.password.clear();
                masked
            })
            .map_err(|_| "配置锁已损坏".to_owned())
    }

    /// Whether the stored profile holds credentials (for placeholder UI).
    /// Does not reveal any secret material.
    pub fn secret_presence(&self, path: &str) -> Result<(bool, bool), String> {
        let settings = self.remote_settings(path)?;
        Ok((
            !settings.access_key.is_empty(),
            !settings.secret_key.is_empty(),
        ))
    }

    /// Whether the saved proxy configuration holds a password (placeholder UI
    /// only; never reveals secret material).
    pub fn proxy_secret_presence(&self) -> Result<bool, String> {
        Ok(!self.proxy_settings()?.password.is_empty())
    }

    /// Outbound client configuration: proxy settings including the decrypted
    /// password. Backend-only; callers must not return this across IPC.
    pub fn proxy_settings(&self) -> Result<ProxySettings, String> {
        self.config
            .lock()
            .map(|guard| guard.integration.proxy.clone())
            .map_err(|_| "配置锁已损坏".to_owned())
    }

    /// Remove the saved proxy password: the config keeps the proxy address and
    /// username, but no credential material remains at rest or in memory.
    pub fn clear_proxy_secret(&self) -> Result<ProxySettings, String> {
        let mut guard = self.config.lock().map_err(|_| "配置锁已损坏".to_owned())?;
        let mut updated = guard.clone();
        updated.integration.proxy.password.clear();
        write_config(&self.project_dir, &updated)?;
        let masked = updated.integration.proxy.clone();
        *guard = updated;
        self.proxy_password_unreadable
            .store(false, Ordering::Release);
        Ok(masked)
    }

    /// Whether `path` names a profile whose stored credential reference this
    /// machine could not resolve. The presence flags are then false for a
    /// reason other than "nothing was ever saved".
    pub fn credential_unreadable(&self, path: &str) -> bool {
        self.unreadable_credentials
            .iter()
            .any(|name| name == path || path.ends_with(name))
    }

    pub fn set(&self, config: AppConfig) -> Result<AppConfig, String> {
        let mut normalized = normalize_config(config);
        normalized.integration.auto_type_safety.abort_on_windows = normalized
            .integration
            .auto_type_safety
            .validate_abort_windows()?;
        // Placeholder-keep: the renderer edits from a masked snapshot, so an
        // empty credential means "keep the stored one", never "clear it".
        // (Clearing happens by deleting the profile.) New non-empty values
        // replace; profiles unknown to the store are taken as-is. The lock is
        // held across the disk write so concurrent `set()` calls cannot
        // interleave file contents with in-memory state.
        let mut guard = self.config.lock().map_err(|_| "配置锁已损坏".to_owned())?;
        for incoming in &mut normalized.remote_profiles {
            let incoming_path = incoming.path();
            if let Some(stored) = guard
                .remote_profiles
                .iter()
                .find(|p| p.path() == incoming_path)
            {
                if incoming.settings.access_key.is_empty() {
                    incoming.settings.access_key = stored.settings.access_key.clone();
                }
                if incoming.settings.secret_key.is_empty() {
                    incoming.settings.secret_key = stored.settings.secret_key.clone();
                }
            }
        }
        if normalized.integration.proxy.password.is_empty() {
            normalized.integration.proxy.password = guard.integration.proxy.password.clone();
        }
        write_config(&self.project_dir, &normalized)?;
        let policy_changed = guard.integration.auto_type_safety
            != normalized.integration.auto_type_safety
            || guard.integration.auto_type_matching.normalize_dashes
                != normalized.integration.auto_type_matching.normalize_dashes;
        *guard = normalized.clone();
        self.proxy_password_unreadable
            .store(false, Ordering::Release);
        if policy_changed {
            self.autotype_revision.fetch_add(1, Ordering::Release);
        }
        drop(guard);
        // Echo back masked: `set_config` must not become a read-back oracle.
        for profile in &mut normalized.remote_profiles {
            profile.settings.access_key.clear();
            profile.settings.secret_key.clear();
        }
        normalized.integration.proxy.password.clear();
        Ok(normalized)
    }

    /// Resolve a canonical `<kind>/<name>` path to decrypted settings. Remote
    /// credentials remain backend-owned and never cross the IPC boundary.
    pub fn remote_settings(&self, path: &str) -> Result<RemoteSettings, String> {
        self.remote_profile(path).map(|(_, settings)| settings)
    }

    /// Canonical path + settings for one profile. The path also determines the
    /// local mirror hierarchy (`Storage/remote/<kind>/<name>`).
    pub fn remote_profile(&self, path: &str) -> Result<(String, RemoteSettings), String> {
        let guard = self.config.lock().map_err(|_| "配置锁已损坏".to_owned())?;
        let profile = guard
            .remote_profiles
            .iter()
            .find(|profile| profile.path() == path)
            .ok_or_else(|| format!("远程配置不存在: {path}"))?;
        Ok((profile.path(), profile.settings.clone()))
    }
}

#[cfg(test)]
mod credential_namespace_tests {
    use super::*;

    #[test]
    fn namespace_separates_transports_and_data_roots() {
        let first = tempfile::TempDir::new().unwrap();
        let second = tempfile::TempDir::new().unwrap();
        let s3 = credential_namespace(first.path(), "s3/config_1");
        assert_ne!(s3, credential_namespace(first.path(), "webdav/config_1"));
        assert_ne!(s3, credential_namespace(second.path(), "s3/config_1"));
        assert_eq!(
            s3,
            credential_namespace(&first.path().join("."), "s3/config_1")
        );
    }
}

#[cfg(test)]
#[path = "autotype_policy_store_tests.rs"]
mod autotype_policy_store_tests;
