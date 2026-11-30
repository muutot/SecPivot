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
#[cfg(target_os = "windows")]
use tauri::Emitter;
use tauri::Manager;

#[cfg(target_os = "windows")]
mod windows;

const SESSION: u8 = 1;
const SUSPEND: u8 = 2;
const REMOTE: u8 = 4;

#[derive(Clone, Copy, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SystemLockCapabilities {
    session_switch: bool,
    suspend: bool,
    remote_control_change: bool,
}

pub(crate) struct Ticket {
    id: String,
    reasons: u8,
    origins: Vec<(String, uuid::Uuid)>,
}

#[derive(Default)]
pub(crate) struct SystemLockState {
    supported: AtomicU8,
    #[cfg(target_os = "windows")]
    pending_reasons: AtomicU8,
    #[cfg(target_os = "windows")]
    queued: AtomicBool,
    ticket: Mutex<Option<Ticket>>,
}

#[cfg(target_os = "windows")]
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct LockRequest {
    request_id: String,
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
    }
}

impl Ticket {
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
    let Some(state) = app.try_state::<SystemLockState>() else {
        return;
    };
    if reasons == 0 || reasons & state.supported.load(Ordering::Acquire) == 0 {
        return;
    }
    state.pending_reasons.fetch_or(reasons, Ordering::AcqRel);
    if state.queued.swap(true, Ordering::AcqRel) {
        return;
    }
    let app = app.clone();
    // Never wait on vault/config locks or emit WebView events in the WndProc.
    // At most one worker snapshots pending reasons; burst notifications coalesce.
    tauri::async_runtime::spawn(async move {
        let worker_app = app.clone();
        let result = tokio::task::spawn_blocking(move || {
            let state = worker_app.state::<SystemLockState>();
            loop {
                let reasons = state.pending_reasons.swap(0, Ordering::AcqRel);
                if reasons == 0 {
                    state.queued.store(false, Ordering::Release);
                    if state.pending_reasons.load(Ordering::Acquire) != 0
                        && !state.queued.swap(true, Ordering::AcqRel)
                    {
                        continue;
                    }
                    return;
                }
                let allowed = worker_app
                    .state::<ConfigStore>()
                    .system_lock_preferences()
                    .unwrap_or(0)
                    & state.supported.load(Ordering::Acquire)
                    & reasons;
                if allowed == 0 {
                    continue;
                }
                let vaults = worker_app.state::<VaultSessions>();
                let active = worker_app.state::<Mutex<VaultSession>>();
                let Ok(active) = active.lock() else {
                    continue;
                };
                if vaults.is_closing() {
                    continue;
                }
                let Ok(origins) = vaults.workspace_lock_origins(&active) else {
                    continue;
                };
                if origins.is_empty() {
                    continue;
                }
                drop(active);
                let request = LockRequest {
                    request_id: uuid::Uuid::new_v4().to_string(),
                };
                let Ok(mut ticket) = state.ticket.lock() else {
                    continue;
                };
                *ticket = Some(Ticket {
                    id: request.request_id.clone(),
                    reasons: allowed,
                    origins,
                });
                drop(ticket);
                if worker_app
                    .emit_to("main", "workspace-lock-request", request.clone())
                    .is_err()
                {
                    let _ = take(&worker_app, &request.request_id);
                }
            }
        })
        .await;
        // Successful drain may already have handed ownership to a newer worker.
        if result.is_err() {
            app.state::<SystemLockState>()
                .queued
                .store(false, Ordering::Release);
        }
    });
}
