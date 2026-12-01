#![allow(dead_code, unused_imports, non_snake_case, clippy::type_complexity)]
use std::sync::{
    atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering},
    Arc, Mutex,
};
mod config {
    use super::*;
    pub struct ConfigStore {
        pub enabled: AtomicU8,
        pub fail: AtomicBool,
    }
    impl Default for ConfigStore {
        fn default() -> Self {
            Self {
                enabled: AtomicU8::new(7),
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
                    security: Security {
                        auto_save_on_close: false,
                    },
                })
            }
        }
        // Existing system-lock cases use the disabled idle/exit defaults and
        // retain the same injected configuration refusal.
        pub fn native_lock_preferences(
            &self,
            _timed: bool,
        ) -> Result<(bool, bool, bool, bool), String> {
            self.get()?;
            Ok((false, false, false, false))
        }
        pub fn idle_lock_preferences(&self) -> Result<(u32, bool, bool), String> {
            self.get()?;
            Ok((0, false, false))
        }
        pub fn system_lock_preferences(&self) -> Result<u8, String> {
            if self.fail.load(Ordering::SeqCst) {
                Err("synthetic-config-refusal".into())
            } else {
                Ok(self.enabled.load(Ordering::SeqCst))
            }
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
    pub struct AppConfig {
        pub security: Security,
    }
    pub struct Security {
        pub auto_save_on_close: bool,
    }
}
mod vault {
    use super::*;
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
    }
    impl Default for VaultSession {
        fn default() -> Self {
            Self {
                control: Arc::new(ProjectionControl::default()),
            }
        }
    }
    impl VaultSession {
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
    }
    impl Default for VaultSessions {
        fn default() -> Self {
            Self {
                origins: Mutex::new(vec![("synthetic-owner".into(), uuid::Uuid::new_v4())]),
                closing: AtomicBool::new(false),
                fail: AtomicBool::new(false),
            }
        }
    }
    impl VaultSessions {
        pub fn is_closing(&self) -> bool {
            self.closing.load(Ordering::Acquire)
        }
        pub fn quick_find_closing(&self) -> bool {
            self.is_closing()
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
            assert!(matches!(target, CloseTarget::All { keep_rpc: false }));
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
    }
    impl AppHandle {
        pub fn new() -> Self {
            Self(Arc::new(Inner {
                states: Default::default(),
                events: Default::default(),
                emit_fail: Default::default(),
                window: AtomicBool::new(true),
                dispatch_fail: Default::default(),
            }))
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
            assert_eq!((label, name), ("main", "workspace-lock-request"));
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
    pub struct Hwnd(pub crate::fake_windows::HWND);
    impl WebviewWindow {
        pub fn label(&self) -> &str {
            &self.label
        }
        pub fn app_handle(&self) -> &AppHandle {
            &self.app
        }
        pub fn minimize(&self) -> Result<(), String> {
            Ok(())
        }
        pub fn run_on_main_thread(
            &self,
            task: impl FnOnce() + Send + 'static,
        ) -> Result<(), String> {
            self.app
                .run_on_main_thread(task)
                .map_err(|_| "synthetic-dispatch-refusal".into())
        }
        pub fn hwnd(&self) -> Result<Hwnd, ()> {
            Ok(Hwnd(1usize as crate::fake_windows::HWND))
        }
    }
    impl Manager for WebviewWindow {}
    pub struct State<'a, T>(pub &'a T);
    impl<T> Deref for State<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            self.0
        }
    }
    pub mod async_runtime {
        pub fn spawn(task: impl std::future::Future<Output = ()> + Send + 'static) {
            tokio::spawn(task);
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
            id: id.clone(),
            reasons: 7,
            origins,
            created_at: std::time::Instant::now(),
        });
        id
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        fn app() -> crate::tauri::AppHandle {
            let app = crate::new_app();
            app.state::<SystemLockState>()
                .supported
                .store(7, Ordering::Release);
            app
        }
        #[test]
        fn capabilities_are_main_only_and_follow_all_flag_masks() {
            let app = app();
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
            let app = app();
            let state = app.state::<SystemLockState>();
            *state.ticket.lock().unwrap() = Some(Ticket {
                id: "synthetic-ticket".into(),
                reasons: 1,
                origins: vec![],
                created_at: std::time::Instant::now(),
            });
            assert!(take(&app, "foreign").is_none());
            assert!(state.ticket.lock().unwrap().is_some());
            assert!(take(&app, "synthetic-ticket").is_some());
            assert!(take(&app, "synthetic-ticket").is_none());
        }
        #[test]
        fn ticket_policy_requires_a_current_supported_enabled_reason_and_exact_workspace() {
            let app = app();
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
                            id: "synthetic".into(),
                            reasons,
                            origins: origins.clone(),
                            created_at: std::time::Instant::now(),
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
                id: "synthetic".into(),
                reasons: 7,
                origins,
                created_at: std::time::Instant::now(),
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
            let app = app();
            let active = app.state::<Mutex<crate::vault::VaultSession>>();
            let held = active.lock().unwrap();
            notify(&app, 1);
            notify(&app, 2);
            notify(&app, 4);
            drop(held);
            crate::settle_worker().await;
            let state = app.state::<SystemLockState>();
            let ticket = state.ticket.lock().unwrap();
            assert!(ticket.is_some());
            assert_eq!(ticket.as_ref().unwrap().reasons & 7, 7);
            assert_eq!(app.0.events.lock().unwrap().len(), 1);
            assert!(!state.queued.load(Ordering::Acquire));
        }
        #[cfg(feature = "fixture-windows")]
        #[tokio::test]
        async fn unsupported_disabled_empty_closing_and_failed_emits_never_leave_a_ticket() {
            for case in 0..5 {
                let app = app();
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
    pub mod vault_close {
        use crate::{
            config::ConfigStore,
            vault::{
                close::{CloseDecision, ClosePrompt, CloseTarget},
                VaultSession, VaultSessions,
            },
        };
        use std::sync::{atomic::Ordering, Mutex};
        // No existing case selects global idle. Refuse synthetically instead
        // of accessing the native idle adapter; it has its own fixture.
        pub async fn close_workspace_for_idle(
            _: &crate::tauri::AppHandle,
            _: &str,
            _: bool,
        ) -> Result<(), String> {
            Err(crate::vault::close::CANCELLED.into())
        }
        // PRODUCTION_CLOSE_SYSTEM_ADAPTER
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
// Synthetic refusal only; no old case enables an exit preference. This seam
// does not execute or claim coverage of the native exit approval.
mod exit {
    pub fn request_after_lock(_: &crate::tauri::AppHandle, _: bool) -> bool {
        false
    }
}
mod platform {
    pub mod autotype {
        pub fn cancel_replay() {}
    }
}
fn new_app() -> tauri::AppHandle {
    let app = tauri::AppHandle::new();
    app.manage(config::ConfigStore::default());
    app.manage(vault::VaultSessions::default());
    app.manage(Mutex::new(vault::VaultSession::default()));
    app.manage(system_lock::SystemLockState::default());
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
