// Execute complete current window-search command bodies and session-end observers.
// Tauri windows, configuration and vault slots are synthetic seams. No OS window,
// keyboard, provider, clipboard or user vault is queried or modified.
macro_rules! eprintln {
    ($template:literal $($arguments:tt)*) => {{ let _ = format_args!($template $($arguments)*); }};
}

mod config {
    use std::sync::Mutex;
    #[derive(Clone, Default)]
    pub struct GeneralSettings {
        pub start_minimized_and_locked: bool,
        pub minimize_after_opening_database: bool,
        pub focus_quick_find_on_restore: bool,
        pub focus_quick_find_on_untray: bool,
    }
    #[derive(Clone, Default)]
    pub struct AppConfig {
        pub general: GeneralSettings,
        pub security: SecuritySettings,
    }
    #[derive(Clone, Default)]
    pub struct SecuritySettings {
        pub minimize_to_tray: bool,
    }
    pub struct ConfigStore(pub Mutex<Result<AppConfig, ()>>);
    impl ConfigStore {
        pub fn get(&self) -> Result<AppConfig, ()> {
            self.0.lock().map_err(|_| ())?.clone()
        }
    }
}

mod vault {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    mod session_end {
        // PRODUCTION_SESSION_END
    }
    pub(crate) use session_end::SessionEndSignal;
    pub struct VaultSession {
        pub open: bool,
    }
    impl VaultSession {
        pub fn is_open(&self) -> bool {
            self.open
        }
    }
    pub struct VaultSessions {
        pub active: Mutex<Option<String>>,
        pub closing: AtomicBool,
        signals: session_end::SessionEndSignals,
    }
    impl VaultSessions {
        pub fn new() -> Self {
            Self {
                active: Mutex::new(Some("synthetic-a".into())),
                closing: AtomicBool::new(false),
                signals: Default::default(),
            }
        }
        pub fn active_id(&self) -> Option<String> {
            self.active.lock().unwrap().clone()
        }
        pub fn is_closing(&self) -> bool {
            self.closing.load(Ordering::SeqCst)
        }
        pub fn watch_active_end(
            &self,
            callback: impl FnOnce() + Send + 'static,
        ) -> Arc<SessionEndSignal> {
            self.signals.watch(callback)
        }
        pub fn end_active(&self) {
            self.signals.finish();
        }
    }
}

mod tauri {
    use std::any::{Any, TypeId};
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    pub struct WindowState {
        pub visible: AtomicBool,
        pub focused: AtomicBool,
        pub minimized: AtomicBool,
        pub minimize_failed: AtomicBool,
        pub query_failed: AtomicBool,
        pub hide_failed: AtomicBool,
        pub tray_available: AtomicBool,
        pub prepare_hide_failed: AtomicBool,
        pub hide_guard: AtomicBool,
        pub prepares: AtomicUsize,
        pub finishes: AtomicUsize,
        pub active_held_during_minimize: AtomicBool,
        pub active_released_during_emit: AtomicBool,
        pub minimizes: AtomicUsize,
        pub hides: AtomicUsize,
        pub events: Mutex<Vec<(String, serde_json::Value)>>,
    }
    impl Default for WindowState {
        fn default() -> Self {
            Self {
                visible: AtomicBool::new(true),
                focused: AtomicBool::new(true),
                minimized: AtomicBool::new(false),
                minimize_failed: AtomicBool::new(false),
                query_failed: AtomicBool::new(false),
                hide_failed: AtomicBool::new(false),
                tray_available: AtomicBool::new(true),
                prepare_hide_failed: AtomicBool::new(false),
                hide_guard: AtomicBool::new(false),
                prepares: AtomicUsize::new(0),
                finishes: AtomicUsize::new(0),
                active_held_during_minimize: AtomicBool::new(false),
                active_released_during_emit: AtomicBool::new(false),
                minimizes: AtomicUsize::new(0),
                hides: AtomicUsize::new(0),
                events: Mutex::new(Vec::new()),
            }
        }
    }
    struct App {
        states: Mutex<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
        window: Arc<WindowState>,
        available: AtomicBool,
    }
    #[derive(Clone)]
    pub struct AppHandle(Arc<App>);
    impl AppHandle {
        pub fn handle(&self) -> &Self {
            self
        }
        pub fn new() -> Self {
            Self(Arc::new(App {
                states: Mutex::new(HashMap::new()),
                window: Arc::new(WindowState::default()),
                available: AtomicBool::new(true),
            }))
        }
        pub fn manage<T: Any + Send + Sync>(&self, value: T) {
            self.0
                .states
                .lock()
                .unwrap()
                .insert(TypeId::of::<T>(), Arc::new(value));
        }
        pub fn remove<T: Any + Send + Sync>(&self) {
            self.0.states.lock().unwrap().remove(&TypeId::of::<T>());
        }
        pub fn window(&self, label: &str) -> WebviewWindow {
            WebviewWindow {
                app: self.clone(),
                label: label.into(),
                state: self.0.window.clone(),
            }
        }
        pub fn native_state(&self) -> Arc<WindowState> {
            self.0.window.clone()
        }
        pub fn tray_by_id(&self, _id: &str) -> Option<()> {
            self.0
                .window
                .tray_available
                .load(Ordering::SeqCst)
                .then_some(())
        }
        pub fn set_window_available(&self, available: bool) {
            self.0.available.store(available, Ordering::SeqCst);
        }
    }
    #[derive(Clone)]
    pub struct WebviewWindow {
        app: AppHandle,
        label: String,
        state: Arc<WindowState>,
    }
    pub trait Manager {
        fn app_handle(&self) -> &AppHandle;
        fn try_state<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
            self.app_handle()
                .0
                .states
                .lock()
                .ok()?
                .get(&TypeId::of::<T>())?
                .clone()
                .downcast()
                .ok()
        }
        fn get_webview_window(&self, label: &str) -> Option<WebviewWindow> {
            (label == "main" && self.app_handle().0.available.load(Ordering::SeqCst))
                .then(|| self.app_handle().window(label))
        }
    }
    impl Manager for AppHandle {
        fn app_handle(&self) -> &AppHandle {
            self
        }
    }
    impl Manager for WebviewWindow {
        fn app_handle(&self) -> &AppHandle {
            &self.app
        }
    }
    impl WebviewWindow {
        pub fn hide(&self) -> Result<(), ()> {
            assert!(self.state.hide_guard.load(Ordering::SeqCst));
            self.state.hides.fetch_add(1, Ordering::SeqCst);
            if self.state.hide_failed.load(Ordering::SeqCst) {
                return Err(());
            }
            self.state.visible.store(false, Ordering::SeqCst);
            Ok(())
        }
        pub fn label(&self) -> &str {
            &self.label
        }
        pub fn is_visible(&self) -> Result<bool, ()> {
            if self.state.query_failed.load(Ordering::SeqCst) {
                return Err(());
            }
            Ok(self.state.visible.load(Ordering::SeqCst))
        }
        pub fn is_focused(&self) -> Result<bool, ()> {
            if self.state.query_failed.load(Ordering::SeqCst) {
                return Err(());
            }
            Ok(self.state.focused.load(Ordering::SeqCst))
        }
        pub fn is_minimized(&self) -> Result<bool, ()> {
            if self.state.query_failed.load(Ordering::SeqCst) {
                return Err(());
            }
            Ok(self.state.minimized.load(Ordering::SeqCst))
        }
        pub fn minimize(&self) -> Result<(), ()> {
            let active = self
                .try_state::<Mutex<crate::vault::VaultSession>>()
                .ok_or(())?;
            self.state
                .active_held_during_minimize
                .store(active.try_lock().is_err(), Ordering::SeqCst);
            self.state.minimizes.fetch_add(1, Ordering::SeqCst);
            if self.state.minimize_failed.load(Ordering::SeqCst) {
                return Err(());
            }
            self.state.minimized.store(true, Ordering::SeqCst);
            Ok(())
        }
    }
    pub trait Emitter {
        fn emit<T: serde::Serialize>(&self, event: &str, value: T) -> Result<(), ()>;
    }
    impl Emitter for WebviewWindow {
        fn emit<T: serde::Serialize>(&self, event: &str, value: T) -> Result<(), ()> {
            let active = self
                .try_state::<Mutex<crate::vault::VaultSession>>()
                .ok_or(())?;
            self.state
                .active_released_during_emit
                .store(active.try_lock().is_ok(), Ordering::SeqCst);
            self.state
                .events
                .lock()
                .unwrap()
                .push((event.into(), serde_json::to_value(value).map_err(|_| ())?));
            Ok(())
        }
    }
}

mod current {
    // PRODUCTION_WINDOW_SEARCH

    mod tray_preferences {
        use std::sync::atomic::Ordering;
        pub fn prepare_hide(app: &crate::tauri::AppHandle) -> Result<(), ()> {
            let state = app.native_state();
            state.prepares.fetch_add(1, Ordering::SeqCst);
            if state.prepare_hide_failed.load(Ordering::SeqCst) {
                return Err(());
            }
            state.hide_guard.store(true, Ordering::SeqCst);
            Ok(())
        }
        pub fn finish_hide(app: &crate::tauri::AppHandle) {
            let state = app.native_state();
            state.finishes.fetch_add(1, Ordering::SeqCst);
            state.hide_guard.store(false, Ordering::SeqCst);
        }
    }

    const TRAY_ID: &str = "synthetic-tray";
    fn startup(app: &crate::tauri::AppHandle, config: &crate::config::AppConfig) {
        // PRODUCTION_STARTUP
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::tauri;
        use std::sync::atomic::Ordering;
        struct Fixture {
            app: tauri::AppHandle,
            state: Arc<WindowSearchState>,
            config: Arc<ConfigStore>,
            active: Arc<Mutex<VaultSession>>,
            vaults: Arc<VaultSessions>,
            native: Arc<tauri::WindowState>,
        }
        fn fixture() -> Fixture {
            let app = tauri::AppHandle::new();
            app.manage(WindowSearchState::default());
            app.manage(ConfigStore(Mutex::new(Ok(crate::config::AppConfig {
                general: GeneralSettings {
                    minimize_after_opening_database: true,
                    focus_quick_find_on_restore: true,
                    focus_quick_find_on_untray: true,
                    ..Default::default()
                },
                security: Default::default(),
            }))));
            app.manage(Mutex::new(VaultSession { open: true }));
            app.manage(VaultSessions::new());
            Fixture {
                state: app.try_state().unwrap(),
                config: app.try_state().unwrap(),
                active: app.try_state().unwrap(),
                vaults: app.try_state().unwrap(),
                native: app.native_state(),
                app,
            }
        }
        fn prepare(f: &Fixture) -> String {
            prepare_open_window_minimize(f.app.window("main"), "synthetic-a".into()).unwrap()
        }
        fn complete(f: &Fixture, token: &str) -> bool {
            complete_open_window_minimize(f.app.window("main"), token.into(), "synthetic-a".into())
        }
        fn issue(f: &Fixture, reason: FocusReason) -> FocusRequest {
            request(&f.app, reason);
            f.state
                .pending
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .request
                .clone()
        }
        fn consume(f: &Fixture, value: &FocusRequest) -> bool {
            consume_window_search_focus(
                f.app.window("main"),
                value.request_id.clone(),
                value.session_id.clone(),
            )
        }

        #[test]
        fn startup_empty_vault_only_minimizes_when_enabled_and_hides_after_success_with_a_real_tray(
        ) {
            for case in [
                "disabled",
                "enabled",
                "tray",
                "missing-tray",
                "minimize-error",
                "hide-error",
                "prepare-error",
                "missing-window",
            ] {
                let f = fixture();
                f.active.lock().unwrap().open = false;
                *f.vaults.active.lock().unwrap() = None;
                let mut config = f.config.get().unwrap();
                config.general.start_minimized_and_locked = case != "disabled";
                config.security.minimize_to_tray = !matches!(case, "disabled" | "enabled");
                if case == "missing-tray" {
                    f.native.tray_available.store(false, Ordering::SeqCst);
                }
                if case == "minimize-error" {
                    f.native.minimize_failed.store(true, Ordering::SeqCst);
                }
                if case == "hide-error" {
                    f.native.hide_failed.store(true, Ordering::SeqCst);
                }
                if case == "prepare-error" {
                    f.native.prepare_hide_failed.store(true, Ordering::SeqCst);
                }
                if case == "missing-window" {
                    f.app.set_window_available(false);
                }
                startup(&f.app, &config);
                assert_eq!(
                    f.native.minimizes.load(Ordering::SeqCst),
                    usize::from(!matches!(case, "disabled" | "missing-window")),
                    "{case}"
                );
                assert_eq!(
                    f.native.hides.load(Ordering::SeqCst),
                    usize::from(matches!(case, "tray" | "hide-error")),
                    "{case}"
                );
                assert_eq!(
                    f.native.visible.load(Ordering::SeqCst),
                    case != "tray",
                    "{case}"
                );
                assert!(!f.active.lock().unwrap().open);
                assert!(f.vaults.active_id().is_none());
                let guarded = usize::from(matches!(case, "tray" | "hide-error" | "prepare-error"));
                assert_eq!(f.native.prepares.load(Ordering::SeqCst), guarded);
                assert_eq!(f.native.finishes.load(Ordering::SeqCst), guarded);
                assert!(!f.native.hide_guard.load(Ordering::SeqCst));
            }
        }

        #[test]
        fn restore_observer_only_reports_a_real_minimized_to_restored_transition() {
            let f = fixture();
            for (input, expected) in [
                (false, false),
                (true, false),
                (true, false),
                (false, true),
                (false, false),
            ] {
                assert_eq!(f.state.observe_minimized(input), expected);
            }
            assert!(!f.state.observe_minimized(true));
            f.state.untray();
            assert!(!f.state.observe_minimized(false));
        }

        #[test]
        fn open_ticket_admission_requires_main_enabled_open_matching_source_and_no_close() {
            for failure in [
                "foreign-window",
                "disabled",
                "closed",
                "closing",
                "wrong-active",
                "busy",
                "missing-state",
                "config-error",
            ] {
                let f = fixture();
                if failure == "disabled" {
                    f.config
                        .0
                        .lock()
                        .unwrap()
                        .as_mut()
                        .unwrap()
                        .general
                        .minimize_after_opening_database = false;
                }
                if failure == "closed" {
                    f.active.lock().unwrap().open = false;
                }
                if failure == "closing" {
                    f.vaults.closing.store(true, Ordering::SeqCst);
                }
                if failure == "wrong-active" {
                    *f.vaults.active.lock().unwrap() = Some("synthetic-b".into());
                }
                if failure == "missing-state" {
                    f.app.remove::<WindowSearchState>();
                }
                if failure == "config-error" {
                    *f.config.0.lock().unwrap() = Err(());
                }
                let held = (failure == "busy").then(|| f.active.lock().unwrap());
                let label = if failure == "foreign-window" {
                    "tcato"
                } else {
                    "main"
                };
                assert!(
                    prepare_open_window_minimize(f.app.window(label), "synthetic-a".into())
                        .is_none(),
                    "{failure}"
                );
                drop(held);
                assert!(f.state.open.lock().unwrap().is_none());
                assert_eq!(f.native.minimizes.load(Ordering::SeqCst), 0);
            }
        }

        #[test]
        fn open_ticket_is_bounded_uuid_v4_and_one_use_with_wrong_ids_preserving_current_ticket() {
            let f = fixture();
            let token = prepare(&f);
            assert_eq!(uuid::Uuid::parse_str(&token).unwrap().get_version_num(), 4);
            let deadline = f.state.open.lock().unwrap().as_ref().unwrap().deadline;
            assert!(deadline > Instant::now());
            assert!(deadline <= Instant::now() + Duration::from_secs(2));
            assert!(!complete(&f, "wrong-token"));
            assert!(!complete_open_window_minimize(
                f.app.window("main"),
                token.clone(),
                "synthetic-b".into()
            ));
            assert!(complete(&f, &token));
            assert!(!complete(&f, &token));
            assert_eq!(f.native.minimizes.load(Ordering::SeqCst), 1);
            assert!(f.native.active_held_during_minimize.load(Ordering::SeqCst));
        }

        #[test]
        fn open_completion_rechecks_live_window_source_preferences_and_consumes_refused_tickets() {
            for failure in [
                "expired",
                "active-end",
                "unfocused",
                "hidden",
                "disabled",
                "closed",
                "wrong-active",
                "closing",
                "busy",
                "native-error",
                "query-error",
            ] {
                let f = fixture();
                let token = prepare(&f);
                if failure == "expired" {
                    f.state.open.lock().unwrap().as_mut().unwrap().deadline = Instant::now();
                }
                if failure == "active-end" {
                    f.vaults.end_active();
                }
                if failure == "unfocused" {
                    f.native.focused.store(false, Ordering::SeqCst);
                }
                if failure == "hidden" {
                    f.native.visible.store(false, Ordering::SeqCst);
                }
                if failure == "disabled" {
                    f.config
                        .0
                        .lock()
                        .unwrap()
                        .as_mut()
                        .unwrap()
                        .general
                        .minimize_after_opening_database = false;
                }
                if failure == "closed" {
                    f.active.lock().unwrap().open = false;
                }
                if failure == "wrong-active" {
                    *f.vaults.active.lock().unwrap() = Some("synthetic-b".into());
                }
                if failure == "closing" {
                    f.vaults.closing.store(true, Ordering::SeqCst);
                }
                if failure == "native-error" {
                    f.native.minimize_failed.store(true, Ordering::SeqCst);
                }
                if failure == "query-error" {
                    f.native.query_failed.store(true, Ordering::SeqCst);
                }
                let held = (failure == "busy").then(|| f.active.lock().unwrap());
                assert!(!complete(&f, &token), "{failure}");
                drop(held);
                assert!(f.state.open.lock().unwrap().is_none());
                assert!(!complete(&f, &token));
                assert_eq!(
                    f.native.minimizes.load(Ordering::SeqCst),
                    usize::from(failure == "native-error")
                );
            }
        }

        #[test]
        fn request_and_consume_keep_reason_policy_main_owner_and_nonsecret_event_shape() {
            for reason in [FocusReason::Restore, FocusReason::Untray] {
                let f = fixture();
                let value = issue(&f, reason);
                let events = f.native.events.lock().unwrap();
                assert!(f.native.active_released_during_emit.load(Ordering::SeqCst));
                assert_eq!(events.len(), 1);
                assert_eq!(events[0].0, "window-search-focus");
                assert_eq!(events[0].1.as_object().unwrap().len(), 3);
                assert_eq!(events[0].1["sessionId"], "synthetic-a");
                assert_eq!(
                    events[0].1["reason"],
                    if matches!(reason, FocusReason::Restore) {
                        "restore"
                    } else {
                        "untray"
                    }
                );
                drop(events);
                assert!(!consume_window_search_focus(
                    f.app.window("tcato"),
                    value.request_id.clone(),
                    value.session_id.clone()
                ));
                assert!(consume(&f, &value));
                assert!(!consume(&f, &value));
            }
        }

        #[test]
        fn focus_ticket_replacement_and_wrong_identifiers_cannot_consume_the_latest_request() {
            let f = fixture();
            let old = issue(&f, FocusReason::Restore);
            let latest = issue(&f, FocusReason::Untray);
            assert_ne!(old.request_id, latest.request_id);
            assert!(!consume(&f, &old));
            assert!(!consume_window_search_focus(
                f.app.window("main"),
                latest.request_id.clone(),
                "synthetic-b".into()
            ));
            assert!(consume(&f, &latest));
        }

        #[test]
        fn focus_consumption_rechecks_all_live_guards_and_refusal_remains_one_use() {
            for failure in [
                "expired",
                "active-end",
                "hidden",
                "minimized",
                "unfocused",
                "disabled",
                "closed",
                "closing",
                "wrong-active",
                "busy",
                "config-error",
                "query-error",
            ] {
                let f = fixture();
                let value = issue(&f, FocusReason::Restore);
                if failure == "expired" {
                    f.state.pending.lock().unwrap().as_mut().unwrap().deadline = Instant::now();
                }
                if failure == "active-end" {
                    f.vaults.end_active();
                }
                if failure == "hidden" {
                    f.native.visible.store(false, Ordering::SeqCst);
                }
                if failure == "minimized" {
                    f.native.minimized.store(true, Ordering::SeqCst);
                }
                if failure == "unfocused" {
                    f.native.focused.store(false, Ordering::SeqCst);
                }
                if failure == "disabled" {
                    f.config
                        .0
                        .lock()
                        .unwrap()
                        .as_mut()
                        .unwrap()
                        .general
                        .focus_quick_find_on_restore = false;
                }
                if failure == "closed" {
                    f.active.lock().unwrap().open = false;
                }
                if failure == "closing" {
                    f.vaults.closing.store(true, Ordering::SeqCst);
                }
                if failure == "wrong-active" {
                    *f.vaults.active.lock().unwrap() = Some("synthetic-b".into());
                }
                if failure == "config-error" {
                    *f.config.0.lock().unwrap() = Err(());
                }
                if failure == "query-error" {
                    f.native.query_failed.store(true, Ordering::SeqCst);
                }
                let held = (failure == "busy").then(|| f.active.lock().unwrap());
                assert!(!consume(&f, &value), "{failure}");
                drop(held);
                assert!(f.state.pending.lock().unwrap().is_none());
                assert!(!consume(&f, &value));
            }
        }

        #[test]
        fn opposite_reason_setting_does_not_silently_authorize_focus() {
            for reason in [FocusReason::Restore, FocusReason::Untray] {
                let f = fixture();
                let mut config = f.config.0.lock().unwrap();
                let g = &mut config.as_mut().unwrap().general;
                match reason {
                    FocusReason::Restore => g.focus_quick_find_on_restore = false,
                    FocusReason::Untray => g.focus_quick_find_on_untray = false,
                };
                drop(config);
                request(&f.app, reason);
                assert!(f.state.pending.lock().unwrap().is_none());
                assert!(f.native.events.lock().unwrap().is_empty());
            }
        }

        #[test]
        fn old_open_and_focus_tickets_do_not_survive_real_observer_end_and_a_b_a_slot_restore() {
            let f = fixture();
            let token = prepare(&f);
            let value = issue(&f, FocusReason::Restore);
            f.vaults.end_active();
            *f.vaults.active.lock().unwrap() = Some("synthetic-b".into());
            *f.vaults.active.lock().unwrap() = Some("synthetic-a".into());
            assert!(!complete(&f, &token));
            assert!(!consume(&f, &value));
            let fresh = prepare(&f);
            assert!(complete(&f, &fresh));
        }
    }
}
