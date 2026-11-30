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
    pub struct VaultSessions {
        pub closing: AtomicBool,
        pub inner: Mutex<Inner>,
    }
    impl VaultSessions {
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
    posts: Vec<(usize, u16)>,
    fail_new: bool,
    fail_text: bool,
    fail_post_at: Option<usize>,
    hook: Option<Box<dyn FnOnce() + Send>>,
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
    }
    pub enum Direction {
        Click,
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
        fn key(&mut self, key: Key, _: Direction) -> Result<(), ()> {
            input(|s| s.keys.push(key));
            run_hook();
            Ok(())
        }
    }
}

mod windows_sys {
    pub mod Win32 {
        pub mod UI {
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
                pub const WM_CHAR: u32 = 0x102;
                pub unsafe fn GetForegroundWindow() -> *mut c_void {
                    input(|s| s.foreground as *mut c_void)
                }
                pub unsafe fn IsWindow(window: *mut c_void) -> i32 {
                    i32::from(!window.is_null())
                }
                pub unsafe fn GetWindowThreadProcessId(_: *mut c_void, process: *mut u32) -> u32 {
                    *process = 42;
                    7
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
mod tests {
    use super::*;
    use platform::autotype::{self, AutotypeContext, AutotypeToken, ReplaySession};
    use tauri::Manager;
    fn app() -> tauri::AppHandle {
        use std::any::TypeId;
        use std::collections::HashMap;
        *INPUT.lock().unwrap() = Some(InputState {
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
        let mut session = bound(&app);
        let source = app
            .state::<Mutex<vault::VaultSession>>()
            .lock()
            .unwrap()
            .clone();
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
}
