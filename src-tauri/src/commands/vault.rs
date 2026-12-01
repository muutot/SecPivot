//! Vault lifecycle + entry/group CRUD IPC commands. Authentication accepts
//! sensitive inputs; command results never return master passwords or keys.

use super::credentials::VaultPassword;
use super::{with_resolved_vault_session, with_vault_session};
use crate::config::ConfigStore;
#[cfg(desktop)]
use crate::platform::autotype;
use crate::platform::shield;
use crate::vault;
use crate::vault::{
    AttachmentInput, EntryAutoTypeInput, EntryInput, EntryPatch, HistoryVersion, ImportEntryInput,
    OtpCodeResult, VaultOpenResult, VaultSession, VaultSessions, VaultState,
};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{Emitter, Manager};
use zeroize::{Zeroize, Zeroizing};

// ---------------------------------------------------------------------------

/// Whether KeePassRPC session keys survive a lock (`rpc.keep_session_after_lock`).
fn keep_rpc_session(app: &tauri::AppHandle) -> bool {
    app.try_state::<crate::config::ConfigStore>()
        .map(|store| {
            store
                .get()
                .map(|cfg| cfg.rpc.keep_session_after_lock)
                .unwrap_or(true)
        })
        .unwrap_or(true)
}

#[tauri::command]
pub(crate) async fn open_vault(
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    path: String,
    password: VaultPassword,
    keyfile: Option<String>,
) -> Result<VaultOpenResult, String> {
    let guard = super::vault_open::OpenGuard::capture(&vaults, &session)?;
    let origin = guard.origin();
    let path_for_work = PathBuf::from(&path);
    let keyfile_path = keyfile.map(PathBuf::from);
    let path_for_read = path_for_work.clone();
    // Only encrypted bytes enter the read worker; credentials remain owned by
    // this cancellable future until the native confirmation returns.
    let file = tauri::async_runtime::spawn_blocking(move || {
        vault::open_file::CapturedOpenFile::local(&path_for_read)
    })
    .await
    .map_err(|_| vault::open_file::CANCELLED.to_owned())??;
    let file = super::vault_open::authorize(&app, &config, &vaults, &origin, file).await?;
    let origin_for_work = origin.clone();
    let app_for_work = app.clone();
    let (prepared, password) = tauri::async_runtime::spawn_blocking(move || {
        let registry = app_for_work.state::<VaultSessions>();
        let result = origin_for_work.ensure_current(&registry).and_then(|()| {
            vault::prepare_local_open_captured(file, &password, keyfile_path.as_deref(), || {
                origin_for_work.ensure_current(&registry)
            })
        });
        (result, password)
    })
    .await
    .map_err(|_| "数据库打开任务异常".to_owned())?;
    let result = match prepared {
        Ok((db, mut keyfile_bytes, hash)) => {
            let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
            origin.ensure_current(&vaults)?;
            vaults.open(&mut active, |fresh| {
                let state = fresh.adopt_local(
                    db,
                    &path_for_work,
                    &password,
                    std::mem::take(&mut *keyfile_bytes),
                )?;
                fresh.local_base_hash = Some(hash);
                Ok(state)
            })
        }
        Err(e) => Err(e),
    };
    drop(password);
    if result.is_ok() {
        apply_capture_guard(&app, &config);
    }
    result
}

/// Apply the screen-capture guard only when the user enabled it in settings.
pub(crate) fn apply_capture_guard(app: &tauri::AppHandle, config: &ConfigStore) {
    let Ok(cfg) = config.get() else { return };
    if cfg.security.screen_capture_guard {
        shield::set_capture_guard(app, true);
    }
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn create_vault(
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    path: String,
    mut password: VaultPassword,
    kdf: String,
    cipher: String,
    compression: String,
    keyfile: Option<String>,
) -> Result<VaultOpenResult, String> {
    // Slow work (KDF, serialization, file write) runs outside the session
    // lock and off the async worker thread; only the state adoption is locked.
    let _persistence = match vaults.acquire_persistence_async().await {
        Ok(permit) => permit,
        Err(error) => {
            password.zeroize();
            return Err(error);
        }
    };
    let path_for_work = PathBuf::from(&path);
    let keyfile_path = keyfile.map(PathBuf::from);
    let path_for_closure = path_for_work.clone();
    let local_backup = config.get()?.local_backup;
    let (prepared, password) = tauri::async_runtime::spawn_blocking(move || {
        let result = vault::prepare_local_create(
            &path_for_closure,
            &password,
            &kdf,
            &cipher,
            &compression,
            keyfile_path.as_deref(),
            &local_backup,
        );
        (result, password)
    })
    .await
    .map_err(|e| format!("数据库创建任务异常: {e}"))?;
    let result = match prepared {
        Ok((db, mut keyfile_bytes, outcome)) => {
            let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
            vaults.open(&mut active, |fresh| {
                fresh.adopt_local(
                    db,
                    &path_for_work,
                    &password,
                    std::mem::take(&mut *keyfile_bytes),
                )?;
                fresh.adopt_persisted(outcome);
                fresh.snapshot()
            })
        }
        Err(e) => Err(e),
    };
    drop(password);
    if result.is_ok() {
        apply_capture_guard(&app, &config);
    }
    result
}

#[tauri::command]
pub(crate) async fn close_vault(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    store: tauri::State<'_, vault::AttachmentTempStore>,
    session_id: Option<String>,
) -> Result<(), String> {
    let auto_save = app
        .state::<ConfigStore>()
        .get()?
        .security
        .auto_save_on_close;
    let closed = vault::close::close_with_save(
        &vaults,
        &session,
        vault::close::CloseTarget::One(session_id),
        auto_save,
        |prompt| super::vault_close::prompt(app.clone(), prompt),
    )
    .await?;
    let closed_session_id = &closed.ids[0];
    let any_open = closed.any_open;
    // The capture guard stays on while any other session is still open.
    if !any_open {
        shield::set_capture_guard(&app, false);
    }
    // Filesystem cleanup must not run while the vault-session mutex is held.
    store.discard_session(closed_session_id);
    #[cfg(desktop)]
    {
        let should_clear = if !any_open {
            true
        } else if let Some(target) = app.try_state::<crate::commands::tcato::TcatoTarget>() {
            target
                .target_session()
                .is_some_and(|sid| sid == *closed_session_id)
        } else {
            false
        };
        if should_clear {
            crate::commands::tcato::clear_tcato_target(&app);
            if let Some(window) = app.get_webview_window(crate::commands::tcato::TCATO_WINDOW_LABEL)
            {
                let _ = window.close();
            }
            let _ = app.emit(crate::commands::tcato::TCATO_CLOSE_EVENT, ());
        }
    }
    Ok(())
}
/// Close every open session (active + parked) and zeroize secrets. The lock
/// path (toolbar lock, idle auto-lock, lock-after-action) uses this so locking
/// never leaves other tabs decrypted in memory.
#[tauri::command]
pub(crate) async fn close_all_vaults(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    copy_window_token: Option<String>,
    system_lock_token: Option<String>,
    global_idle_token: Option<String>,
    timed_idle: Option<bool>,
) -> Result<bool, String> {
    if window.label() != "main" {
        return Err(crate::vault::close::CANCELLED.into());
    }
    if usize::from(copy_window_token.is_some())
        + usize::from(system_lock_token.is_some())
        + usize::from(global_idle_token.is_some())
        > 1
    {
        return Err(crate::vault::close::CANCELLED.into());
    }
    let timed = global_idle_token.is_some() || timed_idle == Some(true);
    // A token's kind cannot be relabelled as an idle timeout.
    if timed_idle == Some(true) && (copy_window_token.is_some() || system_lock_token.is_some()) {
        return Err(crate::vault::close::CANCELLED.into());
    }
    let (_, after_time, always_exit) = app.state::<ConfigStore>().idle_lock_preferences()?;
    let exiting = cfg!(desktop) && (always_exit || timed && after_time);
    let keep_rpc = !exiting && keep_rpc_session(&app);
    if let Some(token) = global_idle_token {
        super::vault_close::close_workspace_for_idle(&app, &token, keep_rpc).await?;
    } else if let Some(token) = system_lock_token {
        super::vault_close::close_workspace_for_system(&app, &window, &token, keep_rpc).await?;
    } else {
        #[cfg(desktop)]
        if let Some(token) = copy_window_token {
            super::vault_close::close_workspace_after_copy(&app, &window, &token, keep_rpc).await?;
        } else {
            super::vault_close::close_workspace(&app, keep_rpc).await?;
        }
        #[cfg(not(desktop))]
        super::vault_close::close_workspace(&app, keep_rpc).await?;
    }
    #[cfg(desktop)]
    if exiting {
        return Ok(crate::exit::request_after_lock(&app, timed));
    }
    #[cfg(not(desktop))]
    let _ = copy_window_token;
    Ok(false)
}

/// Cleanup runs only after the shared save transaction has closed every vault.
pub(crate) fn cleanup_closed_workspace(app: &tauri::AppHandle) {
    shield::set_capture_guard(app, false);
    // Locking wipes extracted temp attachments (external viewers may still
    // hold the files open; failed removals stay registered for later retry).
    app.state::<vault::AttachmentTempStore>().discard_all();
    #[cfg(desktop)]
    {
        crate::entry_menu::clear(app);
        crate::commands::tcato::clear_tcato_target(app);
        if let Some(window) = app.get_webview_window(crate::commands::tcato::TCATO_WINDOW_LABEL) {
            let _ = window.close();
        }
        let _ = app.emit(crate::commands::tcato::TCATO_CLOSE_EVENT, ());
    }
}

#[tauri::command]
pub(crate) fn get_vault_state(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
) -> Result<Option<VaultState>, String> {
    let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
    vaults.state(&mut active, session_id.as_deref())
}

/// Switch the active session to a parked one (multi-database tabs). Returns
/// the newly active state; every subsequent command targets it.
#[tauri::command]
pub(crate) fn set_active_session(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
) -> Result<VaultState, String> {
    let state = {
        let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        vaults.switch_active(&mut active, &session_id)?
    };
    #[cfg(desktop)]
    {
        let should_close =
            if let Some(target) = app.try_state::<crate::commands::tcato::TcatoTarget>() {
                target.target_session().is_some_and(|sid| sid != session_id)
            } else {
                false
            };
        if should_close {
            crate::commands::tcato::clear_tcato_target(&app);
            if let Some(window) = app.get_webview_window(crate::commands::tcato::TCATO_WINDOW_LABEL)
            {
                let _ = window.close();
            }
            let _ = app.emit(crate::commands::tcato::TCATO_CLOSE_EVENT, ());
        }
    }
    Ok(state)
}

/// Open sessions for the tab bar: active first, then parked in park order.
#[tauri::command]
pub(crate) fn list_sessions(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
) -> Result<Vec<vault::SessionInfo>, String> {
    let active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
    Ok(vaults.list(&active))
}

/// Read the open database's storage settings (KDF/cipher/compression/etc).
#[tauri::command]
pub(crate) fn get_database_settings(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
) -> Result<Option<vault::DatabaseSettings>, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.database_settings(),
    )
}

/// Read a nonsecret proposal for this decrypted database lifetime.
#[tauri::command]
pub(crate) fn get_kdf_upgrade_offer(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
) -> Result<vault::KdfUpgradeOffer, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.kdf_upgrade_offer(),
    )
}

/// Validate a draft with the same XML parser used for native expiry assessment.
#[tauri::command]
pub(crate) fn validate_master_key_expiry_rule(rule: String) -> bool {
    vault::validate_expiry_rule(&rule)
}

/// Read native expiry metadata and global rules without copying credentials.
#[tauri::command]
pub(crate) fn get_master_key_expiry_offer(
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
) -> Result<vault::MasterKeyExpiryOffer, String> {
    let security = config.get()?.security;
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| {
            target.master_key_expiry_offer(
                &security.master_key_expiry_rec,
                &security.master_key_expiry_force,
            )
        },
    )
}

/// Stage the reviewed upgrade; no KDF transform, key copy or storage write.
#[tauri::command]
pub(crate) async fn upgrade_weak_kdf(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    token: String,
    expected: vault::KdfParameters,
) -> Result<VaultState, String> {
    vault::stage_weak_kdf(
        vaults.inner(),
        session.inner(),
        &session_id,
        &token,
        &expected,
    )
    .await
}

/// Measure synthetic KDF work without holding a vault lock or copying a key.
#[tauri::command]
pub(crate) async fn benchmark_database_kdf(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    parameters: vault::KdfParameters,
    target_ms: u32,
) -> Result<vault::KdfBenchmarkResult, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| {
            target
                .database_settings()?
                .ok_or_else(|| "Database is not open".to_owned())
                .map(|_| ())
        },
    )?;
    static BENCHMARK_GATE: Mutex<()> = Mutex::new(());
    let result = tauri::async_runtime::spawn_blocking(move || {
        let _permit = BENCHMARK_GATE
            .try_lock()
            .map_err(|_| "Another KDF benchmark is running".to_owned())?;
        vault::benchmark_kdf(&parameters, target_ms)
    })
    .await
    .map_err(|_| "KDF benchmark task failed".to_owned())??;
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| {
            target
                .database_settings()?
                .ok_or_else(|| "Database is no longer open".to_owned())
                .map(|_| ())
        },
    )?;
    Ok(result)
}

/// Apply database-level settings changes (history cap, recycle-bin flag).
#[tauri::command]
pub(crate) async fn update_database_settings(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    patch: vault::DatabaseSettingsPatch,
) -> Result<VaultState, String> {
    if !patch.changes_storage() {
        return with_vault_session(
            vaults.inner(),
            session.inner(),
            session_id.as_deref(),
            |target| target.update_database_settings(&patch),
        );
    }

    let _persistence = vaults.acquire_persistence_async().await?;
    let (session_id, job) = {
        let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        vaults.with_resolved_session_mut(&mut active, session_id.as_deref(), |target| {
            target.prepare_database_settings_update(&patch)
        })?
    };
    let revision = job.revision;
    let persisted = tauri::async_runtime::spawn_blocking(move || vault::persist_save_with_db(job))
        .await
        .map_err(|e| format!("数据库设置保存任务异常: {e}"))?;
    let (db, new_hash) = match persisted {
        Ok(result) => result,
        Err(e) => {
            if matches!(
                vault::classify_save_error(&e),
                vault::SaveErrorClass::Persistent
            ) {
                if let Ok(mut active) = session.lock() {
                    let _ = vaults.with_session_mut(&mut active, Some(&session_id), |target| {
                        target.note_save_failure();
                        Ok(())
                    });
                }
            }
            return Err(e);
        }
    };
    let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
    vaults.with_session_mut(&mut active, Some(&session_id), |target| {
        target.complete_database_settings_update(&patch, revision, db, new_hash)
    })
}

#[tauri::command]
pub(crate) async fn save_vault(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    force: bool,
) -> Result<VaultState, String> {
    // Capture a cheap job under the lock, then run KDF + serialization +
    // transport outside it (off the async worker thread), then mark clean
    // under the lock again.
    let _persistence = vaults.acquire_persistence_async().await?;
    let (session_id, job) = {
        let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        vaults.with_resolved_session_mut(&mut active, session_id.as_deref(), |target| {
            target.prepare_save(force)
        })?
    };
    let revision = job.revision;
    let persisted = tauri::async_runtime::spawn_blocking(move || vault::persist_save(job))
        .await
        .map_err(|e| format!("数据库保存任务异常: {e}"))?;
    match persisted {
        Ok(new_hash) => {
            let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
            vaults.with_session_mut(&mut active, Some(&session_id), |target| {
                target.complete_save(revision, new_hash)
            })
        }
        Err(e) => {
            if matches!(
                vault::classify_save_error(&e),
                vault::SaveErrorClass::Persistent
            ) {
                if let Ok(mut active) = session.lock() {
                    let _ = vaults.with_session_mut(&mut active, Some(&session_id), |target| {
                        target.note_save_failure();
                        Ok(())
                    });
                }
            }
            Err(e)
        }
    }
}

/// Prepare an external-change candidate without changing the live database.
#[tauri::command]
pub(crate) async fn reload_changed_vault(
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
) -> Result<vault::file_reload::FileReloadResult, String> {
    use super::vault_open::{OperationGuard, SourcePurpose};
    use vault::file_reload::{self, AuthorizedChangedFile, FileReloadResult, ReloadStatus};
    if !config.get()?.general.auto_reload_changed_files {
        return Ok(FileReloadResult::status(ReloadStatus::Disabled));
    }
    let Some(persistence) = vaults.try_acquire_persistence() else {
        return Ok(FileReloadResult::status(ReloadStatus::Busy));
    };
    let Some(worker) = file_reload::try_worker() else {
        return Ok(FileReloadResult::status(ReloadStatus::Busy));
    };
    let guard = OperationGuard::new();
    let (ticket, origin, merge_in_memory) = {
        let mut active = session.lock().map_err(|_| file_reload::STALE.to_owned())?;
        vaults.with_session_mut(&mut active, Some(&session_id), |target| {
            let source = target.source_read_origin()?;
            target.pending_file_reload = None;
            Ok((
                target.prepare_file_check()?,
                guard.bind(session_id.clone(), source),
                target.has_unsaved_changes(),
            ))
        })?
    };
    // Reading or asking the user must not prevent a pending lock/close/save.
    drop(persistence);
    origin.ensure_current(&app)?;
    let (ticket, changed, worker) = tauri::async_runtime::spawn_blocking(move || {
        let changed = file_reload::check_file(&ticket);
        (ticket, changed, worker)
    })
    .await
    .map_err(|_| "FILE_RELOAD_UNAVAILABLE: 外部文件检查任务失败".to_owned())?;
    origin.ensure_current(&app)?;
    if !config.get()?.general.auto_reload_changed_files {
        return Ok(FileReloadResult::status(ReloadStatus::Disabled));
    }
    let Some(changed) = changed? else {
        return Ok(FileReloadResult::status(ReloadStatus::Unchanged));
    };
    let (file, hash) = changed.into_captured()?;
    if file.newer_version().is_some() && config.get()?.general.show_db_open_unk_ver_dialog {
        if ticket.version_declined(hash) {
            return Ok(FileReloadResult::status(ReloadStatus::VersionDeclined));
        }
    } else {
        ticket.forget_version_decline();
    }
    let purpose = if merge_in_memory {
        SourcePurpose::ReloadMerge
    } else {
        SourcePurpose::Read
    };
    let file =
        match super::vault_open::authorize_source(&app, &config, &origin, file, purpose).await {
            Ok(file) => file,
            Err(error) if error == vault::open_file::DECLINED => {
                origin.ensure_current(&app)?;
                ticket.remember_version_decline(hash);
                return Ok(FileReloadResult::status(ReloadStatus::VersionDeclined));
            }
            Err(error) => return Err(error),
        };
    if !config.get()?.general.auto_reload_changed_files {
        return Ok(FileReloadResult::status(ReloadStatus::Disabled));
    }
    let Some(persistence) = vaults.try_acquire_persistence() else {
        return Ok(FileReloadResult::status(ReloadStatus::Busy));
    };
    let job = {
        let mut active = session.lock().map_err(|_| file_reload::STALE.to_owned())?;
        vaults.with_session_mut(&mut active, Some(&session_id), |target| {
            origin.ensure_target(target)?;
            target.prepare_file_reload_authorized(&ticket, AuthorizedChangedFile::new(file, hash))
        })?
    };
    let app_for_work = app.clone();
    let origin_for_work = origin.clone();
    let (result, _persistence) = tauri::async_runtime::spawn_blocking(move || {
        let _worker = worker;
        let admitted = || {
            origin_for_work.ensure_current(&app_for_work)?;
            if app_for_work
                .state::<ConfigStore>()
                .get()?
                .general
                .auto_reload_changed_files
            {
                Ok(())
            } else {
                Err(vault::open_file::CANCELLED.to_owned())
            }
        };
        let result = admitted().and_then(|()| file_reload::reload_file_admitted(job, admitted));
        // The actual worker owns the write gate even when its caller is aborted.
        (result, persistence)
    })
    .await
    .map_err(|_| "FILE_RELOAD_UNAVAILABLE: 外部文件重载任务失败".to_owned())?;
    let result = result?;
    if !config.get()?.general.auto_reload_changed_files {
        return Ok(FileReloadResult::status(ReloadStatus::Disabled));
    }
    origin.ensure_current(&app)?;
    let mut active = session.lock().map_err(|_| file_reload::STALE.to_owned())?;
    vaults.with_session_mut(&mut active, Some(&session_id), |target| {
        origin.ensure_target(target)?;
        target.stage_file_reload(ticket, result)
    })
}

/// Commit only a current, unexpired candidate after the renderer excludes drafts.
#[tauri::command]
pub(crate) fn apply_changed_vault(
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    token: String,
) -> Result<vault::file_reload::FileReloadResult, String> {
    use vault::file_reload::{self, FileReloadResult, ReloadStatus};
    let enabled = config.get()?.general.auto_reload_changed_files;
    let Some(_persistence) = vaults.try_acquire_persistence() else {
        return Ok(FileReloadResult::status(ReloadStatus::Busy));
    };
    let mut active = session.lock().map_err(|_| file_reload::STALE.to_owned())?;
    vaults.with_session_mut(&mut active, Some(&session_id), |target| {
        if !enabled {
            target.pending_file_reload = None;
            return Ok(FileReloadResult::status(ReloadStatus::Disabled));
        }
        target.apply_file_reload(&token)
    })
}

/// Download the remote vault's latest bytes and replace the in-memory
/// session (discards local unsaved edits). Only for remote sessions.
#[tauri::command]
pub(crate) async fn refresh_remote_vault(
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
) -> Result<VaultState, String> {
    use super::vault_open::{OperationGuard, SourcePurpose};
    let guard = OperationGuard::new();
    let (session_id, (source, read)) =
        with_resolved_vault_session(&vaults, &session, session_id.as_deref(), |target| {
            Ok((target.source_read_origin()?, target.prepare_remote_read()?))
        })?;
    let origin = guard.bind(session_id.clone(), source);
    origin.ensure_current(&app)?;
    let file = tauri::async_runtime::spawn_blocking(move || vault::read_remote_file(read))
        .await
        .map_err(|_| "远程读取任务异常".to_owned())??;
    let file =
        super::vault_open::authorize_source(&app, &config, &origin, file, SourcePurpose::Read)
            .await?;
    let persistence = vaults.acquire_persistence_async().await?;
    let job = with_vault_session(&vaults, &session, Some(&session_id), |target| {
        origin.ensure_target(target)?;
        target.prepare_remote_refresh()
    })?;
    let revision = job.revision;
    let app_for_work = app.clone();
    let origin_for_work = origin.clone();
    let (result, _persistence) = tauri::async_runtime::spawn_blocking(move || {
        let admitted = || origin_for_work.ensure_current(&app_for_work);
        let result =
            admitted().and_then(|()| vault::persist_remote_refresh_captured(job, file, admitted));
        (result, persistence)
    })
    .await
    .map_err(|_| "远程刷新任务异常".to_owned())?;
    let result = result?;
    origin.ensure_current(&app)?;
    with_vault_session(&vaults, &session, Some(&session_id), |target| {
        origin.ensure_target(target)?;
        target.complete_remote_refresh(revision, result)
    })
}

/// Merge the remote vault's latest bytes into the session by entry/group
/// UUID + last-modified (histories preserved, recycle bin excluded), persist
/// the merged database back and adopt it. Only for remote sessions.
#[tauri::command]
pub(crate) async fn merge_remote_vault(
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
) -> Result<VaultState, String> {
    use super::vault_open::{OperationGuard, SourcePurpose};
    let guard = OperationGuard::new();
    let (session_id, (source, read)) =
        with_resolved_vault_session(&vaults, &session, session_id.as_deref(), |target| {
            Ok((
                target.source_read_origin()?,
                target.prepare_remote_merge_read()?,
            ))
        })?;
    let origin = guard.bind(session_id.clone(), source);
    origin.ensure_current(&app)?;
    let file = tauri::async_runtime::spawn_blocking(move || vault::read_remote_file(read))
        .await
        .map_err(|_| "远程读取任务异常".to_owned())??;
    let file =
        super::vault_open::authorize_source(&app, &config, &origin, file, SourcePurpose::Merge)
            .await?;
    let persistence = vaults.acquire_persistence_async().await?;
    let job = with_vault_session(&vaults, &session, Some(&session_id), |target| {
        origin.ensure_target(target)?;
        target.prepare_remote_merge()
    })?;
    let revision = job.revision;
    let app_for_work = app.clone();
    let origin_for_work = origin.clone();
    let (persisted, _persistence) = tauri::async_runtime::spawn_blocking(move || {
        let admitted = || origin_for_work.ensure_current(&app_for_work);
        let result = match admitted() {
            Ok(()) => vault::persist_remote_merge_captured(job, file, admitted),
            Err(message) => Err(vault::RemoteMergeError {
                message,
                persist_failure: false,
            }),
        };
        (result, persistence)
    })
    .await
    .map_err(|_| "远程合并任务异常".to_owned())?;
    let result = match persisted {
        Ok(result) => result,
        Err(error) => {
            if error.persist_failure {
                let _ = with_vault_session(&vaults, &session, Some(&session_id), |target| {
                    origin.ensure_lifetime(target)?;
                    target.note_save_failure();
                    Ok(())
                });
            }
            return Err(error.message);
        }
    };
    // Upload already committed. Preserve the existing policy: acknowledge its
    // base hash on the same lifetime even when newer edits prevent DB adoption.
    with_vault_session(&vaults, &session, Some(&session_id), |target| {
        origin.ensure_lifetime(target)?;
        target.complete_remote_merge(revision, result)
    })
}

#[tauri::command]
pub(crate) async fn save_vault_as(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    path: String,
) -> Result<VaultState, String> {
    // Capture a cheap job (db clone + new path) under the lock, run the
    // re-encrypt (KDF) + serialization + disk write outside it (off the async
    // worker thread), then switch the session target under the lock again.
    let _persistence = vaults.acquire_persistence_async().await?;
    let (session_id, job) = {
        let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        vaults.with_resolved_session_mut(&mut active, session_id.as_deref(), |target| {
            target.prepare_save_as(Path::new(&path))
        })?
    };
    let revision = job.revision;
    let path_for_complete = PathBuf::from(&path);
    let persisted = tauri::async_runtime::spawn_blocking(move || vault::persist_save(job))
        .await
        .map_err(|e| format!("另存为任务异常: {e}"))?;
    match persisted {
        Ok(outcome) => {
            let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
            vaults.with_session_mut(&mut active, Some(&session_id), |target| {
                target.complete_save_as(path_for_complete, revision, outcome)
            })
        }
        // A failed save-as targets a *different* path: it must not feed the
        // read-only degradation counter of the current session. The session is
        // unchanged on failure (prepare/complete only swap on Ok).
        Err(e) => Err(e),
    }
}

#[tauri::command]
pub(crate) async fn change_master_key(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    password: VaultPassword,
    keyfile: Option<String>,
    expiry_token: Option<String>,
) -> Result<VaultState, String> {
    // Keyfile read, KDF and persistence all happen without the session lock,
    // and the KDF + serialization + transport run off the async worker thread.
    let keyfile_bytes = Zeroizing::new(vault::read_keyfile(keyfile.as_deref().map(Path::new))?);
    let _persistence = vaults.acquire_persistence_async().await?;
    let (session_id, (db, target, revision)) = {
        let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        vaults.with_resolved_session_mut(&mut active, session_id.as_deref(), |target| {
            if let Some(token) = expiry_token.as_deref() {
                target.ensure_master_key_expiry_token(token)?;
            }
            target.prepare_change()
        })?
    };
    let (persisted, password, keyfile_bytes) = tauri::async_runtime::spawn_blocking(move || {
        let result = vault::persist_change(db, &password, keyfile_bytes.as_deref(), &target);
        (result, password, keyfile_bytes)
    })
    .await
    .map_err(|e| format!("更换主密钥任务异常: {e}"))?;
    match persisted {
        Ok((new_hash, changed_at)) => {
            let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
            vaults.with_session_mut(&mut active, Some(&session_id), |target| {
                target.complete_change(
                    &password,
                    keyfile_bytes.as_deref(),
                    revision,
                    new_hash,
                    changed_at,
                )
            })
        }
        // Both temporary credentials stay guarded through completion, including
        // cancellation and errors. Only successful adoption copies into a session.
        Err(e) => {
            if matches!(
                vault::classify_save_error(&e),
                vault::SaveErrorClass::Persistent
            ) {
                if let Ok(mut active) = session.lock() {
                    let _ = vaults.with_session_mut(&mut active, Some(&session_id), |target| {
                        target.note_save_failure();
                        Ok(())
                    });
                }
            }
            Err(e)
        }
    }
}

#[tauri::command]
pub(crate) fn duplicate_entries(
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuids: Vec<String>,
) -> Result<crate::vault::EntryDuplicationResult, String> {
    let settings = config.get()?;
    let suffix = if settings.general.language == "en" {
        "Copy"
    } else {
        "副本"
    };
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.duplicate_entries(&uuids, &settings.database.duplication, suffix),
    )
}

#[tauri::command]
pub(crate) fn add_entry(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    input: EntryInput,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.add_entry(&input),
    )
}

/// Bulk-import many entries in a single IPC call (used by the CSV/XML importer).
#[tauri::command]
pub(crate) fn import_entries(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    inputs: Vec<ImportEntryInput>,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.import_entries(&inputs),
    )
}

#[tauri::command]
pub(crate) fn update_entry(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    input: EntryInput,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.update_entry(&uuid, &input),
    )
}

/// Update matching/quality flags without rewriting stored fields:
/// `overrideUrl` absent = keep, empty string = clear, non-empty = set;
/// `qualityCheck` absent = keep, present = set.
#[tauri::command]
pub(crate) fn update_entry_flags(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    override_url: Option<String>,
    quality_check: Option<bool>,
    foreground_color: Option<String>,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.update_entry_flags(&uuid, override_url, quality_check, foreground_color),
    )
}

#[tauri::command]
pub(crate) fn update_entries(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuids: Vec<String>,
    patch: EntryPatch,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.update_entries(&uuids, &patch),
    )
}

#[tauri::command]
pub(crate) fn update_custom_field(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    name: String,
    value: String,
    protected: bool,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.update_custom_field(&uuid, &name, &value, protected),
    )
}

#[tauri::command]
pub(crate) fn delete_entry(
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    permanent: Option<bool>,
) -> Result<VaultState, String> {
    let collapse = config.get()?.database.recycle_bin_collapse;
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.delete_entries_with_policy(&[uuid], permanent.unwrap_or(false), collapse),
    )
}

#[tauri::command]
pub(crate) fn move_entry(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    group_uuid: String,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.move_entry(&uuid, &group_uuid),
    )
}

#[tauri::command]
pub(crate) fn delete_entries(
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuids: Vec<String>,
    permanent: Option<bool>,
) -> Result<VaultState, String> {
    let collapse = config.get()?.database.recycle_bin_collapse;
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.delete_entries_with_policy(&uuids, permanent.unwrap_or(false), collapse),
    )
}

#[tauri::command]
pub(crate) fn get_entry_history(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
) -> Result<Vec<HistoryVersion>, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.get_entry_history(&uuid),
    )
}

#[tauri::command]
pub(crate) fn restore_entry_version(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    index: usize,
    selection_token: String,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.restore_entry_version(&uuid, index, &selection_token),
    )
}

#[tauri::command]
pub(crate) fn delete_entry_history(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    index: usize,
    selection_token: String,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.delete_entry_history(&uuid, index, &selection_token),
    )
}

#[tauri::command]
pub(crate) fn restore_entry(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.restore_entry(&uuid),
    )
}

#[tauri::command]
pub(crate) fn save_attachment(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    name: String,
    dest: String,
) -> Result<(), String> {
    // Extract under the lock, write the file outside it.
    let data = with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.attachment_data(&uuid, &name),
    )?;
    let data = zeroize::Zeroizing::new(data);
    vault::write_attachment_file(&data, &dest)
}

/// In-memory attachment preview (text/image data URL/binary marker); never
/// writes the attachment to disk.
#[tauri::command]
pub(crate) fn preview_attachment(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    name: String,
) -> Result<vault::AttachmentPreview, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.attachment_preview(&uuid, &name),
    )
}

/// Extract an attachment into the controlled temp directory for external
/// viewing. The returned token removes the file via `cleanup_attachment_temp`.
#[tauri::command]
pub(crate) fn open_attachment_temp(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    store: tauri::State<'_, vault::AttachmentTempStore>,
    session_id: Option<String>,
    uuid: String,
    name: String,
) -> Result<vault::TempAttachmentRef, String> {
    let (session_id, data) = with_resolved_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.attachment_data(&uuid, &name),
    )?;
    let (token, path) = store.create(&session_id, &name, &data)?;
    if let Err(error) = vaults.resolve_id(Some(&session_id)) {
        let _ = store.discard(&token);
        return Err(error);
    }
    Ok(vault::TempAttachmentRef {
        token,
        path: path.to_string_lossy().into_owned(),
        name,
        session_id,
    })
}

/// Remove an attachment's temporary extraction (idempotent for unknown tokens).
#[tauri::command]
pub(crate) fn cleanup_attachment_temp(
    store: tauri::State<'_, vault::AttachmentTempStore>,
    token: String,
) -> Result<(), String> {
    store.discard(&token)
}

/// Import the external viewer's changes back into the attachment: replaces
/// the entry attachment's bytes with the registered temp file's content, then
/// discards the temp file. Arbitrary paths are never accepted.
#[tauri::command]
pub(crate) fn import_attachment_from_temp(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    store: tauri::State<'_, vault::AttachmentTempStore>,
    session_id: Option<String>,
    uuid: String,
    name: String,
    token: String,
) -> Result<VaultState, String> {
    let resolved_session_id = vaults.resolve_id(session_id.as_deref())?;
    // Validate the token and read up to 64 MiB before taking the vault lock.
    // Failed reads keep the token registered so the user can retry.
    let data = store.read_for_session(&token, &resolved_session_id)?;
    let result = with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&resolved_session_id),
        |target| target.import_attachment_bytes(&uuid, &name, data),
    )?;
    let _ = store.discard(&token);
    Ok(result)
}

/// Add (or replace by name) new attachments to an existing entry without
/// rewriting its fields; used by the detail-pane drag-and-drop add flow.
#[tauri::command]
pub(crate) fn add_attachments(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    attachments: Vec<AttachmentInput>,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.add_attachments(&uuid, &attachments),
    )
}

#[tauri::command]
pub(crate) fn totp_code(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
) -> Result<OtpCodeResult, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.totp_code_with_state(&uuid),
    )
}

#[tauri::command]
pub(crate) fn toggle_favorite(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
) -> Result<vault::MutationDelta, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.toggle_favorite_delta(&uuid),
    )
}

/// Replace an entry's Auto-Type configuration.
#[tauri::command]
pub(crate) fn update_entry_autotype(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    input: EntryAutoTypeInput,
) -> Result<VaultState, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| target.update_entry_autotype(&uuid, &input),
    )
}

/// Resolve and replay a KeePass-style auto-type sequence for an entry.
/// Runs synchronously and returns preparation, parsing or replay errors.
///
/// The main window is minimized first so keystrokes land in the window the
/// user switches to during the existing replay delay.
#[tauri::command]
#[cfg(desktop)]
// Four injected Tauri dependencies accompany four IPC arguments.
#[allow(clippy::too_many_arguments)]
pub(crate) fn auto_type(
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: Option<String>,
    uuid: String,
    sequence: Option<String>,
    request_id: Option<String>,
) -> Result<vault::AutoTypeOtpResult, String> {
    let options = config.get()?.integration.auto_type_matching;
    let mut replay = autotype::ReplaySession::new(&app).map_err(|error| error.to_string())?;
    if !replay.is_current() {
        return Ok(vault::AutoTypeOtpResult {
            state: None,
            status: vault::AutoTypeOtpStatus::Cancelled,
        });
    }
    let ((expanded, ctx), state) = with_vault_session(
        vaults.inner(),
        session.inner(),
        session_id.as_deref(),
        |target| {
            let prepared = match request_id.as_deref() {
                Some(id) => {
                    if sequence.is_some() {
                        return Err("选中条目请求不接受覆盖序列".to_owned());
                    }
                    target.prepare_selected_autotype(&uuid, id, &options)
                }
                None => target.prepare_manual_autotype(&uuid, sequence.as_deref()),
            }?;
            let finalized = target.finalize_autotype_sequence(&uuid, prepared)?;
            replay.bind_source(target.autotype_origin());
            Ok(finalized)
        },
    )?;
    let expanded = zeroize::Zeroizing::new(expanded);
    let status = if !replay.is_current() {
        vault::AutoTypeOtpStatus::Cancelled
    } else if let Some(window) = app.get_webview_window("main") {
        if replay.prepare_window(&window).is_err()
            || autotype::run_sequence_admitted(&expanded, &ctx, replay, || true).is_err()
        {
            vault::AutoTypeOtpStatus::Failed
        } else {
            vault::AutoTypeOtpStatus::Completed
        }
    } else {
        vault::AutoTypeOtpStatus::Failed
    };
    Ok(vault::AutoTypeOtpResult { state, status })
}

/// Run auto-type for the entry the user picked from the global-hotkey
/// multi-match dialog. The focused window title was captured when the hotkey
/// fired, so window associations resolve correctly here.
#[tauri::command]
#[cfg(desktop)]
pub(crate) fn autotype_pick(
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    request_id: String,
) -> Result<vault::AutoTypeOtpResult, String> {
    let options = config.get()?.integration.auto_type_matching;
    let mut replay = autotype::ReplaySession::new(&app).map_err(|error| error.to_string())?;
    if !replay.is_current() {
        return Ok(vault::AutoTypeOtpResult {
            state: None,
            status: vault::AutoTypeOtpStatus::Cancelled,
        });
    }
    let ((expanded, ctx), state) = with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| {
            let prepared = target.prepare_autotype_pick(&uuid, &options, &request_id)?;
            let finalized = target.finalize_autotype_sequence(&uuid, prepared)?;
            replay.bind_source(target.autotype_origin());
            Ok(finalized)
        },
    )?;
    let expanded = zeroize::Zeroizing::new(expanded);
    let status = if !replay.is_current() {
        vault::AutoTypeOtpStatus::Cancelled
    } else if let Some(window) = app.get_webview_window("main") {
        if replay.prepare_window(&window).is_err()
            || autotype::run_sequence_admitted(&expanded, &ctx, replay, || true).is_err()
        {
            vault::AutoTypeOtpStatus::Failed
        } else {
            vault::AutoTypeOtpStatus::Completed
        }
    } else {
        vault::AutoTypeOtpStatus::Failed
    };
    Ok(vault::AutoTypeOtpResult { state, status })
}
