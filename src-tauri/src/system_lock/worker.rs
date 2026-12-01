//! One native system-event attempt owns its full prompt/save/close lifetime.
//! WndProc admission captures only nonsecret IDs, lifetimes and policy bits.
use super::{SystemLockState, Ticket, WINDOW_MINIMIZE};
use crate::{
    config::ConfigStore,
    vault::{VaultSession, VaultSessions},
};
use std::sync::{atomic::Ordering, Mutex};
use std::time::Instant;
use tauri::{Emitter, Manager};

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Notification {
    request_id: String,
    phase: &'static str,
    closed_session_ids: Vec<String>,
}

struct Reservation {
    app: tauri::AppHandle,
    handed_off: bool,
}
impl Drop for Reservation {
    fn drop(&mut self) {
        if !self.handed_off {
            self.app
                .state::<SystemLockState>()
                .queued
                .store(false, Ordering::Release);
        }
    }
}

pub(super) fn dispatch(app: &tauri::AppHandle, reasons: u8) {
    let Some(state) = app.try_state::<SystemLockState>() else {
        return;
    };
    let reasons = reasons & state.supported.load(Ordering::Acquire);
    if reasons == 0
        || crate::commands::vault_close::DialogActivity::is_active()
        || reasons == WINDOW_MINIMIZE && super::window_state_auto_blocked()
        || state.queued.swap(true, Ordering::AcqRel)
    {
        return;
    }
    let mut reservation = Reservation {
        app: app.clone(),
        handed_off: false,
    };
    let attempt = (|| {
        let enabled = app
            .try_state::<ConfigStore>()?
            .try_system_lock_preferences()?
            & reasons;
        if enabled == 0 {
            return None;
        }
        let vaults = app.try_state::<VaultSessions>()?;
        if vaults.is_closing() {
            return None;
        }
        let active_state = app.try_state::<Mutex<VaultSession>>()?;
        let active = active_state.try_lock().ok()?;
        let origins = vaults.try_workspace_lock_origins(&active)?;
        if origins.is_empty() {
            return None;
        }
        let closed_ids = origins.iter().map(|(id, _)| id.clone()).collect();
        let id = uuid::Uuid::new_v4().to_string();
        let mut pending = state.ticket.try_lock().ok()?;
        *pending = Some(Ticket {
            id: id.clone(),
            reasons: enabled,
            origins,
            created_at: Instant::now(),
        });
        Some(Attempt {
            app: app.clone(),
            id,
            closed_ids,
            finished: false,
        })
    })();
    if let Some(attempt) = attempt {
        reservation.handed_off = true;
        // No WebView emit or config/vault wait occurs on the message thread.
        tauri::async_runtime::spawn(async move {
            attempt.run().await;
        });
    }
}

struct Attempt {
    app: tauri::AppHandle,
    id: String,
    closed_ids: Vec<String>,
    finished: bool,
}
impl Attempt {
    fn notify(&self, phase: &'static str, closed_session_ids: Vec<String>) {
        let _ = self.app.emit_to(
            "main",
            "background-system-lock",
            Notification {
                request_id: self.id.clone(),
                phase,
                closed_session_ids,
            },
        );
    }
    async fn run(mut self) {
        self.notify("closing", Vec::new());
        match self.close().await {
            Ok(()) => self.notify("closed", self.closed_ids.clone()),
            Err(error) => {
                self.notify("retained", Vec::new());
                if !error.starts_with(crate::vault::close::CANCELLED)
                    && !error.starts_with(crate::vault::close::BUSY)
                {
                    crate::commands::vault_close::show_background_lock_failure(&self.app).await;
                }
            }
        }
        self.finished = true;
    }
    async fn close(&self) -> Result<(), String> {
        let keep_rpc = self
            .app
            .state::<ConfigStore>()
            .native_lock_preferences(false)?
            .1;
        let paths = {
            let active = self.app.state::<Mutex<VaultSession>>();
            let active = active.try_lock().map_err(|_| crate::vault::close::BUSY)?;
            self.app
                .state::<VaultSessions>()
                .list(&active)
                .into_iter()
                .filter(|tab| self.closed_ids.contains(&tab.session_id))
                .map(|tab| tab.path)
                .collect::<Vec<_>>()
        };
        crate::commands::vault_close::close_workspace_for_system_native(
            &self.app, &self.id, keep_rpc,
        )
        .await?;
        crate::commands::vault_close::finish_background_lock(&self.app, &paths, false);
        Ok(())
    }
}
impl Drop for Attempt {
    fn drop(&mut self) {
        if !self.finished {
            self.notify("retained", Vec::new());
        }
        if let Some(state) = self.app.try_state::<SystemLockState>() {
            if let Ok(mut pending) = state.ticket.lock() {
                if pending.as_ref().is_some_and(|ticket| ticket.id == self.id) {
                    pending.take();
                }
            }
            state.queued.store(false, Ordering::Release);
        }
    }
}
