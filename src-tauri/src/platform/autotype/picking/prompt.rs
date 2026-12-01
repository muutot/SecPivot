//! One bounded main-window character-selection capability. Workers wait; the
//! WebView/UI thread never waits for a selection or holds a vault lock.

use super::{AutotypeError, PickSpec, MAX_CHARACTERS};
use crate::{
    config::ConfigStore,
    platform::focus::{self, EntryMenuFocus},
    vault::{VaultSession, VaultSessions},
};
use std::{
    sync::{mpsc, Mutex, OnceLock},
    time::{Duration, Instant},
};
use tauri::{Emitter, Manager};
use zeroize::{Zeroize, Zeroizing};

const LIFETIME: Duration = Duration::from_secs(120);

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Request {
    pub(crate) id: String,
    pub(crate) length: usize,
    pub(crate) count: usize,
    pub(crate) hidden: bool,
    pub(crate) remaining_ms: u64,
    pub(crate) kind: RequestKind,
}

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum RequestKind {
    Characters,
    PasswordReference,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Preview {
    pub(crate) selected: Option<String>,
    pub(crate) source: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FocusLease {
    pub(crate) id: String,
    pub(crate) remaining_ms: u64,
}

enum Decision {
    Selected(Vec<usize>),
    Cancelled,
}
struct Pending {
    request: Request,
    origin: (uuid::Uuid, u64),
    focus: EntryMenuFocus,
    deadline: Instant,
    source: Zeroizing<Vec<u16>>,
    sender: Option<mpsc::Sender<Decision>>,
    choosing: bool,
}
#[derive(Default)]
struct Board {
    pending: Option<Pending>,
}
fn board() -> &'static Mutex<Board> {
    static BOARD: OnceLock<Mutex<Board>> = OnceLock::new();
    BOARD.get_or_init(|| Mutex::new(Board::default()))
}
fn error() -> String {
    "AUTOTYPE_CHARACTER_SELECTION_STALE".into()
}
fn selection_error() -> AutotypeError {
    AutotypeError::Policy(error())
}

pub(crate) fn supported() -> bool {
    cfg!(target_os = "windows")
}

fn clear(app: &tauri::AppHandle, id: Option<&str>) {
    let Ok(mut board) = board().lock() else {
        return;
    };
    if board
        .pending
        .as_ref()
        .is_none_or(|pending| id.is_some_and(|id| pending.request.id != id))
    {
        return;
    }
    let pending = board.pending.take().expect("checked pending");
    if let Some(sender) = pending.sender.as_ref() {
        let _ = sender.send(Decision::Cancelled);
    }
    let closed = pending.request.id.clone();
    drop(pending);
    drop(board);
    let _ = app.emit_to("main", "char-picker-close", closed);
}

/// Acquire active/registry locks before the pending capability. A first
/// metadata-only board read is released before acquiring either session lock.
fn with_pending<T>(
    app: &tauri::AppHandle,
    expected: Option<&str>,
    operation: impl FnOnce(&mut Pending) -> Result<T, String>,
) -> Result<Option<T>, String> {
    let (id, origin) = {
        let board = board().lock().map_err(|_| error())?;
        let Some(pending) = board.pending.as_ref() else {
            return Ok(None);
        };
        if expected.is_some_and(|id| id != pending.request.id) {
            return Ok(None);
        }
        (pending.request.id.clone(), pending.origin)
    };
    let active = app.state::<Mutex<VaultSession>>();
    let active = active.lock().map_err(|_| error())?;
    if !app
        .state::<VaultSessions>()
        .autotype_origin_current(&active, origin)
    {
        return Ok(None);
    }
    let Some(main) = app.get_webview_window("main") else {
        return Ok(None);
    };
    let mut board = board().lock().map_err(|_| error())?;
    let Some(pending) = board.pending.as_mut() else {
        return Ok(None);
    };
    if pending.request.id != id
        || pending.origin != origin
        || pending.deadline <= Instant::now()
        || !focus::entry_menu_popup_foreground_allowed(&main, Some(&pending.focus))
    {
        return Ok(None);
    }
    operation(pending).map(Some)
}

pub(crate) fn current(app: &tauri::AppHandle) -> Result<Option<Request>, String> {
    Ok(with_pending(app, None, |pending| {
        if !pending.choosing {
            return Ok(None);
        }
        let mut request = pending.request.clone();
        request.remaining_ms = pending
            .deadline
            .saturating_duration_since(Instant::now())
            .as_millis()
            .min(120_000) as u64;
        // The polling/event shape never includes source or selected text.
        Ok(Some(request))
    })?
    .flatten())
}

pub(crate) fn focus_lease(app: &tauri::AppHandle) -> Result<Option<FocusLease>, String> {
    with_pending(app, None, |pending| {
        Ok(FocusLease {
            id: pending.request.id.clone(),
            remaining_ms: pending
                .deadline
                .saturating_duration_since(Instant::now())
                .as_millis()
                .min(120_000) as u64,
        })
    })
}

pub(crate) fn reply(
    app: &tauri::AppHandle,
    id: &str,
    indices: Vec<usize>,
    hidden: bool,
    accept: bool,
) -> Result<Preview, String> {
    if indices.len() > MAX_CHARACTERS {
        return Err(error());
    }
    let (_, reveal_source) = app.state::<ConfigStore>().char_picker_preferences()?;
    with_pending(app, Some(id), |pending| {
        // A password-reference confirmation accepts only an explicit approval;
        // it has no source or selectable positions and never offers a preview.
        if pending.request.kind == RequestKind::PasswordReference
            && (!accept || !indices.is_empty() || !hidden)
        {
            return Err(error());
        }
        if !pending.choosing
            || pending.sender.is_none()
            || (pending.request.count > 0 && indices.len() > pending.request.count)
            || indices
                .iter()
                .any(|&index| pending.source.get(index).is_none_or(|unit| *unit == 0))
        {
            return Err(error());
        }
        let selected = Zeroizing::new(
            indices
                .iter()
                .map(|&index| pending.source[index])
                .collect::<Vec<_>>(),
        );
        if accept {
            if pending.request.count > 0 && indices.len() != pending.request.count {
                return Err(error());
            }
            // Validate before accepting; the worker independently reconstructs
            // the result from its own source and never trusts renderer text.
            let text = Zeroizing::new(String::from_utf16(&selected).map_err(|_| error())?);
            drop(text);
            pending
                .sender
                .take()
                .ok_or_else(error)?
                .send(Decision::Selected(indices))
                .map_err(|_| error())?;
            pending.choosing = false;
            pending.source.zeroize();
            pending.source.clear();
            let _ = app.emit_to("main", "char-picker-close", &pending.request.id);
            return Ok(Preview {
                selected: None,
                source: None,
            });
        }
        Ok(Preview {
            selected: (!hidden).then(|| String::from_utf16_lossy(&selected)),
            source: (!hidden && reveal_source).then(|| String::from_utf16_lossy(&pending.source)),
        })
    })?
    .ok_or_else(error)
}

pub(crate) fn cancel(app: &tauri::AppHandle, id: &str) {
    clear(app, Some(id));
}

/// Synchronous lock/cancel invalidation drops the broker's source buffer.
/// Worker-owned plans are dropped when their admitted replay observes cancel.
pub(crate) fn cancel_pending() {
    let Ok(mut board) = board().lock() else {
        return;
    };
    if let Some(pending) = board.pending.take() {
        if let Some(sender) = pending.sender.as_ref() {
            let _ = sender.send(Decision::Cancelled);
        }
    }
}

/// A single pipeline owns every prompt and its bounded native focus lease.
/// Repeated IDs are resolved by the pure plan before another prompt is opened.
pub(crate) struct PickerSession {
    app: tauri::AppHandle,
    origin: Option<(uuid::Uuid, u64)>,
    focus: Option<EntryMenuFocus>,
    deadline: Option<Instant>,
    id: Option<String>,
}
impl PickerSession {
    pub(crate) fn new(app: &tauri::AppHandle, origin: Option<(uuid::Uuid, u64)>) -> Self {
        Self {
            app: app.clone(),
            origin,
            focus: None,
            deadline: None,
            id: None,
        }
    }

    pub(crate) fn choose(
        &mut self,
        spec: &PickSpec,
        when_current: impl FnMut() -> bool,
    ) -> Result<Option<Vec<usize>>, AutotypeError> {
        self.choose_prompt(Some(spec), when_current)
    }

    pub(crate) fn confirm_password_reference(
        &mut self,
        when_current: impl FnMut() -> bool,
    ) -> Result<bool, AutotypeError> {
        self.choose_prompt(None, when_current)
            .map(|decision| decision.is_some())
    }

    fn choose_prompt(
        &mut self,
        spec: Option<&PickSpec>,
        mut when_current: impl FnMut() -> bool,
    ) -> Result<Option<Vec<usize>>, AutotypeError> {
        if !when_current() {
            return Ok(None);
        }
        if !supported() {
            return Err(AutotypeError::Policy(
                "AUTOTYPE_CHARACTER_SELECTION_UNSUPPORTED".into(),
            ));
        }
        let origin = self.origin.ok_or_else(selection_error)?;
        if self.focus.is_none() {
            self.focus = EntryMenuFocus::capture();
        }
        let focus = self.focus.as_ref().ok_or_else(selection_error)?.clone();
        let deadline = *self
            .deadline
            .get_or_insert_with(|| Instant::now() + LIFETIME);
        if deadline <= Instant::now() {
            return Ok(None);
        }
        let (default_hidden, _) = self
            .app
            .state::<ConfigStore>()
            .char_picker_preferences()
            .map_err(AutotypeError::Policy)?;
        let id = uuid::Uuid::new_v4().to_string();
        let request = Request {
            id: id.clone(),
            length: spec.map_or(0, |spec| spec.source.encode_utf16().count()),
            count: spec.map_or(0, |spec| spec.count),
            hidden: spec.map_or(true, |spec| spec.hidden.unwrap_or(default_hidden)),
            kind: if spec.is_some() {
                RequestKind::Characters
            } else {
                RequestKind::PasswordReference
            },
            remaining_ms: deadline
                .saturating_duration_since(Instant::now())
                .as_millis()
                .min(120_000) as u64,
        };
        let (sender, receiver) = mpsc::channel();
        {
            let mut board = board().lock().map_err(|_| selection_error())?;
            if board
                .pending
                .as_ref()
                .is_some_and(|pending| self.id.as_deref() != Some(pending.request.id.as_str()))
            {
                return Err(AutotypeError::Policy(
                    "AUTOTYPE_CHARACTER_SELECTION_BUSY".into(),
                ));
            }
            board.pending = Some(Pending {
                request: request.clone(),
                origin,
                focus,
                deadline,
                source: Zeroizing::new(
                    spec.map_or_else(Vec::new, |spec| spec.source.encode_utf16().collect()),
                ),
                sender: Some(sender),
                choosing: true,
            });
        }
        self.id = Some(id.clone());
        let app = self.app.clone();
        let show_id = id.clone();
        self.app
            .run_on_main_thread(move || {
                let ready = current(&app)
                    .ok()
                    .flatten()
                    .filter(|request| request.id == show_id);
                let Some(request) = ready else {
                    clear(&app, Some(&show_id));
                    return;
                };
                let Some(main) = app.get_webview_window("main") else {
                    clear(&app, Some(&show_id));
                    return;
                };
                if main.unminimize().is_err()
                    || main.show().is_err()
                    || main.set_focus().is_err()
                    || app
                        .emit_to("main", "char-picker-request", &request)
                        .is_err()
                {
                    clear(&app, Some(&show_id));
                }
            })
            .map_err(|_| selection_error())?;
        loop {
            if !when_current()
                || Instant::now() >= deadline
                || focus_lease(&self.app).ok().flatten().is_none()
            {
                return Ok(None);
            }
            match receiver.recv_timeout(Duration::from_millis(50)) {
                Ok(Decision::Selected(indices)) => return Ok(Some(indices)),
                Ok(Decision::Cancelled) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                    return Ok(None)
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }

    /// Restore exactly the previously captured external destination. A user
    /// selecting a third application revokes the capability instead of stealing
    /// focus back. No foreground input is sent before restoration succeeds.
    pub(crate) fn restore(&self, mut current: impl FnMut() -> bool) -> bool {
        let Some(id) = self.id.as_ref() else {
            return current();
        };
        let Some(focus) = self.focus.as_ref().cloned() else {
            return false;
        };
        if !current() {
            return false;
        }
        let (sender, receiver) = mpsc::channel();
        let app = self.app.clone();
        let id = id.clone();
        if self
            .app
            .run_on_main_thread(move || {
                let restored = focus_lease(&app)
                    .ok()
                    .flatten()
                    .is_some_and(|lease| lease.id == id)
                    && app
                        .get_webview_window("main")
                        .is_some_and(|main| focus.restore(&main));
                let _ = sender.send(restored);
            })
            .is_err()
        {
            return false;
        }
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if !current() || Instant::now() >= deadline {
                return false;
            }
            match receiver.recv_timeout(Duration::from_millis(50)) {
                Ok(restored) => return restored && current(),
                Err(mpsc::RecvTimeoutError::Disconnected) => return false,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }

    pub(crate) fn destination_current(&self) -> bool {
        let Some(id) = self.id.as_ref() else {
            return true;
        };
        self.deadline
            .is_some_and(|deadline| deadline > Instant::now())
            && self.focus.as_ref().is_some_and(EntryMenuFocus::is_current)
            && board().lock().is_ok_and(|board| {
                board
                    .pending
                    .as_ref()
                    .is_some_and(|pending| pending.request.id == *id)
            })
    }
}
impl Drop for PickerSession {
    fn drop(&mut self) {
        if let Some(id) = self.id.as_deref() {
            clear(&self.app, Some(id));
        }
    }
}
