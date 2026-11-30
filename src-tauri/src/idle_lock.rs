//! Session input timestamps only; no keys, pointer positions or window text.
//! The renderer polls a bounded native ticket; delayed renderers delay locking.

use crate::{
    config::ConfigStore,
    vault::{VaultSession, VaultSessions},
};
use std::sync::Mutex;
use tauri::Manager;

#[derive(Clone, Copy)]
struct InputSample {
    stamp: u32,
    now_ms: u64,
}

#[cfg(target_os = "windows")]
fn input_sample() -> Option<InputSample> {
    #[repr(C)]
    struct LastInputInfo {
        size: u32,
        time: u32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetLastInputInfo(info: *mut LastInputInfo) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetTickCount64() -> u64;
    }
    let mut info = LastInputInfo {
        size: std::mem::size_of::<LastInputInfo>() as u32,
        time: 0,
    };
    // dwTime is session-specific and can move backwards (including SendInput).
    // Compare it for change; never subtract its wrapping 32-bit value.
    if unsafe { GetLastInputInfo(&mut info) } == 0 {
        return None;
    }
    Some(InputSample {
        stamp: info.time,
        now_ms: unsafe { GetTickCount64() },
    })
}

#[cfg(not(target_os = "windows"))]
fn input_sample() -> Option<InputSample> {
    None
}

struct Watch {
    seconds: u32,
    origins: Vec<(String, uuid::Uuid)>,
    stamp: u32,
    changed_at_ms: u64,
}

pub(crate) struct Ticket {
    id: String,
    seconds: u32,
    origins: Vec<(String, uuid::Uuid)>,
    stamp: u32,
    expires_ms: u64,
}

#[derive(Default)]
pub(crate) struct IdleLockState(Mutex<Pending>);
#[derive(Default)]
struct Pending {
    watch: Option<Watch>,
    ticket: Option<Ticket>,
}

#[tauri::command]
pub(crate) fn global_idle_lock_supported(window: tauri::WebviewWindow) -> bool {
    window.label() == "main" && input_sample().is_some()
}

#[tauri::command]
pub(crate) async fn global_idle_lock_request(
    window: tauri::WebviewWindow,
) -> Result<Option<String>, String> {
    if window.label() != "main" {
        return Ok(None);
    }
    let app = window.app_handle().clone();
    tokio::task::spawn_blocking(move || poll(&app))
        .await
        .map_err(|_| "IDLE_LOCK_UNAVAILABLE".to_owned())?
}

fn poll(app: &tauri::AppHandle) -> Result<Option<String>, String> {
    let seconds = app.state::<ConfigStore>().idle_lock_preferences()?.0;
    let state = app.state::<IdleLockState>();
    let sample = input_sample();
    if seconds == 0 || sample.is_none() {
        *state.0.lock().map_err(|_| "IDLE_LOCK_UNAVAILABLE")? = Pending::default();
        return Ok(None);
    }
    let sample = sample.ok_or("IDLE_LOCK_UNAVAILABLE")?;
    let vaults = app.state::<VaultSessions>();
    let active = app.state::<Mutex<VaultSession>>();
    let Ok(active) = active.try_lock() else {
        return Ok(None);
    };
    if vaults.is_closing() {
        return Ok(None);
    }
    let origins = vaults.workspace_lock_origins(&active)?;
    let mut pending = state.0.lock().map_err(|_| "IDLE_LOCK_UNAVAILABLE")?;
    if origins.is_empty() {
        *pending = Pending::default();
        return Ok(None);
    }
    let changed = pending.watch.as_ref().is_none_or(|watch| {
        watch.seconds != seconds
            || watch.origins != origins
            || watch.stamp != sample.stamp
            || sample.now_ms < watch.changed_at_ms
    });
    if changed {
        pending.watch = Some(Watch {
            seconds,
            origins,
            stamp: sample.stamp,
            changed_at_ms: sample.now_ms,
        });
        pending.ticket = None;
        return Ok(None);
    }
    let watch = pending.watch.as_mut().ok_or("IDLE_LOCK_UNAVAILABLE")?;
    if sample.now_ms.saturating_sub(watch.changed_at_ms) < u64::from(seconds) * 1000 {
        return Ok(None);
    }
    // Refusal/cancellation starts another complete period, avoiding one prompt
    // per poll. Input or workspace/config changes invalidate the old ticket.
    watch.changed_at_ms = sample.now_ms;
    let ticket = Ticket {
        id: uuid::Uuid::new_v4().to_string(),
        seconds,
        origins: watch.origins.clone(),
        stamp: sample.stamp,
        expires_ms: sample.now_ms.saturating_add(2500),
    };
    let id = ticket.id.clone();
    pending.ticket = Some(ticket);
    Ok(Some(id))
}

pub(crate) fn take(app: &tauri::AppHandle, id: &str) -> Option<Ticket> {
    let state = app.try_state::<IdleLockState>()?;
    let mut pending = state.0.lock().ok()?;
    if pending.ticket.as_ref().is_none_or(|ticket| ticket.id != id) {
        return None;
    }
    pending.ticket.take()
}

impl Ticket {
    pub(crate) fn ready(&self) -> bool {
        input_sample()
            .is_some_and(|sample| sample.stamp == self.stamp && sample.now_ms <= self.expires_ms)
    }
    pub(crate) fn current(
        &self,
        app: &tauri::AppHandle,
        vaults: &VaultSessions,
        active: &VaultSession,
    ) -> bool {
        app.state::<ConfigStore>()
            .idle_lock_preferences()
            .is_ok_and(|policy| policy.0 == self.seconds && policy.0 != 0)
            && vaults
                .workspace_lock_origins(active)
                .is_ok_and(|origins| !origins.is_empty() && origins == self.origins)
    }
}
