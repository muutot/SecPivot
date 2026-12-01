//! Native idle clocks; no keys, pointer positions, window text or credentials.

#[cfg(desktop)]
mod application;
mod worker;

use crate::{
    config::ConfigStore,
    vault::{VaultSession, VaultSessions},
};
use std::sync::{atomic::AtomicBool, Arc, Condvar, Mutex};
use tauri::Manager;

#[derive(Clone, Copy)]
struct InputSample {
    stamp: u32,
    now_ms: u64,
}

#[cfg(target_os = "windows")]
fn clock_ms() -> u64 {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetTickCount64() -> u64;
    }
    unsafe { GetTickCount64() }
}

#[cfg(not(target_os = "windows"))]
fn clock_ms() -> u64 {
    static ORIGIN: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    ORIGIN
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_millis()
        .min(u128::from(u64::MAX)) as u64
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
    let mut info = LastInputInfo {
        size: std::mem::size_of::<LastInputInfo>() as u32,
        time: 0,
    };
    // Session-specific dwTime can move backwards, including SendInput. Compare
    // only for change; the deadline uses our independent 64-bit clock.
    if unsafe { GetLastInputInfo(&mut info) } == 0 {
        return None;
    }
    Some(InputSample {
        stamp: info.time,
        now_ms: clock_ms(),
    })
}

#[cfg(not(target_os = "windows"))]
fn input_sample() -> Option<InputSample> {
    None
}

#[cfg(desktop)]
struct Watch {
    seconds: u32,
    origins: Vec<(String, uuid::Uuid)>,
    stamp: u32,
    changed_at_ms: u64,
}

#[derive(Clone, Copy)]
enum TicketKind {
    Global {
        stamp: u32,
    },
    #[cfg(desktop)]
    Application {
        activity: uuid::Uuid,
    },
}

pub(crate) struct Ticket {
    id: String,
    seconds: u32,
    origins: Vec<(String, uuid::Uuid)>,
    kind: TicketKind,
    expires_ms: u64,
}

#[derive(Default)]
pub(crate) struct IdleLockState {
    pending: Mutex<Pending>,
    #[cfg(desktop)]
    activity_lease: Mutex<Option<application::Lease>>,
    control: Arc<WorkerControl>,
}
#[derive(Default)]
struct WorkerControl {
    started: AtomicBool,
    stopped: Mutex<bool>,
    wake: Condvar,
}

#[derive(Default)]
struct Pending {
    #[cfg(desktop)]
    watch: Option<Watch>,
    #[cfg(desktop)]
    application: Option<application::Watch>,
    ticket: Option<Ticket>,
    #[cfg(desktop)]
    running: bool,
}

#[cfg(desktop)]
pub(crate) use application::*;
pub(crate) use worker::{install, stop};

fn worker_started(app: &tauri::AppHandle) -> bool {
    use std::sync::atomic::Ordering;
    app.try_state::<IdleLockState>()
        .is_some_and(|state| state.control.started.load(Ordering::Acquire))
}

#[tauri::command]
pub(crate) fn global_idle_lock_supported(window: tauri::WebviewWindow) -> bool {
    window.label() == "main" && worker_started(window.app_handle()) && input_sample().is_some()
}

#[cfg(desktop)]
fn poll(app: &tauri::AppHandle) -> Result<Option<String>, String> {
    let config = app.state::<ConfigStore>();
    let seconds = config.idle_lock_preferences()?.0;
    let app_seconds = config.application_idle_seconds()?;
    let state = app.state::<IdleLockState>();
    if state
        .pending
        .lock()
        .map_err(|_| "IDLE_LOCK_UNAVAILABLE")?
        .running
    {
        return Ok(None);
    }
    if seconds == 0 && app_seconds == 0 {
        *state.pending.lock().map_err(|_| "IDLE_LOCK_UNAVAILABLE")? = Pending::default();
        return Ok(None);
    }
    let now_ms = clock_ms();
    let vaults = app.state::<VaultSessions>();
    let active = app.state::<Mutex<VaultSession>>();
    let Ok(active) = active.try_lock() else {
        return Ok(None);
    };
    if vaults.is_closing() {
        return Ok(None);
    }
    let origins = vaults.workspace_lock_origins(&active)?;
    let mut pending = state.pending.lock().map_err(|_| "IDLE_LOCK_UNAVAILABLE")?;
    if origins.is_empty() {
        *pending = Pending::default();
        return Ok(None);
    }
    let app_due = application::prepare(&mut pending, app_seconds, &origins, now_ms);
    let mut global_due = None;
    if let Some(sample) = (seconds != 0).then(input_sample).flatten() {
        let changed = pending.watch.as_ref().is_none_or(|watch| {
            watch.seconds != seconds
                || watch.origins != origins
                || watch.stamp != sample.stamp
                || sample.now_ms < watch.changed_at_ms
        });
        if changed {
            pending.watch = Some(Watch {
                seconds,
                origins: origins.clone(),
                stamp: sample.stamp,
                changed_at_ms: sample.now_ms,
            });
        } else if let Some(watch) = &pending.watch {
            if sample.now_ms.saturating_sub(watch.changed_at_ms) >= u64::from(seconds) * 1000 {
                global_due = Some((
                    seconds,
                    TicketKind::Global {
                        stamp: sample.stamp,
                    },
                ));
            }
        }
    } else {
        pending.watch = None;
    }
    // Application expiry cannot be pardoned by fresh input in another app.
    let Some((seconds, kind)) = app_due.or(global_due) else {
        pending.ticket = None;
        return Ok(None);
    };
    let ticket = Ticket {
        id: uuid::Uuid::new_v4().to_string(),
        seconds,
        origins,
        kind,
        expires_ms: now_ms.saturating_add(2500),
    };
    let id = ticket.id.clone();
    pending.ticket = Some(ticket);
    Ok(Some(id))
}

pub(crate) fn take(app: &tauri::AppHandle, id: &str) -> Option<Ticket> {
    let state = app.try_state::<IdleLockState>()?;
    let mut pending = state.pending.lock().ok()?;
    if pending.ticket.as_ref().is_none_or(|ticket| ticket.id != id) {
        return None;
    }
    pending.ticket.take()
}

impl Ticket {
    pub(crate) fn ready(&self, app: &tauri::AppHandle) -> bool {
        #[cfg(not(desktop))]
        let _ = app;
        if clock_ms() > self.expires_ms {
            return false;
        }
        match self.kind {
            TicketKind::Global { stamp } => {
                input_sample().is_some_and(|sample| sample.stamp == stamp)
            }
            #[cfg(desktop)]
            TicketKind::Application { activity } => {
                app.try_state::<IdleLockState>().is_some_and(|state| {
                    state.pending.lock().is_ok_and(|pending| {
                        pending
                            .application
                            .as_ref()
                            .is_some_and(|watch| watch.activity == activity)
                    })
                })
            }
        }
    }
    pub(crate) fn current(
        &self,
        app: &tauri::AppHandle,
        vaults: &VaultSessions,
        active: &VaultSession,
    ) -> bool {
        let config = app.state::<ConfigStore>();
        let seconds = match self.kind {
            TicketKind::Global { .. } => config.idle_lock_preferences().map(|policy| policy.0),
            #[cfg(desktop)]
            TicketKind::Application { .. } => config.application_idle_seconds(),
        };
        seconds.is_ok_and(|seconds| seconds != 0 && seconds == self.seconds)
            && vaults
                .workspace_lock_origins(active)
                .is_ok_and(|origins| !origins.is_empty() && origins == self.origins)
    }
}
