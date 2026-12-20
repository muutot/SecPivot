//! Android background lifecycle lock.
//!
//! Tauri reports Android `onPause` as `WindowEvent::Suspended`; Android always
//! dispatches that callback before `onStop`. The close transaction below runs
//! natively, so a paused WebView is not needed to save and wipe every session.

#[cfg(target_os = "android")]
use tauri::Manager;

#[cfg(target_os = "android")]
use crate::vault::{VaultSession, VaultSessions};
#[cfg(target_os = "android")]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(target_os = "android")]
use std::sync::Mutex;

#[cfg(any(test, target_os = "android"))]
#[derive(Default)]
struct Drain {
    running: bool,
    pending: bool,
}

#[cfg(any(test, target_os = "android"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wake {
    AlreadyRunning,
    Start,
}

#[cfg(any(test, target_os = "android"))]
impl Drain {
    fn request(&mut self) -> Wake {
        if self.running {
            self.pending = true;
            Wake::AlreadyRunning
        } else {
            self.running = true;
            Wake::Start
        }
    }

    fn next_after_attempt(&mut self) -> bool {
        if self.pending {
            self.pending = false;
            true
        } else {
            self.running = false;
            false
        }
    }
}

#[cfg(target_os = "android")]
pub(crate) struct Ticket {
    id: String,
    origins: Vec<(String, uuid::Uuid)>,
}

#[cfg(target_os = "android")]
impl Ticket {
    pub(crate) fn current(&self, vaults: &VaultSessions, active: &VaultSession) -> bool {
        vaults
            .workspace_lock_origins(active)
            .is_ok_and(|current| !current.is_empty() && current == self.origins)
    }
}

#[cfg(target_os = "android")]
#[derive(Default)]
pub(crate) struct MobileBackgroundLockState {
    drain: Mutex<Drain>,
    ticket: Mutex<Option<Ticket>>,
    #[cfg(target_os = "android")]
    failure: AtomicBool,
}

#[cfg(target_os = "android")]
pub(crate) fn take(app: &tauri::AppHandle, request_id: &str) -> Option<Ticket> {
    let state = app.try_state::<MobileBackgroundLockState>()?;
    let mut pending = state.ticket.lock().ok()?;
    if pending
        .as_ref()
        .is_none_or(|ticket| ticket.id != request_id)
    {
        return None;
    }
    pending.take()
}

#[cfg(target_os = "android")]
pub(crate) fn on_window_event(window: &tauri::Window<tauri::Wry>, event: &tauri::WindowEvent) {
    use tauri::{Emitter, WindowEvent};

    if window.label() != "main" {
        return;
    }
    match event {
        WindowEvent::Suspended => request(window.app_handle()),
        WindowEvent::Resumed => {
            let app = window.app_handle();
            let failed = app
                .try_state::<MobileBackgroundLockState>()
                .is_some_and(|state| state.failure.swap(false, Ordering::AcqRel));
            let _ = app.emit_to("main", "background-system-lock-resumed", ());
            if failed {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    crate::commands::vault_close::show_background_lock_failure(&app).await;
                });
            }
        }
        _ => {}
    }
}

#[cfg(not(target_os = "android"))]
pub(crate) fn on_window_event(_window: &tauri::Window<tauri::Wry>, _event: &tauri::WindowEvent) {}

#[cfg(target_os = "android")]
fn request(app: &tauri::AppHandle) {
    // Opening our own SAF picker pauses the Activity. It returns to the same
    // unlocked workspace, so that internal hand-off is not a background exit.
    if tauri_plugin_saf::picker_active() {
        return;
    }
    let Some(state) = app.try_state::<MobileBackgroundLockState>() else {
        return;
    };
    let wake = {
        let Ok(mut drain) = state.drain.lock() else {
            return;
        };
        drain.request()
    };
    if wake == Wake::Start {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            drain(app).await;
        });
    }
}

#[cfg(target_os = "android")]
async fn drain(app: tauri::AppHandle) {
    loop {
        attempt(&app).await;
        let Some(state) = app.try_state::<MobileBackgroundLockState>() else {
            return;
        };
        let again = state
            .drain
            .lock()
            .ok()
            .is_some_and(|mut drain| drain.next_after_attempt());
        if !again {
            return;
        }
    }
}

#[cfg(target_os = "android")]
async fn attempt(app: &tauri::AppHandle) {
    if tauri_plugin_saf::picker_active() {
        return;
    }
    let (id, origins) = {
        let Some(vaults) = app.try_state::<VaultSessions>() else {
            return;
        };
        if vaults.is_closing() {
            return;
        }
        let Some(active_state) = app.try_state::<Mutex<VaultSession>>() else {
            return;
        };
        let Ok(active) = active_state.try_lock() else {
            return;
        };
        // The Windows helper avoids blocking its message thread; this async task
        // can wait for the registry lock before capturing the workspace identity.
        let Ok(origins) = vaults.workspace_lock_origins(&active) else {
            return;
        };
        if origins.is_empty() {
            return;
        }
        let state = app.state::<MobileBackgroundLockState>();
        let id = uuid::Uuid::new_v4().to_string();
        let Ok(mut pending) = state.ticket.try_lock() else {
            return;
        };
        *pending = Some(Ticket {
            id: id.clone(),
            origins: origins.clone(),
        });
        (id, origins)
    };

    let closed_ids = origins
        .into_iter()
        .map(|(session_id, _)| session_id)
        .collect::<Vec<_>>();
    notify(app, &id, "closing", Vec::new());
    let outcome =
        crate::commands::vault_close::close_workspace_for_mobile_background(app, &id).await;
    let state = app.state::<MobileBackgroundLockState>();
    match outcome {
        Ok(()) => {
            state.failure.store(false, Ordering::Release);
            notify(app, &id, "closed", closed_ids);
        }
        Err(error) => {
            notify(app, &id, "retained", Vec::new());
            if !error.starts_with(crate::vault::close::CANCELLED)
                && !error.starts_with(crate::vault::close::BUSY)
            {
                state.failure.store(true, Ordering::Release);
            }
        }
    }
    if let Ok(mut pending) = state.ticket.lock() {
        if pending.as_ref().is_some_and(|ticket| ticket.id == id) {
            pending.take();
        }
    };
}

#[cfg(target_os = "android")]
fn notify(
    app: &tauri::AppHandle,
    request_id: &str,
    phase: &'static str,
    closed_session_ids: Vec<String>,
) {
    use tauri::Emitter;

    #[derive(Clone, serde::Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Notification {
        request_id: String,
        phase: &'static str,
        closed_session_ids: Vec<String>,
    }

    let _ = app.emit_to(
        "main",
        "background-system-lock",
        Notification {
            request_id: request_id.to_owned(),
            phase,
            closed_session_ids,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::{Drain, Wake};

    #[test]
    fn one_running_drain_coalesces_pause_notifications_into_one_follow_up() {
        let mut drain = Drain::default();
        assert_eq!(drain.request(), Wake::Start);
        assert_eq!(drain.request(), Wake::AlreadyRunning);
        assert_eq!(drain.request(), Wake::AlreadyRunning);
        assert!(drain.next_after_attempt());
        assert!(!drain.pending);
        assert!(drain.running);
        assert!(!drain.next_after_attempt());
        assert!(!drain.running);
        assert_eq!(drain.request(), Wake::Start);
    }
}
