//! Windows system notifications request the ordinary save/discard/cancel lock.
//! Tickets bind the complete workspace's lifetimes and contain no vault values.

use crate::{
    config::ConfigStore,
    vault::{VaultSession, VaultSessions},
};
#[cfg(target_os = "windows")]
use std::sync::atomic::AtomicBool;
use std::sync::{
    atomic::{AtomicU8, Ordering},
    Mutex,
};
use std::time::{Duration, Instant};
use tauri::Manager;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
mod worker;

const SESSION: u8 = 1;
const SUSPEND: u8 = 2;
const REMOTE: u8 = 4;
const WINDOW_MINIMIZE: u8 = 8;

#[derive(Clone, Copy, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SystemLockCapabilities {
    session_switch: bool,
    suspend: bool,
    remote_control_change: bool,
    window_minimize: bool,
}

pub(crate) struct Ticket {
    id: String,
    reasons: u8,
    origins: Vec<(String, uuid::Uuid)>,
    created_at: Instant,
}

#[derive(Default)]
pub(crate) struct SystemLockState {
    supported: AtomicU8,
    #[cfg(target_os = "windows")]
    queued: AtomicBool,
    ticket: Mutex<Option<Ticket>>,
}

/// Only the supported Windows messages cause a lock request. Unlock, login,
/// console reconnect, resume and unrelated messages do not lock the workspace.
#[cfg(target_os = "windows")]
fn message_reason(message: u32, wparam: usize) -> u8 {
    match (message, wparam) {
        (0x02b1, 2 | 6 | 7) => SESSION, // console disconnect / logoff / lock
        (0x02b1, 3 | 4 | 9) => REMOTE,  // remote connect / disconnect / control
        (0x0218, 0 | 4) => SUSPEND,     // query suspend / suspend
        (0x0011, _) => SESSION,         // query session end; OS close remains separate
        _ => 0,
    }
}

pub(crate) fn install(app: &tauri::AppHandle) {
    #[cfg(target_os = "windows")]
    {
        let app = app.clone();
        let callback_app = app.clone();
        let _ = app.run_on_main_thread(move || windows::install(&callback_app));
    }
    #[cfg(not(target_os = "windows"))]
    let _ = app;
}

#[tauri::command]
pub(crate) fn system_lock_capabilities(window: tauri::WebviewWindow) -> SystemLockCapabilities {
    if window.label() != "main" {
        return SystemLockCapabilities::default();
    }
    let Some(state) = window.app_handle().try_state::<SystemLockState>() else {
        return SystemLockCapabilities::default();
    };
    let flags = state.supported.load(Ordering::Acquire);
    SystemLockCapabilities {
        session_switch: flags & SESSION != 0,
        suspend: flags & SUSPEND != 0,
        remote_control_change: flags & REMOTE != 0,
        window_minimize: flags & WINDOW_MINIMIZE != 0,
    }
}

impl Ticket {
    /// Only initial admission expires. An admitted native Save/Discard/Cancel
    /// transaction may take longer and still rechecks policy and lifetimes.
    pub(crate) fn ready(&self) -> bool {
        self.created_at.elapsed() < Duration::from_secs(2)
    }

    #[cfg(target_os = "windows")]
    pub(crate) fn window_minimize_only(&self) -> bool {
        self.reasons == WINDOW_MINIMIZE
    }

    pub(crate) fn current(
        &self,
        app: &tauri::AppHandle,
        vaults: &VaultSessions,
        active: &VaultSession,
    ) -> bool {
        let Some(state) = app.try_state::<SystemLockState>() else {
            return false;
        };
        let Some(config) = app.try_state::<ConfigStore>() else {
            return false;
        };
        let supported_reasons = state.supported.load(Ordering::Acquire) & self.reasons;
        config
            .system_lock_preferences()
            .is_ok_and(|enabled| enabled & supported_reasons != 0)
            && vaults
                .workspace_lock_origins(active)
                .is_ok_and(|current| !current.is_empty() && current == self.origins)
    }
}

pub(crate) fn take(app: &tauri::AppHandle, request_id: &str) -> Option<Ticket> {
    let state = app.try_state::<SystemLockState>()?;
    let mut pending = state.ticket.lock().ok()?;
    if pending
        .as_ref()
        .is_none_or(|ticket| ticket.id != request_id)
    {
        return None;
    }
    pending.take()
}

#[cfg(target_os = "windows")]
fn notify(app: &tauri::AppHandle, reasons: u8) {
    // This call is made by the HWND's owning thread. Admission only uses
    // bounded nonsecret snapshots and try_lock; events are emitted by run().
    worker::dispatch(app, reasons);
}

#[cfg(desktop)]
static WINDOW_ACTIVITY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[cfg(desktop)]
struct WindowStateActivity;
#[cfg(desktop)]
impl WindowStateActivity {
    fn new() -> Self {
        WINDOW_ACTIVITY.fetch_add(1, Ordering::AcqRel);
        Self
    }
}
#[cfg(desktop)]
impl Drop for WindowStateActivity {
    fn drop(&mut self) {
        WINDOW_ACTIVITY.fetch_sub(1, Ordering::AcqRel);
    }
}

#[cfg(target_os = "windows")]
pub(crate) fn window_state_auto_blocked() -> bool {
    WINDOW_ACTIVITY.load(Ordering::Acquire) != 0
        || crate::platform::autotype::window_state_auto_blocked()
}

/// Wry handles setters immediately on its main thread, and otherwise queues
/// them on one event proxy. Keep the lease until the subsequent task executes,
/// including when the caller returns before the queued WM_SIZE is delivered.
#[cfg(desktop)]
pub(crate) fn minimize_automatically(window: &tauri::WebviewWindow) -> Result<(), String> {
    let activity = WindowStateActivity::new();
    window.minimize().map_err(|_| "WINDOW_ACTION_UNAVAILABLE")?;
    window
        .run_on_main_thread(move || drop(activity))
        .map_err(|_| "WINDOW_ACTION_UNAVAILABLE".to_owned())
}
