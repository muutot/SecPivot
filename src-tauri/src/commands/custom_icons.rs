use super::with_vault_session;
use crate::vault::{CustomIconCatalog, EntryQuickEditResult, VaultSession, VaultSessions};
use std::sync::{Arc, Mutex, OnceLock};
use tauri::Manager;
use uuid::Uuid;

/// A shared queue for catalog and mutation jobs. Its worker owns both permits
/// through publication, including when the invoking future is abandoned.
async fn icon_job<T: Send + 'static>(
    app: tauri::AppHandle, vaults: &VaultSessions, session: &Mutex<VaultSession>,
    session_id: String, revision: u64, token: Option<String>,
    job: impl FnOnce(&mut VaultSession, Uuid) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let requested = token.as_deref().map(|value| {
        if value.len() > 36 { return Err("图标来源无效".to_owned()); }
        Uuid::parse_str(value).map_err(|_| "图标来源无效".to_owned())
    }).transpose()?;
    let lifetime = with_vault_session(vaults, session, Some(&session_id), |target| {
        if let Some(lifetime) = requested {
            target.check_entry_quick_edit_origin(revision, lifetime)?;
            Ok(lifetime)
        } else {
            target.custom_icon_catalog_origin(revision)
        }
    })?;
    static WORKER: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();
    let permit = WORKER.get_or_init(|| Arc::new(tokio::sync::Semaphore::new(1)))
        .clone().try_acquire_owned().map_err(|_| "图标管理正在进行，请稍后重试")?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        let vaults = app.state::<VaultSessions>();
        let session = app.state::<Mutex<VaultSession>>();
        with_vault_session(vaults.inner(), session.inner(), Some(&session_id), |target| {
            if requested.is_some() {
                target.check_entry_quick_edit_origin(revision, lifetime)?;
            } else if target.custom_icon_catalog_origin(revision)? != lifetime {
                return Err("数据库已改变，请重新打开图标管理".into());
            }
            job(target, lifetime)
        })
    }).await.map_err(|_| "图标管理任务异常；未发布任何修改")?
}

#[tauri::command]
pub(crate) async fn get_custom_icon_catalog(
    app: tauri::AppHandle, vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>, session_id: String, expected_revision: u64,
) -> Result<CustomIconCatalog, String> {
    icon_job(app, vaults.inner(), session.inner(), session_id, expected_revision, None,
        move |target, lifetime| target.get_custom_icon_catalog(expected_revision, lifetime)).await
}

#[tauri::command]
pub(crate) async fn rename_custom_icon(
    app: tauri::AppHandle, vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>, session_id: String,
    uuid: String, name: String, expected_revision: u64, token: String,
) -> Result<EntryQuickEditResult, String> {
    if uuid.len() > 36 || name.len() > 4096 || name.contains('\0') {
        return Err("图标名称请求无效；未修改任何内容".into());
    }
    icon_job(app, vaults.inner(), session.inner(), session_id, expected_revision, Some(token),
        move |target, lifetime| target.rename_custom_icon(&uuid, &name, expected_revision, lifetime)).await
}

#[tauri::command]
pub(crate) async fn delete_custom_icons(
    app: tauri::AppHandle, vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>, session_id: String,
    uuids: Vec<String>, expected_revision: u64, token: String,
) -> Result<EntryQuickEditResult, String> {
    if uuids.len() > 512 || uuids.iter().any(|uuid| uuid.len() > 36) {
        return Err("图标选择请求无效；未修改任何内容".into());
    }
    icon_job(app, vaults.inner(), session.inner(), session_id, expected_revision, Some(token),
        move |target, lifetime| target.delete_custom_icons(&uuids, expected_revision, lifetime)).await
}
