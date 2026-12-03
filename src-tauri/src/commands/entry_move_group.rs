//! One source lease, worker and persistence owner for the complete selection.
use super::custom_icons::{capture_icon_origin, reserve_icon_worker};
use crate::vault::{EntryQuickEditResult, VaultSession, VaultSessions};
use std::sync::Mutex;

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn move_entries_to_group(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    uuids: Vec<String>,
    group_uuid: String,
    expected_revision: u64,
    token: String,
) -> Result<EntryQuickEditResult, String> {
    if group_uuid.is_empty()
        || group_uuid.len() > 36
        || uuids.is_empty()
        || uuids.len() > 10_000
        || uuids.iter().any(|uuid| uuid.is_empty() || uuid.len() > 36)
    {
        return Err("条目移动选择无效；未修改任何内容".into());
    }
    let (_owner, origin) = capture_icon_origin(
        vaults.inner(),
        session.inner(),
        session_id,
        expected_revision,
        Some(token),
        true,
    )?;
    let permit = reserve_icon_worker().map_err(|_| "条目移动正在进行，请稍后重试")?;
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        origin.with_target(&app, |target, lifetime| {
            target.move_entries_to_group(&uuids, &group_uuid, expected_revision, lifetime)
        })
    })
    .await
    .map_err(|_| "条目移动任务异常；未发布任何修改")?
}
