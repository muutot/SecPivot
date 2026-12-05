//! Bounded source-bound group/entry import with the shared persistence gate.
use super::with_vault_session;
use crate::vault::{GroupPathImportInput, VaultSession, VaultSessions};
use std::sync::{Arc, Mutex, OnceLock};
use tauri::Manager;
use uuid::Uuid;

#[tauri::command]
pub(crate) async fn import_entries_with_group_paths(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session_id: String,
    inputs: Vec<GroupPathImportInput>,
    expected_revision: u64,
    token: String,
) -> Result<crate::vault::VaultState, String> {
    if window.label() != "main" || token.len() != 36 || inputs.len() > 8192 {
        return Err("导入请求无效；未导入任何内容".into());
    }
    let lifetime = Uuid::parse_str(&token).map_err(|_| "导入来源无效")?;
    crate::vault::import_group_paths::validate_group_import_inputs(&inputs)?;
    with_vault_session(
        app.state::<VaultSessions>().inner(),
        app.state::<Mutex<VaultSession>>().inner(),
        Some(&session_id),
        |target| target.check_entry_quick_edit_origin(expected_revision, lifetime),
    )?;
    static WORKER: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();
    let permit = WORKER
        .get_or_init(|| Arc::new(tokio::sync::Semaphore::new(1)))
        .clone()
        .try_acquire_owned()
        .map_err(|_| "导入正在进行，请稍后重试")?;
    let persistence = app
        .state::<VaultSessions>()
        .acquire_persistence_async()
        .await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let _persistence = persistence;
        with_vault_session(
            app.state::<VaultSessions>().inner(),
            app.state::<Mutex<VaultSession>>().inner(),
            Some(&session_id),
            |target| target.import_entries_with_group_paths(&inputs, expected_revision, lifetime),
        )
    })
    .await
    .map_err(|_| "导入任务异常；未发布任何修改")?
}
