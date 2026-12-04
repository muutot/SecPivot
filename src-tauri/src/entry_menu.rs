//! Native workspace entry menu. Its metadata-only actions are opaque, bounded,
//! single-use and tied to the originating database lifetime and revision.

use crate::{
    config::ConfigStore,
    vault::{
        self,
        entry_menu::{EntryMenuDatabase, EntryMenuGroup},
        VaultSession, VaultSessions,
    },
};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Mutex,
    },
    time::{Duration, Instant},
};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    Emitter, Manager,
};
use zeroize::{Zeroize, Zeroizing};

#[derive(Clone, Copy)]
enum Action {
    AutoType,
    Username,
    Password,
}

struct Target {
    session_id: String,
    origin: (uuid::Uuid, u64),
    uuid: String,
    action: Action,
}

struct Request<M = Menu<tauri::Wry>> {
    lease_id: uuid::Uuid,
    _menu: M,
    targets: HashMap<String, Target>,
    focus: Option<crate::platform::focus::EntryMenuFocus>,
    expires: Instant,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FocusPhase {
    Popup,
    Action,
}

#[derive(Clone)]
struct FocusActivity {
    id: uuid::Uuid,
    origins: Vec<(String, (uuid::Uuid, u64))>,
    focus: Option<crate::platform::focus::EntryMenuFocus>,
    phase: FocusPhase,
    expires: Instant,
}

impl FocusActivity {
    fn matches_release(
        &self,
        id: uuid::Uuid,
        phase: Option<FocusPhase>,
        expired_only: bool,
        now: Instant,
    ) -> bool {
        self.id == id
            && phase.is_none_or(|phase| self.phase == phase)
            && (!expired_only || self.expires <= now)
    }

    fn begin_action(&mut self, id: uuid::Uuid, now: Instant) -> bool {
        if self.id != id || self.expires <= now || self.phase != FocusPhase::Popup {
            return false;
        }
        self.phase = FocusPhase::Action;
        self.expires = now + Duration::from_secs(10);
        true
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FocusLease {
    id: String,
    remaining_ms: u64,
}

#[derive(Clone, serde::Serialize)]
struct FocusLeaseEvent {
    id: String,
    active: bool,
}

/// Unknown and previous-menu IDs must never consume the current request. Move
/// menu ownership out of the mutex before expiry or native handle destruction.
fn take_request<M>(slot: &mut Option<Request<M>>, id: &str) -> Option<Request<M>> {
    if slot.as_ref()?.targets.contains_key(id) {
        slot.take()
    } else {
        None
    }
}

#[derive(Default)]
pub(crate) struct EntryMenuState {
    request: Mutex<Option<Request>>,
    activity: Mutex<Option<FocusActivity>>,
    displaying: AtomicBool,
    epoch: AtomicU64,
}

struct ActivityPermit {
    app: tauri::AppHandle,
    id: uuid::Uuid,
    phase: FocusPhase,
}
impl Drop for ActivityPermit {
    fn drop(&mut self) {
        release_activity(&self.app, self.id, Some(self.phase), false);
    }
}

fn emit_activity(app: &tauri::AppHandle, id: uuid::Uuid, active: bool) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.emit(
            "entry-menu-focus-lease",
            FocusLeaseEvent {
                id: id.to_string(),
                active,
            },
        );
    }
}

/// Release only this activity. A cancelled/expired older popup cannot clear a
/// new request, and native menu ownership is dropped outside both mutexes.
fn release_activity(
    app: &tauri::AppHandle,
    id: uuid::Uuid,
    phase: Option<FocusPhase>,
    expired_only: bool,
) {
    let state = app.state::<EntryMenuState>();
    let released = {
        let Ok(mut request) = state.request.lock() else {
            return;
        };
        let Ok(mut activity) = state.activity.lock() else {
            return;
        };
        let Some(current) = activity.as_ref() else {
            return;
        };
        if !current.matches_release(id, phase, expired_only, Instant::now()) {
            return;
        }
        let popup = current.phase == FocusPhase::Popup;
        let previous = if request
            .as_ref()
            .is_some_and(|request| request.lease_id == id)
        {
            request.take()
        } else {
            None
        };
        activity.take();
        (popup, previous)
    };
    emit_activity(app, id, false);
    #[cfg(target_os = "windows")]
    if expired_only && released.0 && state.displaying.load(Ordering::Acquire) {
        let app = app.clone();
        let queued = app.clone();
        let _ = app.run_on_main_thread(move || {
            let state = queued.state::<EntryMenuState>();
            let inactive = state
                .activity
                .lock()
                .is_ok_and(|activity| activity.is_none());
            if inactive {
                // SAFETY: Dismiss only the UI thread's still-unleased popup.
                unsafe {
                    windows_sys::Win32::UI::WindowsAndMessaging::EndMenu();
                }
            }
        });
    }
    drop(released);
}

fn expire_activity_after(app: &tauri::AppHandle, id: uuid::Uuid, duration: Duration) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(duration).await;
        release_activity(&app, id, None, true);
    });
}

fn begin_action_activity(app: &tauri::AppHandle, id: uuid::Uuid) -> Option<ActivityPermit> {
    let state = app.state::<EntryMenuState>();
    {
        let mut activity = state.activity.lock().ok()?;
        let current = activity.as_mut()?;
        if !current.begin_action(id, Instant::now()) {
            return None;
        }
    }
    emit_activity(app, id, true);
    expire_activity_after(app, id, Duration::from_secs(10));
    Some(ActivityPermit {
        app: app.clone(),
        id,
        phase: FocusPhase::Action,
    })
}

fn action_activity_current(app: &tauri::AppHandle, id: uuid::Uuid) -> bool {
    app.state::<EntryMenuState>()
        .activity
        .lock()
        .is_ok_and(|activity| {
            activity.as_ref().is_some_and(|activity| {
                activity.id == id
                    && activity.phase == FocusPhase::Action
                    && activity.expires > Instant::now()
            })
        })
}

/// The main renderer asks on blur, so a lease event cannot race ahead of the
/// native popup or grant a blanket bypass. Origins and current foreground are
/// checked again against native state; only an opaque id/remaining duration
/// crosses IPC. Idle and explicit lock commands do not use this exemption.
#[tauri::command]
pub(crate) fn entry_menu_focus_lease(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session_id: String,
) -> Option<FocusLease> {
    if window.label() != "main" {
        return None;
    }
    let state = app.state::<EntryMenuState>();
    let activity = state.activity.lock().ok()?.clone()?;
    if activity.expires <= Instant::now()
        || !activity
            .origins
            .iter()
            .any(|(owner, _)| owner == &session_id)
    {
        return None;
    }
    let active = app.state::<Mutex<VaultSession>>();
    let active = active.lock().ok()?;
    let vaults = app.state::<VaultSessions>();
    if !vaults.entry_menu_action_allowed()
        || vaults.active_id().as_deref() != Some(&session_id)
        || activity
            .origins
            .iter()
            .any(|(owner, origin)| !vaults.entry_menu_origin_current(&active, owner, *origin))
        || !crate::platform::focus::entry_menu_popup_foreground_allowed(
            &window,
            activity.focus.as_ref(),
        )
    {
        return None;
    }
    let remaining = activity.expires.checked_duration_since(Instant::now())?;
    if !state
        .activity
        .lock()
        .ok()?
        .as_ref()
        .is_some_and(|current| current.id == activity.id && current.expires == activity.expires)
    {
        return None;
    }
    Some(FocusLease {
        id: activity.id.to_string(),
        remaining_ms: remaining.as_millis().min(120_000) as u64,
    })
}

struct DisplayPermit<'a>(&'a AtomicBool);
impl Drop for DisplayPermit<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub(crate) fn clear(app: &tauri::AppHandle) {
    if let Some(state) = app.try_state::<EntryMenuState>() {
        state.epoch.fetch_add(1, Ordering::AcqRel);
        let (previous, activity) = {
            let Ok(mut request) = state.request.lock() else {
                return;
            };
            let Ok(mut activity) = state.activity.lock() else {
                return;
            };
            (request.take(), activity.take())
        };
        if let Some(activity) = activity {
            emit_activity(app, activity.id, false);
        }
        #[cfg(target_os = "windows")]
        if previous.is_some() && state.displaying.load(Ordering::Acquire) {
            let _ = app.run_on_main_thread(|| {
                // SAFETY: EndMenu dismisses the calling UI thread's active menu.
                unsafe {
                    windows_sys::Win32::UI::WindowsAndMessaging::EndMenu();
                }
            });
        }
        drop(previous);
    }
}

fn text(value: &str, empty: &str) -> String {
    if value.is_empty() {
        empty.to_owned()
    } else {
        value.replace('&', "&&")
    }
}

struct Build<'a> {
    app: &'a tauri::AppHandle,
    english: bool,
    nonce: uuid::Uuid,
    targets: HashMap<String, Target>,
    can_type: bool,
}

impl Build<'_> {
    fn group(
        &mut self,
        database: &EntryMenuDatabase,
        group: &EntryMenuGroup,
    ) -> tauri::Result<Submenu<tauri::Wry>> {
        let label = text(
            &group.label,
            if self.english {
                "Unnamed group"
            } else {
                "未命名分组"
            },
        );
        let menu = Submenu::new(self.app, label, true)?;
        self.contents(&menu, database, group)?;
        Ok(menu)
    }

    fn contents(
        &mut self,
        menu: &Submenu<tauri::Wry>,
        database: &EntryMenuDatabase,
        group: &EntryMenuGroup,
    ) -> tauri::Result<()> {
        for child in &group.groups {
            menu.append(&self.group(database, child)?)?;
        }
        for entry in &group.entries {
            let entry_menu = Submenu::new(
                self.app,
                text(
                    &entry.label,
                    if self.english {
                        "Untitled entry"
                    } else {
                        "未命名条目"
                    },
                ),
                true,
            )?;
            for (action, label, enabled) in [
                (
                    Action::AutoType,
                    if self.english {
                        "Auto-Type"
                    } else {
                        "自动填充"
                    },
                    entry.auto_type_enabled && self.can_type,
                ),
                (
                    Action::Username,
                    if self.english {
                        "Copy User Name"
                    } else {
                        "复制用户名"
                    },
                    true,
                ),
                (
                    Action::Password,
                    if self.english {
                        "Copy Password"
                    } else {
                        "复制密码"
                    },
                    true,
                ),
            ] {
                if matches!(action, Action::Username) {
                    entry_menu.append(&PredefinedMenuItem::separator(self.app)?)?;
                }
                let id = format!("entry-menu:{}:{}", self.nonce, self.targets.len());
                self.targets.insert(
                    id.clone(),
                    Target {
                        session_id: database.session_id.clone(),
                        origin: database.origin,
                        uuid: entry.uuid.clone(),
                        action,
                    },
                );
                entry_menu.append(&MenuItem::with_id(
                    self.app,
                    id,
                    label,
                    enabled,
                    None::<&str>,
                )?)?;
            }
            menu.append(&entry_menu)?;
        }
        Ok(())
    }
}

/// Open at the cursor using a native popup. The OS popup can activate its owner;
/// Auto-Type explicitly restores the captured target before credential access.
/// Root entries and database labels are workspace enhancements.
pub(crate) fn show(app: &tauri::AppHandle) -> Result<(), String> {
    let state = app.state::<EntryMenuState>();
    if state
        .displaying
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Ok(());
    }
    let _displaying = DisplayPermit(&state.displaying);
    let epoch = state.epoch.load(Ordering::Acquire);
    let config = app.state::<ConfigStore>().get()?;
    let window = app
        .get_webview_window("main")
        .ok_or("ENTRY_MENU_UNAVAILABLE")?;
    let databases = {
        let active = app.state::<Mutex<VaultSession>>();
        let active = active.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        app.state::<VaultSessions>().entry_menu_databases(&active)?
    };
    let focus = crate::platform::focus::EntryMenuFocus::capture();
    let menu = Menu::new(app).map_err(|error| error.to_string())?;
    let mut build = Build {
        app,
        english: config.general.language == "en",
        nonce: uuid::Uuid::new_v4(),
        targets: HashMap::new(),
        can_type: focus.is_some(),
    };
    if databases.is_empty() {
        menu.append(
            &MenuItem::new(
                app,
                if build.english {
                    "No open databases"
                } else {
                    "没有打开的数据库"
                },
                false,
                None::<&str>,
            )
            .map_err(|error| error.to_string())?,
        )
        .map_err(|error| error.to_string())?;
    }
    for database in &databases {
        let item = Submenu::new(app, text(&database.label, "SecPivot"), true)
            .map_err(|error| error.to_string())?;
        build
            .contents(&item, database, &database.root)
            .map_err(|error| error.to_string())?;
        menu.append(&item).map_err(|error| error.to_string())?;
    }
    let lease_id = build.nonce;
    let expires = Instant::now() + Duration::from_secs(120);
    let activity = FocusActivity {
        id: lease_id,
        origins: databases
            .iter()
            .map(|database| (database.session_id.clone(), database.origin))
            .collect(),
        focus: focus.clone(),
        phase: FocusPhase::Popup,
        expires,
    };
    let request = Request {
        lease_id,
        _menu: menu.clone(),
        targets: build.targets,
        focus,
        expires,
    };
    let (previous, previous_activity) = {
        let active = app.state::<Mutex<VaultSession>>();
        let active = active.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        let vaults = app.state::<VaultSessions>();
        if !vaults.entry_menu_action_allowed()
            || databases.iter().any(|database| {
                !vaults.entry_menu_origin_current(&active, &database.session_id, database.origin)
            })
        {
            return Err("ENTRY_MENU_STALE".into());
        }
        let mut slot = state.request.lock().map_err(|_| "ENTRY_MENU_UNAVAILABLE")?;
        let mut activity_slot = state
            .activity
            .lock()
            .map_err(|_| "ENTRY_MENU_UNAVAILABLE")?;
        if state.epoch.load(Ordering::Acquire) != epoch {
            return Err("ENTRY_MENU_STALE".into());
        }
        (slot.replace(request), activity_slot.replace(activity))
    };
    drop(previous);
    if let Some(previous) = previous_activity {
        emit_activity(app, previous.id, false);
    }
    let popup_activity = ActivityPermit {
        app: app.clone(),
        id: lease_id,
        phase: FocusPhase::Popup,
    };
    emit_activity(app, lease_id, true);
    expire_activity_after(app, lease_id, Duration::from_secs(120));
    // Check the epoch on the UI thread immediately before entering native menu
    // tracking. Close during construction/queued dispatch cannot reopen stale
    // metadata; close after admission queues EndMenu on this same UI thread.
    let (complete, result) = std::sync::mpsc::sync_channel(1);
    let popup_app = app.clone();
    app.run_on_main_thread(move || {
        let state = popup_app.state::<EntryMenuState>();
        let current = state.epoch.load(Ordering::Acquire) == epoch
            && state.activity.lock().is_ok_and(|activity| {
                activity.as_ref().is_some_and(|activity| {
                    activity.id == lease_id && activity.expires > Instant::now()
                })
            });
        let result = if current {
            window.popup_menu(&menu).map_err(|error| error.to_string())
        } else {
            Ok(())
        };
        // Muda queues the selected MenuEvent before popup returns. Queue permit
        // release after it so selection can transfer Popup -> Action first.
        // Cancellation/failure then drops only this popup's request and lease.
        #[cfg(target_os = "windows")]
        let _ = popup_app.run_on_main_thread(move || drop(popup_activity));
        #[cfg(not(target_os = "windows"))]
        if result.is_err() || !current {
            drop(popup_activity);
        } else {
            // GTK popup is nonblocking and has no dismissal callback in this
            // adapter. Preserve selection until bounded expiry on that host;
            // the Windows-only foreground adapter never grants its focus lease.
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_secs(120)).await;
                drop(popup_activity);
            });
        }
        let _ = complete.send(result);
    })
    .map_err(|error| error.to_string())?;
    if let Err(error) = result.recv().map_err(|_| "ENTRY_MENU_UNAVAILABLE")? {
        release_activity(app, lease_id, Some(FocusPhase::Popup), false);
        return Err(error);
    }
    Ok(())
}

pub(crate) fn handle_event(app: &tauri::AppHandle, id: &str) {
    let Some(state) = app.try_state::<EntryMenuState>() else {
        return;
    };
    let selected = {
        let Ok(mut slot) = state.request.lock() else {
            return;
        };
        let Some(mut request) = take_request(&mut slot, id) else {
            return;
        };
        drop(slot);
        if request.expires <= Instant::now() {
            release_activity(app, request.lease_id, Some(FocusPhase::Popup), false);
            return;
        }
        let Some(activity) = begin_action_activity(app, request.lease_id) else {
            return;
        };
        let Some(target) = request.targets.remove(id) else {
            return;
        };
        let focus = request.focus.take();
        (target, focus, activity)
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(error) = perform(&app, selected.0, selected.1, selected.2).await {
            eprintln!("entry menu: action failed: {error}");
            report_error(&app, &error);
        }
    });
}

enum Prepared {
    Type(Zeroizing<String>, SecretContext),
    Copied(u64),
}

struct SecretContext(crate::platform::autotype::AutotypeContext);
impl Drop for SecretContext {
    fn drop(&mut self) {
        self.0.username.zeroize();
        self.0.password.zeroize();
        self.0.title.zeroize();
        self.0.url.zeroize();
        self.0.notes.zeroize();
    }
}

pub(crate) fn report_error(app: &tauri::AppHandle, error: &str) {
    if error.starts_with(vault::close::CANCELLED) || error.starts_with(vault::close::BUSY) {
        return;
    }
    use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
    let english = app
        .state::<ConfigStore>()
        .get()
        .is_ok_and(|config| config.general.language == "en");
    let message = match (english, error) {
        (true, "ENTRY_MENU_TOO_LARGE") => "The open databases exceed the entry menu limit (4096 groups and entries, 64 levels). Use the main window to select an entry.",
        (false, "ENTRY_MENU_TOO_LARGE") => "已打开的数据库超过条目菜单上限（4096 个分组及条目、64 层）。请在主窗口选择条目。",
        (true, _) => "The entry menu action could not complete. Reopen the menu and try again.",
        (false, _) => "条目菜单操作未能完成。请重新打开菜单后重试。",
    };
    app.dialog()
        .message(message)
        .title("SecPivot")
        .kind(MessageDialogKind::Warning)
        .show(|_| {});
}

async fn perform(
    app: &tauri::AppHandle,
    mut target: Target,
    focus: Option<crate::platform::focus::EntryMenuFocus>,
    activity: ActivityPermit,
) -> Result<(), String> {
    if !action_activity_current(app, activity.id) {
        return Err("ENTRY_MENU_STALE".into());
    }
    let config = app.state::<ConfigStore>().get()?;
    let vaults = app.state::<VaultSessions>();
    let mut replay = if matches!(target.action, Action::AutoType) {
        Some(
            crate::platform::autotype::ReplaySession::new(app)
                .map_err(|_| "ENTRY_MENU_EXECUTION_FAILED")?,
        )
    } else {
        None
    };
    if replay.as_mut().is_some_and(|replay| !replay.is_current()) {
        return Err("ENTRY_MENU_STALE".into());
    }
    if matches!(target.action, Action::AutoType) {
        let main = app
            .get_webview_window("main")
            .ok_or("ENTRY_MENU_UNAVAILABLE")?;
        if !focus.as_ref().is_some_and(|focus| focus.restore(&main)) {
            return Err("ENTRY_MENU_TARGET_UNAVAILABLE".into());
        }
    }
    let prepared = {
        let active = app.state::<Mutex<VaultSession>>();
        let mut active = active.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        vaults.with_session_mut(&mut active, Some(&target.session_id), |session| {
            if !action_activity_current(app, activity.id)
                || !vaults.entry_menu_action_allowed()
                || !session.entry_menu_origin_matches(target.origin)
                || !session.entry_menu_entry_exists(&target.uuid)
            {
                return Err("ENTRY_MENU_STALE".into());
            }
            match target.action {
                Action::AutoType => {
                    let window = focus
                        .as_ref()
                        .map(|focus| focus.title.as_str())
                        .ok_or("ENTRY_MENU_TARGET_UNAVAILABLE")?;
                    let sequence = session
                        .resolve_autotype_sequence_for_window_with_options(
                            &target.uuid,
                            window,
                            &config.integration.auto_type_matching,
                        )?
                        .ok_or("条目自动填充已禁用")?;
                    let prepared = session.prepare_autotype(&target.uuid, &sequence)?;
                    let ((sequence, context), consumed) =
                        session.finalize_autotype_sequence(&target.uuid, prepared)?;
                    let sequence = Zeroizing::new(sequence);
                    let next_origin = session.autotype_origin();
                    if consumed.is_some() {
                        let _ = app.emit("browser-vault-changed", ());
                        // Keep the existing lease ID/deadline; update only the
                        // consumed entry's already admitted origin.
                        let state = app.state::<EntryMenuState>();
                        let mut current = state.activity.lock().map_err(|_| "ENTRY_MENU_STALE")?;
                        let current = current
                            .as_mut()
                            .filter(|current| {
                                current.id == activity.id
                                    && current.phase == FocusPhase::Action
                                    && current.expires > Instant::now()
                            })
                            .ok_or("ENTRY_MENU_STALE")?;
                        let owner = current
                            .origins
                            .iter_mut()
                            .find(|(owner, origin)| {
                                owner == &target.session_id && *origin == target.origin
                            })
                            .ok_or("ENTRY_MENU_STALE")?;
                        owner.1 = next_origin;
                    }
                    target.origin = next_origin;
                    replay
                        .as_mut()
                        .ok_or("ENTRY_MENU_EXECUTION_FAILED")?
                        .bind_source(next_origin);
                    Ok(Prepared::Type(sequence, SecretContext(context)))
                }
                Action::Username | Action::Password => {
                    let value = Zeroizing::new(match target.action {
                        Action::Username => session.get_entry_username(&target.uuid)?,
                        _ => session.get_entry_password(&target.uuid)?,
                    });
                    let generation = crate::commands::clipboard::copy_native_text_with_privacy(
                        &value,
                        config.security.clipboard_clear_seconds.max(0) as u64,
                        crate::platform::clipboard::ClipboardPrivacy {
                            no_persist: config.security.clipboard_no_persist,
                            viewer_ignore: config.security.use_clipboard_viewer_ignore_format,
                        },
                    )?;
                    Ok(Prepared::Copied(generation))
                }
            }
        })?
    };
    match prepared {
        Prepared::Type(sequence, context) => {
            let focus = focus.ok_or("ENTRY_MENU_TARGET_UNAVAILABLE")?;
            let guarded_app = app.clone();
            let prompt_app = app.clone();
            let prompt_owner = target.session_id.clone();
            let prompt_origin = target.origin;
            let prompt_activity = activity.id;
            crate::platform::autotype::run_sequence_admitted_with_prompt_guard(
                &sequence,
                &context.0,
                replay.take().ok_or("ENTRY_MENU_EXECUTION_FAILED")?,
                move || {
                    // Own the action permit until the replay thread drops this guard.
                    let _activity = &activity;
                    if !action_activity_current(&guarded_app, activity.id) || !focus.is_current() {
                        return false;
                    }
                    let active = guarded_app.state::<Mutex<VaultSession>>();
                    let Ok(active) = active.lock() else {
                        return false;
                    };
                    let vaults = guarded_app.state::<VaultSessions>();
                    vaults.entry_menu_action_allowed()
                        && vaults.entry_menu_origin_current(
                            &active,
                            &target.session_id,
                            target.origin,
                        )
                },
                move || {
                    if !action_activity_current(&prompt_app, prompt_activity) {
                        return false;
                    }
                    let active = prompt_app.state::<Mutex<VaultSession>>();
                    let Ok(active) = active.lock() else {
                        return false;
                    };
                    let vaults = prompt_app.state::<VaultSessions>();
                    vaults.entry_menu_action_allowed()
                        && vaults.entry_menu_origin_current(&active, &prompt_owner, prompt_origin)
                },
            )
            .map_err(|_| "ENTRY_MENU_EXECUTION_FAILED".to_owned())?;
        }
        Prepared::Copied(generation) => {
            use crate::commands::window_copy::CopyWindowAction;
            let copy_action = if config.general.minimize_after_clipboard_copy {
                Some(CopyWindowAction::Minimize)
            } else if config.general.drop_to_back_after_clipboard_copy {
                Some(CopyWindowAction::DropToBack)
            } else {
                None
            };
            let deadline = if config.security.clipboard_clear_seconds > 0 {
                Some(
                    Instant::now()
                        + Duration::from_secs(config.security.clipboard_clear_seconds as u64),
                )
            } else {
                None
            };
            let locking =
                matches!(target.action, Action::Password) && config.security.lock_after_action;
            if locking {
                vault::close::close_with_save_admitted(
                    &vaults,
                    &app.state::<Mutex<VaultSession>>(),
                    vault::close::CloseTarget::All {
                        keep_rpc: !config.security.always_exit_instead_of_locking
                            && config.rpc.keep_session_after_lock,
                    },
                    config.security.auto_save_on_close,
                    |request| crate::commands::vault_close::prompt(app.clone(), request),
                    |active| {
                        if vaults.entry_menu_origin_current(
                            active,
                            &target.session_id,
                            target.origin,
                        ) && crate::commands::clipboard::is_current_native_copy(generation)
                            && app.state::<ConfigStore>().get()?.security.lock_after_action
                        {
                            Ok(())
                        } else {
                            Err(vault::close::CANCELLED.into())
                        }
                    },
                )
                .await?;
                crate::commands::vault::cleanup_closed_workspace(app);
                let _ = app.emit("browser-vault-changed", ());
                if config.security.always_exit_instead_of_locking
                    && crate::exit::request_after_lock(app, false)
                {
                    return Ok(());
                }
            }
            finish_copy(app, &target, generation, deadline, locking, copy_action);
        }
    }

    Ok(())
}

#[cfg(test)]
#[path = "entry_menu_tests.rs"]
mod entry_menu_tests;

fn finish_copy(
    app: &tauri::AppHandle,
    target: &Target,
    generation: u64,
    deadline: Option<Instant>,
    locked: bool,
    copy_action: Option<crate::commands::window_copy::CopyWindowAction>,
) {
    let active = app.state::<Mutex<VaultSession>>();
    let Ok(active) = active.lock() else {
        return;
    };
    let vaults = app.state::<VaultSessions>();
    if locked {
        if active.is_open() || !vaults.close_session_ids().is_ok_and(|ids| ids.is_empty()) {
            return;
        }
    } else if !vaults.entry_menu_origin_current(&active, &target.session_id, target.origin) {
        return;
    }
    let Ok(config) = app.state::<ConfigStore>().get() else {
        return;
    };
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    crate::commands::clipboard::with_current_native_copy(generation, || {
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            return false;
        }
        use crate::commands::window_copy::CopyWindowAction;
        let current = crate::commands::window_copy::current_action(app);
        if (copy_action == Some(CopyWindowAction::Minimize) && current == copy_action)
            || (locked && config.security.minimize_after_locking)
        {
            let _ = window.minimize();
        } else if copy_action == Some(CopyWindowAction::DropToBack) && current == copy_action {
            let _ = crate::platform::focus::drop_main_to_back(&window);
        }
        true
    });
}
