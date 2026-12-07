#![allow(dead_code, unused_imports, non_snake_case, clippy::type_complexity)]
use std::sync::{
    atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering},
    Arc, Mutex,
};
mod config {
    use super::*;
    pub struct ConfigStore {
        pub enabled: AtomicU8,
        pub seconds: std::sync::atomic::AtomicU32,
        pub app_seconds: std::sync::atomic::AtomicU32,
        pub after_time: AtomicBool,
        pub always_exit: AtomicBool,
        pub fail: AtomicBool,
    }
    impl Default for ConfigStore {
        fn default() -> Self {
            Self {
                enabled: AtomicU8::new(7),
                seconds: std::sync::atomic::AtomicU32::new(1),
                app_seconds: std::sync::atomic::AtomicU32::new(0),
                after_time: AtomicBool::new(false),
                always_exit: AtomicBool::new(false),
                fail: AtomicBool::new(false),
            }
        }
    }
    impl ConfigStore {
        pub fn get(&self) -> Result<AppConfig, String> {
            if self.fail.load(Ordering::SeqCst) {
                Err("synthetic-config-refusal".into())
            } else {
                Ok(AppConfig {
                    general: General {
                        language: "en".into(),
                    },
                    security: Security {
                        auto_save_on_close: false,
                        always_exit_instead_of_locking: self.always_exit.load(Ordering::SeqCst),
                        exit_instead_of_locking_after_time: self.after_time.load(Ordering::SeqCst),
                        remember_password: false,
                        minimize_after_locking: true,
                    },
                    rpc: Rpc {
                        keep_session_after_lock: false,
                    },
                })
            }
        }
        pub fn native_lock_preferences(
            &self,
            timed: bool,
        ) -> Result<(bool, bool, bool, bool), String> {
            let config = self.get()?;
            let exiting = config.security.always_exit_instead_of_locking
                || timed && config.security.exit_instead_of_locking_after_time;
            Ok((
                config.security.auto_save_on_close,
                !exiting && config.rpc.keep_session_after_lock,
                config.security.remember_password,
                config.security.minimize_after_locking,
            ))
        }
        pub fn native_dialog_english(&self) -> Result<bool, String> {
            self.get().map(|config| config.general.language == "en")
        }
        pub fn try_system_lock_preferences(&self) -> Option<u8> {
            self.system_lock_preferences().ok()
        }
        pub fn idle_lock_preferences(&self) -> Result<(u32, bool, bool), String> {
            if self.fail.load(Ordering::SeqCst) {
                return Err("synthetic-config-refusal".into());
            }
            Ok((
                self.seconds.load(Ordering::SeqCst),
                self.after_time.load(Ordering::SeqCst),
                self.always_exit.load(Ordering::SeqCst),
            ))
        }
        pub fn system_lock_preferences(&self) -> Result<u8, String> {
            if self.fail.load(Ordering::SeqCst) {
                Err("synthetic-config-refusal".into())
            } else {
                Ok(self.enabled.load(Ordering::SeqCst))
            }
        }
        pub fn application_idle_seconds(&self) -> Result<u32, String> {
            if self.fail.load(Ordering::SeqCst) {
                return Err("synthetic-config-refusal".into());
            }
            Ok(self.app_seconds.load(Ordering::SeqCst))
        }
        pub fn entry_list_deref_settings(
            &self,
        ) -> Result<crate::vault::EntryListDerefOptions, String> {
            Ok(crate::vault::EntryListDerefOptions {
                enabled: true,
                asynchronous: true,
                and_refs: false,
            })
        }
    }
    pub struct General {
        pub language: String,
    }
    pub struct AppConfig {
        pub general: General,
        pub security: Security,
        pub rpc: Rpc,
    }
    pub struct Rpc {
        pub keep_session_after_lock: bool,
    }
    pub struct Security {
        pub auto_save_on_close: bool,
        pub always_exit_instead_of_locking: bool,
        pub exit_instead_of_locking_after_time: bool,
        pub remember_password: bool,
        pub minimize_after_locking: bool,
    }
}
mod vault {
    use super::*;
    #[derive(Default)]
    pub struct SessionEndSignal(pub AtomicBool);
    impl SessionEndSignal {
        pub fn is_pending(&self) -> bool {
            !self.0.load(Ordering::SeqCst)
        }
    }
    pub struct Tab {
        pub session_id: String,
        pub path: String,
    }
    #[derive(Clone, Copy)]
    pub struct EntryListDerefOptions {
        pub enabled: bool,
        pub asynchronous: bool,
        pub and_refs: bool,
    }
    #[derive(Debug)]
    pub struct EntryListValuesResult {
        pub revision: u64,
    }
    #[derive(Default)]
    pub struct ProjectionControl {
        pub entered: AtomicBool,
        pub gate: Mutex<Option<std::sync::mpsc::Receiver<()>>>,
    }
    pub struct VaultSession {
        pub control: Arc<ProjectionControl>,
        pub open: AtomicBool,
    }
    impl Default for VaultSession {
        fn default() -> Self {
            Self {
                control: Arc::new(ProjectionControl::default()),
                open: AtomicBool::new(false),
            }
        }
    }
    impl VaultSession {
        pub fn is_open(&self) -> bool {
            self.open.load(Ordering::SeqCst)
        }
        pub fn entry_list_values(
            &self,
            _ids: &[String],
            _columns: &[String],
            _options: EntryListDerefOptions,
            revision: u64,
            cancelled: &dyn Fn() -> bool,
        ) -> Result<EntryListValuesResult, String> {
            self.control.entered.store(true, Ordering::Release);
            if let Some(gate) = self.control.gate.lock().unwrap().take() {
                gate.recv().unwrap();
            }
            if cancelled() {
                Err("ENTRY_LIST_CANCELLED".into())
            } else {
                Ok(EntryListValuesResult { revision })
            }
        }
    }
    pub struct VaultSessions {
        pub origins: Mutex<Vec<(String, uuid::Uuid)>>,
        pub closing: AtomicBool,
        pub fail: AtomicBool,
        pub active_id: Mutex<Option<String>>,
        pub signal: Arc<SessionEndSignal>,
    }
    impl Default for VaultSessions {
        fn default() -> Self {
            Self {
                origins: Mutex::new(vec![("synthetic-owner".into(), uuid::Uuid::new_v4())]),
                closing: AtomicBool::new(false),
                fail: AtomicBool::new(false),
                active_id: Mutex::new(Some("synthetic-owner".into())),
                signal: Arc::new(SessionEndSignal::default()),
            }
        }
    }
    impl VaultSessions {
        pub fn active_id(&self) -> Option<String> {
            self.active_id.lock().unwrap().clone()
        }
        pub fn watch_active_end(&self, _: impl FnOnce() + Send + 'static) -> Arc<SessionEndSignal> {
            self.signal.clone()
        }
        pub fn list(&self, _: &VaultSession) -> Vec<Tab> {
            self.origins
                .lock()
                .unwrap()
                .iter()
                .map(|(id, _)| Tab {
                    session_id: id.clone(),
                    path: "synthetic-path.kdbx".into(),
                })
                .collect()
        }
        pub fn with_empty_workspace<T>(
            &self,
            active: &VaultSession,
            action: impl FnOnce() -> T,
        ) -> Option<T> {
            (!active.is_open() && self.origins.lock().unwrap().is_empty()).then(action)
        }
        pub fn close_session_ids(&self) -> Result<Vec<String>, String> {
            if self.fail.load(Ordering::SeqCst) {
                return Err("synthetic-registry-refusal".into());
            }
            Ok(self
                .origins
                .lock()
                .unwrap()
                .iter()
                .map(|x| x.0.clone())
                .collect())
        }
        pub fn is_closing(&self) -> bool {
            self.closing.load(Ordering::Acquire)
        }
        pub fn quick_find_closing(&self) -> bool {
            self.is_closing()
        }
        pub fn try_workspace_lock_origins(
            &self,
            _: &VaultSession,
        ) -> Option<Vec<(String, uuid::Uuid)>> {
            if self.fail.load(Ordering::Acquire) {
                return None;
            }
            self.origins.try_lock().ok().map(|origins| origins.clone())
        }
        pub fn workspace_lock_origins(
            &self,
            _active: &VaultSession,
        ) -> Result<Vec<(String, uuid::Uuid)>, String> {
            if self.fail.load(Ordering::SeqCst) {
                Err("synthetic-registry-refusal".into())
            } else {
                Ok(self.origins.lock().unwrap().clone())
            }
        }
        pub fn with_session_mut<T>(
            &self,
            active: &mut VaultSession,
            id: Option<&str>,
            read: impl FnOnce(&mut VaultSession) -> Result<T, String>,
        ) -> Result<T, String> {
            if id == Some("synthetic-owner") {
                read(active)
            } else {
                Err("synthetic-owner-missing".into())
            }
        }
    }
    pub mod close {
        use super::*;
        pub const CANCELLED: &str = "VAULT_CLOSE_CANCELLED:";
        pub const BUSY: &str = "VAULT_CLOSE_BUSY:";
        pub const CHANGED: &str = "VAULT_CLOSE_CHANGED:";
        pub enum CloseTarget {
            All { keep_rpc: bool },
        }
        pub enum CloseDecision {
            Discard,
        }
        pub struct ClosePrompt;
        // Scheduling-only seam: native close/tests separately execute the real
        // save transaction's two admission boundaries against temporary KDBX.
        pub async fn close_with_save_admitted<P, PF, A>(
            vaults: &VaultSessions,
            active: &Mutex<VaultSession>,
            target: CloseTarget,
            auto_save: bool,
            mut prompt: P,
            mut admit: A,
        ) -> Result<(), String>
        where
            P: FnMut(ClosePrompt) -> PF,
            PF: std::future::Future<Output = Result<CloseDecision, String>>,
            A: FnMut(&VaultSession) -> Result<(), String>,
        {
            let CloseTarget::All { keep_rpc } = target;
            assert!(!keep_rpc);
            assert!(!auto_save);
            admit(&active.lock().unwrap())?;
            prompt(ClosePrompt).await?;
            admit(&active.lock().unwrap())?;
            vaults.origins.lock().unwrap().clear();
            Ok(())
        }
    }
}
mod tauri {
    use super::*;
    use std::{
        any::{Any, TypeId},
        collections::HashMap,
        ops::Deref,
    };
    pub trait Manager {}
    pub trait Emitter {}
    #[derive(Clone)]
    pub struct AppHandle(pub Arc<Inner>);
    pub struct Inner {
        states: Mutex<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
        pub events: Mutex<Vec<serde_json::Value>>,
        pub emit_fail: AtomicBool,
        pub window: AtomicBool,
        pub dispatch_fail: AtomicBool,
        pub exits: AtomicUsize,
        pub cleared: AtomicUsize,
        pub visible: AtomicBool,
        pub focused: AtomicBool,
        pub minimized: AtomicUsize,
    }
    impl AppHandle {
        pub fn new() -> Self {
            Self(Arc::new(Inner {
                states: Default::default(),
                events: Default::default(),
                emit_fail: Default::default(),
                window: AtomicBool::new(true),
                dispatch_fail: Default::default(),
                exits: Default::default(),
                cleared: Default::default(),
                visible: AtomicBool::new(true),
                focused: AtomicBool::new(true),
                minimized: Default::default(),
            }))
        }
        pub fn exit(&self, code: i32) {
            assert_eq!(code, 0);
            self.0.exits.fetch_add(1, Ordering::SeqCst);
        }
        pub fn emit(&self, _: &str, _: ()) -> Result<(), ()> {
            Ok(())
        }
        pub fn manage<T: Any + Send + Sync>(&self, value: T) {
            self.0
                .states
                .lock()
                .unwrap()
                .insert(TypeId::of::<T>(), Arc::new(value));
        }
        pub fn try_state<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
            self.0
                .states
                .lock()
                .unwrap()
                .get(&TypeId::of::<T>())
                .cloned()?
                .downcast()
                .ok()
        }
        pub fn state<T: Any + Send + Sync>(&self) -> Arc<T> {
            self.try_state().expect("synthetic managed state")
        }
        pub fn get_webview_window(&self, label: &str) -> Option<WebviewWindow> {
            if self.0.window.load(Ordering::SeqCst) && label == "main" {
                Some(WebviewWindow {
                    app: self.clone(),
                    label: label.into(),
                })
            } else {
                None
            }
        }
        pub fn run_on_main_thread(
            &self,
            callback: impl FnOnce() + Send + 'static,
        ) -> Result<(), ()> {
            if self.0.dispatch_fail.load(Ordering::SeqCst) {
                Err(())
            } else {
                callback();
                Ok(())
            }
        }
        pub fn emit_to(
            &self,
            label: &str,
            name: &str,
            payload: impl serde::Serialize,
        ) -> Result<(), ()> {
            assert_eq!(label, "main");
            assert!([
                "workspace-lock-request",
                "background-idle-lock",
                "background-idle-capability",
                "background-system-lock"
            ]
            .contains(&name));
            if self.0.emit_fail.load(Ordering::SeqCst) {
                Err(())
            } else {
                self.0
                    .events
                    .lock()
                    .unwrap()
                    .push(serde_json::to_value(payload).unwrap());
                Ok(())
            }
        }
    }
    impl Manager for AppHandle {}
    impl Emitter for AppHandle {}
    #[derive(Clone)]
    pub struct WebviewWindow {
        pub app: AppHandle,
        pub label: String,
    }
    pub struct ExitRequestApi(pub AtomicBool);
    impl ExitRequestApi {
        pub fn prevent_exit(&self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }
    pub struct Hwnd(pub crate::fake_windows::HWND);
    impl WebviewWindow {
        pub fn is_minimized(&self) -> Result<bool, ()> {
            Ok(self.app.0.minimized.load(Ordering::SeqCst) != 0)
        }
        pub fn run_on_main_thread(&self, action: impl FnOnce() + Send + 'static) -> Result<(), ()> {
            self.app.run_on_main_thread(action)
        }
        pub fn is_visible(&self) -> Result<bool, ()> {
            Ok(self.app.0.visible.load(Ordering::SeqCst))
        }
        pub fn is_focused(&self) -> Result<bool, ()> {
            Ok(self.app.0.focused.load(Ordering::SeqCst))
        }
        pub fn minimize(&self) -> Result<(), ()> {
            self.app.0.minimized.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
        pub fn show(&self) -> Result<(), ()> {
            Ok(())
        }
        pub fn unminimize(&self) -> Result<(), ()> {
            Ok(())
        }
        pub fn set_focus(&self) -> Result<(), ()> {
            Ok(())
        }
        pub fn label(&self) -> &str {
            &self.label
        }
        pub fn app_handle(&self) -> &AppHandle {
            &self.app
        }
        pub fn hwnd(&self) -> Result<Hwnd, ()> {
            Ok(Hwnd(1usize as crate::fake_windows::HWND))
        }
    }
    impl Manager for WebviewWindow {}
    pub enum RunEvent<'a> {
        ExitRequested {
            api: &'a ExitRequestApi,
            code: Option<i32>,
        },
        Exit,
        Resumed,
    }
    pub struct State<'a, T>(pub &'a T);
    impl<T> Deref for State<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            self.0
        }
    }
    pub mod async_runtime {
        pub fn spawn(task: impl std::future::Future<Output = ()> + Send + 'static) {
            static RUNTIME: std::sync::OnceLock<tokio::runtime::Runtime> =
                std::sync::OnceLock::new();
            RUNTIME
                .get_or_init(|| {
                    tokio::runtime::Builder::new_multi_thread()
                        .enable_all()
                        .build()
                        .unwrap()
                })
                .spawn(task);
        }
    }
}
mod fake_windows {
    use super::*;
    pub type HWND = *mut std::ffi::c_void;
    pub type LPARAM = isize;
    pub type LRESULT = isize;
    pub type WPARAM = usize;
    pub type Callback =
        unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM, usize, usize) -> LRESULT;
    pub struct Api {
        pub subclass_ok: bool,
        pub wts_ok: bool,
        pub data: usize,
        pub register: usize,
        pub unregister: usize,
        pub removed: usize,
        pub delegated: usize,
    }
    pub static API: Mutex<Api> = Mutex::new(Api {
        subclass_ok: true,
        wts_ok: true,
        data: 0,
        register: 0,
        unregister: 0,
        removed: 0,
        delegated: 0,
    });
    pub fn reset() {
        *API.lock().unwrap() = Api {
            subclass_ok: true,
            wts_ok: true,
            data: 0,
            register: 0,
            unregister: 0,
            removed: 0,
            delegated: 0,
        };
    }
    pub unsafe fn SetWindowSubclass(
        _hwnd: HWND,
        _callback: Option<Callback>,
        _id: usize,
        data: usize,
    ) -> i32 {
        let mut api = API.lock().unwrap();
        if api.subclass_ok {
            api.data = data;
            1
        } else {
            0
        }
    }
    pub unsafe fn RemoveWindowSubclass(
        _hwnd: HWND,
        _callback: Option<Callback>,
        _id: usize,
    ) -> i32 {
        API.lock().unwrap().removed += 1;
        1
    }
    pub unsafe fn DefSubclassProc(
        _hwnd: HWND,
        _message: u32,
        _wparam: WPARAM,
        _lparam: LPARAM,
    ) -> LRESULT {
        API.lock().unwrap().delegated += 1;
        23
    }
    pub unsafe fn WTSRegisterSessionNotification(_hwnd: HWND, flags: u32) -> i32 {
        assert_eq!(flags, 0);
        let mut api = API.lock().unwrap();
        api.register += 1;
        i32::from(api.wts_ok)
    }
    pub unsafe fn WTSUnRegisterSessionNotification(_hwnd: HWND) -> i32 {
        API.lock().unwrap().unregister += 1;
        1
    }
}
mod system_lock {
    // PRODUCTION_SYSTEM_LOCK
    // The non-desktop selector has no native minimize capability. Desktop
    // selectors retain the complete production helper and activity lifetime.
    #[cfg(not(feature = "fixture-desktop"))]
    pub(crate) fn minimize_automatically(
        _window: &crate::tauri::WebviewWindow,
    ) -> Result<(), String> {
        Err("WINDOW_ACTION_UNAVAILABLE".into())
    }
    pub(crate) fn fixture_ticket(app: &crate::tauri::AppHandle) -> String {
        let state = app.state::<SystemLockState>();
        state.supported.store(7, Ordering::Release);
        let id = uuid::Uuid::new_v4().to_string();
        let origins = app
            .state::<crate::vault::VaultSessions>()
            .origins
            .lock()
            .unwrap()
            .clone();
        *state.ticket.lock().unwrap() = Some(Ticket {
            created_at: std::time::Instant::now(),
            id: id.clone(),
            reasons: 7,
            origins,
        });
        id
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        fn make_app() -> crate::tauri::AppHandle {
            let app = crate::new_app();
            app.state::<SystemLockState>()
                .supported
                .store(7, Ordering::Release);
            app
        }
        #[test]
        fn capabilities_are_main_only_and_follow_all_flag_masks() {
            let app = make_app();
            for flags in 0..8 {
                app.state::<SystemLockState>()
                    .supported
                    .store(flags, Ordering::Release);
                let window = app.get_webview_window("main").unwrap();
                let caps = system_lock_capabilities(window);
                assert_eq!(
                    (
                        caps.session_switch,
                        caps.suspend,
                        caps.remote_control_change
                    ),
                    (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0)
                );
            }
            let caps = system_lock_capabilities(crate::tauri::WebviewWindow {
                app,
                label: "settings".into(),
            });
            assert!(!caps.session_switch && !caps.suspend && !caps.remote_control_change);
        }
        #[test]
        fn ticket_is_one_use_and_wrong_ids_leave_it_owned() {
            let app = make_app();
            let state = app.state::<SystemLockState>();
            *state.ticket.lock().unwrap() = Some(Ticket {
                created_at: std::time::Instant::now(),
                id: "synthetic-ticket".into(),
                reasons: 1,
                origins: vec![],
            });
            assert!(take(&app, "foreign").is_none());
            assert!(state.ticket.lock().unwrap().is_some());
            assert!(take(&app, "synthetic-ticket").is_some());
            assert!(take(&app, "synthetic-ticket").is_none());
        }
        #[test]
        fn ticket_policy_requires_a_current_supported_enabled_reason_and_exact_workspace() {
            let app = make_app();
            let state = app.state::<SystemLockState>();
            let config = app.state::<crate::config::ConfigStore>();
            let vaults = app.state::<crate::vault::VaultSessions>();
            let active = app.state::<Mutex<crate::vault::VaultSession>>();
            let origins = vaults.origins.lock().unwrap().clone();
            for reasons in 1..8 {
                for supported in 0..8 {
                    for enabled in 0..8 {
                        state.supported.store(supported, Ordering::Release);
                        config.enabled.store(enabled, Ordering::Release);
                        let ticket = Ticket {
                            created_at: std::time::Instant::now(),
                            id: "synthetic".into(),
                            reasons,
                            origins: origins.clone(),
                        };
                        assert_eq!(
                            ticket.current(&app, &vaults, &active.lock().unwrap()),
                            reasons & supported & enabled != 0,
                            "current common reason mask"
                        );
                    }
                }
            }
            state.supported.store(7, Ordering::Release);
            config.enabled.store(7, Ordering::Release);
            let ticket = Ticket {
                created_at: std::time::Instant::now(),
                id: "synthetic".into(),
                reasons: 7,
                origins,
            };
            vaults.origins.lock().unwrap()[0].1 = uuid::Uuid::new_v4();
            assert!(!ticket.current(&app, &vaults, &active.lock().unwrap()));
            vaults.origins.lock().unwrap().clear();
            assert!(!ticket.current(&app, &vaults, &active.lock().unwrap()));
        }
        #[cfg(feature = "fixture-windows")]
        #[test]
        fn message_reason_accepts_only_the_documented_scalar_notifications() {
            for value in [2, 6, 7] {
                assert_eq!(message_reason(0x02b1, value), SESSION);
            }
            for value in [3, 4, 9] {
                assert_eq!(message_reason(0x02b1, value), REMOTE);
            }
            for value in [0, 4] {
                assert_eq!(message_reason(0x0218, value), SUSPEND);
            }
            assert_eq!(message_reason(0x0011, usize::MAX), SESSION);
            for value in [0, 1, 5, 8, 10, usize::MAX] {
                assert_eq!(message_reason(0x02b1, value), 0);
            }
            for value in [1, 2, 3, 5, 7, 18, usize::MAX] {
                assert_eq!(message_reason(0x0218, value), 0);
            }
            assert_eq!(message_reason(0x1234, 7), 0);
        }
        #[cfg(feature = "fixture-windows")]
        #[tokio::test]
        async fn burst_notifications_coalesce_in_one_real_blocking_worker() {
            let app = make_app();
            let active = app.state::<Mutex<crate::vault::VaultSession>>();
            let held = active.lock().unwrap();
            notify(&app, 1);
            notify(&app, 2);
            notify(&app, 4);
            let state = app.state::<SystemLockState>();
            assert!(state.ticket.lock().unwrap().is_none());
            assert!(app.0.events.lock().unwrap().is_empty());
            assert!(!state.queued.load(Ordering::Acquire));
            drop(held);
            notify(&app, 7);
            notify(&app, 2);
            notify(&app, 4);
            assert!(state.queued.load(Ordering::Acquire));
            crate::settle_worker().await;
            assert!(state.ticket.lock().unwrap().is_none());
            let events = app.0.events.lock().unwrap();
            assert_eq!(events.len(), 2);
            assert_eq!(events[0]["phase"], "closing");
            assert_eq!(events[1]["phase"], "closed");
            assert_eq!(
                events[1]["closedSessionIds"],
                serde_json::json!(["synthetic-owner"])
            );
            assert_eq!(
                app.state::<crate::commands::CloseControl>()
                    .prompts
                    .load(Ordering::Acquire),
                1
            );
            assert!(app
                .state::<crate::vault::VaultSessions>()
                .origins
                .lock()
                .unwrap()
                .is_empty());
            assert!(!state.queued.load(Ordering::Acquire));
        }
        #[cfg(feature = "fixture-windows")]
        #[tokio::test]
        async fn unsupported_disabled_empty_closing_and_failed_emits_never_leave_a_ticket() {
            for case in 0..5 {
                let app = make_app();
                match case {
                    0 => app
                        .state::<SystemLockState>()
                        .supported
                        .store(0, Ordering::Release),
                    1 => app
                        .state::<crate::config::ConfigStore>()
                        .enabled
                        .store(0, Ordering::Release),
                    2 => app
                        .state::<crate::vault::VaultSessions>()
                        .origins
                        .lock()
                        .unwrap()
                        .clear(),
                    3 => app
                        .state::<crate::vault::VaultSessions>()
                        .closing
                        .store(true, Ordering::Release),
                    _ => app.0.emit_fail.store(true, Ordering::Release),
                };
                notify(&app, 7);
                crate::settle_worker().await;
                assert!(app
                    .state::<SystemLockState>()
                    .ticket
                    .lock()
                    .unwrap()
                    .is_none());
                assert!(app.0.events.lock().unwrap().is_empty());
            }
        }
    }
}
mod entry_list_command {
    // PRODUCTION_ENTRY_LIST_COMMAND
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn replacement_cancel_and_old_drop_preserve_the_new_permit_even_for_equal_ids() {
            let state = EntryListValuesState::default();
            let id = uuid::Uuid::new_v4();
            let first = state.begin(id).unwrap();
            let second = state.begin(id).unwrap();
            assert!(first.cancelled.load(Ordering::Acquire));
            drop(first);
            assert!(state.current.lock().unwrap().is_some());
            state.cancel(uuid::Uuid::new_v4());
            assert!(state.current.lock().unwrap().is_some());
            state.cancel(id);
            assert!(second.cancelled.load(Ordering::Acquire));
            assert!(state.current.lock().unwrap().is_none());
        }
        #[test]
        fn cancellation_requires_main_window_and_a_uuid_v4() {
            let app = crate::new_app();
            let state = app.state::<EntryListValuesState>();
            let main = app.get_webview_window("main").unwrap();
            assert!(cancel_entry_list_values(
                main.clone(),
                crate::tauri::State(&*state),
                "synthetic".into()
            )
            .is_err());
            assert!(cancel_entry_list_values(
                crate::tauri::WebviewWindow {
                    app,
                    label: "settings".into()
                },
                crate::tauri::State(&*state),
                uuid::Uuid::new_v4().to_string()
            )
            .is_err());
            assert!(cancel_entry_list_values(
                main,
                crate::tauri::State(&*state),
                uuid::Uuid::new_v4().to_string()
            )
            .is_ok());
        }
        async fn query(
            app: crate::tauri::AppHandle,
            label: &str,
            count: usize,
        ) -> Result<crate::vault::EntryListValuesResult, String> {
            entry_list_values(
                app.clone(),
                crate::tauri::WebviewWindow {
                    app,
                    label: label.into(),
                },
                "synthetic-owner".into(),
                17,
                vec!["synthetic-entry".into(); count],
                vec!["title".into()],
                uuid::Uuid::new_v4().to_string(),
            )
            .await
        }
        #[tokio::test]
        async fn command_main_limit_busy_and_success_paths_use_the_complete_body() {
            let app = crate::new_app();
            assert_eq!(
                query(app.clone(), "settings", 1).await.err().as_deref(),
                Some("ENTRY_LIST_MAIN_ONLY")
            );
            assert_eq!(
                query(app.clone(), "main", 257).await.err().as_deref(),
                Some("ENTRY_LIST_INVALID_REQUEST")
            );
            let active = app.state::<Mutex<crate::vault::VaultSession>>();
            let held = active.lock().unwrap();
            assert_eq!(
                query(app.clone(), "main", 1).await.err().as_deref(),
                Some("ENTRY_LIST_BUSY")
            );
            drop(held);
            assert_eq!(query(app, "main", 1).await.unwrap().revision, 17);
        }
        #[tokio::test]
        async fn cancelled_worker_returns_refusal_and_caller_abort_retains_the_live_permit() {
            for cancel in [false, true] {
                let app = crate::new_app();
                let active = app.state::<Mutex<crate::vault::VaultSession>>();
                let control = active.lock().unwrap().control.clone();
                let (release, gate) = std::sync::mpsc::channel();
                *control.gate.lock().unwrap() = Some(gate);
                let current = app.state::<EntryListValuesState>();
                let worker_app = app.clone();
                let worker = tokio::spawn(async move { query(worker_app, "main", 1).await });
                for _ in 0..200 {
                    if control.entered.load(Ordering::Acquire) {
                        break;
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(1)).await;
                }
                assert!(control.entered.load(Ordering::Acquire));
                let id = current.current.lock().unwrap().as_ref().unwrap().0;
                let mut worker = Some(worker);
                if cancel {
                    current.cancel(id);
                } else {
                    let handle = worker.take().unwrap();
                    handle.abort();
                    assert!(handle.await.unwrap_err().is_cancelled());
                    assert!(current.current.lock().unwrap().is_some());
                }
                release.send(()).unwrap();
                if cancel {
                    assert_eq!(
                        worker.take().unwrap().await.unwrap().err().as_deref(),
                        Some("ENTRY_LIST_CANCELLED")
                    );
                }
                crate::settle_worker().await;
                assert!(current.current.lock().unwrap().is_none());
            }
        }
    }
}
mod commands {
    pub mod clipboard {
        pub fn clear_our_copy_on_lock(app: &crate::tauri::AppHandle) -> Result<(), ()> {
            clear_our_copy_on_exit(app)
        }
        pub fn clear_our_copy_on_exit(app: &crate::tauri::AppHandle) -> Result<(), ()> {
            app.0
                .cleared
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if app
                .state::<super::CloseControl>()
                .exit_clear_failure
                .load(std::sync::atomic::Ordering::SeqCst)
            {
                return Err(());
            }
            Ok(())
        }
    }
    pub mod vault_close {
        use crate::tauri_plugin_dialog::{DialogExt, MessageDialogKind};
        use crate::{
            config::ConfigStore,
            vault::{
                close::{CloseDecision, ClosePrompt, CloseTarget},
                VaultSession, VaultSessions,
            },
        };
        use std::sync::{atomic::Ordering, Mutex};
        // PRODUCTION_CLOSE_SYSTEM_NATIVE
        // PRODUCTION_BACKGROUND_FINISH
        // PRODUCTION_BACKGROUND_FAILURE
        // PRODUCTION_CLOSE_SYSTEM_ADAPTER
        // PRODUCTION_CLOSE_IDLE_ADAPTER
        pub struct DialogActivity;
        impl DialogActivity {
            pub fn is_active() -> bool {
                false
            }
            pub fn new(_: crate::tauri::AppHandle) -> Self {
                Self
            }
        }
        pub async fn prompt(
            app: crate::tauri::AppHandle,
            _: ClosePrompt,
        ) -> Result<CloseDecision, String> {
            let control = app.state::<super::CloseControl>();
            control.prompts.fetch_add(1, Ordering::SeqCst);
            match control.change.load(Ordering::SeqCst) {
                1 => app
                    .state::<ConfigStore>()
                    .enabled
                    .store(0, Ordering::SeqCst),
                2 => {
                    app.state::<crate::system_lock::SystemLockState>();
                    app.state::<ConfigStore>()
                        .fail
                        .store(true, Ordering::SeqCst);
                }
                3 => {
                    app.state::<VaultSessions>().origins.lock().unwrap()[0].1 = uuid::Uuid::new_v4()
                }
                4 => return Err(crate::vault::close::CANCELLED.into()),
                _ => {}
            }
            Ok(CloseDecision::Discard)
        }
        pub async fn close_workspace(app: &crate::tauri::AppHandle, _: bool) -> Result<(), String> {
            app.state::<super::CloseControl>()
                .ordinary
                .fetch_add(1, Ordering::SeqCst);
            if let Some(error) = app
                .state::<super::CloseControl>()
                .exit_failure
                .lock()
                .unwrap()
                .clone()
            {
                return Err(error);
            }
            Ok(())
        }
        pub async fn close_workspace_after_copy(
            app: &crate::tauri::AppHandle,
            _: &crate::tauri::WebviewWindow,
            _: &str,
            _: bool,
        ) -> Result<(), String> {
            app.state::<super::CloseControl>()
                .copied
                .fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
    }
    #[derive(Default)]
    pub struct CloseControl {
        pub copied: std::sync::atomic::AtomicUsize,
        pub prompts: std::sync::atomic::AtomicUsize,
        pub cleaned: std::sync::atomic::AtomicUsize,
        pub ordinary: std::sync::atomic::AtomicUsize,
        pub change: std::sync::atomic::AtomicU8,
        pub exit_failure: std::sync::Mutex<Option<String>>,
        pub exit_clear_failure: std::sync::atomic::AtomicBool,
    }
    pub mod vault {
        use crate::config::ConfigStore;
        fn keep_rpc_session(_: &crate::tauri::AppHandle) -> bool {
            false
        }
        pub fn cleanup_closed_workspace(app: &crate::tauri::AppHandle) {
            app.state::<super::CloseControl>()
                .cleaned
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        // PRODUCTION_CLOSE_ALL_COMMAND
        #[cfg(test)]
        mod tests {
            use super::*;
            use std::sync::atomic::Ordering;
            #[cfg(feature = "fixture-desktop")]
            #[tokio::test]
            async fn copy_ticket_keeps_the_independent_desktop_route() {
                let app = crate::new_app();
                assert!(close_all_vaults(
                    app.clone(),
                    app.get_webview_window("main").unwrap(),
                    Some("synthetic-copy".into()),
                    None,
                    None,
                    None
                )
                .await
                .is_ok());
                let control = app.state::<super::super::CloseControl>();
                assert_eq!(control.copied.load(Ordering::SeqCst), 1);
                assert_eq!(control.ordinary.load(Ordering::SeqCst), 0);
                assert_eq!(control.cleaned.load(Ordering::SeqCst), 0);
            }
            #[tokio::test]
            async fn dual_tokens_and_foreign_window_refuse_before_ticket_consumption() {
                let app = crate::new_app();
                let id = crate::system_lock::fixture_ticket(&app);
                let main = app.get_webview_window("main").unwrap();
                assert!(close_all_vaults(
                    app.clone(),
                    main.clone(),
                    Some("synthetic-copy".into()),
                    Some(id.clone()),
                    None,
                    None
                )
                .await
                .is_err());
                assert!(close_all_vaults(
                    app.clone(),
                    crate::tauri::WebviewWindow {
                        app: app.clone(),
                        label: "settings".into()
                    },
                    None,
                    Some(id.clone()),
                    None,
                    None
                )
                .await
                .is_err());
                assert!(close_all_vaults(
                    app.clone(),
                    main,
                    None,
                    Some("foreign-ticket".into()),
                    None,
                    None
                )
                .await
                .is_err());
                assert!(crate::system_lock::take(&app, &id).is_some());
                assert_eq!(
                    app.state::<super::super::CloseControl>()
                        .prompts
                        .load(Ordering::SeqCst),
                    0
                );
            }
            #[tokio::test]
            async fn system_ticket_success_cleans_once_and_cannot_replay() {
                let app = crate::new_app();
                let id = crate::system_lock::fixture_ticket(&app);
                let main = app.get_webview_window("main").unwrap();
                assert!(close_all_vaults(
                    app.clone(),
                    main.clone(),
                    None,
                    Some(id.clone()),
                    None,
                    None
                )
                .await
                .is_ok());
                assert!(
                    close_all_vaults(app.clone(), main, None, Some(id), None, None)
                        .await
                        .is_err()
                );
                let control = app.state::<super::super::CloseControl>();
                assert_eq!(control.prompts.load(Ordering::SeqCst), 1);
                assert_eq!(control.cleaned.load(Ordering::SeqCst), 1);
                assert_eq!(control.ordinary.load(Ordering::SeqCst), 0);
            }
            #[tokio::test]
            async fn late_policy_workspace_and_cancel_refusals_preserve_sessions_and_skip_cleanup()
            {
                for change in 1..=4 {
                    let app = crate::new_app();
                    let id = crate::system_lock::fixture_ticket(&app);
                    let control = app.state::<super::super::CloseControl>();
                    control.change.store(change, Ordering::SeqCst);
                    assert!(close_all_vaults(
                        app.clone(),
                        app.get_webview_window("main").unwrap(),
                        None,
                        Some(id.clone()),
                        None,
                        None
                    )
                    .await
                    .is_err());
                    assert_eq!(control.prompts.load(Ordering::SeqCst), 1);
                    assert_eq!(control.cleaned.load(Ordering::SeqCst), 0);
                    assert_eq!(
                        app.state::<crate::vault::VaultSessions>()
                            .origins
                            .lock()
                            .unwrap()
                            .len(),
                        1
                    );
                    assert!(crate::system_lock::take(&app, &id).is_none());
                }
            }
            #[tokio::test]
            async fn stale_admission_refuses_before_prompt_and_ordinary_calls_keep_their_route() {
                let app = crate::new_app();
                let id = crate::system_lock::fixture_ticket(&app);
                app.state::<crate::config::ConfigStore>()
                    .enabled
                    .store(0, Ordering::SeqCst);
                assert!(close_all_vaults(
                    app.clone(),
                    app.get_webview_window("main").unwrap(),
                    None,
                    Some(id),
                    None,
                    None
                )
                .await
                .is_err());
                let control = app.state::<super::super::CloseControl>();
                assert_eq!(control.prompts.load(Ordering::SeqCst), 0);
                assert_eq!(control.cleaned.load(Ordering::SeqCst), 0);
                assert!(close_all_vaults(
                    app.clone(),
                    app.get_webview_window("main").unwrap(),
                    None,
                    None,
                    None,
                    None
                )
                .await
                .is_ok());
                assert_eq!(control.ordinary.load(Ordering::SeqCst), 1);
            }
        }
    }
}
mod platform {
    pub mod autotype {
        pub fn cancel_replay() {}
        pub fn window_state_auto_blocked() -> bool {
            false
        }
    }
    pub mod credential {
        pub static FORGOTTEN: std::sync::atomic::AtomicUsize =
            std::sync::atomic::AtomicUsize::new(0);
        pub fn forget(path: &str) -> Result<(), ()> {
            assert_eq!(path, "synthetic-path.kdbx");
            FORGOTTEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        }
    }
}
fn new_app() -> tauri::AppHandle {
    let app = tauri::AppHandle::new();
    app.manage(config::ConfigStore::default());
    app.manage(vault::VaultSessions::default());
    app.manage(Mutex::new(vault::VaultSession::default()));
    app.manage(system_lock::SystemLockState::default());
    app.manage(crate::idle_lock::IdleLockState::default());
    app.manage(crate::exit::ExitGate::default());
    app.manage(entry_list_command::EntryListValuesState::default());
    app.manage(commands::CloseControl::default());
    app
}
async fn settle_worker() {
    for _ in 0..30 {
        tokio::task::yield_now().await;
        tokio::time::sleep(std::time::Duration::from_millis(2)).await;
    }
}
// BEGIN_WINDOWS_TESTS
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subclass_refusal_and_wts_refusal_advertise_only_installed_capabilities() {
        for case in 0..2 {
            crate::fake_windows::reset();
            let app = crate::new_app();
            if case == 0 {
                crate::fake_windows::API.lock().unwrap().subclass_ok = false;
            } else {
                crate::fake_windows::API.lock().unwrap().wts_ok = false;
            }
            install(&app);
            let flags = app
                .state::<SystemLockState>()
                .supported
                .load(Ordering::Acquire);
            assert_eq!(flags, if case == 0 { 0 } else { SUSPEND });
            let data = crate::fake_windows::API.lock().unwrap().data;
            if data != 0 {
                assert_eq!(
                    unsafe { process_message(1usize as _, WM_NCDESTROY, 0, 0, data) },
                    23
                );
            }
        }
    }
    #[test]
    fn destroy_releases_the_owned_hook_and_disables_pending_tickets() {
        crate::fake_windows::reset();
        let app = crate::new_app();
        install(&app);
        assert_eq!(
            app.state::<SystemLockState>()
                .supported
                .load(Ordering::Acquire),
            7
        );
        let data = crate::fake_windows::API.lock().unwrap().data;
        assert_ne!(data, 0);
        assert_eq!(
            unsafe { window_proc(1usize as _, WM_NCDESTROY, 0, 0, SUBCLASS_ID, data) },
            23
        );
        let api = crate::fake_windows::API.lock().unwrap();
        assert_eq!((api.unregister, api.removed, api.delegated), (1, 1, 1));
        assert_eq!(
            app.state::<SystemLockState>()
                .supported
                .load(Ordering::Acquire),
            0
        );
    }
    #[tokio::test]
    async fn native_message_body_reads_no_foreign_payload_and_always_delegates() {
        crate::fake_windows::reset();
        let app = crate::new_app();
        install(&app);
        let data = crate::fake_windows::API.lock().unwrap().data;
        assert_eq!(
            unsafe { window_proc(1usize as _, 0x1234, 7, isize::MAX, SUBCLASS_ID, data) },
            23
        );
        assert_eq!(
            unsafe { window_proc(1usize as _, 0x02b1, 7, isize::MAX, SUBCLASS_ID, data) },
            23
        );
        crate::settle_worker().await;
        assert_eq!(app.0.events.lock().unwrap().len(), 1);
        assert_eq!(
            unsafe { process_message(1usize as _, 0x1234, 0, isize::MAX, 0) },
            23
        );
        assert_eq!(
            unsafe { process_message(1usize as _, WM_NCDESTROY, 0, 0, data) },
            23
        );
    }
}
// END_WINDOWS_TESTS

mod idle_lock {
    // PRODUCTION_IDLE_LOCK
    pub(crate) fn fixture_is_stopped(app: &crate::tauri::AppHandle) -> bool {
        *app.state::<IdleLockState>().control.stopped.lock().unwrap()
    }
    pub(crate) fn fixture_started(app: &crate::tauri::AppHandle, value: bool) {
        app.state::<IdleLockState>()
            .control
            .started
            .store(value, std::sync::atomic::Ordering::SeqCst);
    }
    pub(crate) fn fixture_is_started(app: &crate::tauri::AppHandle) -> bool {
        worker_started(app)
    }
    pub(crate) async fn fixture_request(
        window: crate::tauri::WebviewWindow,
    ) -> Result<Option<String>, String> {
        #[cfg(feature = "fixture-desktop")]
        {
            poll(window.app_handle())
        }
        #[cfg(not(feature = "fixture-desktop"))]
        {
            let _ = window;
            Ok(None)
        }
    }
    #[cfg(feature = "fixture-desktop")]
    pub(crate) fn fixture_abandon(app: &crate::tauri::AppHandle, id: &str) -> bool {
        worker::fixture_abandon(app, id)
    }
    #[cfg(feature = "fixture-desktop")]
    pub(crate) async fn fixture_run(app: &crate::tauri::AppHandle, id: &str) {
        worker::fixture_run(app, id).await;
    }
    #[cfg(feature = "fixture-desktop")]
    pub(crate) fn fixture_running(app: &crate::tauri::AppHandle) -> bool {
        app.state::<IdleLockState>().pending.lock().unwrap().running
    }
    #[cfg(feature = "fixture-desktop")]
    pub(crate) fn fixture_stop_and_drop(app: &crate::tauri::AppHandle) {
        worker::fixture_stop_and_drop(app);
    }
}
mod exit { // PRODUCTION_EXIT
    pub(crate) fn fixture_is_idle(app: &crate::tauri::AppHandle) -> bool {
        app.state::<ExitGate>().0.load(std::sync::atomic::Ordering::Acquire) == 0
    }
}

mod tauri_plugin_dialog {
    pub trait DialogExt {
        fn dialog(&self) -> Dialog;
    }
    impl DialogExt for crate::tauri::AppHandle {
        fn dialog(&self) -> Dialog {
            Dialog
        }
    }
    pub struct Dialog;
    pub enum MessageDialogKind {
        Error,
    }
    impl Dialog {
        pub fn message(self, _: impl Into<String>) -> Self {
            self
        }
        pub fn title(self, _: &str) -> Self {
            self
        }
        pub fn kind(self, _: MessageDialogKind) -> Self {
            self
        }
        pub fn parent(self, _: &crate::tauri::WebviewWindow) -> Self {
            self
        }
        pub fn show_with_result(self, callback: impl FnOnce(()) + Send + 'static) {
            callback(());
        }
    }
}
mod fake_input {
    use std::sync::Mutex;
    pub static SAMPLE: Mutex<(bool, u32, u64)> = Mutex::new((true, 1, 1000));
    pub fn set(available: bool, stamp: u32, now: u64) {
        *SAMPLE.lock().unwrap() = (available, stamp, now);
    }
    pub unsafe fn GetLastInputInfo<T>(info: *mut T) -> i32 {
        let sample = *SAMPLE.lock().unwrap();
        assert_eq!(info.cast::<u32>().read(), 8);
        if !sample.0 {
            return 0;
        }
        info.cast::<u32>().add(1).write(sample.1);
        1
    }
    pub unsafe fn GetTickCount64() -> u64 {
        SAMPLE.lock().unwrap().2
    }
}
// BEGIN_IDLE_WORKER_CONTROLS
#[cfg(feature = "fixture-desktop")]
pub(super) fn fixture_abandon(app: &crate::tauri::AppHandle, id: &str) -> bool {
    let Some(attempt) = Attempt::begin(app.clone(), id.into()) else {
        return false;
    };
    // The real Attempt destructor resets every watch after caller abort/unwind.
    assert!(Attempt::begin(app.clone(), id.into()).is_none());
    drop(attempt);
    true
}
#[cfg(feature = "fixture-desktop")]
pub(super) async fn fixture_run(app: &crate::tauri::AppHandle, id: &str) {
    let attempt = Attempt::begin(app.clone(), id.into()).expect("owned idle ticket");
    assert!(Attempt::begin(app.clone(), id.into()).is_none());
    attempt.run().await;
}
#[cfg(feature = "fixture-desktop")]
pub(super) fn fixture_stop_and_drop(app: &crate::tauri::AppHandle) {
    let control = app.state::<IdleLockState>().control.clone();
    stop(app);
    assert!(!wait(&control));
    drop(WorkerLifetime {
        control,
        app: app.clone(),
    });
}
// END_IDLE_WORKER_CONTROLS
#[cfg(test)]
mod idle_exit_tests {
    use super::*;
    fn make_app() -> tauri::AppHandle {
        fake_input::set(true, 7, 1000);
        let app = new_app();
        idle_lock::fixture_started(&app, cfg!(feature = "fixture-desktop"));
        app
    }
    fn window(app: &tauri::AppHandle) -> tauri::WebviewWindow {
        app.get_webview_window("main").unwrap()
    }
    async fn poll(app: &tauri::AppHandle, stamp: u32, now: u64) -> Option<String> {
        fake_input::set(true, stamp, now);
        idle_lock::fixture_request(window(app)).await.unwrap()
    }
    async fn ticket(app: &tauri::AppHandle) -> String {
        assert!(poll(app, 7, 1000).await.is_none());
        poll(app, 7, 2000).await.unwrap()
    }
    fn empty(app: &tauri::AppHandle) {
        app.state::<vault::VaultSessions>()
            .origins
            .lock()
            .unwrap()
            .clear();
    }
    #[cfg(all(feature = "fixture-desktop", feature = "fixture-windows"))]
    fn activity_app() -> (tauri::AppHandle, String) {
        let app = make_app();
        app.state::<config::ConfigStore>()
            .seconds
            .store(0, Ordering::SeqCst);
        app.state::<config::ConfigStore>()
            .app_seconds
            .store(2, Ordering::SeqCst);
        let id = uuid::Uuid::new_v4().to_string();
        let vaults = app.state::<vault::VaultSessions>();
        *vaults.origins.lock().unwrap() = vec![(id.clone(), uuid::Uuid::new_v4())];
        *vaults.active_id.lock().unwrap() = Some(id.clone());
        (app, id)
    }
    #[cfg(all(feature = "fixture-desktop", feature = "fixture-windows"))]
    fn observe(app: &tauri::AppHandle, id: &str) -> String {
        idle_lock::application_idle_lock_observe(window(app), id.into(), vec![id.into()])
            .unwrap()
            .unwrap()
    }
    #[cfg(all(feature = "fixture-desktop", feature = "fixture-windows"))]
    #[tokio::test]
    async fn application_lease_rejects_hidden_foreign_duplicate_stale_and_expired_activity() {
        let (app, id) = activity_app();
        assert!(poll(&app, 7, 1000).await.is_none());
        assert!(idle_lock::application_idle_lock_observe(
            window(&app),
            id.clone(),
            vec![id.clone(), id.clone()]
        )
        .unwrap()
        .is_none());
        let token = observe(&app, &id);
        app.0.visible.store(false, Ordering::SeqCst);
        assert!(!idle_lock::application_idle_lock_activity(window(&app), token.clone()).unwrap());
        app.0.visible.store(true, Ordering::SeqCst);
        assert!(!idle_lock::application_idle_lock_activity(
            window(&app),
            uuid::Uuid::new_v4().to_string()
        )
        .unwrap());
        fake_input::set(true, 9, 1500);
        assert!(idle_lock::application_idle_lock_activity(window(&app), token.clone()).unwrap());
        app.state::<vault::VaultSessions>()
            .signal
            .0
            .store(true, Ordering::SeqCst);
        assert!(!idle_lock::application_idle_lock_activity(window(&app), token).unwrap());
        let (app, id) = activity_app();
        let token = observe(&app, &id);
        fake_input::set(true, 7, 31_001);
        assert!(!idle_lock::application_idle_lock_activity(window(&app), token).unwrap());
    }
    #[cfg(all(feature = "fixture-desktop", feature = "fixture-windows"))]
    #[tokio::test]
    async fn application_expiry_is_not_pardoned_by_foreign_input_or_delayed_activity() {
        let (app, id) = activity_app();
        assert!(poll(&app, 7, 1000).await.is_none());
        let token = observe(&app, &id);
        fake_input::set(true, 99, 3000);
        assert!(!idle_lock::application_idle_lock_activity(window(&app), token).unwrap());
        let due = poll(&app, 100, 3000).await.unwrap();
        let ticket = idle_lock::take(&app, &due).unwrap();
        assert!(ticket.ready(&app));
        assert!(ticket.current(
            &app,
            &app.state::<vault::VaultSessions>(),
            &app.state::<Mutex<vault::VaultSession>>().lock().unwrap()
        ));
        fake_input::set(true, 101, 5501);
        assert!(!ticket.ready(&app));
    }
    #[cfg(all(feature = "fixture-desktop", feature = "fixture-windows"))]
    #[tokio::test]
    async fn native_worker_owns_one_attempt_and_retained_abort_restarts_period() {
        for change in [0, 3, 4] {
            let app = make_app();
            let id = ticket(&app).await;
            app.state::<commands::CloseControl>()
                .change
                .store(change, Ordering::SeqCst);
            idle_lock::fixture_run(&app, &id).await;
            assert!(!idle_lock::fixture_running(&app));
            let events = app.0.events.lock().unwrap();
            assert!(events.iter().any(|event| event["phase"] == "closing"));
            assert!(events
                .iter()
                .any(|event| event["phase"] == if change == 0 { "closed" } else { "retained" }));
            assert!(events
                .iter()
                .filter(|event| event["phase"] == "retained")
                .all(|event| event["closedSessionIds"].as_array().unwrap().is_empty()));
            drop(events);
            if change == 0 {
                assert_eq!(app.0.cleared.load(Ordering::SeqCst), 1);
                assert_eq!(app.0.minimized.load(Ordering::SeqCst), 1);
            } else {
                assert_eq!(app.0.cleared.load(Ordering::SeqCst), 0);
                assert!(poll(&app, 7, 3000).await.is_none());
                assert!(poll(&app, 7, 3999).await.is_none());
            }
        }
    }
    #[cfg(feature = "fixture-desktop")]
    #[test]
    fn native_worker_teardown_stops_wait_and_revokes_advertised_capability() {
        let app = make_app();
        idle_lock::fixture_stop_and_drop(&app);
        assert!(!idle_lock::global_idle_lock_supported(window(&app)));
        assert!(!idle_lock::application_idle_lock_supported(window(&app)));
        assert!(app
            .0
            .events
            .lock()
            .unwrap()
            .iter()
            .any(|event| event == &serde_json::Value::Bool(false)));
    }
    #[cfg(feature = "fixture-desktop")]
    #[test]
    fn native_worker_install_is_process_owned_and_stops_its_real_thread() {
        let app = make_app();
        idle_lock::fixture_started(&app, false);
        idle_lock::install(&app);
        assert!(idle_lock::fixture_is_started(&app));
        idle_lock::install(&app);
        idle_lock::stop(&app);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
        while idle_lock::fixture_is_started(&app) {
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(!idle_lock::application_idle_lock_supported(window(&app)));
    }
    #[test]
    fn capability_requires_main_window_and_successful_native_timestamp_probe() {
        let app = make_app();
        assert_eq!(
            idle_lock::global_idle_lock_supported(window(&app)),
            cfg!(feature = "fixture-windows")
        );
        assert!(!idle_lock::global_idle_lock_supported(
            tauri::WebviewWindow {
                app: app.clone(),
                label: "settings".into()
            }
        ));
        fake_input::set(false, 7, 1000);
        assert!(!idle_lock::global_idle_lock_supported(window(&app)));
    }
    #[cfg(not(feature = "fixture-windows"))]
    #[tokio::test]
    async fn unsupported_selector_never_produces_an_idle_ticket() {
        let app = make_app();
        for now in [1000, 2000, u64::MAX] {
            assert!(poll(&app, 7, now).await.is_none());
        }
    }
    #[cfg(feature = "fixture-windows")]
    #[tokio::test]
    async fn observed_timestamp_requires_a_full_period_and_deadline_is_inclusive() {
        let app = make_app();
        assert!(poll(&app, 7, 1000).await.is_none());
        assert!(poll(&app, 7, 1999).await.is_none());
        let id = poll(&app, 7, 2000).await.unwrap();
        let ticket = idle_lock::take(&app, &id).unwrap();
        assert!(idle_lock::take(&app, &id).is_none());
        fake_input::set(true, 7, 4500);
        assert!(ticket.ready(&app));
        fake_input::set(true, 7, 4501);
        assert!(!ticket.ready(&app));
        fake_input::set(true, 8, 2001);
        assert!(!ticket.ready(&app));
    }
    #[cfg(feature = "fixture-windows")]
    #[tokio::test]
    async fn backwards_input_stamp_and_clock_regression_restart_the_observed_period() {
        let app = make_app();
        assert!(poll(&app, u32::MAX, 1000).await.is_none());
        assert!(poll(&app, 1, 2000).await.is_none());
        assert!(poll(&app, 1, 2999).await.is_none());
        assert!(poll(&app, 1, 500).await.is_none());
        assert!(poll(&app, 1, 1499).await.is_none());
        assert!(poll(&app, 1, 1500).await.is_some());
    }
    #[cfg(feature = "fixture-windows")]
    #[tokio::test]
    async fn policy_and_workspace_lifetime_changes_invalidate_previous_tickets() {
        let app = make_app();
        let id = ticket(&app).await;
        let taken = idle_lock::take(&app, &id).unwrap();
        let config = app.state::<config::ConfigStore>();
        let vaults = app.state::<vault::VaultSessions>();
        let active = app.state::<Mutex<vault::VaultSession>>();
        assert!(taken.current(&app, &vaults, &active.lock().unwrap()));
        config.seconds.store(2, Ordering::SeqCst);
        assert!(!taken.current(&app, &vaults, &active.lock().unwrap()));
        assert!(poll(&app, 7, 3000).await.is_none());
        assert!(poll(&app, 7, 4999).await.is_none());
        assert!(poll(&app, 7, 5000).await.is_some());
        vaults.origins.lock().unwrap()[0].1 = uuid::Uuid::new_v4();
        assert!(!taken.current(&app, &vaults, &active.lock().unwrap()));
        assert!(poll(&app, 7, 6000).await.is_none());
    }
    #[cfg(feature = "fixture-windows")]
    #[tokio::test]
    async fn disabled_or_empty_workspace_resets_watch_and_native_failure_issues_no_ticket() {
        let app = make_app();
        let id = ticket(&app).await;
        app.state::<config::ConfigStore>()
            .seconds
            .store(0, Ordering::SeqCst);
        assert!(poll(&app, 7, 3000).await.is_none());
        assert!(idle_lock::take(&app, &id).is_none());
        app.state::<config::ConfigStore>()
            .seconds
            .store(1, Ordering::SeqCst);
        empty(&app);
        assert!(poll(&app, 7, 4000).await.is_none());
        fake_input::set(false, 7, 5000);
        assert!(idle_lock::fixture_request(window(&app))
            .await
            .unwrap()
            .is_none());
    }
    #[cfg(feature = "fixture-windows")]
    #[tokio::test]
    async fn busy_active_closing_and_configuration_refusal_cannot_admit_idle_work() {
        let app = make_app();
        let active = app.state::<Mutex<vault::VaultSession>>();
        let guard = active.lock().unwrap();
        assert!(poll(&app, 7, 1000).await.is_none());
        drop(guard);
        app.state::<vault::VaultSessions>()
            .closing
            .store(true, Ordering::SeqCst);
        assert!(poll(&app, 7, 2000).await.is_none());
        app.state::<config::ConfigStore>()
            .fail
            .store(true, Ordering::SeqCst);
        assert!(idle_lock::fixture_request(window(&app)).await.is_err());
    }
    #[cfg(feature = "fixture-windows")]
    #[tokio::test]
    async fn cancellation_restarts_the_whole_period_and_foreign_tokens_are_not_consumed() {
        let app = make_app();
        let id = ticket(&app).await;
        assert!(idle_lock::take(&app, "foreign").is_none());
        assert!(idle_lock::fixture_abandon(&app, &id));
        assert!(poll(&app, 7, 2999).await.is_none());
        assert!(poll(&app, 7, 3998).await.is_none());
        assert!(poll(&app, 7, 3999).await.is_some());
    }
    #[cfg(feature = "fixture-windows")]
    #[tokio::test]
    async fn actual_idle_close_adapter_consumes_once_and_cleans_after_both_admissions() {
        let app = make_app();
        let id = ticket(&app).await;
        assert!(
            commands::vault_close::close_workspace_for_idle(&app, &id, false)
                .await
                .is_ok()
        );
        assert!(
            commands::vault_close::close_workspace_for_idle(&app, &id, false)
                .await
                .is_err()
        );
        let c = app.state::<commands::CloseControl>();
        assert_eq!(c.prompts.load(Ordering::SeqCst), 1);
        assert_eq!(c.cleaned.load(Ordering::SeqCst), 1);
        assert!(app
            .state::<vault::VaultSessions>()
            .origins
            .lock()
            .unwrap()
            .is_empty());
    }
    #[cfg(feature = "fixture-windows")]
    #[tokio::test]
    async fn expired_idle_admission_refuses_before_prompt_and_late_workspace_change_refuses_wipe() {
        let app = make_app();
        let id = ticket(&app).await;
        fake_input::set(true, 7, 4501);
        assert!(
            commands::vault_close::close_workspace_for_idle(&app, &id, false)
                .await
                .is_err()
        );
        assert_eq!(
            app.state::<commands::CloseControl>()
                .prompts
                .load(Ordering::SeqCst),
            0
        );
        let app = make_app();
        let id = ticket(&app).await;
        app.state::<commands::CloseControl>()
            .change
            .store(3, Ordering::SeqCst);
        assert!(
            commands::vault_close::close_workspace_for_idle(&app, &id, false)
                .await
                .is_err()
        );
        assert_eq!(
            app.state::<commands::CloseControl>()
                .cleaned
                .load(Ordering::SeqCst),
            0
        );
    }
    #[tokio::test]
    async fn close_command_rejects_token_relabelling_and_non_main_before_closing() {
        let app = make_app();
        for (copy, system, idle, timed) in [
            (Some("copy".into()), Some("system".into()), None, None),
            (None, Some("system".into()), Some("idle".into()), None),
            (Some("copy".into()), None, None, Some(true)),
            (None, Some("system".into()), None, Some(true)),
        ] {
            assert!(commands::vault::close_all_vaults(
                app.clone(),
                window(&app),
                copy,
                system,
                idle,
                timed
            )
            .await
            .is_err());
        }
        assert!(commands::vault::close_all_vaults(
            app.clone(),
            tauri::WebviewWindow {
                app: app.clone(),
                label: "settings".into()
            },
            None,
            None,
            None,
            None
        )
        .await
        .is_err());
        assert_eq!(
            app.state::<commands::CloseControl>()
                .ordinary
                .load(Ordering::SeqCst),
            0
        );
    }
    #[tokio::test]
    async fn manual_and_timed_exit_policy_matrix_returns_only_actual_exit_acceptance() {
        for after in [false, true] {
            for always in [false, true] {
                for timed in [false, true] {
                    let app = make_app();
                    empty(&app);
                    app.state::<config::ConfigStore>()
                        .after_time
                        .store(after, Ordering::SeqCst);
                    app.state::<config::ConfigStore>()
                        .always_exit
                        .store(always, Ordering::SeqCst);
                    let result = commands::vault::close_all_vaults(
                        app.clone(),
                        window(&app),
                        None,
                        None,
                        None,
                        Some(timed),
                    )
                    .await
                    .unwrap();
                    let expected = cfg!(feature = "fixture-desktop") && (always || timed && after);
                    assert_eq!(result, expected);
                    assert_eq!(app.0.exits.load(Ordering::SeqCst), usize::from(expected));
                }
            }
        }
    }
    #[test]
    fn lock_exit_request_requires_enabled_policy_an_empty_workspace_and_one_use_gate() {
        let app = make_app();
        assert!(!exit::request_after_lock(&app, true));
        app.state::<config::ConfigStore>()
            .after_time
            .store(true, Ordering::SeqCst);
        assert!(!exit::request_after_lock(&app, true));
        empty(&app);
        assert!(!exit::request_after_lock(&app, false));
        assert!(exit::request_after_lock(&app, true));
        assert!(!exit::request_after_lock(&app, true));
        assert_eq!(app.0.exits.load(Ordering::SeqCst), 1);
    }
    #[test]
    fn accepted_lock_exit_rechecks_policy_and_new_workspace_without_closing_them() {
        for reopen in [false, true] {
            let app = make_app();
            empty(&app);
            app.state::<config::ConfigStore>()
                .always_exit
                .store(true, Ordering::SeqCst);
            assert!(exit::request_after_lock(&app, false));
            if reopen {
                app.state::<vault::VaultSessions>()
                    .origins
                    .lock()
                    .unwrap()
                    .push(("new-workspace".into(), uuid::Uuid::new_v4()));
            } else {
                app.state::<config::ConfigStore>()
                    .always_exit
                    .store(false, Ordering::SeqCst);
            }
            let api = tauri::ExitRequestApi(AtomicBool::new(false));
            exit::handle_request(&app, &api, Some(0));
            assert!(api.0.load(Ordering::SeqCst));
            assert_eq!(app.0.cleared.load(Ordering::SeqCst), 0);
            assert_eq!(
                app.state::<commands::CloseControl>()
                    .ordinary
                    .load(Ordering::SeqCst),
                0
            );
        }
    }
    #[test]
    fn valid_lock_exit_event_cleans_the_synthetic_owned_copy_once() {
        let app = make_app();
        empty(&app);
        app.state::<config::ConfigStore>()
            .always_exit
            .store(true, Ordering::SeqCst);
        assert!(exit::request_after_lock(&app, false));
        let api = tauri::ExitRequestApi(AtomicBool::new(false));
        exit::handle_request(&app, &api, Some(0));
        assert!(!api.0.load(Ordering::SeqCst));
        assert_eq!(app.0.cleared.load(Ordering::SeqCst), 1);
        assert_eq!(
            app.state::<commands::CloseControl>()
                .ordinary
                .load(Ordering::SeqCst),
            0
        );
    }
}

// The shared OS clipboard is never used. A blanket native clear in the real
// callback is an immediate failure, including after approved cleanup failed.
mod platform {
    pub mod clipboard {
        pub fn clear_clipboard() -> Result<(), String> {
            panic!("final run event attempted an unconditional clipboard clear")
        }
    }
}

fn dispatch_run_event<'a>(handle: &'a tauri::AppHandle, event: tauri::RunEvent<'a>) {
    struct FixtureApp<'a> {
        handle: &'a tauri::AppHandle,
        event: tauri::RunEvent<'a>,
    }
    impl<'a> FixtureApp<'a> {
        fn run(self, callback: impl FnOnce(&'a tauri::AppHandle, tauri::RunEvent<'a>)) {
            callback(self.handle, self.event);
        }
    }
    let app = FixtureApp { handle, event };
    // PRODUCTION_RUN_EVENT
}

#[cfg(test)]
mod idle_exit_tests_run_event {
    use super::*;

    fn empty(app: &tauri::AppHandle) {
        app.state::<vault::VaultSessions>()
            .origins
            .lock()
            .unwrap()
            .clear();
    }

    #[test]
    fn final_run_event_stops_idle_work_without_clipboard_io_or_exit_approval() {
        for open in [false, true] {
            for empty_workspace in [false, true] {
                let app = new_app();
                app.state::<Mutex<vault::VaultSession>>()
                    .lock()
                    .unwrap()
                    .open
                    .store(open, Ordering::SeqCst);
                app.state::<config::ConfigStore>()
                    .fail
                    .store(true, Ordering::SeqCst);
                if empty_workspace {
                    empty(&app);
                }
                dispatch_run_event(&app, tauri::RunEvent::Resumed);
                assert!(!idle_lock::fixture_is_stopped(&app));
                dispatch_run_event(&app, tauri::RunEvent::Exit);
                dispatch_run_event(&app, tauri::RunEvent::Exit);
                assert!(idle_lock::fixture_is_stopped(&app));
                assert_eq!(app.0.cleared.load(Ordering::SeqCst), 0);
                assert_eq!(app.0.exits.load(Ordering::SeqCst), 0);
                assert_eq!(
                    app.state::<commands::CloseControl>()
                        .ordinary
                        .load(Ordering::SeqCst),
                    0
                );
            }
        }
    }

    #[cfg(feature = "fixture-desktop")]
    #[tokio::test]
    async fn complete_run_callback_cleans_only_at_approved_manual_and_lock_exit() {
        for (lock_exit, clear_failure) in [(false, false), (false, true), (true, false), (true, true)] {
            let app = new_app();
            empty(&app);
            app.state::<commands::CloseControl>()
                .exit_clear_failure
                .store(clear_failure, Ordering::SeqCst);
            if lock_exit {
                app.state::<config::ConfigStore>()
                    .always_exit
                    .store(true, Ordering::SeqCst);
                assert!(exit::request_after_lock(&app, false));
            } else {
                let api = tauri::ExitRequestApi(AtomicBool::new(false));
                dispatch_run_event(
                    &app,
                    tauri::RunEvent::ExitRequested {
                        api: &api,
                        code: Some(0),
                    },
                );
                assert!(api.0.load(Ordering::SeqCst));
                tokio::time::timeout(std::time::Duration::from_secs(2), async {
                    while app.0.exits.load(Ordering::SeqCst) == 0 {
                        tokio::task::yield_now().await;
                    }
                })
                .await
                .unwrap();
                assert_eq!(app.0.cleared.load(Ordering::SeqCst), 0);
            }
            assert!(!idle_lock::fixture_is_stopped(&app));
            let api = tauri::ExitRequestApi(AtomicBool::new(false));
            dispatch_run_event(
                &app,
                tauri::RunEvent::ExitRequested {
                    api: &api,
                    code: Some(0),
                },
            );
            assert!(!api.0.load(Ordering::SeqCst));
            assert_eq!(app.0.cleared.load(Ordering::SeqCst), 1);
            assert_eq!(app.0.exits.load(Ordering::SeqCst), 1);
            assert!(!idle_lock::fixture_is_stopped(&app));
            dispatch_run_event(&app, tauri::RunEvent::Exit);
            assert!(idle_lock::fixture_is_stopped(&app));
            assert_eq!(app.0.cleared.load(Ordering::SeqCst), 1);
        }
    }

    #[cfg(feature = "fixture-desktop")]
    #[tokio::test]
    async fn complete_run_callback_preserves_cancelled_busy_changed_and_failed_close_retry() {
        for error in [
            vault::close::CANCELLED,
            vault::close::BUSY,
            vault::close::CHANGED,
            "synthetic-save-failed",
        ] {
            let app = new_app();
            *app.state::<commands::CloseControl>()
                .exit_failure
                .lock()
                .unwrap() = Some(error.into());
            for attempts in 1..=2 {
                let api = tauri::ExitRequestApi(AtomicBool::new(false));
                dispatch_run_event(
                    &app,
                    tauri::RunEvent::ExitRequested {
                        api: &api,
                        code: Some(0),
                    },
                );
                assert!(api.0.load(Ordering::SeqCst));
                tokio::time::timeout(std::time::Duration::from_secs(2), async {
                    while !exit::fixture_is_idle(&app) {
                        tokio::task::yield_now().await;
                    }
                })
                .await
                .unwrap();
                assert_eq!(
                    app.state::<commands::CloseControl>()
                        .ordinary
                        .load(Ordering::SeqCst),
                    attempts
                );
                assert_eq!(app.0.cleared.load(Ordering::SeqCst), 0);
                assert_eq!(app.0.exits.load(Ordering::SeqCst), 0);
                assert!(!idle_lock::fixture_is_stopped(&app));
                assert_eq!(
                    app.state::<vault::VaultSessions>()
                        .origins
                        .lock()
                        .unwrap()
                        .len(),
                    1
                );
            }
        }
    }
}
