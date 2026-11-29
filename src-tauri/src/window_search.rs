//! Optional search focus after actual restore/untray transitions. Tickets are
//! metadata only, short-lived and bound to the continuous active vault lifetime.
use crate::config::{ConfigStore, GeneralSettings};
use crate::vault::{SessionEndSignal, VaultSession, VaultSessions};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager};

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum FocusReason {
    Restore,
    Untray,
}
impl FocusReason {
    fn enabled(self, settings: &GeneralSettings) -> bool {
        match self {
            Self::Restore => settings.focus_quick_find_on_restore,
            Self::Untray => settings.focus_quick_find_on_untray,
        }
    }
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FocusRequest {
    pub request_id: String,
    pub session_id: String,
    pub reason: FocusReason,
}
struct Ticket {
    request: FocusRequest,
    source: Arc<SessionEndSignal>,
    deadline: Instant,
}
struct OpenTicket {
    id: String,
    session_id: String,
    source: Arc<SessionEndSignal>,
    deadline: Instant,
}

#[derive(Default)]
pub(crate) struct WindowSearchState {
    minimized: Mutex<bool>,
    pending: Mutex<Option<Ticket>>,
    open: Mutex<Option<OpenTicket>>,
}

impl WindowSearchState {
    pub(crate) fn observe_minimized(&self, minimized: bool) -> bool {
        let Ok(mut previous) = self.minimized.lock() else {
            return false;
        };
        let restored = *previous && !minimized;
        *previous = minimized;
        restored
    }

    pub(crate) fn untray(&self) {
        let _ = self.observe_minimized(false);
    }

    fn take(&self, request_id: &str, session_id: &str) -> Option<Ticket> {
        let mut pending = self.pending.lock().ok()?;
        if pending.as_ref().is_none_or(|ticket| {
            ticket.request.request_id != request_id || ticket.request.session_id != session_id
        }) {
            return None;
        }
        pending.take()
    }
}

#[tauri::command]
pub(crate) fn prepare_open_window_minimize(
    window: tauri::WebviewWindow,
    session_id: String,
) -> Option<String> {
    if window.label() != "main" {
        return None;
    }
    let app = window.app_handle();
    let config = app.try_state::<ConfigStore>()?;
    if !config.get().ok()?.general.minimize_after_opening_database {
        return None;
    }
    let active = app.try_state::<Mutex<VaultSession>>()?;
    let vaults = app.try_state::<VaultSessions>()?;
    let active = active.try_lock().ok()?;
    if !active.is_open()
        || vaults.is_closing()
        || vaults.active_id().as_deref() != Some(session_id.as_str())
    {
        return None;
    }
    let ticket = OpenTicket {
        id: uuid::Uuid::new_v4().to_string(),
        session_id,
        source: vaults.watch_active_end(|| {}),
        deadline: Instant::now() + Duration::from_secs(2),
    };
    let id = ticket.id.clone();
    drop(active);
    *app.try_state::<WindowSearchState>()?.open.lock().ok()? = Some(ticket);
    Some(id)
}

#[tauri::command]
pub(crate) fn complete_open_window_minimize(
    window: tauri::WebviewWindow,
    token: String,
    session_id: String,
) -> bool {
    if window.label() != "main" {
        return false;
    }
    let app = window.app_handle();
    let Some(state) = app.try_state::<WindowSearchState>() else {
        return false;
    };
    let ticket = {
        let Ok(mut open) = state.open.lock() else {
            return false;
        };
        if open
            .as_ref()
            .is_none_or(|ticket| ticket.id != token || ticket.session_id != session_id)
        {
            return false;
        }
        let Some(ticket) = open.take() else {
            return false;
        };
        ticket
    };
    if ticket.deadline <= Instant::now()
        || !ticket.source.is_pending()
        || !window.is_focused().unwrap_or(false)
        || !window.is_visible().unwrap_or(false)
    {
        return false;
    }
    let Some(config) = app.try_state::<ConfigStore>() else {
        return false;
    };
    if !config
        .get()
        .is_ok_and(|config| config.general.minimize_after_opening_database)
    {
        return false;
    }
    let Some(active) = app.try_state::<Mutex<VaultSession>>() else {
        return false;
    };
    let Some(vaults) = app.try_state::<VaultSessions>() else {
        return false;
    };
    let Ok(active) = active.try_lock() else {
        return false;
    };
    if !active.is_open()
        || vaults.is_closing()
        || vaults.active_id().as_deref() != Some(session_id.as_str())
        || !ticket.source.is_pending()
    {
        return false;
    }
    // Keep the active lifetime admitted across this bounded native transition.
    // The window-event focus handler only try-locks the vault and cannot block.
    window.minimize().is_ok()
}

pub(crate) fn request(app: &tauri::AppHandle, reason: FocusReason) {
    let Some(state) = app.try_state::<WindowSearchState>() else {
        return;
    };
    let Some(config) = app.try_state::<ConfigStore>() else {
        return;
    };
    let Ok(config) = config.get() else {
        return;
    };
    if !reason.enabled(&config.general) {
        return;
    }
    let Some(active) = app.try_state::<Mutex<VaultSession>>() else {
        return;
    };
    let Some(vaults) = app.try_state::<VaultSessions>() else {
        return;
    };
    // Focus is optional; a busy vault never blocks the UI event thread.
    let Ok(active) = active.try_lock() else {
        return;
    };
    if !active.is_open() || vaults.is_closing() {
        return;
    }
    let Some(session_id) = vaults.active_id() else {
        return;
    };
    let request = FocusRequest {
        request_id: uuid::Uuid::new_v4().to_string(),
        session_id,
        reason,
    };
    let ticket = Ticket {
        request: request.clone(),
        source: vaults.watch_active_end(|| {}),
        deadline: Instant::now() + Duration::from_secs(2),
    };
    drop(active);
    let Ok(mut pending) = state.pending.lock() else {
        return;
    };
    *pending = Some(ticket);
    drop(pending);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.emit("window-search-focus", request);
    }
}

#[tauri::command]
pub(crate) fn consume_window_search_focus(
    window: tauri::WebviewWindow,
    request_id: String,
    session_id: String,
) -> bool {
    if window.label() != "main" {
        return false;
    }
    let app = window.app_handle();
    let Some(state) = app.try_state::<WindowSearchState>() else {
        return false;
    };
    let Some(ticket) = state.take(&request_id, &session_id) else {
        return false;
    };
    if ticket.deadline <= Instant::now()
        || !ticket.source.is_pending()
        || !window.is_visible().unwrap_or(false)
        || window.is_minimized().unwrap_or(true)
        || !window.is_focused().unwrap_or(false)
    {
        return false;
    }
    let Some(config) = app.try_state::<ConfigStore>() else {
        return false;
    };
    if !config
        .get()
        .is_ok_and(|config| ticket.request.reason.enabled(&config.general))
    {
        return false;
    }
    let Some(active) = app.try_state::<Mutex<VaultSession>>() else {
        return false;
    };
    let Some(vaults) = app.try_state::<VaultSessions>() else {
        return false;
    };
    let Ok(active) = active.try_lock() else {
        return false;
    };
    active.is_open()
        && !vaults.is_closing()
        && vaults.active_id().as_deref() == Some(session_id.as_str())
        && ticket.source.is_pending()
}
