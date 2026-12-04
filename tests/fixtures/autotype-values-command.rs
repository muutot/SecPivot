#![allow(dead_code, unused_imports)]

use config::ConfigStore;
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};
use vault::{VaultSession, VaultSessions};

// Keep the production lexical diagnostic contract: type-check arguments but
// never format or publish payloads, including the synthetic marker values.
macro_rules! eprintln {
    ($template:literal $($arguments:tt)*) => {{
        let _ = format_args!($template $($arguments)*);
    }};
}

#[derive(Clone, Copy, Default)]
enum GlobalKind {
    Pick,
    #[default]
    Run,
    RunOtp,
}

struct Controls {
    log: Vec<&'static str>,
    events: Vec<(String, serde_json::Value)>,
    guards: Vec<Box<dyn Fn() -> bool + Send>>,
    admission_fail: bool,
    precancel: bool,
    cancelled: bool,
    prepare_fail: bool,
    finalize_fail: bool,
    consume: bool,
    consumed: usize,
    cancel_after_finalize: bool,
    main_exists: bool,
    minimize_fail: bool,
    run_fail: bool,
    foreground_available: bool,
    restore_allowed: bool,
    focus_current: bool,
    vault_allowed: bool,
    entry_exists: bool,
    global: GlobalKind,
    post_finalize: Option<Box<dyn FnOnce() + Send>>,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            log: Vec::new(),
            events: Vec::new(),
            guards: Vec::new(),
            admission_fail: false,
            precancel: false,
            cancelled: false,
            prepare_fail: false,
            finalize_fail: false,
            consume: true,
            consumed: 0,
            cancel_after_finalize: false,
            main_exists: true,
            minimize_fail: false,
            run_fail: false,
            foreground_available: true,
            restore_allowed: true,
            focus_current: true,
            vault_allowed: true,
            entry_exists: true,
            global: GlobalKind::Run,
            post_finalize: None,
        }
    }
}

fn record(controls: &Mutex<Controls>, event: &'static str) {
    controls.lock().unwrap().log.push(event);
}

mod tauri {
    use super::*;
    use std::any::{Any, TypeId};
    use std::collections::HashMap;
    use std::ops::Deref;
    #[derive(Clone)]
    pub struct AppHandle {
        pub states: Arc<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
        pub controls: Arc<Mutex<Controls>>,
    }
    pub struct State<'a, T>(pub &'a T);
    impl<'a, T> State<'a, T> {
        pub fn inner(&self) -> &'a T {
            self.0
        }
    }
    impl<T> Deref for State<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            self.0
        }
    }
    pub trait Manager {
        fn state<T: Any + Send + Sync>(&self) -> Arc<T>;
        fn try_state<T: Any + Send + Sync>(&self) -> Option<Arc<T>>;
    }
    impl Manager for AppHandle {
        fn state<T: Any + Send + Sync>(&self) -> Arc<T> {
            self.try_state().unwrap()
        }
        fn try_state<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
            self.states.get(&TypeId::of::<T>())?.clone().downcast().ok()
        }
    }
    pub trait Emitter {
        fn emit<T: serde::Serialize>(&self, name: &str, value: T) -> Result<(), ()>;
    }
    impl Emitter for AppHandle {
        fn emit<T: serde::Serialize>(&self, name: &str, value: T) -> Result<(), ()> {
            let mut controls = self.controls.lock().unwrap();
            controls.log.push("emit");
            controls
                .events
                .push((name.into(), serde_json::to_value(value).unwrap()));
            Ok(())
        }
    }
    #[derive(Clone)]
    pub struct WebviewWindow(pub AppHandle);
    impl AppHandle {
        pub fn get_webview_window(&self, label: &str) -> Option<WebviewWindow> {
            assert_eq!(label, "main");
            self.controls
                .lock()
                .unwrap()
                .main_exists
                .then(|| WebviewWindow(self.clone()))
        }
    }
    impl Emitter for WebviewWindow {
        fn emit<T: serde::Serialize>(&self, name: &str, value: T) -> Result<(), ()> {
            self.0.emit(name, value)
        }
    }
    impl WebviewWindow {
        pub fn minimize(&self) -> Result<(), ()> {
            record(&self.0.controls, "minimize");
            if self.0.controls.lock().unwrap().minimize_fail {
                Err(())
            } else {
                Ok(())
            }
        }
        pub fn unminimize(&self) -> Result<(), ()> {
            record(&self.0.controls, "unminimize");
            Ok(())
        }
        pub fn show(&self) -> Result<(), ()> {
            record(&self.0.controls, "show");
            Ok(())
        }
        pub fn set_focus(&self) -> Result<(), ()> {
            record(&self.0.controls, "focus");
            Ok(())
        }
    }
    pub struct Wry;
    pub mod menu {
        pub struct Menu<T>(pub std::marker::PhantomData<T>);
    }
}

// Synthetic refusal only: old command cases retain the default disabled exit
// policy. This fixture never requests an OS exit or verifies the native gate.
mod exit {
    pub fn request_after_lock(_: &crate::tauri::AppHandle, _: bool) -> bool {
        false
    }
}

mod config {
    use super::*;
    #[derive(Clone, Default)]
    pub struct AutoTypeMatchingSettings {
        pub policy_tag: u32,
    }
    #[derive(Clone, Default)]
    pub struct Integration {
        pub auto_type_matching: AutoTypeMatchingSettings,
    }
    #[derive(Clone, Default)]
    pub struct General {
        pub auto_type_ctx_flags: u32,
        pub minimize_after_clipboard_copy: bool,
        pub drop_to_back_after_clipboard_copy: bool,
    }
    #[derive(Clone, Default)]
    pub struct Security {
        pub clipboard_clear_seconds: i32,
        pub clipboard_no_persist: bool,
        pub use_clipboard_viewer_ignore_format: bool,
        pub lock_after_action: bool,
        pub auto_save_on_close: bool,
        pub minimize_after_locking: bool,
        pub always_exit_instead_of_locking: bool,
    }
    #[derive(Clone, Default)]
    pub struct Rpc {
        pub keep_session_after_lock: bool,
    }
    #[derive(Clone, Default)]
    pub struct Config {
        pub integration: Integration,
        pub general: General,
        pub security: Security,
        pub rpc: Rpc,
    }
    pub struct ConfigStore(pub Mutex<Result<Config, String>>);
    impl ConfigStore {
        pub fn get(&self) -> Result<Config, String> {
            self.0.lock().unwrap().clone()
        }
    }
}

mod vault {
    use super::*;
    use serde::{Deserialize, Serialize};
    #[derive(Clone, Debug, Serialize, PartialEq, Eq)]
    pub struct VaultState {
        pub revision: u64,
        pub masked: bool,
    }
    // PRODUCTION_AUTOTYPE_SHAPES

    pub struct VaultSession {
        pub revision: u64,
        pub history_lifetime: uuid::Uuid,
        pub open: bool,
        pub controls: Arc<Mutex<Controls>>,
    }
    impl VaultSession {
        pub fn is_open(&self) -> bool {
            self.open
        }
        pub fn autotype_origin(&self) -> (uuid::Uuid, u64) {
            (self.history_lifetime, self.revision)
        }
        fn prepare(
            &self,
            route: &'static str,
        ) -> Result<(String, platform::autotype::AutotypeContext), String> {
            record(&self.controls, route);
            if self.controls.lock().unwrap().prepare_fail {
                return Err("SYNTHETIC_PREPARE_REFUSED".into());
            }
            Ok((
                "synthetic-terminal".into(),
                platform::autotype::AutotypeContext::default(),
            ))
        }
        pub fn prepare_manual_autotype(
            &mut self,
            uuid: &str,
            sequence: Option<&str>,
        ) -> Result<(String, platform::autotype::AutotypeContext), String> {
            assert_eq!(uuid, "synthetic-entry");
            assert!(sequence.is_none() || sequence == Some("synthetic-override"));
            self.prepare("prepare_manual")
        }
        pub fn prepare_selected_autotype(
            &mut self,
            uuid: &str,
            id: &str,
            options: &config::AutoTypeMatchingSettings,
        ) -> Result<(String, platform::autotype::AutotypeContext), String> {
            assert_eq!(uuid, "synthetic-entry");
            assert_eq!(options.policy_tag, 7);
            if id != "synthetic-request" {
                return Err("SYNTHETIC_SELECTED_REFUSED".into());
            }
            self.prepare("prepare_selected")
        }
        pub fn prepare_autotype_pick(
            &mut self,
            uuid: &str,
            options: &config::AutoTypeMatchingSettings,
            id: &str,
        ) -> Result<(String, platform::autotype::AutotypeContext), String> {
            assert_eq!(uuid, "synthetic-entry");
            assert_eq!(options.policy_tag, 7);
            if id != "synthetic-request" {
                return Err("SYNTHETIC_PICK_REFUSED".into());
            }
            self.prepare("prepare_pick")
        }
        pub fn prepare_autotype(
            &mut self,
            uuid: &str,
            sequence: &str,
        ) -> Result<(String, platform::autotype::AutotypeContext), String> {
            assert_eq!(uuid, "synthetic-entry");
            assert_eq!(sequence, "synthetic-menu-recipe");
            self.prepare("prepare_menu")
        }
        pub fn finalize_autotype_sequence(
            &mut self,
            uuid: &str,
            prepared: (String, platform::autotype::AutotypeContext),
        ) -> Result<
            (
                (String, platform::autotype::AutotypeContext),
                Option<VaultState>,
            ),
            String,
        > {
            assert_eq!(uuid, "synthetic-entry");
            record(&self.controls, "finalize");
            if self.controls.lock().unwrap().finalize_fail {
                return Err("SYNTHETIC_FINALIZE_REFUSED".into());
            }
            let state = self.consume();
            Ok((prepared, state))
        }
        fn consume(&mut self) -> Option<VaultState> {
            let (consume, hook) = {
                let mut controls = self.controls.lock().unwrap();
                let consume = controls.consume;
                if consume {
                    controls.consumed += 1;
                    controls.log.push("consume");
                }
                if controls.cancel_after_finalize {
                    controls.cancelled = true;
                }
                (consume, controls.post_finalize.take())
            };
            let state = if consume {
                self.revision += 1;
                Some(VaultState {
                    revision: self.revision,
                    masked: true,
                })
            } else {
                None
            };
            if let Some(hook) = hook {
                hook();
            }
            state
        }
        pub fn prepare_global_autotype_with_columns(
            &mut self,
            title: &str,
            options: &config::AutoTypeMatchingSettings,
            id: &str,
            mode: AutoTypeMode,
            flags: u32,
        ) -> Result<AutoTypeAction, String> {
            assert_eq!(title, "Synthetic foreground");
            assert_eq!(options.policy_tag, 7);
            assert_eq!(id, "synthetic-session");
            assert_eq!(flags, 0x52);
            record(
                &self.controls,
                if mode == AutoTypeMode::Password {
                    "global_password"
                } else {
                    "global_default"
                },
            );
            if self.controls.lock().unwrap().prepare_fail {
                return Err("SYNTHETIC_GLOBAL_REFUSED".into());
            }
            let kind = self.controls.lock().unwrap().global;
            match kind {
                GlobalKind::Pick => Ok(AutoTypeAction::Pick(AutoTypePickRequest {
                    session_id: id.into(),
                    request_id: "synthetic-request".into(),
                    candidates: Vec::new(),
                })),
                GlobalKind::Run => Ok(AutoTypeAction::Run(
                    "synthetic-terminal".into(),
                    platform::autotype::AutotypeContext::default(),
                )),
                GlobalKind::RunOtp => {
                    let state = self.consume().expect("RunOtp fixture consumes one counter");
                    Ok(AutoTypeAction::RunOtp(
                        "synthetic-terminal".into(),
                        platform::autotype::AutotypeContext::default(),
                        Box::new(state),
                    ))
                }
            }
        }
        pub fn entry_menu_origin_matches(&self, origin: (uuid::Uuid, u64)) -> bool {
            self.open && self.autotype_origin() == origin
        }
        pub fn entry_menu_entry_exists(&self, uuid: &str) -> bool {
            uuid == "synthetic-entry" && self.controls.lock().unwrap().entry_exists
        }
        pub fn resolve_autotype_sequence_for_window_with_options(
            &self,
            uuid: &str,
            title: &str,
            options: &config::AutoTypeMatchingSettings,
        ) -> Result<Option<String>, String> {
            assert_eq!(uuid, "synthetic-entry");
            assert_eq!(title, "Synthetic foreground");
            assert_eq!(options.policy_tag, 7);
            record(&self.controls, "resolve_menu");
            Ok(Some("synthetic-menu-recipe".into()))
        }
        pub fn get_entry_username(&self, _: &str) -> Result<String, String> {
            Ok("synthetic-user".into())
        }
        pub fn get_entry_password(&self, _: &str) -> Result<String, String> {
            Ok("synthetic-value".into())
        }
    }
    pub struct VaultSessions {
        pub controls: Arc<Mutex<Controls>>,
    }
    impl VaultSessions {
        pub fn active_id(&self) -> Option<String> {
            Some("synthetic-session".into())
        }
        pub fn with_session_mut<T>(
            &self,
            active: &mut VaultSession,
            id: Option<&str>,
            operation: impl FnOnce(&mut VaultSession) -> Result<T, String>,
        ) -> Result<T, String> {
            if id.is_some_and(|id| id != "synthetic-session") {
                return Err("SYNTHETIC_SESSION_REFUSED".into());
            }
            operation(active)
        }
        pub fn entry_menu_action_allowed(&self) -> bool {
            self.controls.lock().unwrap().vault_allowed
        }
        pub fn entry_menu_origin_current(
            &self,
            active: &VaultSession,
            id: &str,
            origin: (uuid::Uuid, u64),
        ) -> bool {
            id == "synthetic-session" && active.entry_menu_origin_matches(origin)
        }
        pub fn close_session_ids(&self) -> Result<Vec<String>, String> {
            Ok(Vec::new())
        }
    }
    pub mod close {
        use super::*;
        pub const CANCELLED: &str = "SYNTHETIC_CANCELLED";
        pub const BUSY: &str = "SYNTHETIC_BUSY";
        pub enum CloseTarget {
            All { keep_rpc: bool },
        }
        pub async fn close_with_save_admitted<P, F, G>(
            _: &VaultSessions,
            active: &Mutex<VaultSession>,
            _: CloseTarget,
            _: bool,
            _: P,
            guard: G,
        ) -> Result<(), String>
        where
            P: FnOnce(()) -> F,
            F: std::future::Future<Output = bool>,
            G: FnOnce(&VaultSession) -> Result<(), String>,
        {
            let mut active = active.lock().unwrap();
            guard(&active)?;
            active.open = false;
            Ok(())
        }
    }
}

mod platform {
    pub mod clipboard {
        #[derive(Clone, Copy)]
        pub struct ClipboardPrivacy { pub no_persist: bool, pub viewer_ignore: bool }
    }
    pub mod autotype {
        use super::super::*;
        // PRODUCTION_CONTEXT
        #[derive(Debug)]
        pub struct AutotypeError;
        impl std::fmt::Display for AutotypeError {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("SYNTHETIC_REPLAY_REFUSED")
            }
        }
        pub struct ReplaySession {
            pub app: tauri::AppHandle,
            pub origin: Option<(uuid::Uuid, u64)>,
            pub initial_title: Option<String>,
        }
        impl ReplaySession {
            pub fn new(app: &tauri::AppHandle) -> Result<Self, AutotypeError> {
                record(&app.controls, "admit");
                if app.controls.lock().unwrap().admission_fail {
                    return Err(AutotypeError);
                }
                Ok(Self {
                    app: app.clone(),
                    origin: None,
                    initial_title: crate::platform::focus::foreground_external_window_title(),
                })
            }
            pub fn is_current(&mut self) -> bool {
                record(&self.app.controls, "check_replay");
                let controls = self.app.controls.lock().unwrap();
                !controls.precancel && !controls.cancelled
            }
            pub fn captured_window_title(&self) -> Option<&str> {
                self.initial_title.as_deref()
            }
            pub fn prepare_window(
                &mut self,
                window: &tauri::WebviewWindow,
            ) -> Result<(), AutotypeError> {
                if !self.is_current() {
                    return Err(AutotypeError);
                }
                window.minimize().map_err(|_| AutotypeError)
            }
            pub fn bind_source(&mut self, origin: (uuid::Uuid, u64)) {
                record(&self.app.controls, "bind");
                self.origin = Some(origin);
            }
        }
        pub fn run_sequence_admitted_with_prompt_guard(
            seq: &str,
            ctx: &AutotypeContext,
            replay: ReplaySession,
            guard: impl Fn() -> bool + Send + 'static,
            prompt_guard: impl Fn() -> bool + Send + 'static,
        ) -> Result<(), AutotypeError> {
            run_sequence_admitted(seq, ctx, replay, move || guard() && prompt_guard())
        }
        pub fn run_sequence_admitted(
            _: &str,
            _: &AutotypeContext,
            mut replay: ReplaySession,
            guard: impl Fn() -> bool + Send + 'static,
        ) -> Result<(), AutotypeError> {
            record(&replay.app.controls, "run_attempt");
            if replay.app.controls.lock().unwrap().run_fail {
                return Err(AutotypeError);
            }
            if !replay.is_current() || !guard() {
                return Ok(());
            }
            let active = replay.app.state::<Mutex<vault::VaultSession>>();
            assert_eq!(
                replay.origin,
                Some(active.lock().unwrap().autotype_origin()),
                "Bind must use post-consumption revision"
            );
            let mut controls = replay.app.controls.lock().unwrap();
            controls.log.push("replay_started");
            controls.guards.push(Box::new(guard));
            Ok(())
        }
    }
    pub mod focus {
        use super::super::*;
        pub fn foreground_external_window_title() -> Option<String> {
            FOREGROUND.with(|available| available.get().then(|| "Synthetic foreground".into()))
        }
        thread_local! { pub static FOREGROUND: std::cell::Cell<bool> = const { std::cell::Cell::new(true) }; }
        #[derive(Clone)]
        pub struct EntryMenuFocus {
            pub title: String,
            pub controls: Arc<Mutex<Controls>>,
        }
        impl EntryMenuFocus {
            pub fn restore(&self, _: &tauri::WebviewWindow) -> bool {
                record(&self.controls, "restore");
                self.controls.lock().unwrap().restore_allowed
            }
            pub fn is_current(&self) -> bool {
                self.controls.lock().unwrap().focus_current
            }
        }
        pub fn drop_main_to_back(_: &tauri::WebviewWindow) -> Result<(), ()> {
            Ok(())
        }
    }
}

mod commands {
    use super::*;
    // PRODUCTION_WITH_VAULT_SESSION
    pub mod vault {
        use super::*;
        use crate::platform::autotype;
        use crate::vault;
        // PRODUCTION_AUTO_TYPE
        // PRODUCTION_AUTOTYPE_PICK
        pub fn cleanup_closed_workspace(_: &tauri::AppHandle) {}
    }
    pub mod clipboard {
        pub fn copy_native_text_with_privacy(_: &str, _: u64, _: crate::platform::clipboard::ClipboardPrivacy) -> Result<u64, String> {
            Ok(1)
        }
        pub fn is_current_native_copy(_: u64) -> bool {
            true
        }
        pub fn with_current_native_copy<T>(_: u64, operation: impl FnOnce() -> T) -> T {
            operation()
        }
    }
    pub mod window_copy {
        #[derive(Clone, Copy, PartialEq, Eq)]
        pub enum CopyWindowAction {
            Minimize,
            DropToBack,
        }
        pub fn current_action(_: &crate::tauri::AppHandle) -> Option<CopyWindowAction> {
            None
        }
    }
    pub mod vault_close {
        pub async fn prompt(_: crate::tauri::AppHandle, _: ()) -> bool {
            true
        }
    }
}

// PRODUCTION_CONFIGURED_PICKER
// PRODUCTION_GLOBAL

mod entry_menu {
    use super::*;
    use std::{
        collections::HashMap,
        sync::atomic::{AtomicBool, AtomicU64, Ordering},
        time::{Duration, Instant},
    };
    use tauri::menu::Menu;
    use zeroize::{Zeroize, Zeroizing};
    // PRODUCTION_MENU_SHAPES
    // PRODUCTION_ACTION_CURRENT
    // PRODUCTION_EMIT_ACTIVITY
    // PRODUCTION_RELEASE_ACTIVITY
    // PRODUCTION_PERFORM
    // PRODUCTION_FINISH_COPY

    #[derive(Clone)]
    pub struct LeaseSnapshot {
        pub id: uuid::Uuid,
        pub origins: Vec<(String, (uuid::Uuid, u64))>,
        pub phase: bool,
        pub expires: Instant,
    }
    pub fn seed(app: &tauri::AppHandle) -> LeaseSnapshot {
        let active = app.state::<Mutex<VaultSession>>();
        let origin = active.lock().unwrap().autotype_origin();
        let value = FocusActivity {
            id: uuid::Uuid::from_u128(7),
            origins: vec![
                ("synthetic-session".into(), origin),
                ("other-session".into(), (uuid::Uuid::from_u128(9), 8)),
            ],
            focus: None,
            phase: FocusPhase::Action,
            expires: Instant::now() + Duration::from_secs(60),
        };
        *app.state::<EntryMenuState>().activity.lock().unwrap() = Some(value);
        snapshot(app).unwrap()
    }
    pub fn snapshot(app: &tauri::AppHandle) -> Option<LeaseSnapshot> {
        app.state::<EntryMenuState>()
            .activity
            .lock()
            .unwrap()
            .as_ref()
            .map(|a| LeaseSnapshot {
                id: a.id,
                origins: a.origins.clone(),
                phase: a.phase == FocusPhase::Action,
                expires: a.expires,
            })
    }
    pub fn mutate(app: &tauri::AppHandle, mutation: u8) {
        let state = app.state::<EntryMenuState>();
        let mut activity = state.activity.lock().unwrap();
        let activity = activity.as_mut().unwrap();
        match mutation {
            0 => activity.id = uuid::Uuid::from_u128(88),
            1 => activity.expires = Instant::now() - Duration::from_secs(1),
            2 => activity.phase = FocusPhase::Popup,
            3 => activity.origins[0].1 .1 += 10,
            _ => unreachable!(),
        }
    }
    pub async fn invoke(app: &tauri::AppHandle, origin_revision: u64) -> Result<(), String> {
        let target = Target {
            session_id: "synthetic-session".into(),
            origin: (uuid::Uuid::from_u128(1), origin_revision),
            uuid: "synthetic-entry".into(),
            action: Action::AutoType,
        };
        let focus = Some(platform::focus::EntryMenuFocus {
            title: "Synthetic foreground".into(),
            controls: app.controls.clone(),
        });
        let activity = ActivityPermit {
            app: app.clone(),
            id: uuid::Uuid::from_u128(7),
            phase: FocusPhase::Action,
        };
        perform(app, target, focus, activity).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::any::TypeId;
    use std::collections::HashMap;
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Wake, Waker};

    fn app() -> tauri::AppHandle {
        let controls = Arc::new(Mutex::new(Controls::default()));
        let mut states: HashMap<TypeId, Arc<dyn std::any::Any + Send + Sync>> = HashMap::new();
        let mut config = config::Config::default();
        config.integration.auto_type_matching.policy_tag = 7;
        config.general.auto_type_ctx_flags = 0x52;
        states.insert(
            TypeId::of::<ConfigStore>(),
            Arc::new(ConfigStore(Mutex::new(Ok(config)))),
        );
        states.insert(
            TypeId::of::<Mutex<VaultSession>>(),
            Arc::new(Mutex::new(VaultSession {
                revision: 3,
                history_lifetime: uuid::Uuid::from_u128(1),
                open: true,
                controls: controls.clone(),
            })),
        );
        states.insert(
            TypeId::of::<VaultSessions>(),
            Arc::new(VaultSessions {
                controls: controls.clone(),
            }),
        );
        states.insert(
            TypeId::of::<entry_menu::EntryMenuState>(),
            Arc::new(entry_menu::EntryMenuState::default()),
        );
        platform::focus::FOREGROUND.with(|flag| flag.set(true));
        tauri::AppHandle {
            states: Arc::new(states),
            controls,
        }
    }
    fn invoke(app: &tauri::AppHandle, route: u8) -> Result<vault::AutoTypeOtpResult, String> {
        let config = app.state::<ConfigStore>();
        let vaults = app.state::<VaultSessions>();
        let session = app.state::<Mutex<VaultSession>>();
        if route == 2 {
            commands::vault::autotype_pick(
                app.clone(),
                tauri::State(&config),
                tauri::State(&vaults),
                tauri::State(&session),
                "synthetic-session".into(),
                "synthetic-entry".into(),
                "synthetic-request".into(),
            )
        } else {
            commands::vault::auto_type(
                app.clone(),
                tauri::State(&config),
                tauri::State(&vaults),
                tauri::State(&session),
                Some("synthetic-session".into()),
                "synthetic-entry".into(),
                None,
                (route == 1).then(|| "synthetic-request".into()),
            )
        }
    }
    fn log(app: &tauri::AppHandle) -> Vec<&'static str> {
        app.controls.lock().unwrap().log.clone()
    }
    fn started(app: &tauri::AppHandle) -> bool {
        log(app).contains(&"replay_started")
    }
    fn drop_guards(app: &tauri::AppHandle) {
        let guards = std::mem::take(&mut app.controls.lock().unwrap().guards);
        drop(guards);
    }
    fn poll_guard(app: &tauri::AppHandle) -> bool {
        let guards = std::mem::take(&mut app.controls.lock().unwrap().guards);
        assert_eq!(guards.len(), 1);
        let current = guards[0]();
        app.controls.lock().unwrap().guards = guards;
        current
    }
    fn ready<T>(future: impl Future<Output = T>) -> T {
        struct NoWake;
        impl Wake for NoWake {
            fn wake(self: Arc<Self>) {}
        }
        let waker = Waker::from(Arc::new(NoWake));
        let mut context = Context::from_waker(&waker);
        match pin!(future).as_mut().poll(&mut context) {
            Poll::Ready(value) => value,
            Poll::Pending => panic!("Synthetic external futures must be immediately ready"),
        }
    }
    fn assert_consumed(state: &Option<vault::VaultState>) {
        assert_eq!(
            state.as_ref(),
            Some(&vault::VaultState {
                revision: 4,
                masked: true
            })
        );
    }
    fn changed_event(app: &tauri::AppHandle) {
        let controls = app.controls.lock().unwrap();
        let changed: Vec<_> = controls
            .events
            .iter()
            .filter(|(name, _)| name == "browser-vault-changed")
            .collect();
        assert_eq!(changed.len(), 1);
        assert_eq!(changed[0].1, serde_json::Value::Null);
    }

    #[test]
    fn complete_manual_selected_and_picker_commands_finalize_before_binding_and_replay() {
        for route in 0..3 {
            let app = app();
            let result = invoke(&app, route).unwrap();
            assert!(matches!(result.status, vault::AutoTypeOtpStatus::Completed));
            assert_consumed(&result.state);
            let events = log(&app);
            let position = |name| events.iter().position(|event| *event == name).unwrap();
            assert!(position("admit") < position("finalize"));
            assert!(position("finalize") < position("consume"));
            assert!(position("consume") < position("bind"));
            assert!(position("bind") < position("minimize"));
            assert!(position("minimize") < position("run_attempt"));
            assert!(started(&app));
            assert_eq!(app.controls.lock().unwrap().consumed, 1);
            drop_guards(&app);
        }
    }
    #[test]
    fn admission_and_precancellation_refuse_before_preparation_for_all_three_commands() {
        for route in 0..3 {
            for admission in [false, true] {
                let app = app();
                {
                    let mut controls = app.controls.lock().unwrap();
                    controls.admission_fail = admission;
                    controls.precancel = !admission;
                }
                let result = invoke(&app, route);
                if admission {
                    assert!(result.is_err());
                } else {
                    assert!(matches!(
                        result.unwrap().status,
                        vault::AutoTypeOtpStatus::Cancelled
                    ));
                }
                assert!(!log(&app).iter().any(|name| name.starts_with("prepare_")));
                assert!(!log(&app).contains(&"finalize"));
                assert!(!started(&app));
                assert_eq!(app.controls.lock().unwrap().consumed, 0);
            }
        }
    }
    #[test]
    fn preparation_and_finalization_errors_do_not_bind_or_replay() {
        for route in 0..3 {
            for finalization in [false, true] {
                let app = app();
                {
                    let mut controls = app.controls.lock().unwrap();
                    controls.prepare_fail = !finalization;
                    controls.finalize_fail = finalization;
                }
                assert!(invoke(&app, route).is_err());
                assert!(!log(&app).contains(&"bind"));
                assert!(!started(&app));
                assert_eq!(app.controls.lock().unwrap().consumed, 0);
            }
        }
    }
    #[test]
    fn consumed_state_survives_cancelled_missing_window_minimize_and_replay_refusals() {
        for route in 0..3 {
            for failure in 0..4 {
                let app = app();
                {
                    let mut controls = app.controls.lock().unwrap();
                    match failure {
                        0 => controls.cancel_after_finalize = true,
                        1 => controls.main_exists = false,
                        2 => controls.minimize_fail = true,
                        _ => controls.run_fail = true,
                    }
                }
                let result = invoke(&app, route).unwrap();
                assert_consumed(&result.state);
                assert!(if failure == 0 {
                    matches!(result.status, vault::AutoTypeOtpStatus::Cancelled)
                } else {
                    matches!(result.status, vault::AutoTypeOtpStatus::Failed)
                });
                assert_eq!(app.controls.lock().unwrap().consumed, 1);
                assert!(!started(&app));
            }
        }
    }
    #[test]
    fn selected_override_and_bad_picker_requests_refuse_without_consumption() {
        let app = app();
        let config = app.state::<ConfigStore>();
        let vaults = app.state::<VaultSessions>();
        let session = app.state::<Mutex<VaultSession>>();
        assert!(commands::vault::auto_type(
            app.clone(),
            tauri::State(&config),
            tauri::State(&vaults),
            tauri::State(&session),
            Some("synthetic-session".into()),
            "synthetic-entry".into(),
            Some("synthetic-override".into()),
            Some("synthetic-request".into())
        )
        .is_err());
        assert!(commands::vault::autotype_pick(
            app.clone(),
            tauri::State(&config),
            tauri::State(&vaults),
            tauri::State(&session),
            "synthetic-session".into(),
            "synthetic-entry".into(),
            "wrong-request".into()
        )
        .is_err());
        assert_eq!(app.controls.lock().unwrap().consumed, 0);
        assert!(!log(&app).contains(&"finalize"));
        assert!(!started(&app));
    }
    #[test]
    fn ordinary_command_returns_no_masked_state_when_no_counter_is_consumed() {
        let app = app();
        app.controls.lock().unwrap().consume = false;
        let result = invoke(&app, 0).unwrap();
        assert!(result.state.is_none());
        assert!(started(&app));
        drop_guards(&app);
    }
    #[test]
    fn complete_global_runotp_sends_only_empty_notification_before_bound_replay() {
        for mode in [vault::AutoTypeMode::Default, vault::AutoTypeMode::Password] {
            let app = app();
            app.controls.lock().unwrap().global = GlobalKind::RunOtp;
            handle_matching_autotype_hotkey(&app, mode);
            changed_event(&app);
            let events = log(&app);
            assert!(
                events.iter().position(|e| *e == "consume").unwrap()
                    < events.iter().position(|e| *e == "bind").unwrap()
            );
            assert!(
                events.iter().position(|e| *e == "emit").unwrap()
                    < events.iter().position(|e| *e == "run_attempt").unwrap()
            );
            assert!(started(&app));
            assert_eq!(app.controls.lock().unwrap().consumed, 1);
            drop_guards(&app);
        }
    }
    #[test]
    fn global_consumption_notification_survives_replay_refusal_and_cancellation() {
        for refusal in [false, true] {
            let app = app();
            {
                let mut c = app.controls.lock().unwrap();
                c.global = GlobalKind::RunOtp;
                c.run_fail = refusal;
                c.cancel_after_finalize = !refusal;
            }
            handle_matching_autotype_hotkey(&app, vault::AutoTypeMode::Default);
            changed_event(&app);
            assert_eq!(app.controls.lock().unwrap().consumed, 1);
            assert!(!started(&app));
        }
    }
    #[test]
    fn complete_global_picker_shows_metadata_and_plain_run_avoids_consumption_notification() {
        for picker in [false, true] {
            let app = app();
            if picker {
                app.controls.lock().unwrap().global = GlobalKind::Pick;
            }
            handle_matching_autotype_hotkey(&app, vault::AutoTypeMode::Default);
            assert_eq!(app.controls.lock().unwrap().consumed, 0);
            assert!(!app
                .controls
                .lock()
                .unwrap()
                .events
                .iter()
                .any(|(name, _)| name == "browser-vault-changed"));
            if picker {
                assert!(log(&app).contains(&"focus"));
                assert!(!started(&app));
            } else {
                assert!(started(&app));
                drop_guards(&app);
            }
        }
    }
    #[test]
    fn global_config_foreground_admission_and_preparation_failures_stop_dispatch() {
        for failure in 0..4 {
            let app = app();
            match failure {
                0 => {
                    *app.state::<ConfigStore>().0.lock().unwrap() =
                        Err("SYNTHETIC_CONFIG_REFUSED".into())
                }
                1 => platform::focus::FOREGROUND.with(|flag| flag.set(false)),
                2 => app.controls.lock().unwrap().admission_fail = true,
                _ => app.controls.lock().unwrap().prepare_fail = true,
            }
            handle_matching_autotype_hotkey(&app, vault::AutoTypeMode::Default);
            assert!(!started(&app));
            assert_eq!(app.controls.lock().unwrap().consumed, 0);
            assert!(!log(&app).contains(&"bind"));
        }
    }
    #[test]
    fn complete_menu_consumption_updates_only_admitted_origin_and_keeps_action_permit_in_guard() {
        let app = app();
        let before = entry_menu::seed(&app);
        ready(entry_menu::invoke(&app, 3)).unwrap();
        changed_event(&app);
        let after = entry_menu::snapshot(&app).unwrap();
        assert_eq!(after.id, before.id);
        assert_eq!(after.expires, before.expires);
        assert_eq!(after.phase, before.phase);
        assert_eq!(after.origins[0].0, before.origins[0].0);
        assert_eq!(after.origins[0].1, (uuid::Uuid::from_u128(1), 4));
        assert_eq!(after.origins[1], before.origins[1]);
        assert!(started(&app));
        assert!(poll_guard(&app));
        assert_eq!(app.controls.lock().unwrap().guards.len(), 1);
        drop_guards(&app);
        assert!(entry_menu::snapshot(&app).is_none());
    }
    #[test]
    fn menu_postconsumption_stale_expired_phase_and_wrong_origin_refusals_keep_consumption_without_replay(
    ) {
        for mutation in 0..4 {
            let app = app();
            entry_menu::seed(&app);
            let captured = app.clone();
            app.controls.lock().unwrap().post_finalize =
                Some(Box::new(move || entry_menu::mutate(&captured, mutation)));
            assert!(ready(entry_menu::invoke(&app, 3)).is_err());
            changed_event(&app);
            assert_eq!(app.controls.lock().unwrap().consumed, 1);
            assert!(!started(&app));
            assert!(!log(&app).contains(&"bind"));
        }
    }
    #[test]
    fn menu_execution_refusal_keeps_consumption_and_releases_owned_permit() {
        let app = app();
        entry_menu::seed(&app);
        app.controls.lock().unwrap().run_fail = true;
        assert!(ready(entry_menu::invoke(&app, 3)).is_err());
        changed_event(&app);
        assert_eq!(app.controls.lock().unwrap().consumed, 1);
        assert!(!started(&app));
        assert!(entry_menu::snapshot(&app).is_none());
    }
    #[test]
    fn menu_early_refusals_do_not_prepare_or_consume() {
        for failure in 0..6 {
            let app = app();
            entry_menu::seed(&app);
            let revision = if failure == 0 { 2 } else { 3 };
            match failure {
                1 => app.controls.lock().unwrap().restore_allowed = false,
                2 => app.controls.lock().unwrap().precancel = true,
                3 => app.controls.lock().unwrap().entry_exists = false,
                4 => entry_menu::mutate(&app, 1),
                5 => app.controls.lock().unwrap().vault_allowed = false,
                _ => {}
            }
            assert!(ready(entry_menu::invoke(&app, revision)).is_err());
            assert_eq!(app.controls.lock().unwrap().consumed, 0);
            assert!(!log(&app).contains(&"finalize"));
            assert!(!started(&app));
        }
    }
    #[test]
    fn menu_replay_guard_rechecks_focus_origin_and_activity_until_owned_drop() {
        for failure in 0..3 {
            let app = app();
            entry_menu::seed(&app);
            ready(entry_menu::invoke(&app, 3)).unwrap();
            match failure {
                0 => app.controls.lock().unwrap().focus_current = false,
                1 => app.state::<Mutex<VaultSession>>().lock().unwrap().revision += 1,
                _ => entry_menu::mutate(&app, 1),
            }
            assert!(!poll_guard(&app));
            assert!(entry_menu::snapshot(&app).is_some());
            drop_guards(&app);
            assert!(entry_menu::snapshot(&app).is_none());
        }
    }
}
