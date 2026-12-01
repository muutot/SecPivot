#![allow(dead_code, unused_imports, non_snake_case, non_upper_case_globals)]
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc, Mutex,
};
const TRAY_ID: &str = "fixture-tray";
mod config {
    use super::*;
    // PRODUCTION_FLAGS
    #[derive(Default)]
    pub struct General {
        pub tray_single_click_default: bool,
        pub tray_gray_icon: bool,
        pub tray_show_only_if_trayed: bool,
    }
    #[derive(Default)]
    pub struct Config {
        pub general: General,
    }
    pub mod store {
        use super::*;
        #[derive(Default)]
        pub struct ConfigStore {
            pub config: Mutex<Config>,
        }
        impl ConfigStore {
            // PRODUCTION_GETTER
        }
    }
    pub use store::ConfigStore;
}
mod tauri {
    use super::*;
    use std::{
        any::{Any, TypeId},
        collections::HashMap,
    };
    pub trait Manager {}
    type Callback = Box<dyn FnOnce() + Send>;
    #[derive(Clone)]
    pub struct AppHandle(pub Arc<Inner>);
    impl Manager for AppHandle {}
    pub struct Inner {
        states: Mutex<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
        pub tray: AtomicBool,
        pub window: AtomicBool,
        pub visible: AtomicBool,
        pub query_fail: AtomicBool,
        pub icon_fail: AtomicBool,
        pub visible_fail: AtomicBool,
        pub dispatch_fail: AtomicBool,
        pub hwnd_fail: AtomicBool,
        pub reenter_sync: AtomicBool,
        pub icon_calls: AtomicUsize,
        pub visible_calls: AtomicUsize,
        pub callbacks: Mutex<Vec<Callback>>,
        pub last_icon: Mutex<Vec<u8>>,
        pub tray_visible: AtomicBool,
        icon: image::Image<'static>,
    }
    impl AppHandle {
        pub fn new() -> Self {
            Self(Arc::new(Inner {
                states: Default::default(),
                tray: AtomicBool::new(true),
                window: AtomicBool::new(true),
                visible: AtomicBool::new(true),
                query_fail: Default::default(),
                icon_fail: Default::default(),
                visible_fail: Default::default(),
                dispatch_fail: Default::default(),
                hwnd_fail: Default::default(),
                reenter_sync: Default::default(),
                icon_calls: Default::default(),
                visible_calls: Default::default(),
                callbacks: Default::default(),
                last_icon: Default::default(),
                tray_visible: AtomicBool::new(true),
                icon: image::Image::new_owned(
                    vec![255, 0, 0, 7, 0, 255, 0, 128, 0, 0, 255, 0],
                    3,
                    1,
                ),
            }))
        }
        pub fn manage<T: Any + Send + Sync>(&self, value: T) -> bool {
            let mut states = self.0.states.lock().unwrap();
            if states.contains_key(&TypeId::of::<T>()) {
                return false;
            }
            states.insert(TypeId::of::<T>(), Arc::new(value));
            true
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
        pub fn remove<T: Any>(&self) {
            self.0.states.lock().unwrap().remove(&TypeId::of::<T>());
        }
        pub fn tray_by_id(&self, id: &str) -> Option<Tray> {
            assert_eq!(id, TRAY_ID);
            self.0
                .tray
                .load(Ordering::SeqCst)
                .then(|| Tray(self.clone()))
        }
        pub fn get_webview_window(&self, label: &str) -> Option<Window> {
            assert_eq!(label, "main");
            self.0
                .window
                .load(Ordering::SeqCst)
                .then(|| Window(self.clone()))
        }
        pub fn default_window_icon(&self) -> Option<&image::Image<'static>> {
            Some(&self.0.icon)
        }
        pub fn run_on_main_thread<F: FnOnce() + Send + 'static>(
            &self,
            callback: F,
        ) -> Result<(), ()> {
            if self.0.dispatch_fail.load(Ordering::SeqCst) {
                return Err(());
            }
            self.0.callbacks.lock().unwrap().push(Box::new(callback));
            Ok(())
        }
        pub fn drain(&self) {
            let callbacks = std::mem::take(&mut *self.0.callbacks.lock().unwrap());
            for callback in callbacks {
                callback();
            }
        }
    }
    pub struct Tray(AppHandle);
    impl Tray {
        pub fn set_icon(&self, icon: Option<image::Image<'_>>) -> Result<(), ()> {
            self.0 .0.icon_calls.fetch_add(1, Ordering::SeqCst);
            // Native dispatch is represented by a seam, with no real UI calls.
            #[cfg(feature = "windows")]
            crate::tray_settings::assert_mutex_available(&self.0);
            if self.0 .0.reenter_sync.swap(false, Ordering::SeqCst) {
                crate::tray_preferences::sync(&self.0);
            }
            if self.0 .0.icon_fail.load(Ordering::SeqCst) {
                return Err(());
            }
            *self.0 .0.last_icon.lock().unwrap() = icon.unwrap().rgba().to_vec();
            Ok(())
        }
        pub fn set_visible(&self, value: bool) -> Result<(), ()> {
            self.0 .0.visible_calls.fetch_add(1, Ordering::SeqCst);
            #[cfg(feature = "windows")]
            crate::tray_settings::assert_mutex_available(&self.0);
            if self.0 .0.visible_fail.load(Ordering::SeqCst) {
                return Err(());
            }
            self.0 .0.tray_visible.store(value, Ordering::SeqCst);
            Ok(())
        }
    }
    #[derive(Clone)]
    pub struct Window(AppHandle);
    pub type WebviewWindow = Window;
    pub struct Hwnd(pub crate::fake_tray_windows::HWND);
    impl Window {
        pub fn app_handle(&self) -> &AppHandle {
            &self.0
        }
        pub fn label(&self) -> &str {
            "main"
        }
        pub fn hwnd(&self) -> Result<Hwnd, ()> {
            if self.0 .0.hwnd_fail.load(Ordering::SeqCst) {
                return Err(());
            }
            Ok(Hwnd(
                Arc::as_ptr(&self.0 .0) as crate::fake_tray_windows::HWND
            ))
        }
        pub fn is_visible(&self) -> Result<bool, ()> {
            if self.0 .0.query_fail.load(Ordering::SeqCst) {
                Err(())
            } else {
                Ok(self.0 .0.visible.load(Ordering::SeqCst))
            }
        }
    }
    pub mod image {
        #[derive(Clone)]
        pub struct Image<'a> {
            bytes: Vec<u8>,
            width: u32,
            height: u32,
            marker: std::marker::PhantomData<&'a ()>,
        }
        impl<'a> Image<'a> {
            pub fn new_owned(bytes: Vec<u8>, width: u32, height: u32) -> Image<'static> {
                Image {
                    bytes,
                    width,
                    height,
                    marker: std::marker::PhantomData,
                }
            }
            pub fn rgba(&self) -> &[u8] {
                &self.bytes
            }
            pub fn width(&self) -> u32 {
                self.width
            }
            pub fn height(&self) -> u32 {
                self.height
            }
        }
    }
    pub mod tray {
        #[derive(Clone, Copy)]
        pub enum MouseButton {
            Left,
            Right,
            Middle,
        }
        #[derive(Clone, Copy)]
        pub enum MouseButtonState {
            Up,
            Down,
        }
        pub enum TrayIconEvent {
            Click {
                button: MouseButton,
                button_state: MouseButtonState,
            },
            DoubleClick {
                button: MouseButton,
            },
            Other,
        }
    }
    pub mod async_runtime {
        // Production tray requests contain no timer wait. Poll the entire
        // future once, leaving main-thread callbacks queued for explicit drain.
        pub fn spawn<T: std::future::Future<Output = ()>>(future: T) {
            struct Wake;
            impl std::task::Wake for Wake {
                fn wake(self: std::sync::Arc<Self>) {}
            }
            let waker = std::task::Waker::from(std::sync::Arc::new(Wake));
            let mut context = std::task::Context::from_waker(&waker);
            assert!(std::pin::pin!(future)
                .as_mut()
                .poll(&mut context)
                .is_ready());
        }
    }
}
mod fake_tray_windows {
    use super::*;
    pub type HWND = *mut std::ffi::c_void;
    pub type LPARAM = isize;
    pub type LRESULT = isize;
    pub type WPARAM = usize;
    pub type Callback =
        unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM, usize, usize) -> LRESULT;
    pub static SET_OK: AtomicBool = AtomicBool::new(true);
    pub static REENTER_DESTROY: AtomicBool = AtomicBool::new(false);
    pub static REGISTERED: AtomicUsize = AtomicUsize::new(0);
    pub static REMOVED: AtomicUsize = AtomicUsize::new(0);
    fn hooks() -> &'static Mutex<std::collections::HashMap<usize, (Callback, usize, usize)>> {
        static HOOKS: std::sync::OnceLock<
            Mutex<std::collections::HashMap<usize, (Callback, usize, usize)>>,
        > = std::sync::OnceLock::new();
        HOOKS.get_or_init(Default::default)
    }
    pub unsafe fn SetWindowSubclass(
        hwnd: HWND,
        callback: Option<Callback>,
        id: usize,
        data: usize,
    ) -> i32 {
        if !SET_OK.load(Ordering::SeqCst) {
            return 0;
        }
        assert!(hooks()
            .lock()
            .unwrap()
            .insert(hwnd as usize, (callback.unwrap(), id, data))
            .is_none());
        REGISTERED.fetch_add(1, Ordering::SeqCst);
        1
    }
    pub unsafe fn RemoveWindowSubclass(hwnd: HWND, _: Option<Callback>, _: usize) -> i32 {
        if hooks().lock().unwrap().remove(&(hwnd as usize)).is_some() {
            REMOVED.fetch_add(1, Ordering::SeqCst);
        }
        1
    }
    pub unsafe fn DefSubclassProc(hwnd: HWND, message: u32, _: WPARAM, _: LPARAM) -> LRESULT {
        if message == 0x18 && REENTER_DESTROY.swap(false, Ordering::SeqCst) {
            send(hwnd, 0x82);
        }
        7
    }
    pub fn send(hwnd: HWND, message: u32) -> LRESULT {
        let entry = hooks().lock().unwrap().get(&(hwnd as usize)).copied();
        if let Some((callback, id, data)) = entry {
            unsafe { callback(hwnd, message, usize::MAX, isize::MAX, id, data) }
        } else {
            7
        }
    }
}
mod tray_preferences {
    // PRODUCTION_TRAY
}
mod tray_settings {
    // PRODUCTION_TRAY_SETTINGS
    use crate::tray_preferences::{activates, start, supported, sync};
    #[cfg(feature = "windows")]
    pub(crate) fn assert_mutex_available(app: &crate::tauri::AppHandle) {
        assert!(app
            .try_state::<TrayState>()
            .unwrap()
            .applied
            .try_lock()
            .is_ok());
    }
    #[cfg(all(test, feature = "windows"))]
    mod tests {
        use super::*;
        use crate::tauri::tray::*;
        fn fixture() -> crate::tauri::AppHandle {
            let app = crate::tauri::AppHandle::new();
            app.manage(crate::config::ConfigStore::default());
            start(&app);
            app.drain();
            app
        }
        #[test]
        fn visibility_hook_is_installed_once_and_refusal_keeps_only_actual_capabilities() {
            let before = crate::fake_tray_windows::REGISTERED.load(Ordering::SeqCst);
            let app = fixture();
            start(&app);
            assert_eq!(
                crate::fake_tray_windows::REGISTERED.load(Ordering::SeqCst),
                before + 1
            );
            let caps = tray_icon_capabilities(app.get_webview_window("main").unwrap());
            assert!(caps.show_only_if_trayed && caps.gray_icon && caps.single_click_default);
            crate::fake_tray_windows::SET_OK.store(false, Ordering::SeqCst);
            let failed = fixture();
            crate::fake_tray_windows::SET_OK.store(true, Ordering::SeqCst);
            let caps = tray_icon_capabilities(failed.get_webview_window("main").unwrap());
            assert!(!caps.show_only_if_trayed && caps.gray_icon && caps.single_click_default);
            let missing = crate::tauri::AppHandle::new();
            missing.0.hwnd_fail.store(true, Ordering::SeqCst);
            start(&missing);
            assert!(
                !tray_icon_capabilities(missing.get_webview_window("main").unwrap())
                    .show_only_if_trayed
            );
        }
        #[test]
        fn native_show_callback_defers_configuration_and_reentrant_destroy_revokes_hook() {
            let app = fixture();
            let hwnd = app.get_webview_window("main").unwrap().hwnd().unwrap().0;
            let store = app.state::<crate::config::ConfigStore>();
            let held = store.config.lock().unwrap();
            for _ in 0..1000 {
                assert_eq!(crate::fake_tray_windows::send(hwnd, 0x18), 7);
            }
            assert_eq!(app.0.callbacks.lock().unwrap().len(), 1);
            drop(held);
            app.drain();
            let before = crate::fake_tray_windows::REMOVED.load(Ordering::SeqCst);
            crate::fake_tray_windows::REENTER_DESTROY.store(true, Ordering::SeqCst);
            assert_eq!(crate::fake_tray_windows::send(hwnd, 0x18), 7);
            assert_eq!(
                crate::fake_tray_windows::REMOVED.load(Ordering::SeqCst),
                before + 1
            );
            assert!(
                !tray_icon_capabilities(app.get_webview_window("main").unwrap())
                    .show_only_if_trayed
            );
            app.drain();
            assert!(!app.state::<TrayState>().queued.load(Ordering::SeqCst));
        }
        #[test]
        fn api_reentry_sets_dirty_and_queues_one_followup_without_cache_mutex() {
            let app = fixture();
            app.state::<crate::config::ConfigStore>()
                .config
                .lock()
                .unwrap()
                .general
                .tray_gray_icon = true;
            app.0.reenter_sync.store(true, Ordering::SeqCst);
            sync(&app);
            app.drain();
            assert_eq!(app.0.callbacks.lock().unwrap().len(), 1);
            app.drain();
            assert!(app.0.callbacks.lock().unwrap().is_empty());
            assert!(!app.state::<TrayState>().dirty.load(Ordering::SeqCst));
            assert_eq!(
                app.state::<TrayState>().applied.lock().unwrap().0,
                Some(true)
            );
        }
        #[test]
        fn grayscale_rejects_invalid_geometry_and_retains_alpha_without_source_mutation() {
            for icon in [
                crate::tauri::image::Image::new_owned(vec![], 0, 1),
                crate::tauri::image::Image::new_owned(vec![1, 2, 3], 1, 1),
                crate::tauri::image::Image::new_owned(vec![], u32::MAX, u32::MAX),
            ] {
                assert!(gray_image(&icon).is_none());
            }
        }
        #[test]
        fn click_kind_is_live_and_strict_for_left_up_and_double_only() {
            let app = fixture();
            for single in [false, true] {
                app.try_state::<crate::config::ConfigStore>()
                    .unwrap()
                    .config
                    .lock()
                    .unwrap()
                    .general
                    .tray_single_click_default = single;
                assert_eq!(
                    activates(
                        &app,
                        &TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up
                        }
                    ),
                    single
                );
                assert_eq!(
                    activates(
                        &app,
                        &TrayIconEvent::DoubleClick {
                            button: MouseButton::Left
                        }
                    ),
                    !single
                );
                for event in [
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Down,
                    },
                    TrayIconEvent::Click {
                        button: MouseButton::Right,
                        button_state: MouseButtonState::Up,
                    },
                    TrayIconEvent::DoubleClick {
                        button: MouseButton::Right,
                    },
                    TrayIconEvent::Other,
                ] {
                    assert!(!activates(&app, &event));
                }
            }
            app.remove::<crate::config::ConfigStore>();
            assert!(!activates(
                &app,
                &TrayIconEvent::DoubleClick {
                    button: MouseButton::Left
                }
            ));
        }
        #[test]
        fn gray_rounding_dimensions_and_alpha_are_exact() {
            let input = crate::tauri::image::Image::new_owned(
                vec![
                    255, 0, 0, 7, 0, 255, 0, 128, 0, 0, 255, 0, 0, 0, 0, 255, 255, 255, 255, 32,
                ],
                5,
                1,
            );
            let gray = gray_image(&input).unwrap();
            assert_eq!(
                gray.rgba(),
                [
                    76, 76, 76, 7, 150, 150, 150, 128, 29, 29, 29, 0, 0, 0, 0, 255, 255, 255, 255,
                    32
                ]
            );
            assert_eq!((gray.width(), gray.height()), (5, 1));
            assert_eq!(input.rgba()[0], 255);
        }

        #[test]
        fn missing_and_poisoned_configuration_refuses_clicks_and_updates() {
            let app = fixture();
            let before = (
                app.0.icon_calls.load(Ordering::SeqCst),
                app.0.visible_calls.load(Ordering::SeqCst),
            );
            let store = app.try_state::<crate::config::ConfigStore>().unwrap();
            let _ = std::thread::spawn(move || {
                let _held = store.config.lock().unwrap();
                panic!("synthetic config poison");
            })
            .join();
            assert!(!activates(
                &app,
                &TrayIconEvent::DoubleClick {
                    button: MouseButton::Left
                }
            ));
            sync(&app);
            app.drain();
            assert_eq!(
                (before.0, before.1 + 1),
                (
                    app.0.icon_calls.load(Ordering::SeqCst),
                    app.0.visible_calls.load(Ordering::SeqCst)
                )
            );
            assert!(!app
                .try_state::<TrayState>()
                .unwrap()
                .queued
                .load(Ordering::SeqCst));
            app.remove::<crate::config::ConfigStore>();
            sync(&app);
            app.drain();
            assert_eq!(
                (before.0, before.1 + 1),
                (
                    app.0.icon_calls.load(Ordering::SeqCst),
                    app.0.visible_calls.load(Ordering::SeqCst)
                )
            );
            let absent = crate::tauri::AppHandle::new();
            absent.0.tray.store(false, Ordering::SeqCst);
            start(&absent);
            assert!(absent.try_state::<TrayState>().is_some());
            sync(&absent);
            absent.drain();
            assert!(absent.0.callbacks.lock().unwrap().is_empty());
        }
        #[test]
        fn pending_callback_is_bounded_and_reads_fresh_flags() {
            let app = fixture();
            for _ in 0..1000 {
                sync(&app);
            }
            assert_eq!(app.0.callbacks.lock().unwrap().len(), 1);
            {
                let store = app.try_state::<crate::config::ConfigStore>().unwrap();
                let mut c = store.config.lock().unwrap();
                c.general.tray_gray_icon = true;
                c.general.tray_show_only_if_trayed = true;
            }
            app.drain();
            assert!(!app.0.tray_visible.load(Ordering::SeqCst));
            assert_eq!(
                *app.0.last_icon.lock().unwrap(),
                [76, 76, 76, 7, 150, 150, 150, 128, 29, 29, 29, 0]
            );
            let counts = (
                app.0.icon_calls.load(Ordering::SeqCst),
                app.0.visible_calls.load(Ordering::SeqCst),
            );
            sync(&app);
            app.drain();
            assert_eq!(
                counts,
                (
                    app.0.icon_calls.load(Ordering::SeqCst),
                    app.0.visible_calls.load(Ordering::SeqCst)
                )
            );
            app.0.visible.store(false, Ordering::SeqCst);
            sync(&app);
            app.drain();
            assert!(app.0.tray_visible.load(Ordering::SeqCst));
        }
        #[test]
        fn failed_dispatch_and_native_updates_retry_without_marking_applied() {
            let app = fixture();
            app.0.dispatch_fail.store(true, Ordering::SeqCst);
            sync(&app);
            assert!(!app
                .try_state::<TrayState>()
                .unwrap()
                .queued
                .load(Ordering::SeqCst));
            app.0.dispatch_fail.store(false, Ordering::SeqCst);
            {
                let s = app.try_state::<crate::config::ConfigStore>().unwrap();
                let mut c = s.config.lock().unwrap();
                c.general.tray_gray_icon = true;
                c.general.tray_show_only_if_trayed = true;
            }
            app.0.icon_fail.store(true, Ordering::SeqCst);
            app.0.visible_fail.store(true, Ordering::SeqCst);
            sync(&app);
            app.drain();
            let runtime = app.try_state::<TrayState>().unwrap();
            assert_eq!(runtime.applied.lock().unwrap().0, Some(false));
            assert_eq!(runtime.applied.lock().unwrap().1, Some(true));
            app.0.icon_fail.store(false, Ordering::SeqCst);
            app.0.visible_fail.store(false, Ordering::SeqCst);
            sync(&app);
            app.drain();
            assert_eq!(runtime.applied.lock().unwrap().0, Some(true));
            assert_eq!(runtime.applied.lock().unwrap().1, Some(false));
            app.0.query_fail.store(true, Ordering::SeqCst);
            sync(&app);
            app.drain();
            assert!(!runtime.queued.load(Ordering::SeqCst));
            app.0.query_fail.store(false, Ordering::SeqCst);
            sync(&app);
            app.drain();
        }
        #[test]
        fn prepare_hide_preserves_recovery_and_finish_reconciles_success_or_refusal() {
            for success in [false, true] {
                let app = fixture();
                app.try_state::<crate::config::ConfigStore>()
                    .unwrap()
                    .config
                    .lock()
                    .unwrap()
                    .general
                    .tray_show_only_if_trayed = true;
                sync(&app);
                app.drain();
                assert!(!app.0.tray_visible.load(Ordering::SeqCst));
                prepare_hide(&app).unwrap();
                assert!(app.0.tray_visible.load(Ordering::SeqCst));
                sync(&app);
                app.drain();
                assert!(app.0.tray_visible.load(Ordering::SeqCst));
                if success {
                    app.0.visible.store(false, Ordering::SeqCst);
                }
                finish_hide(&app);
                app.drain();
                assert_eq!(app.0.tray_visible.load(Ordering::SeqCst), success);
                assert!(!app
                    .try_state::<TrayState>()
                    .unwrap()
                    .hide_pending
                    .load(Ordering::SeqCst));
            }
            let app = fixture();
            app.0.visible_fail.store(true, Ordering::SeqCst);
            assert!(prepare_hide(&app).is_err());
            assert!(!app
                .try_state::<TrayState>()
                .unwrap()
                .hide_pending
                .load(Ordering::SeqCst));
            app.drain();
            app.0.tray.store(false, Ordering::SeqCst);
            assert!(prepare_hide(&app).is_err());
            assert!(!supported(&app));
        }
    }
}
// PRODUCTION_CAPABILITY
#[derive(Debug)]
enum AutotypeError {
    Policy(String),
}
mod path_api {
    use super::*;
    use std::{ffi::OsString, path::PathBuf};
    #[cfg(feature = "windows")]
    pub const MAIN_SEPARATOR: char = '\\';
    #[cfg(not(feature = "windows"))]
    pub const MAIN_SEPARATOR: char = '/';
    pub struct State {
        pub exe: Option<PathBuf>,
        pub env: Option<OsString>,
        pub shell: Vec<u16>,
        pub result: i32,
        pub exe_calls: usize,
        pub env_calls: usize,
        pub shell_calls: usize,
    }
    pub static STATE: Mutex<State> = Mutex::new(State {
        exe: None,
        env: None,
        shell: Vec::new(),
        result: 0,
        exe_calls: 0,
        env_calls: 0,
        shell_calls: 0,
    });
    pub fn reset() {
        *STATE.lock().unwrap() = State {
            exe: Some(PathBuf::from(r"C:\Synthetic\App\SecPivot.exe")),
            env: None,
            shell: r"C:\Program Files".encode_utf16().chain([0]).collect(),
            result: 0,
            exe_calls: 0,
            env_calls: 0,
            shell_calls: 0,
        };
    }
    pub fn current_exe() -> std::io::Result<PathBuf> {
        let mut state = STATE.lock().unwrap();
        state.exe_calls += 1;
        state
            .exe
            .clone()
            .ok_or_else(|| std::io::Error::other("synthetic refusal"))
    }
    pub fn var_os(name: &str) -> Option<OsString> {
        assert_eq!(name, "ProgramFiles(x86)");
        let mut state = STATE.lock().unwrap();
        state.env_calls += 1;
        state.env.clone()
    }
    pub mod windows_sys {
        pub mod Win32 {
            pub mod UI {
                pub mod Shell {
                    pub const CSIDL_PROGRAM_FILES: u32 = 0x26;
                    pub unsafe fn SHGetFolderPathW(
                        window: *mut std::ffi::c_void,
                        folder: i32,
                        token: *mut std::ffi::c_void,
                        flags: u32,
                        out: *mut u16,
                    ) -> i32 {
                        assert!(window.is_null() && token.is_null());
                        assert_eq!(folder, CSIDL_PROGRAM_FILES as i32);
                        assert_eq!(flags, 0);
                        let mut state = crate::path_api::STATE.lock().unwrap();
                        state.shell_calls += 1;
                        assert!(state.shell.len() <= 260);
                        unsafe {
                            std::ptr::copy_nonoverlapping(
                                state.shell.as_ptr(),
                                out,
                                state.shell.len(),
                            );
                        }
                        state.result
                    }
                }
            }
        }
    }
}
mod paths {
    // PRODUCTION_PATHS
    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn lazy_paths_capture_once_and_ignore_unknown_tokens() {
            crate::path_api::reset();
            let mut paths = SequencePaths::default();
            for name in ["UNKNOWN", "ENV_HOME", "DB_UNKNOWN"] {
                assert!(paths.resolve(name).unwrap().is_none());
            }
            assert_eq!(
                paths.resolve("ENV_DIRSEP").unwrap().unwrap(),
                crate::path_api::MAIN_SEPARATOR.to_string()
            );
            assert_eq!(crate::path_api::STATE.lock().unwrap().exe_calls, 0);
            let first = paths.resolve("APPDIR").unwrap();
            crate::path_api::STATE.lock().unwrap().exe = Some("/different/new.exe".into());
            assert_eq!(paths.resolve("APPDIR").unwrap(), first);
            assert_eq!(crate::path_api::STATE.lock().unwrap().exe_calls, 1);
            assert_ne!(SequencePaths::default().resolve("APPDIR").unwrap(), first);
        }
        #[test]
        fn appdir_refuses_unavailable_control_and_oversize_without_caching_failure() {
            crate::path_api::reset();
            crate::path_api::STATE.lock().unwrap().exe = None;
            let mut paths = SequencePaths::default();
            assert!(paths.resolve("APPDIR").is_err());
            crate::path_api::STATE.lock().unwrap().exe = Some("/ok/app.exe".into());
            assert_eq!(paths.resolve("APPDIR").unwrap().as_deref(), Some("/ok"));
            for value in ["/bad\napp.exe".to_owned(), "a".repeat(65537)] {
                crate::path_api::STATE.lock().unwrap().exe = Some(value.into());
                assert!(SequencePaths::default().resolve("APPDIR").is_err());
            }
        }
        #[cfg(feature = "windows")]
        #[test]
        fn named_environment_precedes_shell_and_captures_once() {
            crate::path_api::reset();
            crate::path_api::STATE.lock().unwrap().env = Some(r"D:\Synthetic\x86".into());
            let mut paths = SequencePaths::default();
            assert_eq!(
                paths.resolve("ENV_PROGRAMFILES_X86").unwrap().as_deref(),
                Some(r"D:\Synthetic\x86")
            );
            crate::path_api::STATE.lock().unwrap().env = Some("changed".into());
            assert_eq!(
                paths.resolve("ENV_PROGRAMFILES_X86").unwrap().as_deref(),
                Some(r"D:\Synthetic\x86")
            );
            let state = crate::path_api::STATE.lock().unwrap();
            assert_eq!((state.env_calls, state.shell_calls), (1, 0));
        }
        #[cfg(feature = "windows")]
        #[test]
        fn empty_or_absent_environment_falls_back_to_exact_shell_path() {
            for empty in [false, true] {
                crate::path_api::reset();
                if empty {
                    crate::path_api::STATE.lock().unwrap().env = Some("".into());
                }
                let mut paths = SequencePaths::default();
                assert_eq!(
                    paths.resolve("ENV_PROGRAMFILES_X86").unwrap().as_deref(),
                    Some(r"C:\Program Files")
                );
                assert_eq!(
                    paths.resolve("ENV_PROGRAMFILES_X86").unwrap().as_deref(),
                    Some(r"C:\Program Files")
                );
                let state = crate::path_api::STATE.lock().unwrap();
                assert_eq!((state.env_calls, state.shell_calls), (1, 1));
            }
        }
        #[cfg(feature = "windows")]
        #[test]
        fn invalid_environment_refuses_without_silent_shell_fallback() {
            for invalid in [
                "bad\0path".to_owned(),
                "bad\npath".to_owned(),
                "x".repeat(65537),
            ] {
                crate::path_api::reset();
                crate::path_api::STATE.lock().unwrap().env = Some(invalid.into());
                assert!(SequencePaths::default()
                    .resolve("ENV_PROGRAMFILES_X86")
                    .is_err());
                assert_eq!(crate::path_api::STATE.lock().unwrap().shell_calls, 0);
            }
        }

        #[cfg(all(feature = "windows", target_os = "windows"))]
        #[test]
        fn invalid_native_utf16_environment_and_executable_refuse() {
            use std::os::windows::ffi::OsStringExt;
            crate::path_api::reset();
            let invalid = std::ffi::OsString::from_wide(&[0xd800]);
            crate::path_api::STATE.lock().unwrap().env = Some(invalid.clone());
            assert!(SequencePaths::default()
                .resolve("ENV_PROGRAMFILES_X86")
                .is_err());
            assert_eq!(crate::path_api::STATE.lock().unwrap().shell_calls, 0);
            crate::path_api::STATE.lock().unwrap().exe = Some(invalid.into());
            assert!(SequencePaths::default().resolve("APPDIR").is_err());
        }

        #[cfg(feature = "windows")]
        #[test]
        fn environment_exact_byte_bound_is_accepted_and_cached() {
            crate::path_api::reset();
            crate::path_api::STATE.lock().unwrap().env = Some("a".repeat(65536).into());
            let mut paths = SequencePaths::default();
            assert_eq!(
                paths
                    .resolve("ENV_PROGRAMFILES_X86")
                    .unwrap()
                    .unwrap()
                    .len(),
                65536
            );
            assert_eq!(
                paths
                    .resolve("ENV_PROGRAMFILES_X86")
                    .unwrap()
                    .unwrap()
                    .len(),
                65536
            );
            assert_eq!(crate::path_api::STATE.lock().unwrap().env_calls, 1);
        }
        #[cfg(feature = "windows")]
        #[test]
        fn shell_failure_empty_unterminated_and_invalid_utf16_refuse() {
            for case in 0..5 {
                crate::path_api::reset();
                {
                    let mut state = crate::path_api::STATE.lock().unwrap();
                    match case {
                        0 => state.result = -1,
                        1 => state.shell = vec![0],
                        2 => state.shell = vec![65; 260],
                        3 => state.shell = vec![0xd800, 0],
                        _ => state.shell = vec![65, 10, 0],
                    };
                }
                assert!(SequencePaths::default()
                    .resolve("ENV_PROGRAMFILES_X86")
                    .is_err());
                assert_eq!(crate::path_api::STATE.lock().unwrap().shell_calls, 1);
            }
        }
        #[cfg(not(feature = "windows"))]
        #[test]
        fn nonwindows_program_files_refuses_without_environment_or_shell_reads() {
            crate::path_api::reset();
            assert!(SequencePaths::default()
                .resolve("ENV_PROGRAMFILES_X86")
                .is_err());
            let state = crate::path_api::STATE.lock().unwrap();
            assert_eq!((state.env_calls, state.shell_calls), (0, 0));
        }
    }
}
#[cfg(test)]
mod platform_tests {
    use super::*;
    #[test]
    fn capability_tracks_platform_and_actual_tray_availability() {
        let app = tauri::AppHandle::new();
        assert_eq!(
            tray_preferences_supported(app.clone()),
            cfg!(all(feature = "desktop", feature = "windows"))
        );
        app.0.tray.store(false, Ordering::SeqCst);
        assert!(!tray_preferences_supported(app));
    }
    #[cfg(not(feature = "windows"))]
    #[test]
    fn nonwindows_keeps_existing_left_up_activation_and_no_runtime() {
        use tauri::tray::*;
        let app = tauri::AppHandle::new();
        tray_preferences::start(&app);
        assert!(tray_preferences::activates(
            &app,
            &TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up
            }
        ));
        assert!(!tray_preferences::activates(
            &app,
            &TrayIconEvent::DoubleClick {
                button: MouseButton::Left
            }
        ));
        assert_eq!(app.0.callbacks.lock().unwrap().len(), 1);
        app.drain();
        assert!(app.0.callbacks.lock().unwrap().is_empty());
        assert!(tray_preferences::prepare_hide(&app).is_ok());
    }
}
