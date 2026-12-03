#![allow(dead_code, non_snake_case)]

use std::sync::{Arc, Mutex};
use zeroize::Zeroize;

mod tauri {
    use std::any::{Any, TypeId};
    use std::collections::HashMap;
    use std::sync::Arc;
    #[derive(Clone)]
    pub struct AppHandle(pub Arc<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>);
    pub trait Manager {
        fn state<T: Any + Send + Sync>(&self) -> Arc<T>;
    }
    pub trait Emitter {}
    impl Emitter for AppHandle {}
    impl AppHandle {
        pub fn get_webview_window(&self, label: &str) -> Option<WebviewWindow> {
            assert_eq!(label, "main");
            crate::picker_ui(|ui| ui.main_present).then(|| WebviewWindow(self.clone()))
        }
        pub fn run_on_main_thread(&self, action: impl FnOnce() + Send + 'static) -> Result<(), ()> {
            if crate::picker_ui(|ui| ui.dispatch_fail) {
                return Err(());
            }
            action();
            Ok(())
        }
        pub fn emit_to(
            &self,
            label: &str,
            event: &str,
            payload: impl serde::Serialize,
        ) -> Result<(), ()> {
            assert_eq!(label, "main");
            if crate::picker_ui(|ui| ui.emit_fail) {
                return Err(());
            }
            crate::picker_ui(|ui| {
                ui.events
                    .push((event.to_owned(), serde_json::to_value(payload).unwrap()))
            });
            Ok(())
        }
    }
    #[derive(Clone)]
    pub struct WebviewWindow(AppHandle);
    pub struct Hwnd(pub *mut std::ffi::c_void);
    impl WebviewWindow {
        pub fn label(&self) -> &str {
            "main"
        }
        pub fn app_handle(&self) -> &AppHandle {
            &self.0
        }
        pub fn set_always_on_top(&self, topmost: bool) -> Result<(), ()> {
            if crate::picker_ui(|ui| ui.config_fail) {
                return Err(());
            }
            crate::input(|state| state.topmost = topmost);
            Ok(())
        }
        pub fn emit(&self, event: &str, payload: impl serde::Serialize) -> Result<(), ()> {
            self.0.emit_to("main", event, payload)
        }
        pub fn hwnd(&self) -> Result<Hwnd, ()> {
            Ok(Hwnd(300usize as *mut std::ffi::c_void))
        }
        pub fn unminimize(&self) -> Result<(), ()> {
            if crate::picker_ui(|ui| ui.show_fail) {
                Err(())
            } else {
                Ok(())
            }
        }
        pub fn show(&self) -> Result<(), ()> {
            self.unminimize()
        }
        pub fn set_focus(&self) -> Result<(), ()> {
            if crate::picker_ui(|ui| ui.focus_fail) {
                return Err(());
            }
            crate::input(|state| state.foreground = 300);
            Ok(())
        }
    }
    impl Manager for AppHandle {
        fn state<T: Any + Send + Sync>(&self) -> Arc<T> {
            self.0
                .get(&TypeId::of::<T>())
                .unwrap()
                .clone()
                .downcast()
                .ok()
                .unwrap()
        }
    }
}

mod config {
    use std::sync::Mutex;
    #[derive(Clone, Default)]
    pub struct AutoTypeSafetySettings {
        pub allow_interleaved: bool,
        pub cancel_on_window_change: bool,
        pub cancel_on_title_change: bool,
        pub abort_on_windows: Vec<String>,
    }
    impl AutoTypeSafetySettings {
        pub fn validate_abort_windows(&self) -> Result<Vec<String>, String> {
            Ok(self.abort_on_windows.clone())
        }
    }
    #[derive(Default)]
    pub struct ConfigStore(pub Mutex<(u64, AutoTypeSafetySettings)>);
    impl ConfigStore {
        pub fn password_reference_confirmation(&self) -> Result<bool, String> {
            if crate::picker_ui(|ui| ui.config_fail || ui.password_reference_config_fail) {
                Err("synthetic-config-refusal".into())
            } else {
                Ok(crate::picker_ui(|ui| {
                    ui.password_reference_policy.unwrap_or(true)
                }))
            }
        }
        pub fn autotype_adjust_keyboard_layout(&self) -> Result<bool, String> {
            if crate::picker_ui(|ui| ui.config_fail) {
                Err("synthetic-config-refusal".into())
            } else {
                Ok(true)
            }
        }
        pub fn autotype_window_preferences(&self) -> Result<(bool, bool), String> {
            if crate::picker_ui(|ui| ui.config_fail) {
                Err("synthetic-config-refusal".into())
            } else {
                Ok((false, false))
            }
        }
        pub fn autotype_inter_key_delay(&self) -> Result<i32, String> {
            if crate::picker_ui(|ui| ui.config_fail) {
                return Err("synthetic-config-refusal".into());
            }
            Ok(0)
        }
        pub fn char_picker_preferences(&self) -> Result<(bool, bool), String> {
            crate::picker_ui(|ui| {
                if ui.config_fail {
                    Err("synthetic-config-refusal".into())
                } else {
                    Ok((true, ui.reveal_source))
                }
            })
        }
        pub fn autotype_policy_after(
            &self,
            revision: Option<u64>,
        ) -> Result<Option<(u64, AutoTypeSafetySettings, bool)>, String> {
            let policy = self.0.lock().map_err(|_| "AUTOTYPE_POLICY_UNAVAILABLE")?;
            Ok((revision != Some(policy.0)).then(|| (policy.0, policy.1.clone(), true)))
        }
    }
}

mod vault {
    use std::collections::HashMap;
    use std::sync::{atomic::AtomicBool, Mutex};
    #[derive(Clone)]
    pub struct VaultSession {
        pub open: bool,
        pub history_lifetime: uuid::Uuid,
        pub revision: u64,
    }
    impl VaultSession {
        pub fn is_open(&self) -> bool {
            self.open
        }
        // PRODUCTION_ORIGIN_CAPTURE
    }
    #[derive(Default)]
    pub struct Inner {
        pub parked: HashMap<String, VaultSession>,
    }
    #[derive(Default)]
    pub struct SessionEndSignal(pub AtomicBool);
    impl SessionEndSignal {
        pub fn is_pending(&self) -> bool {
            !self.0.load(std::sync::atomic::Ordering::Acquire)
        }
    }
    #[derive(Default)]
    pub struct VaultSessions {
        pub closing: AtomicBool,
        pub inner: Mutex<Inner>,
        pub active_end: std::sync::Arc<SessionEndSignal>,
    }
    impl VaultSessions {
        pub fn is_closing(&self) -> bool {
            self.closing.load(std::sync::atomic::Ordering::Acquire)
        }
        pub fn active_id(&self) -> Option<String> {
            (!self.is_closing()).then(|| "synthetic-active".into())
        }
        pub fn watch_active_end(
            &self,
            _: impl FnOnce() + Send + 'static,
        ) -> std::sync::Arc<SessionEndSignal> {
            self.active_end.clone()
        }
        // PRODUCTION_ORIGIN_CURRENT
    }
    pub mod autotype_matching {
        pub fn normalize(value: &str, _: bool) -> String {
            value.trim().to_owned()
        }
        pub fn window_matches(pattern: &str, title: &str, _: bool) -> bool {
            pattern.eq_ignore_ascii_case(title)
        }
    }
}

#[derive(Default)]
struct InputState {
    foreground: usize,
    title: String,
    windows: Vec<(usize, bool)>,
    text: Vec<String>,
    keys: Vec<enigo::Key>,
    key_actions: Vec<(enigo::Key, enigo::Direction)>,
    map_override: Option<i16>,
    map_calls: usize,
    physical_modifiers: u8,
    posts: Vec<(usize, u16)>,
    fail_new: bool,
    fail_text: bool,
    fail_post_at: Option<usize>,
    hook: Option<Box<dyn FnOnce() + Send>>,
    invalid_window: Option<usize>,
    disabled: bool,
    iconic: bool,
    process_override: Option<u32>,
    keyboard_layout: usize,
    topmost: bool,
}
#[derive(Default)]
struct PickerUi {
    main_present: bool,
    dispatch_fail: bool,
    emit_fail: bool,
    show_fail: bool,
    focus_fail: bool,
    restore_fail: bool,
    config_fail: bool,
    reveal_source: bool,
    password_reference_policy: Option<bool>,
    password_reference_config_fail: bool,
    events: Vec<(String, serde_json::Value)>,
}
fn picker_ui<T>(read: impl FnOnce(&mut PickerUi) -> T) -> T {
    static UI: std::sync::OnceLock<Mutex<PickerUi>> = std::sync::OnceLock::new();
    read(
        &mut UI
            .get_or_init(|| {
                Mutex::new(PickerUi {
                    main_present: true,
                    ..Default::default()
                })
            })
            .lock()
            .unwrap(),
    )
}
static INPUT: Mutex<Option<InputState>> = Mutex::new(None);
fn input<T>(f: impl FnOnce(&mut InputState) -> T) -> T {
    f(INPUT.lock().unwrap().as_mut().unwrap())
}
fn run_hook() {
    let hook = input(|s| s.hook.take());
    if let Some(hook) = hook {
        hook();
    }
}

mod enigo {
    use crate::{input, run_hook};
    #[derive(Default)]
    pub struct Settings;
    pub struct Enigo;
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Key {
        Tab,
        Return,
        Space,
        Backspace,
        Delete,
        Escape,
        UpArrow,
        DownArrow,
        LeftArrow,
        RightArrow,
        Home,
        End,
        PageUp,
        PageDown,
        CapsLock,
        Help,
        F1,
        F2,
        F3,
        F4,
        F5,
        F6,
        F7,
        F8,
        F9,
        F10,
        F11,
        F12,
        F13,
        F14,
        F15,
        F16,
        F17,
        F18,
        F19,
        F20,
        F21,
        F22,
        F23,
        F24,
        Add,
        Subtract,
        Multiply,
        Divide,
        Numpad0,
        Numpad1,
        Numpad2,
        Numpad3,
        Numpad4,
        Numpad5,
        Numpad6,
        Numpad7,
        Numpad8,
        Numpad9,
        Insert,
        Cancel,
        Clear,
        Numlock,
        PrintScr,
        LWin,
        RWin,
        Apps,
        Scroll,
        Shift,
        Control,
        Alt,
        Other(u32),
        Meta,
        ScrollLock,
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Direction {
        Click,
        Press,
        Release,
    }
    pub trait Keyboard {
        fn text(&mut self, value: &str) -> Result<(), ()>;
        fn key(&mut self, key: Key, direction: Direction) -> Result<(), ()>;
    }
    impl Enigo {
        pub fn new(_: &Settings) -> Result<Self, ()> {
            if input(|s| s.fail_new) {
                Err(())
            } else {
                Ok(Self)
            }
        }
    }
    impl Keyboard for Enigo {
        fn text(&mut self, value: &str) -> Result<(), ()> {
            if input(|s| s.fail_text) {
                return Err(());
            }
            input(|s| s.text.push(value.to_owned()));
            run_hook();
            Ok(())
        }
        fn key(&mut self, key: Key, direction: Direction) -> Result<(), ()> {
            input(|s| {
                s.key_actions.push((key, direction));
                if direction == Direction::Click {
                    s.keys.push(key);
                }
            });
            run_hook();
            Ok(())
        }
    }
}

mod windows_sys {
    pub mod Win32 {
        pub mod Foundation {
            pub type HWND = *mut std::ffi::c_void;
        }
        pub mod UI {
            pub mod Input {
                pub mod KeyboardAndMouse {
                    pub const VK_SHIFT: u16 = 0x10;
                    pub const VK_CONTROL: u16 = 0x11;
                    pub const VK_MENU: u16 = 0x12;
                    pub unsafe fn GetAsyncKeyState(key: i32) -> i16 {
                        let flag = match key {
                            0x10 => 1,
                            0x11 => 2,
                            0x12 => 4,
                            _ => 0,
                        };
                        crate::input(|s| {
                            if s.physical_modifiers & flag != 0 {
                                i16::MIN
                            } else {
                                0
                            }
                        })
                    }
                    pub unsafe fn VkKeyScanExW(unit: u16, _: *mut std::ffi::c_void) -> i16 {
                        crate::input(|s| {
                            s.map_calls += 1;
                            s.map_override.unwrap_or_else(|| {
                                if (65..=90).contains(&unit) {
                                    (0x100 | unit) as i16
                                } else if (97..=122).contains(&unit) {
                                    (unit - 32) as i16
                                } else {
                                    unit as i16
                                }
                            })
                        })
                    }
                    pub unsafe fn GetKeyboardLayout(_: u32) -> *mut std::ffi::c_void {
                        crate::input(|state| state.keyboard_layout as _)
                    }
                    pub unsafe fn ActivateKeyboardLayout(
                        layout: *mut std::ffi::c_void,
                        flags: u32,
                    ) -> *mut std::ffi::c_void {
                        assert_eq!(flags, 0);
                        crate::input(|state| {
                            let previous = state.keyboard_layout;
                            state.keyboard_layout = layout as usize;
                            previous as _
                        })
                    }
                    pub unsafe fn IsWindowEnabled(_: *mut std::ffi::c_void) -> i32 {
                        crate::input(|state| i32::from(!state.disabled))
                    }
                }
            }
            pub mod Shell {
                pub const CSIDL_PROGRAM_FILES: u32 = 0x26;
                pub unsafe fn SHGetFolderPathW(
                    _: *mut std::ffi::c_void,
                    _: i32,
                    _: *mut std::ffi::c_void,
                    _: u32,
                    _: *mut u16,
                ) -> i32 {
                    panic!("path capture is covered by the separate synthetic path fixture")
                }
            }
            pub mod WindowsAndMessaging {
                use crate::{input, run_hook};
                use std::ffi::c_void;
                pub const GW_HWNDNEXT: u32 = 2;
                pub const GWL_EXSTYLE: i32 = -20;
                pub const GWL_STYLE: i32 = -16;
                pub const WS_DISABLED: u32 = 0x08000000;
                pub const WS_EX_NOACTIVATE: u32 = 0x08000000;
                pub const WS_EX_TOOLWINDOW: u32 = 0x80;
                pub const WS_EX_TOPMOST: u32 = 0x8;
                pub unsafe fn GetShellWindow() -> *mut c_void {
                    std::ptr::null_mut()
                }
                pub unsafe fn GetWindowLongW(_: *mut c_void, index: i32) -> i32 {
                    input(|state| {
                        if index == GWL_STYLE && state.disabled {
                            WS_DISABLED as i32
                        } else if index == GWL_EXSTYLE && state.topmost {
                            WS_EX_TOPMOST as i32
                        } else {
                            0
                        }
                    })
                }
                pub unsafe fn GetClassNameW(
                    _: *mut c_void,
                    output: *mut u16,
                    capacity: i32,
                ) -> i32 {
                    let name = "SyntheticClass".encode_utf16().collect::<Vec<_>>();
                    assert!(capacity as usize > name.len());
                    std::ptr::copy_nonoverlapping(name.as_ptr(), output, name.len());
                    *output.add(name.len()) = 0;
                    name.len() as i32
                }
                pub const WM_CHAR: u32 = 0x102;
                pub unsafe fn GetForegroundWindow() -> *mut c_void {
                    input(|s| s.foreground as *mut c_void)
                }
                pub unsafe fn IsWindow(window: *mut c_void) -> i32 {
                    input(|state| {
                        i32::from(
                            !window.is_null() && state.invalid_window != Some(window as usize),
                        )
                    })
                }
                pub unsafe fn GetWindowThreadProcessId(
                    window: *mut c_void,
                    process: *mut u32,
                ) -> u32 {
                    *process = if window as usize == 300 {
                        std::process::id()
                    } else {
                        input(|state| state.process_override.unwrap_or(42))
                    };
                    7
                }
                pub unsafe fn IsIconic(_: *mut c_void) -> i32 {
                    input(|state| i32::from(state.iconic))
                }
                pub unsafe fn SetForegroundWindow(window: *mut c_void) -> i32 {
                    if crate::picker_ui(|ui| ui.restore_fail) {
                        return 0;
                    }
                    input(|state| state.foreground = window as usize);
                    1
                }
                pub unsafe fn GetWindowTextLengthW(_: *mut c_void) -> i32 {
                    input(|s| s.title.encode_utf16().count() as i32)
                }
                pub unsafe fn GetWindowTextW(
                    _: *mut c_void,
                    output: *mut u16,
                    capacity: i32,
                ) -> i32 {
                    let title: Vec<u16> = input(|s| s.title.encode_utf16().collect());
                    assert!(capacity as usize > title.len());
                    std::ptr::copy_nonoverlapping(title.as_ptr(), output, title.len());
                    title.len() as i32
                }
                pub unsafe fn GetWindow(window: *mut c_void, command: u32) -> *mut c_void {
                    assert_eq!(command, GW_HWNDNEXT);
                    input(|s| {
                        s.windows
                            .iter()
                            .position(|(handle, _)| *handle == window as usize)
                            .and_then(|index| s.windows.get(index + 1))
                            .map_or(0, |(handle, _)| *handle) as *mut c_void
                    })
                }
                pub unsafe fn IsWindowVisible(window: *mut c_void) -> i32 {
                    input(|s| {
                        i32::from(
                            s.windows
                                .iter()
                                .any(|(handle, visible)| *handle == window as usize && *visible),
                        )
                    })
                }
                pub unsafe fn PostMessageW(
                    window: *mut c_void,
                    message: u32,
                    value: usize,
                    _: isize,
                ) -> i32 {
                    assert_eq!(message, WM_CHAR);
                    let succeeded = input(|s| {
                        if s.fail_post_at == Some(s.posts.len()) {
                            return false;
                        }
                        s.posts.push((window as usize, value as u16));
                        true
                    });
                    if succeeded {
                        run_hook();
                    }
                    i32::from(succeeded)
                }
            }
        }
    }
}

mod system_lock {
    pub fn minimize_automatically(window: &crate::tauri::WebviewWindow) -> Result<(), ()> {
        window.unminimize()
    }
}
mod platform {
    pub mod autotype {
        // The generator embeds the current parser/REF, comments, values,
        // metadata, replay and safety bodies here. Only external OS/Tauri/vault
        // seams above are synthetic; no shared clipboard or native input runs.
        // PRODUCTION_AUTOTYPE
    }
    pub mod focus {
        use zeroize::Zeroize;
        fn foreground_is_tcato(window: *mut std::ffi::c_void) -> bool {
            window as usize == 100
        }
        mod tcato_destination { // PRODUCTION_TCATO_DESTINATION
        }
        pub(crate) use tcato_destination::{capture_tcato_destination, TcatoDestination};
        mod drop_to_back { // PRODUCTION_EXACT_HANDOFF
        }
        mod entry_menu { // PRODUCTION_MENU_FOCUS
        }
        pub(crate) use entry_menu::{entry_menu_popup_foreground_allowed, EntryMenuFocus};
        // PRODUCTION_TCATO
    }
}

mod owned_cleanup {
    use super::*;
    pub use crate::platform::autotype::SpecialKey;
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    pub struct ObservedText {
        pub value: String,
    }
    static RELEASES: Mutex<Vec<bool>> = Mutex::new(Vec::new());
    impl Zeroize for ObservedText {
        fn zeroize(&mut self) {
            self.value.zeroize();
        }
    }
    impl Drop for ObservedText {
        fn drop(&mut self) {
            RELEASES.lock().unwrap().push(self.value.is_empty());
            self.value.zeroize();
        }
    }
    // PRODUCTION_OWNED_CLEANUP
    pub fn reset() {
        RELEASES.lock().unwrap().clear();
    }
    pub fn releases() -> Vec<bool> {
        RELEASES.lock().unwrap().clone()
    }
}

#[cfg(test)]
// BEGIN_PROMPT_CONTROLS
pub(crate) fn fixture_expire() {
    board().lock().unwrap().pending.as_mut().unwrap().deadline = std::time::Instant::now();
}
pub(crate) fn fixture_source_cleared() -> bool {
    board()
        .lock()
        .unwrap()
        .pending
        .as_ref()
        .is_some_and(|pending| {
            pending.source.is_empty() && pending.sender.is_none() && !pending.choosing
        })
}
pub(crate) fn fixture_empty() -> bool {
    board().lock().unwrap().pending.is_none()
}
pub(crate) fn fixture_confirmation_empty_source() -> bool {
    board()
        .lock()
        .unwrap()
        .pending
        .as_ref()
        .is_some_and(|pending| {
            pending.request.kind == RequestKind::PasswordReference
                && pending.source.is_empty()
                && pending.sender.is_some()
                && pending.choosing
        })
}
// END_PROMPT_CONTROLS
mod tests {
    use super::*;
    use platform::autotype::{self, AutotypeContext, AutotypeToken, ReplaySession};
    use tauri::Manager;
    pub(crate) fn app() -> tauri::AppHandle {
        use std::any::TypeId;
        use std::collections::HashMap;
        autotype::picking::prompt::cancel_pending();
        picker_ui(|ui| {
            *ui = PickerUi {
                main_present: true,
                ..Default::default()
            }
        });
        *INPUT.lock().unwrap() = Some(InputState {
            keyboard_layout: 0x409,
            foreground: 200,
            title: "Synthetic window".into(),
            windows: vec![(100, true), (200, true)],
            ..Default::default()
        });
        let mut states: HashMap<TypeId, Arc<dyn std::any::Any + Send + Sync>> = HashMap::new();
        states.insert(
            TypeId::of::<config::ConfigStore>(),
            Arc::new(config::ConfigStore::default()),
        );
        states.insert(
            TypeId::of::<Mutex<vault::VaultSession>>(),
            Arc::new(Mutex::new(vault::VaultSession {
                open: true,
                history_lifetime: uuid::Uuid::from_u128(1),
                revision: 3,
            })),
        );
        states.insert(
            TypeId::of::<vault::VaultSessions>(),
            Arc::new(vault::VaultSessions::default()),
        );
        tauri::AppHandle(Arc::new(states))
    }
    fn bound(app: &tauri::AppHandle) -> ReplaySession {
        let mut session = ReplaySession::new(app).unwrap();
        session.bind_source(
            app.state::<Mutex<vault::VaultSession>>()
                .lock()
                .unwrap()
                .autotype_origin(),
        );
        session
    }
    fn picker_worker(
        app: &tauri::AppHandle,
        running: Arc<std::sync::atomic::AtomicBool>,
    ) -> std::thread::JoinHandle<(
        autotype::picking::prompt::PickerSession,
        Result<Option<Vec<usize>>, autotype::AutotypeError>,
    )> {
        let app = app.clone();
        let origin = app
            .state::<Mutex<vault::VaultSession>>()
            .lock()
            .unwrap()
            .autotype_origin();
        std::thread::spawn(move || {
            let request = autotype::picking::request("PICKCHARS:Password:count=2")
                .unwrap()
                .unwrap();
            let encoded = autotype::picking::encode(request, "A🙂Z".into()).unwrap();
            let name = encoded
                .strip_prefix('{')
                .unwrap()
                .strip_suffix('}')
                .unwrap();
            let spec = autotype::picking::decode(name).unwrap();
            let mut picker = autotype::picking::prompt::PickerSession::new(&app, Some(origin));
            let result = picker.choose(&spec, || running.load(std::sync::atomic::Ordering::SeqCst));
            (picker, result)
        })
    }
    fn wait_picker(app: &tauri::AppHandle) -> autotype::picking::prompt::Request {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            if let Some(request) = autotype::picking::prompt::current(app).unwrap() {
                return request;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "synthetic picker request"
            );
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    fn wait_replay_finished(app: &tauri::AppHandle) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        loop {
            if let Ok(session) = ReplaySession::new(app) {
                drop(session);
                break;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "synthetic replay completion"
            );
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    fn reference_pipeline(app: &tauri::AppHandle, sequence: &str, flag: bool) {
        let mut context = AutotypeContext::default();
        context.password_reference_used = flag;
        autotype::run_sequence_admitted_with_prompt_guard(
            sequence,
            &context,
            bound(app),
            || true,
            || true,
        )
        .unwrap();
    }

    #[test]
    fn password_reference_actual_prompt_has_no_source_and_refuses_every_preview_or_nonempty_reply()
    {
        use autotype::picking::prompt;
        let app = app();
        reference_pipeline(&app, "synthetic-terminal", true);
        let request = wait_picker(&app);
        assert!(request.kind == prompt::RequestKind::PasswordReference);
        assert!(
            request.length == 0
                && request.count == 0
                && request.hidden
                && request.remaining_ms <= 120000
        );
        assert!(prompt::fixture_confirmation_empty_source());
        assert!(input(|state| state.text.is_empty()
            && state.keys.is_empty()
            && state.posts.is_empty()));
        let wire = serde_json::to_value(&request).unwrap();
        assert_eq!(wire.as_object().unwrap().len(), 6);
        assert_eq!(wire["kind"], "passwordReference");
        for (indices, hidden, accept) in [
            (vec![0], true, true),
            (vec![], false, true),
            (vec![], true, false),
        ] {
            assert!(prompt::reply(&app, &request.id, indices, hidden, accept).is_err());
            assert!(prompt::fixture_confirmation_empty_source());
        }
        let preview = prompt::reply(&app, &request.id, vec![], true, true).unwrap();
        assert!(preview.selected.is_none() && preview.source.is_none());
        wait_replay_finished(&app);
        assert!(input(
            |state| state.text.concat() == "synthetic-terminal" && state.foreground == 200
        ));
        assert!(prompt::fixture_empty());
    }

    #[test]
    fn password_reference_confirmation_precedes_character_selection_and_all_input() {
        use autotype::picking::prompt;
        let app = app();
        let sequence = autotype::values::expand_values_with_picks(
            "pre{PICKCHARS:Password:count=2}post",
            |name| {
                Ok(name
                    .eq_ignore_ascii_case("PASSWORD")
                    .then(|| "A🙂Z".to_owned()))
            },
        )
        .unwrap();
        reference_pipeline(&app, &sequence, true);
        let first = wait_picker(&app);
        assert!(first.kind == prompt::RequestKind::PasswordReference);
        prompt::reply(&app, &first.id, vec![], true, true).unwrap();
        let second = wait_picker(&app);
        assert!(second.kind == prompt::RequestKind::Characters && second.id != first.id);
        assert!(input(
            |state| state.text.is_empty() && state.posts.is_empty()
        ));
        prompt::reply(&app, &second.id, vec![1, 2], true, true).unwrap();
        wait_replay_finished(&app);
        assert!(input(
            |state| state.text.concat() == "pre🙂post" && state.foreground == 200
        ));
        assert_eq!(
            picker_ui(|ui| ui
                .events
                .iter()
                .filter(|(event, _)| event == "char-picker-request")
                .count()),
            2
        );
        assert!(prompt::fixture_empty());
    }

    #[test]
    fn password_reference_cancel_lock_revision_aba_expiry_and_third_focus_stop_before_input() {
        use autotype::picking::prompt;
        for mode in [
            "cancel",
            "lock",
            "revision",
            "aba",
            "expiry",
            "focus",
            "caller-cancel",
        ] {
            let app = app();
            reference_pipeline(&app, "synthetic-refusal-only", true);
            let request = wait_picker(&app);
            match mode {
                "cancel" => prompt::cancel(&app, &request.id),
                "lock" => {
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .open = false
                }
                "revision" => {
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .revision += 1
                }
                "aba" => app
                    .state::<vault::VaultSessions>()
                    .active_end
                    .0
                    .store(true, std::sync::atomic::Ordering::Release),
                "expiry" => prompt::fixture_expire(),
                "focus" => input(|state| state.foreground = 400),
                "caller-cancel" => autotype::cancel_replay(),
                _ => unreachable!(),
            }
            wait_replay_finished(&app);
            assert!(
                input(|state| state.text.is_empty()
                    && state.keys.is_empty()
                    && state.posts.is_empty()),
                "{mode}"
            );
            assert!(prompt::fixture_empty(), "{mode}");
        }
    }

    #[test]
    fn password_reference_disabled_policy_and_unrelated_context_do_not_prompt() {
        use autotype::picking::prompt;
        for (policy, flag) in [(false, true), (true, false)] {
            let app = app();
            picker_ui(|ui| ui.password_reference_policy = Some(policy));
            reference_pipeline(&app, "synthetic-no-prompt", flag);
            wait_replay_finished(&app);
            assert!(input(|state| state.text.concat() == "synthetic-no-prompt"));
            assert!(prompt::fixture_empty());
            assert!(!picker_ui(|ui| ui
                .events
                .iter()
                .any(|(event, _)| event == "char-picker-request")));
        }
    }

    #[test]
    fn password_reference_newly_enabled_policy_stops_unapproved_replay_at_next_input_boundary() {
        let app = app();
        picker_ui(|ui| ui.password_reference_policy = Some(false));
        input(|state| {
            state.hook = Some(Box::new(|| {
                picker_ui(|ui| ui.password_reference_policy = Some(true))
            }))
        });
        reference_pipeline(&app, "A{TAB}B", true);
        wait_replay_finished(&app);
        assert!(input(
            |state| state.text.concat() == "A" && state.keys.is_empty()
        ));
    }

    #[test]
    fn password_reference_approval_remains_operation_scoped_when_saved_policy_changes() {
        use autotype::picking::prompt;
        let app = app();
        input(|state| {
            state.hook = Some(Box::new(|| {
                picker_ui(|ui| {
                    ui.password_reference_policy = Some(false);
                    ui.password_reference_policy = Some(true);
                });
            }));
        });
        reference_pipeline(&app, "A{TAB}B", true);
        let request = wait_picker(&app);
        prompt::reply(&app, &request.id, vec![], true, true).unwrap();
        wait_replay_finished(&app);
        assert!(input(|state| state.text.concat() == "AB"));
        assert_eq!(
            picker_ui(|ui| ui
                .events
                .iter()
                .filter(|(event, _)| event == "char-picker-request")
                .count()),
            1
        );
        assert!(prompt::fixture_empty());
    }

    #[test]
    fn password_reference_config_failure_refuses_before_prompt_or_input() {
        let app = app();
        let session = bound(&app);
        picker_ui(|ui| ui.password_reference_config_fail = true);
        let mut context = AutotypeContext::default();
        context.password_reference_used = true;
        autotype::run_sequence_admitted_with_prompt_guard(
            "synthetic-config-refusal",
            &context,
            session,
            || true,
            || true,
        )
        .unwrap();
        wait_replay_finished(&app);
        assert!(input(
            |state| state.text.is_empty() && state.posts.is_empty()
        ));
        assert!(!picker_ui(|ui| ui
            .events
            .iter()
            .any(|(event, _)| event == "char-picker-request")));
    }
    #[test]
    fn real_picker_broker_validates_indices_clears_source_and_restores_captured_destination() {
        use autotype::picking::prompt;
        let app = app();
        picker_ui(|ui| ui.reveal_source = true);
        let worker = picker_worker(&app, Arc::new(std::sync::atomic::AtomicBool::new(true)));
        let request = wait_picker(&app);
        assert_eq!(
            (request.length, request.count, request.hidden),
            (4, 2, true)
        );
        let encoded = picker_ui(|ui| serde_json::to_string(&ui.events).unwrap());
        assert!(!encoded.contains("A🙂Z"));
        prompt::cancel(&app, "foreign-request");
        assert!(prompt::reply(&app, "foreign-request", vec![1, 2], true, true).is_err());
        input(|state| state.foreground = 200);
        let (other, busy) = picker_worker(&app, Arc::new(std::sync::atomic::AtomicBool::new(true)))
            .join()
            .unwrap();
        assert!(
            matches!(busy, Err(autotype::AutotypeError::Policy(ref error)) if error == "AUTOTYPE_CHARACTER_SELECTION_BUSY")
        );
        drop(other);
        input(|state| state.foreground = 300);
        for indices in [vec![99], vec![1], vec![0, 1]] {
            assert!(prompt::reply(&app, &request.id, indices, true, true).is_err());
        }
        let hidden = prompt::reply(&app, &request.id, vec![1, 2], true, false).unwrap();
        assert!(hidden.selected.is_none() && hidden.source.is_none());
        let visible = prompt::reply(&app, &request.id, vec![1, 2], false, false).unwrap();
        assert_eq!(visible.selected.as_deref(), Some("🙂"));
        assert_eq!(visible.source.as_deref(), Some("A🙂Z"));
        prompt::reply(&app, &request.id, vec![1, 2], true, true).unwrap();
        assert!(prompt::current(&app).unwrap().is_none());
        assert!(prompt::focus_lease(&app).unwrap().is_some());
        assert!(prompt::fixture_source_cleared());
        assert!(prompt::reply(&app, &request.id, vec![1, 2], true, true).is_err());
        let (picker, result) = worker.join().unwrap();
        assert_eq!(result.unwrap(), Some(vec![1, 2]));
        assert!(picker.restore(|| true));
        assert!(picker.destination_current());
        assert_eq!(input(|state| state.foreground), 200);
        drop(picker);
        assert!(prompt::fixture_empty());
        assert!(input(
            |state| state.text.is_empty() && state.posts.is_empty()
        ));
    }
    #[test]
    fn real_picker_wait_revokes_on_cancel_origin_focus_expiry_stop_and_missing_main() {
        use autotype::picking::prompt;
        for mode in ["cancel", "origin", "focus", "expiry", "stop", "main"] {
            let app = app();
            let running = Arc::new(std::sync::atomic::AtomicBool::new(true));
            let worker = picker_worker(&app, running.clone());
            let request = wait_picker(&app);
            match mode {
                "cancel" => prompt::cancel(&app, &request.id),
                "origin" => {
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .revision += 1
                }
                "focus" => input(|state| state.foreground = 400),
                "expiry" => prompt::fixture_expire(),
                "stop" => running.store(false, std::sync::atomic::Ordering::SeqCst),
                "main" => picker_ui(|ui| ui.main_present = false),
                _ => unreachable!(),
            }
            let (picker, result) = worker.join().unwrap();
            assert!(result.unwrap().is_none(), "{mode}");
            drop(picker);
            assert!(prompt::fixture_empty(), "{mode}");
            assert!(input(
                |state| state.text.is_empty() && state.posts.is_empty()
            ));
        }
    }
    #[test]
    fn real_picker_admission_and_native_show_failures_drop_pending_buffers() {
        use autotype::picking::prompt;
        for mode in ["config", "dispatch", "emit", "show", "focus"] {
            let app = app();
            picker_ui(|ui| match mode {
                "config" => ui.config_fail = true,
                "dispatch" => ui.dispatch_fail = true,
                "emit" => ui.emit_fail = true,
                "show" => ui.show_fail = true,
                "focus" => ui.focus_fail = true,
                _ => unreachable!(),
            });
            let (picker, result) =
                picker_worker(&app, Arc::new(std::sync::atomic::AtomicBool::new(true)))
                    .join()
                    .unwrap();
            assert!(result.is_err() || result.unwrap().is_none());
            drop(picker);
            assert!(prompt::fixture_empty());
        }
    }
    #[test]
    fn real_picker_restore_refuses_native_failure_foreign_focus_and_changed_origin() {
        use autotype::picking::prompt;
        for mode in ["native", "foreign", "origin"] {
            let app = app();
            let worker = picker_worker(&app, Arc::new(std::sync::atomic::AtomicBool::new(true)));
            let request = wait_picker(&app);
            prompt::reply(&app, &request.id, vec![1, 2], true, true).unwrap();
            let (picker, result) = worker.join().unwrap();
            assert!(result.unwrap().is_some());
            match mode {
                "native" => picker_ui(|ui| ui.restore_fail = true),
                "foreign" => input(|state| state.foreground = 400),
                "origin" => {
                    app.state::<Mutex<vault::VaultSession>>()
                        .lock()
                        .unwrap()
                        .revision += 1
                }
                _ => unreachable!(),
            }
            assert!(!picker.restore(|| true));
            drop(picker);
            assert!(prompt::fixture_empty());
            assert!(input(
                |state| state.posts.is_empty() && state.text.is_empty()
            ));
        }
    }
    #[test]
    fn captured_tcato_destination_refuses_retargeting_reused_process_disabled_and_iconic_window() {
        for mode in ["focus", "process", "dead", "disabled", "iconic"] {
            let app = app();
            let destination = platform::focus::capture_tcato_destination().unwrap();
            match mode {
                "focus" => input(|state| state.foreground = 400),
                "process" => input(|state| state.process_override = Some(99)),
                "dead" => input(|state| state.invalid_window = Some(200)),
                "disabled" => input(|state| state.disabled = true),
                "iconic" => input(|state| state.iconic = true),
                _ => unreachable!(),
            }
            assert!(!destination.is_current());
            platform::focus::send_text_to_destination_admitted(
                "synthetic",
                bound(&app),
                destination,
            )
            .unwrap();
            assert!(input(|state| state.posts.is_empty()));
        }
    }
    #[test]
    fn real_replay_parses_delay_kinds_and_refuses_invalid_timing_before_input() {
        let app = app();
        let tokens =
            autotype::parse_sequence("A{DELAY 0}{DELAY=0}B", &AutotypeContext::default()).unwrap();
        assert!(matches!(tokens[1], AutotypeToken::Delay(0)));
        assert!(matches!(tokens[2], AutotypeToken::SetDelay(0)));
        autotype::execute_tokens_admitted(&tokens, &mut bound(&app)).unwrap();
        assert_eq!(input(|state| state.text.concat()), "AB");
        let before = input(|state| state.text.len());
        for text in ["A{DELAY invalid}B", "A{DELAY -1}B", "A{DELAY=4294967296}B"] {
            assert!(autotype::parse_sequence(text, &AutotypeContext::default()).is_err());
        }
        assert_eq!(input(|state| state.text.len()), before);
    }
    #[test]
    fn actual_pipeline_waits_for_native_picker_then_restores_before_first_input() {
        use autotype::picking::prompt;
        let app = app();
        let mut context = AutotypeContext::default();
        context.password = "A🙂Z".into();
        let sequence = autotype::values::expand_values_with_picks(
            "pre{PICKCHARS:Password:count=2}{DELAY=0}post",
            |name| {
                Ok(name
                    .eq_ignore_ascii_case("PASSWORD")
                    .then(|| context.password.clone()))
            },
        )
        .unwrap();
        autotype::run_sequence_admitted_with_prompt_guard(
            &sequence,
            &context,
            bound(&app),
            || true,
            || true,
        )
        .unwrap();
        let request = wait_picker(&app);
        assert!(input(
            |state| state.text.is_empty() && state.posts.is_empty()
        ));
        prompt::reply(&app, &request.id, vec![1, 2], true, true).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            if let Ok(session) = ReplaySession::new(&app) {
                drop(session);
                break;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(input(|state| state.text.concat()), "pre🙂post");
        assert_eq!(input(|state| state.foreground), 200);
        assert!(prompt::fixture_empty());
    }

    #[test]
    fn preadmitted_replay_stays_cancelled_when_close_precedes_bind_and_new_admission() {
        let app = app();
        app.state::<config::ConfigStore>()
            .0
            .lock()
            .unwrap()
            .1
            .allow_interleaved = true;
        let origin = app
            .state::<Mutex<vault::VaultSession>>()
            .lock()
            .unwrap()
            .autotype_origin();
        let mut old = ReplaySession::new(&app).unwrap();
        autotype::cancel_replay();
        app.state::<Mutex<vault::VaultSession>>()
            .lock()
            .unwrap()
            .history_lifetime = uuid::Uuid::from_u128(2);
        old.bind_source(origin);
        let mut fresh = bound(&app);
        assert!(!old.is_current());
        assert!(fresh.is_current());
        assert!(!old.is_current());
    }
    #[test]
    fn origin_cancellation_is_sticky_across_close_revision_restore_and_same_path_reopen() {
        for change in 0..3 {
            let app = app();
            let mut old = bound(&app);
            let active = app.state::<Mutex<vault::VaultSession>>();
            let saved = active.lock().unwrap().clone();
            {
                let mut source = active.lock().unwrap();
                match change {
                    0 => source.open = false,
                    1 => source.revision += 1,
                    _ => source.history_lifetime = uuid::Uuid::from_u128(2),
                }
            }
            assert!(!old.is_current());
            *active.lock().unwrap() = saved;
            assert!(!old.is_current());
        }
    }
    #[test]
    fn parked_origin_survives_switch_then_is_permanently_revoked_when_closed() {
        let app = app();
        let source = app
            .state::<Mutex<vault::VaultSession>>()
            .lock()
            .unwrap()
            .clone();
        let source_origin = source.autotype_origin();
        app.state::<vault::VaultSessions>()
            .inner
            .lock()
            .unwrap()
            .parked
            .insert("synthetic-first".into(), source.clone());
        app.state::<Mutex<vault::VaultSession>>()
            .lock()
            .unwrap()
            .history_lifetime = uuid::Uuid::from_u128(2);
        let mut session = ReplaySession::new(&app).unwrap();
        session.bind_source(source_origin);
        assert!(session.is_current());
        app.state::<vault::VaultSessions>()
            .inner
            .lock()
            .unwrap()
            .parked
            .clear();
        assert!(!session.is_current());
        app.state::<vault::VaultSessions>()
            .inner
            .lock()
            .unwrap()
            .parked
            .insert("synthetic-first".into(), source);
        assert!(!session.is_current());
    }
    #[test]
    fn real_execution_body_checks_origin_between_unicode_scalars_inside_one_placeholder() {
        let app = app();
        let mut session = bound(&app);
        let active = app.state::<Mutex<vault::VaultSession>>();
        input(|s| s.hook = Some(Box::new(move || active.lock().unwrap().revision += 1)));
        autotype::execute_tokens_admitted(&[AutotypeToken::Text("😀界rest".into())], &mut session)
            .unwrap();
        assert_eq!(input(|s| s.text.clone()), vec!["😀"]);
        assert!(!session.is_current());
    }
    #[test]
    fn compiled_regex_replacements_replay_terminal_text_and_preserve_scalar_origin_guards() {
        for interrupt in [false, true] {
            let app = app();
            let context = AutotypeContext::default();
            let sequence = autotype::values::expand_values(
                "{T-REPLACE-RX:|{USERNAME}|(x)|{S:Replacement}|}",
                |name| {
                    Ok(match name {
                        "USERNAME" => Some("🙂x{TAB}".into()),
                        "S:Replacement" => Some("${1}{ENTER}$'".into()),
                        _ => None,
                    })
                },
            )
            .unwrap();
            let tokens = autotype::parse_sequence(&sequence, &context).unwrap();
            assert_eq!(
                tokens,
                vec![AutotypeToken::Text("🙂x{ENTER}{TAB}{TAB}".into())]
            );
            let mut session = bound(&app);
            if interrupt {
                let active = app.state::<Mutex<vault::VaultSession>>();
                input(|s| s.hook = Some(Box::new(move || active.lock().unwrap().revision += 1)));
            }
            autotype::execute_tokens_admitted(&tokens, &mut session).unwrap();
            assert_eq!(
                input(|s| s.text.concat()),
                if interrupt {
                    "🙂"
                } else {
                    "🙂x{ENTER}{TAB}{TAB}"
                }
            );
            assert!(input(|s| s.keys.is_empty() && s.posts.is_empty()));
            if interrupt {
                assert!(!session.is_current());
            }
            drop(session);
            assert!(ReplaySession::new(&app).is_ok());
        }
    }
    #[test]
    fn actual_window_and_title_policy_stop_inside_one_text_token() {
        for title_change in [false, true] {
            let app = app();
            {
                let config = app.state::<config::ConfigStore>();
                let mut policy = config.0.lock().unwrap();
                policy.1.cancel_on_window_change = !title_change;
                policy.1.cancel_on_title_change = title_change;
            }
            let mut session = bound(&app);
            input(|s| {
                s.hook = Some(Box::new(move || {
                    input(|s| {
                        if title_change {
                            s.title = "Changed synthetic title".into()
                        } else {
                            s.foreground = 300
                        }
                    })
                }))
            });
            autotype::execute_tokens_admitted(
                &[AutotypeToken::Text("😀rest".into())],
                &mut session,
            )
            .unwrap();
            assert_eq!(input(|s| s.text.clone()), vec!["😀"]);
            input(|s| {
                s.foreground = 200;
                s.title = "Synthetic window".into();
            });
            assert!(!session.check().unwrap());
        }
    }
    #[test]
    fn live_abort_policy_revision_is_observed_before_next_scalar() {
        let app = app();
        let mut session = bound(&app);
        let config = app.state::<config::ConfigStore>();
        input(|s| {
            s.hook = Some(Box::new(move || {
                let mut policy = config.0.lock().unwrap();
                policy.0 += 1;
                policy.1.abort_on_windows = vec!["Synthetic window".into()];
            }))
        });
        autotype::execute_tokens_admitted(&[AutotypeToken::Text("😀rest".into())], &mut session)
            .unwrap();
        assert_eq!(input(|s| s.text.clone()), vec!["😀"]);
    }
    #[test]
    fn close_after_preparation_refuses_before_parsing_and_spawning() {
        let app = app();
        let session = bound(&app);
        app.state::<Mutex<vault::VaultSession>>()
            .lock()
            .unwrap()
            .open = false;
        autotype::run_sequence_admitted("{UNKNOWN}", &AutotypeContext::default(), session, || true)
            .unwrap();
        assert!(input(|s| s.text.is_empty() && s.keys.is_empty()));
        assert!(ReplaySession::new(&app).is_ok());
    }
    #[test]
    fn cancellation_after_special_key_stops_remaining_text_and_keys() {
        let app = app();
        let mut session = bound(&app);
        input(|s| s.hook = Some(Box::new(autotype::cancel_replay)));
        autotype::execute_tokens_admitted(
            &[
                AutotypeToken::Key(autotype::SpecialKey::Tab),
                AutotypeToken::Text("synthetic".into()),
                AutotypeToken::Key(autotype::SpecialKey::Enter),
            ],
            &mut session,
        )
        .unwrap();
        assert_eq!(input(|s| s.keys.clone()), vec![enigo::Key::Tab]);
        assert!(input(|s| s.text.is_empty()));
    }
    #[test]
    fn input_failures_return_only_static_categories_and_release_permit() {
        for startup in [false, true] {
            let app = app();
            let mut session = bound(&app);
            input(|s| {
                s.fail_new = startup;
                s.fail_text = !startup;
            });
            let error = autotype::execute_tokens_admitted(
                &[AutotypeToken::Text("synthetic-private-marker".into())],
                &mut session,
            )
            .unwrap_err()
            .to_string();
            assert_eq!(
                error,
                if startup {
                    "键盘模拟失败: AUTOTYPE_INPUT_UNAVAILABLE"
                } else {
                    "键盘模拟失败: AUTOTYPE_INPUT_FAILED"
                }
            );
            assert!(input(|s| s.text.is_empty()));
            drop(session);
            assert!(ReplaySession::new(&app).is_ok());
        }
    }
    #[test]
    fn actual_startup_worker_reuses_cancelled_permit_and_releases_without_input() {
        let app = app();
        let session = bound(&app);
        let mut context = AutotypeContext::default();
        context.password = "synthetic-private-marker".into();
        autotype::run_sequence_admitted("{PASSWORD}", &context, session, || true).unwrap();
        autotype::cancel_replay();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        loop {
            if let Ok(session) = ReplaySession::new(&app) {
                drop(session);
                break;
            }
            assert!(std::time::Instant::now() < deadline);
            std::thread::yield_now();
        }
        assert!(input(|s| s.text.is_empty() && s.keys.is_empty()));
    }
    #[test]
    fn real_tcato_body_checks_actual_overlay_fallback_receiver_and_fails_closed_when_guarded() {
        for enabled in [false, true] {
            let app = app();
            input(|s| s.foreground = 100);
            app.state::<config::ConfigStore>()
                .0
                .lock()
                .unwrap()
                .1
                .cancel_on_window_change = enabled;
            platform::focus::send_text_to_foreground_admitted("S", bound(&app)).unwrap();
            assert_eq!(
                input(|s| s.posts.clone()),
                if enabled {
                    Vec::new()
                } else {
                    vec![(200, b'S' as u16)]
                }
            );
        }
    }
    #[test]
    fn tcato_keeps_posted_surrogate_pair_together_then_observes_cancel() {
        let app = app();
        input(|s| s.hook = Some(Box::new(autotype::cancel_replay)));
        platform::focus::send_text_to_foreground_admitted("😀Z", bound(&app)).unwrap();
        assert_eq!(
            input(|s| s.posts.clone()),
            vec![(200, 0xD83D), (200, 0xDE00)]
        );
    }
    #[test]
    fn tcato_partial_post_failure_stops_remaining_units_and_releases_permit() {
        let app = app();
        input(|s| s.fail_post_at = Some(1));
        assert_eq!(
            platform::focus::send_text_to_foreground_admitted("😀Z", bound(&app)).unwrap_err(),
            "向目标窗口发送输入失败"
        );
        assert_eq!(input(|s| s.posts.clone()), vec![(200, 0xD83D)]);
        assert!(ReplaySession::new(&app).is_ok());
    }
    #[test]
    fn production_context_and_token_destructors_clear_owned_observed_payloads_before_release() {
        use owned_cleanup::{AutotypeContext as Context, AutotypeToken as Token, ObservedText};
        owned_cleanup::reset();
        {
            let value = || ObservedText {
                value: "synthetic-private-marker".into(),
            };
            let context = Context {
                username: value(),
                password: value(),
                title: value(),
                url: value(),
                notes: value(),
                password_reference_used: false,
            };
            let tokens = vec![Token::Text(value()), Token::Key(autotype::SpecialKey::Tab)];
            drop((context, tokens));
        }
        assert_eq!(owned_cleanup::releases(), vec![true; 6]);
        owned_cleanup::reset();
        let result = std::panic::catch_unwind(|| {
            let _token = owned_cleanup::AutotypeToken::Text(ObservedText {
                value: "synthetic-private-marker".into(),
            });
            panic!("synthetic unwind");
        });
        assert!(result.is_err());
        assert_eq!(owned_cleanup::releases(), vec![true]);
    }
    #[test]
    fn password_reference_observed_context_clears_flag_and_all_owned_text_before_release() {
        use owned_cleanup::{AutotypeContext as Context, ObservedText};
        owned_cleanup::reset();
        let value = || ObservedText {
            value: "synthetic-context-only".into(),
        };
        let mut context = Context {
            username: value(),
            password: value(),
            title: value(),
            url: value(),
            notes: value(),
            password_reference_used: true,
        };
        context.zeroize();
        assert!(!context.password_reference_used);
        drop(context);
        assert_eq!(owned_cleanup::releases(), vec![true; 5]);
    }

    #[test]
    fn whole_repetition_validation_precedes_all_synthetic_native_input() {
        for sequence in [
            "before{TAB 4097}after".to_owned(),
            "{TAB 4096}".repeat(4) + "{ENTER}",
            "{TAB -1}".to_owned(),
        ] {
            let app = app();
            assert!(autotype::run_sequence_admitted(
                &sequence,
                &AutotypeContext::default(),
                bound(&app),
                || true
            )
            .is_err());
            assert!(input(|s| s.keys.is_empty()
                && s.text.is_empty()
                && s.posts.is_empty()));
        }
    }

    #[test]
    fn direct_token_repetition_limit_precedes_keyboard_constructor_and_text() {
        let app = app();
        let mut tokens = vec![AutotypeToken::Text("before".into())];
        tokens.extend((0..16385).map(|_| AutotypeToken::Key(autotype::SpecialKey::Tab)));
        input(|s| s.fail_new = true);
        let result = autotype::execute_tokens_admitted(&tokens, &mut bound(&app));
        assert!(
            matches!(result, Err(autotype::AutotypeError::Policy(value)) if value == "AUTOTYPE_KEY_REPEAT_LIMIT")
        );
        assert!(input(|s| s.keys.is_empty() && s.text.is_empty()));
    }

    #[test]
    fn actual_expansion_keeps_field_repetition_syntax_terminal_during_replay() {
        let app = app();
        let expanded = autotype::values::expand_values("{PASSWORD}{TAB 2}", |name| {
            Ok(name
                .eq_ignore_ascii_case("PASSWORD")
                .then(|| "{TAB 3}".to_owned()))
        })
        .unwrap();
        assert_eq!(expanded, "{{}TAB 3{}}{TAB 2}");
        let tokens = autotype::parse_sequence(&expanded, &AutotypeContext::default()).unwrap();
        autotype::execute_tokens_admitted(&tokens, &mut bound(&app)).unwrap();
        assert_eq!(input(|s| s.text.concat()), "{TAB 3}");
        assert_eq!(
            input(|s| s.keys.clone()),
            vec![enigo::Key::Tab, enigo::Key::Tab]
        );
    }

    #[test]
    fn actual_clearfield_replay_owns_shift_and_releases_it_on_success_and_cancellation() {
        for interrupt in 0..3 {
            let app = app();
            if interrupt == 1 {
                input(|s| s.hook = Some(Box::new(autotype::cancel_replay)));
            } else if interrupt == 2 {
                input(|s| s.hook = Some(Box::new(|| {
                    input(|s| s.hook = Some(Box::new(autotype::cancel_replay)));
                })));
            }
            let tokens = autotype::parse_sequence("{CLEARFIELD}", &AutotypeContext::default()).unwrap();
            let mut session = bound(&app);
            autotype::execute_tokens_admitted(&tokens, &mut session).unwrap();
            assert_eq!(input(|s| s.keys.clone()), if interrupt == 0 {
                vec![enigo::Key::Home, enigo::Key::End, enigo::Key::Backspace]
            } else if interrupt == 1 {
                vec![enigo::Key::Home]
            } else {
                // Synchronizing Shift and clicking End share one owned key
                // operation. Cancellation is observed before the next token.
                vec![enigo::Key::Home, enigo::Key::End]
            });
            let mut expected = vec![(enigo::Key::Home, enigo::Direction::Click)];
            if interrupt != 1 {
                expected.push((enigo::Key::Shift, enigo::Direction::Press));
                expected.push((enigo::Key::End, enigo::Direction::Click));
                expected.push((enigo::Key::Shift, enigo::Direction::Release));
                if interrupt == 0 { expected.push((enigo::Key::Backspace, enigo::Direction::Click)); }
            }
            assert_eq!(input(|s| s.key_actions.clone()), expected);
            if interrupt != 0 {
                assert!(input(|s| !s.keys.contains(&enigo::Key::Backspace)));
            }
            if interrupt == 2 {
                assert_eq!(input(|s| s.key_actions.last().copied()),
                    Some((enigo::Key::Shift, enigo::Direction::Release)));
            }
            assert!(input(|s| s.text.is_empty() && s.posts.is_empty()));
            drop(session);
            let fresh = ReplaySession::new(&app).expect("replay permit released");
            #[cfg(feature = "windows-fixture")]
            {
                let admitted = fresh.admit_text_input().expect("owned input permit released");
                drop(admitted);
            }
            drop(fresh);
        }
    }

    #[test]
    fn terminal_clearfield_custom_field_is_literal_through_complete_replay() {
        let app = app();
        let expanded = autotype::values::expand_values("{S:PIN}", |_| Ok(Some("{CLEARFIELD}^+%~(){}".into()))).unwrap();
        let tokens = autotype::parse_sequence(&expanded, &AutotypeContext::default()).unwrap();
        autotype::execute_tokens_admitted(&tokens, &mut bound(&app)).unwrap();
        assert_eq!(input(|s| s.text.concat()), "{CLEARFIELD}^+%~(){}");
        assert!(input(|s| s.keys.is_empty() && s.key_actions.is_empty()));
    }
}
