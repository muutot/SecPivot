//! Bound Auto-Type window transitions and bounded focus-lock leases.
//! Records contain window/session identities only; never entry values.
use super::AutotypeError;
use crate::platform::focus::EntryMenuFocus;
use crate::vault::{SessionEndSignal, VaultSession, VaultSessions};
use std::collections::HashMap;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc, Mutex, OnceLock,
};
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager};

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
const LEASE_LIMIT: usize = 32;
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
const LEASE_DURATION: Duration = Duration::from_secs(120);
type LiveProbe = Arc<dyn Fn() -> bool + Send + Sync>;
static TOPMOST_REVISION: AtomicU64 = AtomicU64::new(0);
fn topmost_gate() -> &'static Mutex<()> {
    static GATE: OnceLock<Mutex<()>> = OnceLock::new();
    GATE.get_or_init(|| Mutex::new(()))
}
/// Explicit changes and guard restoration serialize their actual OS writes,
/// so a newer user preference cannot be overwritten after a revision check.
pub(crate) fn set_topmost(app: &tauri::AppHandle, on_top: bool) -> Result<(), String> {
    let _gate = topmost_gate()
        .lock()
        .map_err(|_| "AUTOTYPE_WINDOW_UNAVAILABLE")?;
    TOPMOST_REVISION.fetch_add(1, Ordering::AcqRel);
    if let Some(main) = app.get_webview_window("main") {
        main.set_always_on_top(on_top)
            .map_err(|_| "AUTOTYPE_WINDOW_UNAVAILABLE")?;
    }
    Ok(())
}
pub(crate) fn supported() -> bool {
    cfg!(target_os = "windows")
}
fn unavailable() -> AutotypeError {
    AutotypeError::Policy("AUTOTYPE_WINDOW_UNAVAILABLE".into())
}

#[derive(Clone)]
pub(super) struct Context {
    active_id: String,
    active_origin: (uuid::Uuid, u64),
    signal: Arc<SessionEndSignal>,
}
impl Context {
    /// Preparation may consume HOTP in the captured active lifetime. Adopt
    /// that command's resulting revision without changing its tab/end signal.
    pub(super) fn bind_source(&mut self, source: (uuid::Uuid, u64)) {
        if self.active_origin.0 == source.0 {
            self.active_origin = source;
        }
    }
    pub(super) fn capture(app: &tauri::AppHandle) -> Result<Self, AutotypeError> {
        let session = app.state::<Mutex<VaultSession>>();
        let active = session.lock().map_err(|_| unavailable())?;
        let vaults = app.state::<VaultSessions>();
        if !active.is_open() || vaults.is_closing() {
            return Err(unavailable());
        }
        Ok(Self {
            active_id: vaults.active_id().ok_or_else(unavailable)?,
            active_origin: active.autotype_origin(),
            signal: vaults.watch_active_end(|| {}),
        })
    }
    pub(super) fn current(&self, app: &tauri::AppHandle, source: (uuid::Uuid, u64)) -> bool {
        if !self.signal.is_pending() {
            return false;
        }
        let session = app.state::<Mutex<VaultSession>>();
        let Ok(active) = session.lock() else {
            return false;
        };
        let vaults = app.state::<VaultSessions>();
        !vaults.is_closing()
            && active.is_open()
            && self.signal.is_pending()
            && vaults.active_id().as_deref() == Some(self.active_id.as_str())
            && active.autotype_origin() == self.active_origin
            && vaults.autotype_origin_current(&active, source)
    }
}

#[derive(Clone)]
struct Record {
    app: tauri::AppHandle,
    source: (uuid::Uuid, u64),
    context: Context,
    focus: EntryMenuFocus,
    until: Instant,
    live: LiveProbe,
}
fn records() -> &'static Mutex<HashMap<uuid::Uuid, Record>> {
    static RECORDS: OnceLock<Mutex<HashMap<uuid::Uuid, Record>>> = OnceLock::new();
    RECORDS.get_or_init(|| Mutex::new(HashMap::new()))
}
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FocusLease {
    id: String,
    remaining_ms: u64,
}
#[derive(Clone, serde::Serialize)]
struct Activity {
    id: String,
    active: bool,
}
fn emit(app: &tauri::AppHandle, id: uuid::Uuid, active: bool) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.emit(
            "autotype-focus-lease",
            Activity {
                id: id.to_string(),
                active,
            },
        );
    }
}
pub(crate) fn cancel_all() {
    let removed = records()
        .lock()
        .map(|mut records| records.drain().collect::<Vec<_>>())
        .unwrap_or_default();
    for (id, record) in removed {
        emit(&record.app, id, false);
    }
}
pub(crate) fn focus_lease(app: &tauri::AppHandle, session_id: &str) -> Option<FocusLease> {
    if !supported() {
        return None;
    }
    // Release the metadata mutex before acquiring a vault lock: close may cancel
    // under the active lock, and must never invert this order.
    let snapshot = records()
        .lock()
        .ok()?
        .iter()
        .map(|(id, r)| (*id, r.clone()))
        .collect::<Vec<_>>();
    let now = Instant::now();
    snapshot.into_iter().find_map(|(id, r)| {
        if r.context.active_id != session_id
            || now >= r.until
            || !(r.live)()
            || !r.context.current(app, r.source)
            || !app.get_webview_window("main").is_some_and(|main| {
                crate::platform::focus::entry_menu_popup_foreground_allowed(&main, Some(&r.focus))
            })
        {
            return None;
        }
        Some(FocusLease {
            id: id.to_string(),
            remaining_ms: r
                .until
                .saturating_duration_since(now)
                .as_millis()
                .min(120_000) as u64,
        })
    })
}

/// Clear topmost for previous-window handoff and restore the latest saved
/// intent only if no newer explicit window preference replaced this operation.
pub(crate) struct TopmostGuard {
    main: tauri::WebviewWindow,
    revision: u64,
    restore: bool,
}
impl TopmostGuard {
    #[cfg(target_os = "windows")]
    pub(crate) fn prepare(main: &tauri::WebviewWindow) -> Result<Self, AutotypeError> {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowLongW, GWL_EXSTYLE, WS_EX_TOPMOST,
        };
        let _gate = topmost_gate().lock().map_err(|_| unavailable())?;
        let handle = main.hwnd().map_err(|_| unavailable())?;
        let (_, configured) = main
            .app_handle()
            .state::<crate::config::ConfigStore>()
            .autotype_window_preferences()
            .map_err(AutotypeError::Policy)?;
        // SAFETY: the main-window opaque HWND is queried, never dereferenced.
        let topmost =
            unsafe { (GetWindowLongW(handle.0 as _, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST) != 0 };
        let revision = TOPMOST_REVISION
            .fetch_add(1, Ordering::AcqRel)
            .wrapping_add(1);
        let restore = configured || topmost;
        if restore {
            main.set_always_on_top(false).map_err(|_| unavailable())?;
        }
        Ok(Self {
            main: main.clone(),
            revision,
            restore,
        })
    }
}
impl Drop for TopmostGuard {
    fn drop(&mut self) {
        let Ok(_gate) = topmost_gate().lock() else {
            return;
        };
        if self.restore
            && TOPMOST_REVISION.load(Ordering::Acquire) == self.revision
            && self
                .main
                .app_handle()
                .state::<crate::config::ConfigStore>()
                .autotype_window_preferences()
                .is_ok_and(|(_, topmost)| topmost)
        {
            let _ = self.main.set_always_on_top(true);
        }
    }
}

pub(crate) struct ReplayWindow {
    app: tauri::AppHandle,
    focus: EntryMenuFocus,
    context: Option<Context>,
    source: Option<(uuid::Uuid, u64)>,
    live: LiveProbe,
    id: Option<uuid::Uuid>,
    _topmost: Option<TopmostGuard>,
}
impl ReplayWindow {
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub(super) fn prepare(
        main: &tauri::WebviewWindow,
        app: &tauri::AppHandle,
        source: Option<(uuid::Uuid, u64)>,
        context: Option<Context>,
        focus: EntryMenuFocus,
        live: LiveProbe,
        topmost: Option<TopmostGuard>,
    ) -> Result<Self, AutotypeError> {
        if main.label() != "main"
            || !live()
            || !crate::platform::focus::entry_menu_popup_foreground_allowed(main, Some(&focus))
        {
            return Err(unavailable());
        }
        if source.is_some() && context.is_none() {
            return Err(unavailable());
        }
        let id = if let (Some(source), Some(context)) = (source, context.as_ref()) {
            if !context.current(app, source) {
                return Err(unavailable());
            }
            let id = uuid::Uuid::new_v4();
            let record = Record {
                app: app.clone(),
                source,
                context: context.clone(),
                focus: focus.clone(),
                until: Instant::now() + LEASE_DURATION,
                live: Arc::clone(&live),
            };
            let mut pending = records().lock().map_err(|_| unavailable())?;
            pending.retain(|_, record| Instant::now() < record.until && (record.live)());
            if pending.len() >= LEASE_LIMIT {
                return Err(unavailable());
            }
            pending.insert(id, record);
            drop(pending);
            Some(id)
        } else {
            None
        };
        let window = Self {
            app: app.clone(),
            focus,
            context,
            source,
            live,
            id,
            _topmost: topmost,
        };
        if !window.context_current()
            || !crate::platform::focus::entry_menu_popup_foreground_allowed(
                main,
                Some(&window.focus),
            )
        {
            return Err(unavailable());
        }
        if let Some(id) = window.id {
            emit(app, id, true);
        }
        Ok(window)
    }
    pub(crate) fn context_current(&self) -> bool {
        (self.live)()
            && match (&self.context, self.source) {
                (Some(context), Some(source)) => context.current(&self.app, source),
                _ => !self.app.state::<VaultSessions>().is_closing(),
            }
    }
    pub(crate) fn destination_current(&self) -> bool {
        self.focus.is_current()
    }
    pub(crate) fn finish(&self) {
        if self.source.is_none() || !self.context_current() || !self.destination_current() {
            return;
        }
        let Ok((minimize, _)) = self
            .app
            .state::<crate::config::ConfigStore>()
            .autotype_window_preferences()
        else {
            return;
        };
        if minimize && self.context_current() && self.destination_current() {
            if let Some(main) = self.app.get_webview_window("main") {
                let _ = crate::system_lock::minimize_automatically(&main);
            }
        }
    }
}
impl Drop for ReplayWindow {
    fn drop(&mut self) {
        if let Some(id) = self.id {
            let removed = records()
                .lock()
                .is_ok_and(|mut pending| pending.remove(&id).is_some());
            if removed {
                emit(&self.app, id, false);
            }
        }
    }
}
