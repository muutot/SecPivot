//! Entry read-only + export IPC commands: password/TOTP fetch on demand,
//! security report, CSV export, CSV/XML import file reader (extracted from
//! commands.rs).

#[cfg(desktop)]
use super::vault_open::OpenGuard;
use super::vault_open::OperationGuard;
use super::{with_resolved_vault_session, with_vault_session};
use crate::config::ConfigStore;
use crate::vault;
use crate::vault::{EntryStorage, SecurityReport, VaultSession, VaultSessions};
use std::path::Path;
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};
#[cfg(desktop)]
use tauri_plugin_opener::OpenerExt;
use tokio::sync::Notify;
use zeroize::Zeroize;

pub(crate) struct HibpCancel {
    pub notify: Arc<Notify>,
    pub flag: Arc<std::sync::atomic::AtomicBool>,
    /// Run generation, bumped by every `reset`. A run that observes a newer
    /// epoch must stop even when the flag was cleared: otherwise a second
    /// run's reset would erase the first run's cancel and let it finish
    /// stale work (and stale network requests) instead of aborting.
    pub epoch: Arc<std::sync::atomic::AtomicU64>,
    /// Session that owns the current run (`reset_for`). A cancel from any
    /// other session is ignored so one tab cannot abort another tab's run.
    owner: Mutex<Option<String>>,
}

impl Default for HibpCancel {
    fn default() -> Self {
        Self {
            notify: Arc::new(Notify::new()),
            flag: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            epoch: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            owner: Mutex::new(None),
        }
    }
}

impl HibpCancel {
    /// Request cancellation: persisting the flag (for tasks spawned after
    /// the wake) plus waking tasks already awaiting on `notify`.
    pub(crate) fn cancel(&self) {
        self.flag.store(true, std::sync::atomic::Ordering::SeqCst);
        self.notify.notify_waiters();
    }

    /// Session-scoped cancel: fires only when `session_id` owns the current
    /// run (or when no run is tracked and no session is given, preserving the
    /// legacy global behavior for compat callers).
    pub(crate) fn cancel_for(&self, session_id: Option<&str>) {
        let owned = self.owner.lock().map(|owner| owner.clone()).unwrap_or(None);
        match (owned.as_deref(), session_id) {
            (Some(owner), Some(id)) if owner == id => self.cancel(),
            (None, None) => self.cancel(),
            _ => {}
        }
    }

    /// Start a new run generation: clears any previous cancel, wakes tasks
    /// parked by the previous run so they observe the epoch change, and
    /// returns the new epoch for `should_stop`.
    pub(crate) fn reset(&self) -> u64 {
        let epoch = self.epoch.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        self.flag.store(false, std::sync::atomic::Ordering::SeqCst);
        self.notify.notify_waiters();
        epoch
    }

    /// Start a new run generation owned by `session_id` (see `owner`).
    pub(crate) fn reset_for(&self, session_id: &str) -> u64 {
        if let Ok(mut owner) = self.owner.lock() {
            *owner = Some(session_id.to_owned());
        }
        self.reset()
    }

    /// Whether the run started at `epoch` must stop: cancelled inside its own
    /// generation, or superseded by a newer `reset`.
    pub(crate) fn should_stop(&self, epoch: u64) -> bool {
        self.epoch.load(std::sync::atomic::Ordering::SeqCst) != epoch
            || self.flag.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[tauri::command]
pub(crate) fn cancel_hibp(
    cancel: tauri::State<'_, HibpCancel>,
    session_id: Option<String>,
) -> Result<(), String> {
    cancel.cancel_for(session_id.as_deref());
    Ok(())
}

/// Text import cap (8 MiB), enforced during reads as well as metadata preflight.
const MAX_TEXT_IMPORT_BYTES: u64 = 8 * 1024 * 1024;

/// Resolve a username UUID reference only for an explicit user action.
#[tauri::command]
pub(crate) fn get_entry_username(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
) -> Result<String, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.get_entry_username(&uuid),
    )
}

/// Fetch one entry's password on demand; passwords are never part of `VaultState`.
#[tauri::command]
pub(crate) fn get_entry_password(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
) -> Result<String, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.get_entry_password(&uuid),
    )
}

/// Fetch one entry's TOTP seed on demand; seeds are never part of `VaultState`.
#[tauri::command]
pub(crate) fn get_entry_totp(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
) -> Result<Option<String>, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.get_entry_totp(&uuid),
    )
}

/// Fetch one custom field's value on demand; protected custom fields are never
/// part of `VaultState`/`VaultEntry`.
#[tauri::command]
pub(crate) fn get_custom_field_value(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    name: String,
) -> Result<Option<String>, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.get_custom_field_value(&uuid, &name),
    )
}

/// Server-side security analysis; no passwords leave the session.
#[tauri::command]
pub(crate) fn security_report(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
) -> Result<SecurityReport, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.security_report(),
    )
}

/// Group entries whose passwords are similar (server-side analysis; passwords
/// never cross IPC).
#[tauri::command]
pub(crate) fn similar_passwords(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
) -> Result<Vec<crate::vault::SimilarPasswordGroup>, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.similar_passwords(),
    )
}

/// Clear the stored history of every entry; returns how many entries had
/// history removed plus the refreshed state.
#[tauri::command]
pub(crate) fn clear_all_history(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
) -> Result<crate::vault::HistoryCleanResult, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.clear_all_history(),
    )
}

/// List entries whose expiry has passed (maintenance view; recycle bin
/// excluded, no secrets).
#[tauri::command]
pub(crate) fn expired_entries(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
) -> Result<Vec<crate::vault::ExpiredEntry>, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.expired_entries(),
    )
}

/// Vault-wide change timeline: transitions between consecutive snapshots,
/// newest first (recycle bin excluded, capped, no secrets).
#[tauri::command]
pub(crate) fn change_timeline(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
) -> Result<Vec<crate::vault::ChangeTimelineEvent>, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.change_timeline(),
    )
}

/// Check the selected (or every) entry's passwords against HIBP using
/// Testable core of the HIBP k-anonymity range check, extracted from
/// `check_hibp`: groups entries by 5-char SHA-1 prefix, fetches each distinct
/// range from `base_url`, matches suffixes locally, honors cooperative cancel
/// (flag checks plus `Notify` wake), and reports progress through
/// `on_progress`. Owns `entries` and zeroizes every password on all return
/// paths, mirroring the old blocking `breach::check_hibp`.
pub(crate) async fn check_hibp_entries(
    entries: Vec<(String, String, String, String)>,
    client: &reqwest::Client,
    base_url: &str,
    cancel: &HibpCancel,
    epoch: u64,
    mut on_progress: impl FnMut(usize, usize),
) -> Result<Vec<crate::vault::BreachFinding>, String> {
    // Group by 5-char prefix to avoid duplicate range fetches (same as breach::check_hibp).
    let mut by_prefix: std::collections::HashMap<String, Vec<usize>> =
        std::collections::HashMap::new();
    for (index, (_, _, _, password)) in entries.iter().enumerate() {
        if cancel.should_stop(epoch) {
            break;
        }
        let prefix =
            crate::crypto::hex(&crate::crypto::sha1_bytes(password.as_bytes()))[..5].to_uppercase();
        by_prefix.entry(prefix).or_default().push(index);
    }

    let total = by_prefix.len();
    let mut findings: Vec<crate::vault::BreachFinding> = Vec::new();

    for (done_idx, (mut prefix, indices)) in by_prefix.into_iter().enumerate() {
        if cancel.should_stop(epoch) {
            break;
        }
        let url = format!("{base_url}{prefix}");
        let body = tokio::select! {
            res = async {
                let resp = client.get(&url).send().await
                    .map_err(|e| format!("HIBP 查询失败: {e}"))?;
                let resp = resp.error_for_status()
                    .map_err(|e| format!("HIBP 返回错误: {e}"))?;
                resp.text().await
                    .map_err(|e| format!("读取 HIBP 响应失败: {e}"))
            } => match res {
                Ok(b) => b,
                Err(e) => {
                    // Single prefix failure aborts the whole check (matches old blocking behavior).
                    for (_, _, _, mut password) in entries {
                        password.zeroize();
                    }
                    return Err(e);
                }
            },
            _ = cancel.notify.notified() => {
                eprintln!("[hibp] 已取消 {prefix}");
                break;
            }
        };
        // Derived digests are wiped once used; only full-hash comparisons
        // happen above, so nothing below needs the prefix again.
        prefix.zeroize();

        // Local suffix matching (same as breach::parse_range + full-hash compare).
        let suffixes = {
            let mut map = std::collections::HashMap::new();
            for line in body.lines() {
                if let Some((suffix, count)) = line.trim().split_once(':') {
                    if let Ok(n) = count.trim().parse::<usize>() {
                        map.insert(suffix.trim().to_uppercase(), n);
                    }
                }
            }
            map
        };
        for index in indices {
            let (uuid, title, username, password) = &entries[index];
            let mut digest =
                crate::crypto::hex(&crate::crypto::sha1_bytes(password.as_bytes())).to_uppercase();
            let suffix = &digest[5..];
            if let Some(&count) = suffixes.get(suffix) {
                findings.push(crate::vault::BreachFinding {
                    uuid: uuid.clone(),
                    title: title.clone(),
                    username: username.clone(),
                    count,
                });
            }
            digest.zeroize();
        }
        let done = done_idx + 1;
        on_progress(done, total);
        if cancel.should_stop(epoch) {
            break;
        }
    }

    findings.sort_by_key(|f| std::cmp::Reverse(f.count));
    for (_, _, _, mut password) in entries {
        password.zeroize();
    }
    Ok(findings)
}

/// k-anonymity: only the first 5 hex chars of each SHA-1 leave the machine.
/// Strictly opt-in; network I/O runs off the async runtime with per-prefix
/// 15 s timeout, `hibp-progress` events, and cooperative cancel via
/// `cancel_hibp` (mirrors `cancel_favicons`).
#[tauri::command]
pub(crate) async fn check_hibp(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    config: tauri::State<'_, ConfigStore>,
    cancel_state: tauri::State<'_, HibpCancel>,
    session_id: Option<String>,
    uuids: Option<Vec<String>>,
) -> Result<Vec<crate::vault::BreachFinding>, String> {
    let (resolved_id, entries) = {
        let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        let (id, rows) =
            vaults.with_resolved_session_mut(&mut active, session_id.as_deref(), |target| {
                target.hibp_entries(uuids.as_deref())
            })?;
        (id, rows)
    };
    if entries.is_empty() {
        return Ok(Vec::new());
    }
    // Reset cancel flag for this run (owned by the originating session so a
    // cancel from another tab cannot abort it).
    let epoch = cancel_state.reset_for(&resolved_id);

    let proxy = config.proxy_settings()?;
    let plan = crate::net::proxy_plan(&proxy);
    let builder = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .user_agent("SecPivot/1.0 (HIBP k-anonymity range check)");
    let builder = crate::net::apply_proxy_to_builder(builder, &plan)?;
    let client = crate::net::client_builder(builder)
        .build()
        .map_err(|e| format!("构建 HIBP 客户端失败: {e}"))?;

    check_hibp_entries(
        entries,
        &client,
        crate::vault::HIBP_RANGE_URL,
        &cancel_state,
        epoch,
        |done, total| {
            let _ = app.emit(
                "hibp-progress",
                crate::vault::HibpProgress {
                    session_id: resolved_id.clone(),
                    done,
                    total,
                },
            );
        },
    )
    .await
}

/// Byte-size breakdown of an entry's stored data (fields, attachments, history).
#[tauri::command]
pub(crate) fn get_entry_storage(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
) -> Result<EntryStorage, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.get_entry_storage(&uuid),
    )
}

/// A successful file write remains successful if an optional desktop action fails.
#[derive(Debug, Clone, Copy, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub post_action_failed: bool,
}

#[derive(Clone)]
enum ExportFormat {
    Csv,
    Xml {
        scope: Option<vault::XmlExportScope>,
    },
    Html {
        include_passwords: bool,
    },
}
const EXPORT_CANCELLED: &str = "EXPORT_CANCELLED";
fn export_cancelled(_: String) -> String {
    EXPORT_CANCELLED.to_owned()
}

async fn export_prepared_file(
    app: tauri::AppHandle,
    config: &ConfigStore,
    vaults: &VaultSessions,
    session: &Mutex<VaultSession>,
    session_id: Option<&str>,
    path: String,
    format: ExportFormat,
) -> Result<ExportResult, String> {
    #[cfg(desktop)]
    let active_guard = OpenGuard::capture(vaults, session).map_err(export_cancelled)?;
    #[cfg(desktop)]
    let active_origin = active_guard.origin();
    let guard = OperationGuard::new();
    let requested = config.export_post_preferences()?;
    let scoped_xml = matches!(&format, ExportFormat::Xml { scope: Some(_) });
    let parent_groups = if scoped_xml {
        config.export_parent_groups()?
    } else {
        false
    };
    // Queue only a nonsecret source identity; no plaintext waits for a worker.
    let (resolved_id, source) =
        with_resolved_vault_session(vaults, session, session_id, |target| {
            target.source_read_origin()
        })?;
    let origin = guard.bind(resolved_id.clone(), source);
    #[cfg(desktop)]
    {
        active_origin
            .ensure_current(vaults)
            .map_err(export_cancelled)?;
        if vaults.active_id().as_deref() != Some(resolved_id.as_str()) {
            return Err(EXPORT_CANCELLED.into());
        }
    }
    origin.ensure_current(&app).map_err(export_cancelled)?;
    tauri::async_runtime::spawn_blocking(move || {
        let vaults = app.state::<VaultSessions>();
        let session = app.state::<Mutex<VaultSession>>();
        // Build, write and clear plaintext inside the actual worker's source
        // lock. A queued/abandoned worker holds only nonsecret source metadata.
        with_vault_session(
            vaults.inner(),
            session.inner(),
            Some(&resolved_id),
            |target| {
                origin.ensure_target(target).map_err(export_cancelled)?;
                if vaults.is_closing() {
                    return Err(EXPORT_CANCELLED.into());
                }
                #[cfg(desktop)]
                active_origin
                    .ensure_current(vaults.inner())
                    .map_err(export_cancelled)?;
                let content = zeroize::Zeroizing::new(match format {
                    ExportFormat::Csv => target.export_csv_content()?,
                    ExportFormat::Xml { scope: None } => target.export_xml_content()?,
                    ExportFormat::Xml { scope: Some(scope) } => {
                        if app.state::<ConfigStore>().export_parent_groups()? != parent_groups {
                            return Err(EXPORT_CANCELLED.into());
                        }
                        target.export_scoped_xml_content(&scope, parent_groups)?
                    }
                    ExportFormat::Html { include_passwords } => {
                        target.emergency_sheet_content(include_passwords)?
                    }
                });
                // Cancellation during preparation refuses the write; the owned
                // content clears before this closure releases the source lock.
                origin.ensure_target(target).map_err(export_cancelled)?;
                #[cfg(desktop)]
                active_origin
                    .ensure_current(vaults.inner())
                    .map_err(export_cancelled)?;
                if scoped_xml && app.state::<ConfigStore>().export_parent_groups()? != parent_groups
                {
                    return Err(EXPORT_CANCELLED.into());
                }
                let written = vault::write_csv_file(&path, &content);
                drop(content);
                written
            },
        )?;
        #[cfg(desktop)]
        let post_action_failed = with_vault_session(
            vaults.inner(),
            session.inner(),
            Some(&resolved_id),
            |target| {
                if origin.ensure_target(target).is_err()
                    || active_origin.ensure_current(vaults.inner()).is_err()
                {
                    return Ok(false);
                }
                let config = app.state::<ConfigStore>();
                let latest = config.export_post_preferences()?;
                if !(requested.0 && latest.0 || requested.1 && latest.1) {
                    return Ok(false);
                }
                // The desktop actions only address a completed local regular
                // file, never content:// or another URI/provider destination.
                if !Path::new(&path).is_absolute() {
                    return Ok(true);
                }
                let destination =
                    std::fs::canonicalize(&path).map_err(|_| "无法定位已导出的文件".to_owned())?;
                if !destination.is_file() {
                    return Ok(true);
                }
                let mut failed = false;
                if requested.0
                    && config.export_post_preferences()?.0
                    && origin.ensure_target(target).is_ok()
                    && active_origin.ensure_current(vaults.inner()).is_ok()
                {
                    let Some(local_path) = destination.to_str() else {
                        return Ok(true);
                    };
                    failed |= app.opener().open_path(local_path, None::<&str>).is_err();
                }
                if requested.1
                    && config.export_post_preferences()?.1
                    && origin.ensure_target(target).is_ok()
                    && active_origin.ensure_current(vaults.inner()).is_ok()
                {
                    failed |= app.opener().reveal_item_in_dir(&destination).is_err();
                }
                Ok(failed)
            },
        )
        .unwrap_or(true);
        #[cfg(not(desktop))]
        let post_action_failed = {
            let _ = requested;
            false
        };
        Ok(ExportResult { post_action_failed })
    })
    .await
    .map_err(|_| "导出任务内部错误".to_owned())?
}

/// Export CSV to a user-picked destination; plaintext stays native.
#[tauri::command]
pub(crate) async fn export_csv(
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    path: String,
) -> Result<ExportResult, String> {
    export_prepared_file(
        app,
        config.inner(),
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        path,
        ExportFormat::Csv,
    )
    .await
}

/// HTML may contain passwords only after the existing explicit UI choice.
#[tauri::command]
pub(crate) async fn export_emergency_sheet(
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    path: String,
    include_passwords: bool,
) -> Result<ExportResult, String> {
    export_prepared_file(
        app,
        config.inner(),
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        path,
        ExportFormat::Html { include_passwords },
    )
    .await
}

/// Full KeePass PlainXml export retains the existing serializer and payload.
#[tauri::command]
pub(crate) async fn export_xml(
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    path: String,
    scope: Option<vault::XmlExportScope>,
) -> Result<ExportResult, String> {
    export_prepared_file(
        app,
        config.inner(),
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        path,
        ExportFormat::Xml { scope },
    )
    .await
}

/// Read a user-picked UTF-8 CSV/XML/JSON/1PIF file. Document URIs use the
/// provider display name for format validation; local paths use their actual
/// extension. The name check is a format filter, not filesystem authorization.
#[tauri::command]
pub(crate) fn read_text_file(path: String, file_name: Option<String>) -> Result<String, String> {
    let path = Path::new(&path);
    validate_text_import_path(path, file_name.as_deref())?;
    let bytes = vault::file_io::read_with_limit(path, "导入文件", MAX_TEXT_IMPORT_BYTES)?;
    String::from_utf8(bytes).map_err(|_| "导入文件不是有效的 UTF-8 文本".to_owned())
}

fn validate_text_import_path(path: &Path, file_name: Option<&str>) -> Result<(), String> {
    let name = if vault::file_io::is_document_uri(path) {
        Path::new(
            file_name.ok_or_else(|| "无法确定文档类型，请重新选择有扩展名的导入文件".to_owned())?,
        )
    } else {
        path
    };
    let allowed = name.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        e.eq_ignore_ascii_case("csv")
            || e.eq_ignore_ascii_case("xml")
            || e.eq_ignore_ascii_case("json")
            || e.eq_ignore_ascii_case("1pif")
    });
    if !allowed {
        return Err("仅支持导入 .csv / .xml / .json / .1pif 文件".to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod text_import_tests {
    use super::*;

    #[test]
    fn document_type_uses_display_name_and_local_type_cannot_be_overridden() {
        let uri = Path::new("content://synthetic/document/42");
        for name in ["export.CSV", "export.xml", "export.json", "export.1pif"] {
            assert!(validate_text_import_path(uri, Some(name)).is_ok());
        }
        assert!(validate_text_import_path(uri, None).is_err());
        assert!(validate_text_import_path(uri, Some("export.kdbx")).is_err());
        assert!(validate_text_import_path(Path::new("local.kdbx"), Some("export.csv")).is_err());
        assert!(validate_text_import_path(Path::new("local.csv"), Some("export.kdbx")).is_ok());
    }
}

/// Parse an unencrypted Bitwarden `.json` export into normalized import rows. Strict:
/// malformed documents fail; types 1–8 and their favorite metadata map to rows
/// (folders become the group path, specialized fields stay protected).
#[tauri::command]
pub(crate) fn parse_bitwarden_json(text: String) -> Result<Vec<crate::vault::ImportRow>, String> {
    let text = zeroize::Zeroizing::new(text);
    crate::vault::parse_bitwarden_json(&text)
}

/// Parse a 1Password Interchange Format (`.1pif`) text export into rows.
#[tauri::command]
pub(crate) fn parse_1pif(text: String) -> Result<Vec<crate::vault::ImportRow>, String> {
    let text = zeroize::Zeroizing::new(text);
    crate::vault::parse_1pif(&text)
}

/// KeePass `Entry → Data Exchange → Copy Entry (Encrypted|Unencrypted)`: put the
/// addressed entries on the clipboard as a KDBX entry-exchange payload. The
/// payload is never text, so the renderer cannot build it; it only asks for the
/// copy; native publication commits its wipe before the reply.
#[tauri::command]
pub(crate) fn copy_entries_exchange(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    config: tauri::State<'_, ConfigStore>,
    session_id: Option<String>,
    uuids: Vec<String>,
    encrypt: bool,
) -> Result<usize, String> {
    let (privacy, seconds) = config.clipboard_preferences()?;
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| {
            let format = crate::vault::exchange::clipboard_format_for_count(uuids.len())?;
            let payload = target.prepare_entries_exchange_payload(&uuids, encrypt)?;
            super::clipboard::copy_native_entries_with_format(format, &payload, seconds, privacy)?;
            Ok(uuids.len())
        },
    )
}

/// KeePass `Entry → Data Exchange → Paste Entry`: insert the clipboard's entries
/// into `group_uuid` under fresh UUIDs.
#[tauri::command]
pub(crate) fn paste_entries_exchange(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    group_uuid: String,
) -> Result<crate::vault::dto::PasteEntriesResult, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.paste_entries_from_exchange(&group_uuid),
    )
    .map(|(uuids, state)| crate::vault::dto::PasteEntriesResult { uuids, state })
}
