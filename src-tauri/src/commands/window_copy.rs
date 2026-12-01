//! One nonsecret copy ticket. Clipboard generations, active lifetime and final
//! foreground checks guard automatic handoff; no clipboard or title is read.

use crate::{
    config::ConfigStore,
    vault::{SessionEndSignal, VaultSession, VaultSessions},
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, OnceLock,
};
use std::time::{Duration, Instant};
use tauri::Manager;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CopyWindowAction {
    DropToBack,
    Minimize,
}

pub(crate) fn current_action(app: &tauri::AppHandle) -> Option<CopyWindowAction> {
    let (drop_to_back, minimize) = app.state::<ConfigStore>().copy_window_preferences().ok()?;
    if minimize {
        Some(CopyWindowAction::Minimize)
    } else if drop_to_back {
        Some(CopyWindowAction::DropToBack)
    } else {
        None
    }
}

pub(crate) struct Ticket {
    token: String,
    session_id: String,
    lifetime: uuid::Uuid,
    revision: u64,
    signal: Arc<SessionEndSignal>,
    pub(crate) permit: CopyWindowPermit,
}

impl Ticket {
    pub(crate) fn origin_is_current(&self, vaults: &VaultSessions, active: &VaultSession) -> bool {
        self.signal.is_pending()
            && active.is_open()
            && active.copy_window_origin() == Some((self.lifetime, self.revision))
            && vaults.active_id().as_deref() == Some(self.session_id.as_str())
    }
    pub(crate) fn is_current(&self, vaults: &VaultSessions, active: &VaultSession) -> bool {
        self.is_current_using(vaults, active, super::clipboard::is_current_wipe_generation)
    }

    fn is_current_using(
        &self,
        vaults: &VaultSessions,
        active: &VaultSession,
        generation_current: impl FnOnce(u64) -> bool,
    ) -> bool {
        self.permit.is_valid()
            && generation_current(self.permit.generation)
            && self.origin_is_current(vaults, active)
    }
}

pub(crate) struct CopyWindowPermit {
    action: CopyWindowAction,
    generation: u64,
    deadline: Option<Instant>,
    valid: Arc<AtomicBool>,
}

impl CopyWindowPermit {
    fn is_valid(&self) -> bool {
        self.valid.load(Ordering::Acquire)
            && self
                .deadline
                .is_none_or(|deadline| Instant::now() < deadline)
    }

    /// Clipboard reservations cannot interleave with this bounded native
    /// window request. The guard never performs clipboard I/O.
    pub(crate) fn drop_window(self, window: &tauri::WebviewWindow) {
        let _ = super::clipboard::with_current_wipe_generation(self.generation, || {
            if !self.is_valid() || current_action(window.app_handle()) != Some(self.action) {
                return false;
            }
            match self.action {
                CopyWindowAction::DropToBack => {
                    crate::platform::focus::drop_main_to_back_if(window, || self.is_valid())
                        .unwrap_or(false)
                }
                CopyWindowAction::Minimize => {
                    window.label() == "main"
                        && self.is_valid()
                        && crate::system_lock::minimize_automatically(window).is_ok()
                }
            }
        });
    }
}

#[derive(Default)]
struct Pending {
    ticket: Option<Ticket>,
    // Retain cancellation identity after taking a ticket, including while a
    // native save prompt/close runs. This is one bool, never clipboard data.
    validity: Option<(u64, Arc<AtomicBool>)>,
}

#[derive(Default)]
pub(crate) struct CopyWindowActions(Mutex<Pending>);

impl CopyWindowActions {
    pub(crate) fn clear(&self) {
        if let Ok(mut pending) = self.0.lock() {
            if let Some((_, valid)) = pending.validity.take() {
                valid.store(false, Ordering::Release);
            }
            pending.ticket = None;
        }
    }

    fn generation(&self) -> Option<u64> {
        self.0
            .lock()
            .ok()?
            .validity
            .as_ref()
            .map(|(generation, _)| *generation)
    }

    fn clear_generation(&self, generation: u64) {
        if let Ok(mut pending) = self.0.lock() {
            if pending
                .validity
                .as_ref()
                .is_some_and(|(current, _)| *current == generation)
            {
                if let Some((_, valid)) = pending.validity.take() {
                    valid.store(false, Ordering::Release);
                }
                pending.ticket = None;
            }
        }
    }

    /// Caller holds the active mutex and clipboard generation guard.
    fn record(
        &self,
        origin: super::clipboard::CopyWindowOrigin,
        generation: u64,
        seconds: u64,
        vaults: &VaultSessions,
        active: &VaultSession,
        action: CopyWindowAction,
    ) -> Option<String> {
        if origin.token.is_empty()
            || origin.token.len() > 128
            || origin.session_id.len() > 128
            || !active.is_open()
            || vaults.active_id().as_deref() != Some(origin.session_id.as_str())
        {
            return None;
        }
        let deadline = if seconds == 0 {
            None
        } else {
            let deadline = Instant::now().checked_add(Duration::from_secs(seconds))?;
            Some(deadline)
        };
        let valid = Arc::new(AtomicBool::new(true));
        let (lifetime, revision) = active.copy_window_origin()?;
        let token = origin.token.clone();
        let ticket = Ticket {
            token: origin.token,
            session_id: origin.session_id,
            lifetime,
            revision,
            signal: vaults.watch_active_end(|| {}),
            permit: CopyWindowPermit {
                action,
                generation,
                deadline,
                valid: Arc::clone(&valid),
            },
        };
        if let Ok(mut pending) = self.0.lock() {
            if let Some((_, previous)) = pending.validity.take() {
                previous.store(false, Ordering::Release);
            }
            pending.ticket = Some(ticket);
            pending.validity = Some((generation, valid));
            return Some(token);
        }
        None
    }

    /// Origin validation happens before close consumes the active lifetime.
    /// No metadata mutex lives across a window request or vault close.
    pub(crate) fn take(
        &self,
        token: &str,
        vaults: &VaultSessions,
        active: &VaultSession,
    ) -> Option<Ticket> {
        let mut pending = self.0.lock().ok()?;
        if pending.ticket.as_ref()?.token != token {
            return None;
        }
        let ticket = pending.ticket.take()?;
        drop(pending);
        if !ticket.is_current(vaults, active) {
            ticket.permit.valid.store(false, Ordering::Release);
            return None;
        }
        Some(ticket)
    }
}

pub(crate) fn actions() -> &'static CopyWindowActions {
    static ACTIONS: OnceLock<CopyWindowActions> = OnceLock::new();
    ACTIONS.get_or_init(CopyWindowActions::default)
}

pub(crate) fn clear_generation(generation: u64) {
    let _ = super::clipboard::with_current_wipe_generation(generation, || {
        actions().clear();
        true
    });
}

pub(crate) fn conditional_clear_generation() -> Option<u64> {
    actions().generation()
}
pub(crate) fn conditional_cleared(generation: Option<u64>) {
    if let Some(generation) = generation {
        actions().clear_generation(generation);
    }
}

pub(crate) fn record_copy(
    app: &tauri::AppHandle,
    window: &tauri::WebviewWindow,
    origin: Option<super::clipboard::CopyWindowOrigin>,
    generation: u64,
    seconds: u64,
) -> Option<String> {
    if !cfg!(target_os = "windows") || window.label() != "main" {
        return None;
    }
    let origin = origin?;
    let action = current_action(app)?;
    let vaults = app.state::<VaultSessions>();
    let session = app.state::<Mutex<VaultSession>>();
    let active = session.lock().ok()?;
    // Echo a supported request even when its origin is refused. Lock consumers
    // must attempt native admission and cancel, never fall back to an unbound
    // ordinary workspace close because a ticket was not installed.
    let token = origin.token.clone();
    let _ = super::clipboard::with_current_wipe_generation(generation, || {
        let _ = actions().record(origin, generation, seconds, &vaults, &active, action);
        true
    });
    Some(token)
}

/// A new vault opened while close returned must never inherit the old action.
pub(crate) fn finish_locked(window: &tauri::WebviewWindow, permit: CopyWindowPermit) {
    let app = window.app_handle();
    let session = app.state::<Mutex<VaultSession>>();
    let Ok(active) = session.lock() else {
        return;
    };
    if active.is_open()
        || !app
            .state::<VaultSessions>()
            .close_session_ids()
            .is_ok_and(|ids| ids.is_empty())
        || current_action(app) != Some(permit.action)
    {
        return;
    }
    permit.drop_window(window);
}

#[tauri::command]
pub(crate) fn copy_window_action_supported() -> bool {
    cfg!(target_os = "windows")
}

#[tauri::command]
pub(crate) fn finish_copy_window_action(
    window: tauri::WebviewWindow,
    token: String,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("WINDOW_ACTION_UNAVAILABLE".into());
    }
    let app = window.app_handle();
    let Some(action) = current_action(app) else {
        return Ok(());
    };
    let vaults = app.state::<VaultSessions>();
    let session = app.state::<Mutex<VaultSession>>();
    let active = session.lock().map_err(|_| "WINDOW_ACTION_UNAVAILABLE")?;
    if let Some(ticket) = actions().take(&token, &vaults, &active) {
        if ticket.permit.action == action {
            ticket.permit.drop_window(&window);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
