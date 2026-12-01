//! Main-window activity admission contains only session IDs, never input data.

use super::{clock_ms, worker_started, IdleLockState, Pending, TicketKind};
use crate::{
    config::ConfigStore,
    vault::{VaultSession, VaultSessions},
};
use std::sync::Mutex;
use tauri::Manager;

pub(super) struct Lease {
    id: String,
    active_id: String,
    origins: Vec<(String, uuid::Uuid)>,
    source: std::sync::Arc<crate::vault::SessionEndSignal>,
    expires_ms: u64,
}

pub(super) struct Watch {
    seconds: u32,
    origins: Vec<(String, uuid::Uuid)>,
    changed_at_ms: u64,
    pub(super) activity: uuid::Uuid,
}

pub(super) fn prepare(
    pending: &mut Pending,
    seconds: u32,
    origins: &[(String, uuid::Uuid)],
    now_ms: u64,
) -> Option<(u32, TicketKind)> {
    if seconds == 0 {
        pending.application = None;
        return None;
    }
    let changed = pending.application.as_ref().is_none_or(|watch| {
        watch.seconds != seconds || watch.origins != origins || now_ms < watch.changed_at_ms
    });
    if changed {
        pending.application = Some(Watch {
            seconds,
            origins: origins.to_vec(),
            changed_at_ms: now_ms,
            activity: uuid::Uuid::new_v4(),
        });
        return None;
    }
    let watch = pending.application.as_ref()?;
    (now_ms.saturating_sub(watch.changed_at_ms) >= u64::from(seconds) * 1000).then_some((
        seconds,
        TicketKind::Application {
            activity: watch.activity,
        },
    ))
}

#[tauri::command]
pub(crate) fn application_idle_lock_supported(window: tauri::WebviewWindow) -> bool {
    window.label() == "main" && worker_started(window.app_handle())
}

#[tauri::command]
pub(crate) fn application_idle_lock_observe(
    window: tauri::WebviewWindow,
    session_id: String,
    mut workspace_session_ids: Vec<String>,
) -> Result<Option<String>, String> {
    if window.label() != "main"
        || !worker_started(window.app_handle())
        || !window.is_visible().unwrap_or(false)
        || !window.is_focused().unwrap_or(false)
        || session_id.len() != 36
        || workspace_session_ids.is_empty()
        || workspace_session_ids.len() > 1024
        || workspace_session_ids.iter().any(|id| id.len() != 36)
    {
        return Ok(None);
    }
    workspace_session_ids.sort_unstable();
    if workspace_session_ids.windows(2).any(|ids| ids[0] == ids[1]) {
        return Ok(None);
    }
    let app = window.app_handle();
    let seconds = app.state::<ConfigStore>().application_idle_seconds()?;
    if seconds == 0 {
        return Ok(None);
    }
    let vaults = app.state::<VaultSessions>();
    let active = app.state::<Mutex<VaultSession>>();
    let Ok(active) = active.try_lock() else {
        return Ok(None);
    };
    if vaults.is_closing() {
        return Ok(None);
    }
    // Complete workspace and backend active ownership reject delayed A→B→A
    // or old requests after open/close/reload. Native tickets retain lifetimes.
    if vaults.active_id().as_deref() != Some(session_id.as_str()) {
        return Ok(None);
    }
    let origins = vaults.workspace_lock_origins(&active)?;
    if !origins
        .iter()
        .map(|(id, _)| id)
        .eq(workspace_session_ids.iter())
    {
        return Ok(None);
    }
    let state = app.state::<IdleLockState>();
    let id = uuid::Uuid::new_v4().to_string();
    let lease = Lease {
        id: id.clone(),
        active_id: session_id,
        origins,
        source: vaults.watch_active_end(|| {}),
        expires_ms: clock_ms().saturating_add(30_000),
    };
    *state
        .activity_lease
        .lock()
        .map_err(|_| "IDLE_LOCK_UNAVAILABLE")? = Some(lease);
    Ok(Some(id))
}

#[tauri::command]
pub(crate) fn application_idle_lock_activity(
    window: tauri::WebviewWindow,
    activity_token: String,
) -> Result<bool, String> {
    if window.label() != "main"
        || activity_token.len() != 36
        || !worker_started(window.app_handle())
        || !window.is_visible().unwrap_or(false)
        || !window.is_focused().unwrap_or(false)
    {
        return Ok(false);
    }
    let app = window.app_handle();
    let seconds = app.state::<ConfigStore>().application_idle_seconds()?;
    if seconds == 0 {
        return Ok(false);
    }
    let vaults = app.state::<VaultSessions>();
    let active = app.state::<Mutex<VaultSession>>();
    let Ok(active) = active.try_lock() else {
        return Ok(false);
    };
    if vaults.is_closing() {
        return Ok(false);
    }
    let origins = vaults.workspace_lock_origins(&active)?;
    let state = app.state::<IdleLockState>();
    let now_ms = clock_ms();
    let lease = state
        .activity_lease
        .lock()
        .map_err(|_| "IDLE_LOCK_UNAVAILABLE")?;
    if lease.as_ref().is_none_or(|lease| {
        lease.id != activity_token
            || lease.expires_ms < now_ms
            || !lease.source.is_pending()
            || lease.origins != origins
            || vaults.active_id().as_deref() != Some(lease.active_id.as_str())
    }) {
        return Ok(false);
    }
    let mut pending = state.pending.lock().map_err(|_| "IDLE_LOCK_UNAVAILABLE")?;
    if pending.running {
        return Ok(false);
    }
    if prepare(&mut pending, seconds, &origins, now_ms).is_some() {
        // Check the old deadline first: a resumed UI's first key cannot erase
        // time spent paused, and delayed queued activity cannot grant extra time.
        state.control.wake.notify_all();
        return Ok(false);
    }
    let Some(watch) = pending.application.as_mut() else {
        return Ok(false);
    };
    watch.changed_at_ms = now_ms;
    watch.activity = uuid::Uuid::new_v4();
    Ok(true)
}
