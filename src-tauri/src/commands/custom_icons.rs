use super::{
    vault_open::{OpenGuard, OpenOrigin},
    with_vault_session,
};
use crate::vault::{CustomIconCatalog, EntryQuickEditResult, VaultSession, VaultSessions};
use std::sync::{Arc, Mutex, OnceLock};
use tauri::Manager;
use uuid::Uuid;

pub(super) fn reserve_icon_worker() -> Result<tokio::sync::OwnedSemaphorePermit, String> {
    static WORKER: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();
    WORKER
        .get_or_init(|| Arc::new(tokio::sync::Semaphore::new(1)))
        .clone()
        .try_acquire_owned()
        .map_err(|_| "图标管理正在进行，请稍后重试".to_owned())
}

/// Report the compiled native decoder, without reading a vault or opening a picker.
#[tauri::command]
pub(crate) fn custom_icon_metafile_supported() -> bool {
    cfg!(windows)
}

/// The caller owns cancellation; workers hold only a view of that owner.
pub(super) struct IconOrigin {
    pub(super) session_id: String,
    pub(super) revision: u64,
    pub(super) lifetime: Uuid,
    active: OpenOrigin,
    writable: bool,
}

impl IconOrigin {
    pub(super) fn ensure_target(
        &self,
        target: &VaultSession,
        vaults: &VaultSessions,
    ) -> Result<(), String> {
        self.active
            .ensure_current(vaults)
            .map_err(|_| "图标来源已改变或操作已取消".to_owned())?;
        if self.writable {
            target.check_entry_quick_edit_origin(self.revision, self.lifetime)
        } else if target.custom_icon_catalog_origin(self.revision)? == self.lifetime {
            Ok(())
        } else {
            Err("数据库已改变，请重新打开图标管理".into())
        }
    }

    pub(super) fn with_target<T>(
        &self,
        app: &tauri::AppHandle,
        job: impl FnOnce(&mut VaultSession, Uuid) -> Result<T, String>,
    ) -> Result<T, String> {
        let vaults = app.state::<VaultSessions>();
        let session = app.state::<Mutex<VaultSession>>();
        with_vault_session(
            vaults.inner(),
            session.inner(),
            Some(&self.session_id),
            |target| {
                self.ensure_target(target, vaults.inner())?;
                job(target, self.lifetime)
            },
        )
    }
}

pub(super) fn capture_icon_origin(
    vaults: &VaultSessions,
    session: &Mutex<VaultSession>,
    session_id: String,
    revision: u64,
    token: Option<String>,
    writable: bool,
) -> Result<(OpenGuard, IconOrigin), String> {
    if session_id.is_empty() || session_id.len() > 64 {
        return Err("图标来源无效".into());
    }
    let owner = OpenGuard::capture(vaults, session)?;
    let active = owner.origin();
    if vaults.active_id().as_deref() != Some(session_id.as_str()) {
        return Err("图标来源已改变".into());
    }
    let requested = token
        .as_deref()
        .map(|value| {
            if value.len() > 36 {
                return Err("图标来源无效".to_owned());
            }
            Uuid::parse_str(value).map_err(|_| "图标来源无效".to_owned())
        })
        .transpose()?;
    if writable && requested.is_none() {
        return Err("图标来源无效".into());
    }
    let lifetime = with_vault_session(vaults, session, Some(&session_id), |target| {
        active.ensure_current(vaults)?;
        let lifetime = target.custom_icon_catalog_origin(revision)?;
        if requested.is_some_and(|requested| requested != lifetime) {
            return Err("数据库已改变，请重新打开图标管理".into());
        }
        if writable {
            target.check_entry_quick_edit_origin(revision, lifetime)?;
        }
        Ok(lifetime)
    })?;
    Ok((
        owner,
        IconOrigin {
            session_id,
            revision,
            lifetime,
            active,
            writable,
        },
    ))
}

/// A shared queue for catalog and mutation jobs. Its worker owns both permits
/// through publication, including when the invoking future is abandoned.
#[allow(clippy::too_many_arguments)]
async fn icon_job<T: Send + 'static>(
    app: tauri::AppHandle,
    vaults: &VaultSessions,
    session: &Mutex<VaultSession>,
    session_id: String,
    revision: u64,
    token: Option<String>,
    job: impl FnOnce(&mut VaultSession, Uuid) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let writable = token.is_some();
    let (_owner, origin) =
        capture_icon_origin(vaults, session, session_id, revision, token, writable)?;
    let permit = reserve_icon_worker()?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        origin.with_target(&app, job)
    })
    .await
    .map_err(|_| "图标管理任务异常；未发布任何修改")?
}

#[tauri::command]
pub(crate) async fn get_custom_icon_catalog(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    expected_revision: u64,
) -> Result<CustomIconCatalog, String> {
    icon_job(
        app,
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        None,
        move |target, lifetime| target.get_custom_icon_catalog(expected_revision, lifetime),
    )
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn rename_custom_icon(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuid: String,
    name: String,
    expected_revision: u64,
    token: String,
) -> Result<EntryQuickEditResult, String> {
    if uuid.len() > 36 || name.len() > 4096 || name.contains('\0') {
        return Err("图标名称请求无效；未修改任何内容".into());
    }
    icon_job(
        app,
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        Some(token),
        move |target, lifetime| {
            target.rename_custom_icon(&uuid, &name, expected_revision, lifetime)
        },
    )
    .await
}

#[tauri::command]
pub(crate) async fn delete_custom_icons(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuids: Vec<String>,
    expected_revision: u64,
    token: String,
) -> Result<EntryQuickEditResult, String> {
    if uuids.len() > 512 || uuids.iter().any(|uuid| uuid.len() > 36) {
        return Err("图标选择请求无效；未修改任何内容".into());
    }
    icon_job(
        app,
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        Some(token),
        move |target, lifetime| target.delete_custom_icons(&uuids, expected_revision, lifetime),
    )
    .await
}
