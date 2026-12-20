//! S3/WebDAV remote vault commands: list objects, open remote, create + upload
//! (extracted from commands.rs).

use super::config::normalize_backup_template;
use super::credentials::VaultPassword;
use super::vault::apply_capture_guard;
use super::{with_resolved_vault_session, with_vault_session};
use crate::config::ConfigStore;
use crate::remote::{local_storage_dir, make_storage, RemoteObject};
use crate::vault;
use crate::vault::{RemoteMode, VaultOpenResult, VaultSession, VaultSessions, VaultState};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::Manager;
use zeroize::Zeroize;
// ---------------------------------------------------------------------------
// Remote vault commands
// ---------------------------------------------------------------------------

/// List remote files under the selected profile's prefix. `profile` is the
/// canonical `<kind>/<name>` path; decrypted credentials are resolved from
/// `ConfigStore` and never sent over IPC.
#[tauri::command]
pub(crate) async fn s3_list_objects(
    profile: String,
    config: tauri::State<'_, ConfigStore>,
) -> Result<Vec<RemoteObject>, String> {
    let cfg = config.remote_settings(&profile)?;
    let proxy = config.proxy_settings()?;
    crate::remote::list_objects_async(cfg, proxy).await
}

/// Download a vault from the selected remote transport and open it. `mode` is
/// `"memory"` (upload back
/// only) or `"local"` (also mirror locally under
/// `Storage/remote/<kind>/<sanitized profile name>`).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn open_remote_vault(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    profile: String,
    key: String,
    password: VaultPassword,
    keyfile: Option<String>,
    mode: String,
) -> Result<VaultOpenResult, String> {
    let guard = super::vault_open::OpenGuard::capture(&vaults, &session)?;
    let origin = guard.origin();
    let (profile_path, cfg) = config.remote_profile(&profile)?;
    let proxy = config.proxy_settings()?;
    let storage = make_storage(&cfg, &proxy)?;
    let mode = RemoteMode::parse(&mode)?;
    let local_dir = local_storage_dir(&app, &profile_path)?;
    let backup_count = cfg.backup_count.clamp(0, 10) as usize;
    let backup_template = normalize_backup_template(&cfg.backup_template);
    let keyfile_path = keyfile.map(PathBuf::from);
    let storage_for_read = storage.clone();
    let (key, file) = tauri::async_runtime::spawn_blocking(move || {
        let key = crate::remote::backup::validate_remote_key(&key)?;
        let data = storage_for_read
            .get(&key)
            .map_err(|e| format!("下载远程文件失败: {e}"))?;
        Ok::<_, String>((key, vault::open_file::CapturedOpenFile::new(data)?))
    })
    .await
    .map_err(|_| "远程读取任务异常".to_owned())??;
    let file = super::vault_open::authorize(&app, &config, &vaults, &origin, file).await?;
    origin.ensure_current(&vaults)?;
    // No persistence permit spans the prompt. Once the writing worker starts,
    // it owns the permit until completion even if its caller is abandoned.
    let persistence = vaults.acquire_persistence_async().await?;
    origin.ensure_current(&vaults)?;
    let local_dir_for_work = local_dir.clone();
    let backup_template_for_work = backup_template.clone();
    let app_for_work = app.clone();
    let origin_for_work = origin.clone();
    let (prepared, password, _persistence) = tauri::async_runtime::spawn_blocking(move || {
        let registry = app_for_work.state::<VaultSessions>();
        let result = origin_for_work.ensure_current(&registry).and_then(|()| {
            vault::prepare_remote_open_captured(
                file,
                &key,
                &password,
                keyfile_path.as_deref(),
                mode,
                &local_dir_for_work,
                backup_count,
                &backup_template_for_work,
                || origin_for_work.ensure_current(&registry),
            )
        });
        (result, password, persistence)
    })
    .await
    .map_err(|_| "远程打开任务异常".to_owned())?;
    let result = match prepared {
        Ok((db, mut keyfile_bytes, key, base_hash)) => {
            let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
            origin.ensure_current(&vaults)?;
            vaults.open(&mut active, |fresh| {
                fresh.adopt_remote(
                    db,
                    storage,
                    &key,
                    &password,
                    std::mem::take(&mut *keyfile_bytes),
                    mode,
                    &local_dir,
                    cfg.backup_count.clamp(0, 10) as usize,
                    &backup_template,
                    base_hash,
                )
            })
        }
        Err(e) => Err(e),
    };
    // `password` is a VaultPassword: dropping it here zeroizes the copy
    // that came back from the blocking task.
    if result.is_ok() {
        apply_capture_guard(&app, &config);
    }
    result
}

/// Create an empty vault and upload it to the selected transport immediately.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn create_remote_vault(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    profile: String,
    key: String,
    mut password: VaultPassword,
    kdf: String,
    cipher: String,
    compression: String,
    keyfile: Option<String>,
    mode: String,
) -> Result<VaultOpenResult, String> {
    let (profile_path, cfg) = config.remote_profile(&profile)?;
    let proxy = config.proxy_settings()?;
    let storage = make_storage(&cfg, &proxy)?;
    let mode = RemoteMode::parse(&mode)?;
    let local_dir = local_storage_dir(&app, &profile_path)?;
    let backup_count = cfg.backup_count.clamp(0, 10) as usize;
    let backup_template = normalize_backup_template(&cfg.backup_template);
    let keyfile_path = keyfile.map(PathBuf::from);
    let local_dir_for_network = local_dir.clone();
    let storage_for_network = storage.clone();
    let backup_template_for_network = backup_template.clone();
    let _persistence = match vaults.acquire_persistence_async().await {
        Ok(permit) => permit,
        Err(error) => {
            password.zeroize();
            return Err(error);
        }
    };
    // KDF, serialization, upload and local mirror run without the lock, off
    // the async worker thread (the remote transport must not block a runtime
    // worker — see the comment in `open_remote_vault`).
    // The owned password guard also covers preflight/permit cancellation and
    // a blocking-task panic, before any session adopts a borrowed value.
    let (prepared, password) = tauri::async_runtime::spawn_blocking(move || {
        let result = vault::prepare_remote_create(
            storage_for_network,
            &key,
            &password,
            &kdf,
            &cipher,
            &compression,
            keyfile_path.as_deref(),
            mode,
            &local_dir_for_network,
            backup_count,
            &backup_template_for_network,
        );
        (result, password)
    })
    .await
    .map_err(|e| format!("远程创建任务异常: {e}"))?;
    let result = match prepared {
        Ok((db, mut keyfile_bytes, key, base_hash)) => {
            let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
            vaults.open(&mut active, |fresh| {
                fresh.adopt_remote(
                    db,
                    storage,
                    &key,
                    &password,
                    std::mem::take(&mut *keyfile_bytes),
                    mode,
                    &local_dir,
                    cfg.backup_count.clamp(0, 10) as usize,
                    &backup_template,
                    base_hash,
                )
            })
        }
        Err(e) => Err(e),
    };
    // `password` is a VaultPassword: dropping it here zeroizes the copy
    // that came back from the blocking task.
    if result.is_ok() {
        apply_capture_guard(&app, &config);
    }
    result
}

/// Upload the database currently open in the session onto the selected remote
/// profile, then switch the session to that remote target so later saves go
/// straight to the transport (the "move this vault to remote" gesture).
///
/// `overwrite` is the renderer's explicit answer to the
/// [`crate::remote::REMOTE_EXISTS_MARKER`] refusal: without it a pre-existing
/// object is never replaced, because the object may belong to another device.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn upload_vault_to_remote(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    app: tauri::AppHandle,
    config: tauri::State<'_, ConfigStore>,
    session_id: Option<String>,
    profile: String,
    key: String,
    mode: String,
    overwrite: bool,
) -> Result<VaultState, String> {
    let (profile_path, cfg) = config.remote_profile(&profile)?;
    let proxy = config.proxy_settings()?;
    let storage = make_storage(&cfg, &proxy)?;
    let mode = RemoteMode::parse(&mode)?;
    let local_dir = local_storage_dir(&app, &profile_path)?;
    let backup_count = cfg.backup_count.clamp(0, 10) as usize;
    let backup_template = normalize_backup_template(&cfg.backup_template);
    let key = crate::remote::backup::validate_remote_key(&key)?;
    let _persistence = vaults.acquire_persistence_async().await?;
    // Existence check before the upload so an accidental replacement of
    // another device's vault is a confirmation prompt, not a silent overwrite.
    if !overwrite && storage.exists(&key)? {
        return Err(format!("{}{key}", crate::remote::REMOTE_EXISTS_MARKER));
    }
    let target = crate::vault::RemoteTarget {
        storage,
        key: key.clone(),
        mode,
        local_dir,
        backup_count,
        backup_template,
        base_hash: [0u8; 32],
    };
    let target_for_job = target.clone();
    let (session_id, job) =
        with_resolved_vault_session(&vaults, &session, session_id.as_deref(), |s| {
            s.prepare_upload_to_remote(&target_for_job)
        })?;
    let revision = job.revision;
    let persisted = tauri::async_runtime::spawn_blocking(move || vault::persist_save(job))
        .await
        .map_err(|e| format!("远程上传任务异常: {e}"))?;
    let outcome = persisted?;
    let state = with_vault_session(&vaults, &session, Some(&session_id), |s| {
        s.complete_upload_to_remote(target, revision, outcome)
    })?;
    apply_capture_guard(&app, &config);
    Ok(state)
}
