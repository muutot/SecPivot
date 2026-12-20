//! Config IPC commands: read/write settings plus bridge/RPC server sync
//! (extracted from commands.rs).

use crate::config;
use crate::config::ConfigStore;
#[cfg(desktop)]
use crate::register_global_hotkeys;
use crate::vault;
#[cfg(desktop)]
use crate::HotkeyKind;
use tauri::Manager;
// ---------------------------------------------------------------------------
// Config commands
// ---------------------------------------------------------------------------

/// Full settings snapshot with remote credentials blanked: stored secrets
/// never cross the IPC boundary (transports resolve them server-side by
/// profile path; see `ConfigStore::remote_settings`).
#[tauri::command]
pub(crate) fn get_config(
    store: tauri::State<'_, ConfigStore>,
) -> Result<config::AppConfig, String> {
    store.get_masked()
}

#[tauri::command]
pub(crate) fn tray_preferences_supported(app: tauri::AppHandle) -> bool {
    #[cfg(desktop)]
    {
        crate::tray_preferences::supported(&app)
    }
    #[cfg(not(desktop))]
    {
        let _ = app;
        false
    }
}

/// Metadata only. Log contents never cross IPC.
#[tauri::command]
pub(crate) fn diagnostic_log_status() -> crate::diagnostics::DiagnosticStatus {
    crate::diagnostics::global().status()
}

#[tauri::command]
pub(crate) fn validate_local_backup_template(template: String) -> Result<String, String> {
    crate::vault::local_backup::validate_template(&template)
}

/// Validate a draft without changing persistent or active settings.
#[tauri::command]
pub(crate) fn validate_autotype_abort_windows(
    patterns: Vec<String>,
) -> Result<Vec<String>, String> {
    config::AutoTypeSafetySettings {
        abort_on_windows: patterns,
        ..Default::default()
    }
    .validate_abort_windows()
}

/// Nonsecret suggestions only; no database or keyfile content is read.
#[tauri::command]
pub(crate) async fn search_key_files(
    store: tauri::State<'_, ConfigStore>,
) -> Result<crate::keyfile_search::KeyfileSuggestions, String> {
    let integration = store.get()?.integration;
    Ok(crate::keyfile_search::search(
        integration.search_key_files,
        integration.search_key_files_on_removable_media,
    )
    .await)
}

/// Whether a remote profile holds stored credentials, without revealing
/// them. Drives the settings/welcome placeholder UI ("saved — leave blank
/// to keep"): an empty field means keep, a filled one replaces.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteSecretPresence {
    pub access_key: bool,
    pub secret_key: bool,
    /// The profile had a saved credential reference this machine could not
    /// resolve, so an empty field means "unreadable", not "never saved".
    pub unreadable: bool,
}

#[tauri::command]
pub(crate) fn remote_secret_present(
    store: tauri::State<'_, ConfigStore>,
    profile: String,
) -> Result<RemoteSecretPresence, String> {
    let (access_key, secret_key) = store.secret_presence(&profile)?;
    Ok(RemoteSecretPresence {
        access_key,
        secret_key,
        unreadable: store.credential_unreadable(&profile),
    })
}

/// Whether the proxy configuration holds a stored password, without revealing
/// it. Drives the settings placeholder ("saved — leave blank to keep") and
/// the unreadable explanation; clearing is an explicit separate command so a
/// blank field never deletes a saved credential.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxySecretPresence {
    pub saved: bool,
    pub unreadable: bool,
}

#[tauri::command]
pub(crate) fn proxy_secret_present(
    store: tauri::State<'_, ConfigStore>,
) -> Result<ProxySecretPresence, String> {
    Ok(ProxySecretPresence {
        saved: store.proxy_secret_presence()?,
        unreadable: store.proxy_password_unreadable(),
    })
}

/// Explicitly delete the stored proxy password (KeePass's empty
/// password field means no credential; the renderer's blank-field-keeps rule
/// needs this separate action).
#[tauri::command]
pub(crate) fn clear_proxy_secret(store: tauri::State<'_, ConfigStore>) -> Result<(), String> {
    store.clear_proxy_secret().map(|_| ())
}

/// Where the app keeps its data and whether it runs portably (data beside the
/// executable). Read-only introspection for the About panel.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub portable: bool,
    pub config_path: String,
    pub data_dir: String,
}

#[tauri::command]
pub(crate) fn app_info(store: tauri::State<'_, ConfigStore>) -> AppInfo {
    AppInfo {
        portable: store.is_portable(),
        config_path: store.config_path().to_string_lossy().to_string(),
        data_dir: store.data_dir().to_string_lossy().to_string(),
    }
}

/// Set the main-window opacity in percent (40–100, Windows layered window).
/// The `windowOpacity` setting was previously persisted but never applied;
/// the settings bootstrap invokes this on every settings change so the
/// slider takes effect. 100% restores the default (non-layered) style.
#[tauri::command]
pub(crate) fn set_window_opacity(app: tauri::AppHandle, opacity: f64) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use tauri::Manager;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowLongW, SetLayeredWindowAttributes, SetWindowLongW, GWL_EXSTYLE, LWA_ALPHA,
            WS_EX_LAYERED,
        };
        let Some(window) = app.get_webview_window("main") else {
            return Ok(());
        };
        let Ok(hwnd) = window.hwnd() else {
            return Err("获取窗口句柄失败".to_owned());
        };
        let hwnd = hwnd.0;
        // SAFETY: `hwnd` is the live main window owned by the Tauri runtime.
        unsafe {
            let mut exstyle = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            let alpha = (opacity.clamp(40.0, 100.0) / 100.0 * 255.0).round() as u8;
            if alpha == 255 {
                exstyle &= !WS_EX_LAYERED;
                SetWindowLongW(hwnd, GWL_EXSTYLE, exstyle as i32);
            } else {
                exstyle |= WS_EX_LAYERED;
                SetWindowLongW(hwnd, GWL_EXSTYLE, exstyle as i32);
                if SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA) == 0 {
                    return Err("设置窗口透明度失败".to_owned());
                }
            }
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (app, opacity);
        Ok(())
    }
}

/// Keep the main window above other windows (KeePass "Interface" option).
/// Uses Tauri's cross-platform window API rather than a Win32-specific style,
/// so it works on every desktop target; a missing main window is a no-op.
#[tauri::command]
pub(crate) fn set_always_on_top(app: tauri::AppHandle, on_top: bool) -> Result<(), String> {
    #[cfg(desktop)]
    {
        crate::platform::autotype::window::set_topmost(&app, on_top)
    }
    #[cfg(not(desktop))]
    {
        // Always-on-top is a desktop window option; mobile has no main window
        // to keep above other applications.
        let _ = (app, on_top);
        Ok(())
    }
}

/// Trim a stored backup template, falling back to the default when empty.
pub(crate) fn normalize_backup_template(template: &str) -> String {
    let trimmed = template.trim();
    if trimmed.is_empty() {
        vault::DEFAULT_BACKUP_TEMPLATE.to_owned()
    } else {
        trimmed.to_owned()
    }
}

#[tauri::command]
pub(crate) fn set_config(
    store: tauri::State<'_, ConfigStore>,
    app: tauri::AppHandle,
    config: config::AppConfig,
) -> Result<config::AppConfig, String> {
    let saved = store.set(config)?;
    crate::diagnostics::global().configure(store.data_dir(), saved.logging.enabled);
    #[cfg(desktop)]
    crate::tray_preferences::sync(&app);
    #[cfg(desktop)]
    register_global_hotkeys(
        &app,
        &[
            (&saved.keyboard.auto_type_global, HotkeyKind::AutoType),
            (
                &saved.keyboard.auto_type_password_global,
                HotkeyKind::AutoTypePassword,
            ),
            (
                &saved.keyboard.auto_type_selected_global,
                HotkeyKind::AutoTypeSelected,
            ),
            (&saved.keyboard.tcato_summon_global, HotkeyKind::Tcato),
            (&saved.keyboard.show_window_global, HotkeyKind::ShowWindow),
            (&saved.keyboard.entry_menu_global, HotkeyKind::EntryMenu),
        ],
    );
    sync_vault_matching(&app, &saved);
    sync_local_backup(&app, &saved);
    sync_capture_guard(&app, &saved);
    #[cfg(desktop)]
    sync_bridge(&app, &saved);
    #[cfg(desktop)]
    sync_rpc(&app, &saved);
    Ok(saved)
}

/// Re-apply the screen-capture guard when the setting changes at runtime: a
/// vault already open must pick up the toggle without requiring a reopen, and
/// turning it off must release the guard immediately.
pub(crate) fn sync_capture_guard(app: &tauri::AppHandle, config: &config::AppConfig) {
    let Some(session) = app.try_state::<std::sync::Mutex<crate::vault::VaultSession>>() else {
        return;
    };
    let Ok(active) = session.lock() else {
        return;
    };
    if !active.is_open() {
        return;
    }
    crate::platform::shield::set_capture_guard(app, config.security.screen_capture_guard);
}

pub(crate) fn sync_local_backup(app: &tauri::AppHandle, config: &config::AppConfig) {
    let Some(session) = app.try_state::<std::sync::Mutex<crate::vault::VaultSession>>() else {
        return;
    };
    let Some(vaults) = app.try_state::<crate::vault::VaultSessions>() else {
        return;
    };
    let Ok(mut active) = session.lock() else {
        return;
    };
    if let Err(error) = vaults.set_local_backup(&mut active, &config.local_backup) {
        eprintln!("local backup settings could not be applied: {error}");
    }
}

/// Keep URL matching consistent across the active slot, parked tabs and
/// sessions opened after the setting changes. Startup calls this after both
/// managed states are registered so persisted configuration applies before
/// either loopback server begins serving requests.
pub(crate) fn sync_vault_matching(app: &tauri::AppHandle, config: &config::AppConfig) {
    let Some(session) = app.try_state::<std::sync::Mutex<crate::vault::VaultSession>>() else {
        return;
    };
    let Some(vaults) = app.try_state::<crate::vault::VaultSessions>() else {
        return;
    };
    let Ok(mut active) = session.lock() else {
        return;
    };
    let _ =
        vaults.set_match_registrable_domain(&mut active, config.rpc.match_by_registrable_domain);
    let _ = vaults.set_rpc_session_timeout(&mut active, config.rpc.session_timeout_secs);
}

/// Start or stop the loopback bridge to match `bridge.enabled`; failures are
/// logged, never fatal (the app stays usable without browser integration).
#[cfg(desktop)]
pub(crate) fn sync_bridge(app: &tauri::AppHandle, config: &config::AppConfig) {
    let state = app.state::<crate::bridge::server::BridgeState>();
    state.set_generator(config.database.generator.clone());
    if config.bridge.enabled {
        if let Err(e) = state.start(app) {
            eprintln!("bridge: {e}");
        }
    } else {
        state.stop();
    }
}

/// Start or stop the loopback KeePassRPC server to match `rpc.enabled`;
/// failures are logged, never fatal (the app stays usable without Kee).
#[cfg(desktop)]
pub(crate) fn sync_rpc(app: &tauri::AppHandle, config: &config::AppConfig) {
    let state = app.state::<crate::rpc::server::RpcState>();
    state.set_generator(config.database.generator.clone());
    if config.rpc.enabled {
        if let Err(e) = state.start(app) {
            eprintln!("rpc: {e}");
        }
    } else {
        state.stop();
    }
}
