use super::with_vault_session;
use crate::vault::{EntryTagOffer, EntryTagOperation, EntryTagResult, VaultSession, VaultSessions};
use std::sync::{Arc, Mutex, OnceLock};
use tauri::Manager;
use uuid::Uuid;

#[tauri::command]
pub(crate) fn entry_tag_offer(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    expected_revision: u64,
) -> Result<EntryTagOffer, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.entry_tag_offer(expected_revision),
    )
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn mutate_entry_tags(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuids: Vec<String>,
    tags: Vec<String>,
    operation: EntryTagOperation,
    expected_revision: u64,
    token: String,
) -> Result<EntryTagResult, String> {
    crate::vault::entry_tags::validate_tag_request(&uuids, &tags)?;
    let lifetime = Uuid::parse_str(&token).map_err(|_| "条目标签来源无效")?;
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.check_entry_tag_origin(expected_revision, lifetime),
    )?;
    static WORKER: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();
    let permit = WORKER
        .get_or_init(|| Arc::new(tokio::sync::Semaphore::new(1)))
        .clone()
        .try_acquire_owned()
        .map_err(|_| "标签修改正在进行，请稍后重试")?;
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
                target.mutate_entry_tags(&uuids, &tags, operation, expected_revision, lifetime)
            },
        )
    })
    .await
    .map_err(|_| "标签修改任务异常；未发布任何修改")?
}
