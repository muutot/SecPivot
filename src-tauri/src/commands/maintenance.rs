use super::with_vault_session;
use crate::vault::{
    DatabaseMaintenanceKind, DatabaseMaintenanceOffer, DatabaseMaintenanceResult, VaultSession,
    VaultSessions,
};
use std::sync::{Arc, Mutex, OnceLock};
use tauri::Manager;
use uuid::Uuid;

#[tauri::command]
pub(crate) fn database_maintenance_offer(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    expected_revision: u64,
) -> Result<DatabaseMaintenanceOffer, String> {
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.database_maintenance_offer(expected_revision),
    )
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub(crate) async fn maintain_database(
    app: tauri::AppHandle,
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    kind: DatabaseMaintenanceKind,
    expected_revision: u64,
    token: String,
    history_days: Option<u32>,
) -> Result<DatabaseMaintenanceResult, String> {
    if history_days.is_some_and(|days| days > 3650)
        || (history_days.is_some() && !matches!(kind, DatabaseMaintenanceKind::OldHistory))
    {
        return Err("历史维护天数无效；未修改任何内容".to_owned());
    }
    let lifetime = Uuid::parse_str(&token).map_err(|_| "数据库维护确认无效")?;
    with_vault_session(
        vaults.inner(),
        session.inner(),
        Some(&session_id),
        |target| target.check_database_maintenance(expected_revision, lifetime),
    )?;
    static WORKER: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();
    let permit = WORKER
        .get_or_init(|| Arc::new(tokio::sync::Semaphore::new(1)))
        .clone()
        .try_acquire_owned()
        .map_err(|_| "数据库维护正在进行，请稍后重试")?;
    // Retain serialization through publication: an older save cannot later
    // overwrite the new unsaved candidate. Worker startup rechecks the source.
    let persistence = vaults.acquire_persistence_async().await?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        // The worker retains serialization even if its caller stops awaiting it.
        let _persistence = persistence;
        let vaults = app.state::<VaultSessions>();
        let session = app.state::<Mutex<VaultSession>>();
        with_vault_session(
            vaults.inner(),
            session.inner(),
            Some(&session_id),
            |target| match history_days {
                None => target.maintain_database(kind, expected_revision, lifetime),
                Some(days) => target.maintain_database_with_history_days(
                    kind,
                    expected_revision,
                    lifetime,
                    Some(days),
                ),
            },
        )
    })
    .await
    .map_err(|_| "数据库维护任务异常；未发布任何修改")?
}
