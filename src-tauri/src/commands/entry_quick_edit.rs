use super::with_vault_session;
use crate::vault::{
    EntryExpiryAction, EntryIconSelection, EntryQuickEditOffer, EntryQuickEditResult, VaultSession,
    VaultSessions,
};
use std::sync::{Arc, Mutex, OnceLock};
use tauri::Manager;
use uuid::Uuid;

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn set_entries_icon(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuids: Vec<String>,
    selection: EntryIconSelection,
    expected_revision: u64,
    token: String,
) -> Result<EntryQuickEditResult, String> {
    if uuids.len() > 10_000 {
        return Err("条目处理量超限；未修改任何内容".into());
    }
    let lifetime = Uuid::parse_str(&token).map_err(|_| "条目来源无效")?;
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.check_entry_quick_edit_origin(expected_revision, lifetime),
    )?;
    static WORKER: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();
    let permit = WORKER
        .get_or_init(|| Arc::new(tokio::sync::Semaphore::new(1)))
        .clone()
        .try_acquire_owned()
        .map_err(|_| "条目修改正在进行，请稍后重试")?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        let vaults = app.state::<VaultSessions>();
        let session = app.state::<Mutex<VaultSession>>();
        with_vault_session(
            vaults.inner(),
            session.inner(),
            Some(&session_id),
            |target| target.set_entries_icon(&uuids, &selection, expected_revision, lifetime),
        )
    })
    .await
    .map_err(|_| "条目修改任务异常；未发布任何修改")?
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn set_entries_color(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuids: Vec<String>,
    color: Option<String>,
    expected_revision: u64,
    token: String,
) -> Result<EntryQuickEditResult, String> {
    if uuids.len() > 10_000 || color.as_ref().is_some_and(|value| value.len() != 7) {
        return Err("条目颜色请求无效；未修改任何内容".into());
    }
    let lifetime = Uuid::parse_str(&token).map_err(|_| "条目来源无效")?;
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.check_entry_quick_edit_origin(expected_revision, lifetime),
    )?;
    static WORKER: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();
    let permit = WORKER
        .get_or_init(|| Arc::new(tokio::sync::Semaphore::new(1)))
        .clone()
        .try_acquire_owned()
        .map_err(|_| "条目修改正在进行，请稍后重试")?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        let vaults = app.state::<VaultSessions>();
        let session = app.state::<Mutex<VaultSession>>();
        with_vault_session(
            vaults.inner(),
            session.inner(),
            Some(&session_id),
            |target| {
                target.set_entries_color(&uuids, color.as_deref(), expected_revision, lifetime)
            },
        )
    })
    .await
    .map_err(|_| "条目修改任务异常；未发布任何修改")?
}

#[tauri::command]
pub(crate) fn entry_quick_edit_offer(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    expected_revision: u64,
) -> Result<EntryQuickEditOffer, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.entry_quick_edit_offer(expected_revision),
    )
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn set_entries_expiry(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuids: Vec<String>,
    action: EntryExpiryAction,
    expected_revision: u64,
    token: String,
) -> Result<EntryQuickEditResult, String> {
    if uuids.len() > 10_000 {
        return Err("条目处理量超限；未修改任何内容".into());
    }
    let lifetime = Uuid::parse_str(&token).map_err(|_| "条目来源无效")?;
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.check_entry_quick_edit_origin(expected_revision, lifetime),
    )?;
    static WORKER: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();
    let permit = WORKER
        .get_or_init(|| Arc::new(tokio::sync::Semaphore::new(1)))
        .clone()
        .try_acquire_owned()
        .map_err(|_| "条目修改正在进行，请稍后重试")?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        let vaults = app.state::<VaultSessions>();
        let session = app.state::<Mutex<VaultSession>>();
        with_vault_session(
            vaults.inner(),
            session.inner(),
            Some(&session_id),
            |target| target.set_entries_expiry(&uuids, action, expected_revision, lifetime),
        )
    })
    .await
    .map_err(|_| "条目修改任务异常；未发布任何修改")?
}
