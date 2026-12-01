#![allow(dead_code, non_snake_case)]

mod tauri {
    pub struct WebviewWindow {
        pub owner: usize,
        pub available: bool,
    }
    pub struct Handle(pub usize);
    impl WebviewWindow {
        pub fn hwnd(&self) -> Result<Handle, ()> {
            if self.available {
                Ok(Handle(self.owner))
            } else {
                Err(())
            }
        }
    }
}

mod windows_sys {
    pub mod Win32 {
        pub mod UI {
            pub mod Input {
                pub mod KeyboardAndMouse {
                    pub use crate::api::{GetKeyboardLayout, IsWindowEnabled};
                }
            }
            pub mod WindowsAndMessaging {
                pub use crate::api::{
                    GetClassNameW, GetForegroundWindow, GetShellWindow, GetWindow, GetWindowLongW,
                    GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
                    IsWindow, IsWindowVisible, SetForegroundWindow,
                };
                pub const GWL_EXSTYLE: i32 = -20;
                pub const GWL_STYLE: i32 = -16;
                pub const GW_HWNDNEXT: u32 = 2;
                pub const WS_DISABLED: u32 = 0x08000000;
                pub const WS_EX_NOACTIVATE: u32 = 0x08000000;
                pub const WS_EX_TOOLWINDOW: u32 = 0x80;
            }
        }
    }
}

mod api {
    use std::ffi::c_void;
    use std::sync::Mutex;
    pub type Hwnd = *mut c_void;
    pub struct State {
        pub foreground: usize,
        pub process: u32,
        pub thread: u32,
        pub title: String,
        pub alive: bool,
        pub visible: bool,
        pub enabled: bool,
        pub iconic: bool,
        pub refuse: bool,
        pub changed_during_read: bool,
        pub sets: usize,
        pub layout: usize,
        pub changed_during_layout_read: bool,
    }
    static STATE: Mutex<Option<State>> = Mutex::new(None);
    pub fn reset() {
        *STATE.lock().unwrap() = Some(State {
            foreground: 100,
            process: std::process::id() + 1,
            thread: 7,
            title: "Synthetic target".into(),
            alive: true,
            visible: true,
            enabled: true,
            iconic: false,
            refuse: false,
            changed_during_read: false,
            sets: 0,
            layout: 20,
            changed_during_layout_read: false,
        });
    }
    pub fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
        f(STATE.lock().unwrap().as_mut().unwrap())
    }
    pub unsafe fn GetForegroundWindow() -> Hwnd {
        with(|s| s.foreground as Hwnd)
    }
    pub unsafe fn GetWindowThreadProcessId(window: Hwnd, process: *mut u32) -> u32 {
        with(|s| {
            if window as usize == 100 {
                *process = s.process;
                s.thread
            } else if window as usize == 200 {
                *process = std::process::id();
                8
            } else {
                *process = 0;
                0
            }
        })
    }
    pub unsafe fn GetWindowTextLengthW(window: Hwnd) -> i32 {
        with(|s| {
            if window as usize == 100 && s.alive {
                s.title.encode_utf16().count() as i32
            } else {
                0
            }
        })
    }
    pub unsafe fn GetWindowTextW(window: Hwnd, output: *mut u16, capacity: i32) -> i32 {
        with(|s| {
            assert_eq!(window as usize, 100);
            let text = s.title.encode_utf16().collect::<Vec<_>>();
            assert!(capacity as usize > text.len());
            std::ptr::copy_nonoverlapping(text.as_ptr(), output, text.len());
            *output.add(text.len()) = 0;
            if s.changed_during_read {
                s.foreground = 300;
            }
            text.len() as i32
        })
    }
    pub unsafe fn IsWindow(window: Hwnd) -> i32 {
        with(|s| i32::from(window as usize == 200 || window as usize == 100 && s.alive))
    }
    pub unsafe fn IsWindowVisible(_: Hwnd) -> i32 {
        with(|s| i32::from(s.visible))
    }
    pub unsafe fn IsWindowEnabled(_: Hwnd) -> i32 {
        with(|s| i32::from(s.enabled))
    }
    pub unsafe fn IsIconic(_: Hwnd) -> i32 {
        with(|s| i32::from(s.iconic))
    }
    pub unsafe fn SetForegroundWindow(window: Hwnd) -> i32 {
        with(|s| {
            assert_eq!(window as usize, 100);
            s.sets += 1;
            if s.refuse {
                0
            } else {
                s.foreground = 100;
                1
            }
        })
    }
    pub unsafe fn GetKeyboardLayout(thread: u32) -> Hwnd {
        with(|s| {
            assert_eq!(thread, 7);
            let layout = s.layout;
            if s.changed_during_layout_read {
                s.foreground = 300;
            }
            layout as Hwnd
        })
    }
    pub unsafe fn GetWindow(window: Hwnd, _command: u32) -> Hwnd {
        if window as usize == 200 {
            100usize as Hwnd
        } else {
            std::ptr::null_mut()
        }
    }
    pub unsafe fn GetShellWindow() -> Hwnd {
        std::ptr::null_mut()
    }
    pub unsafe fn GetWindowLongW(_window: Hwnd, index: i32) -> i32 {
        with(|s| {
            if index == -16 && !s.enabled {
                0x08000000
            } else {
                0
            }
        })
    }
    pub unsafe fn GetClassNameW(_window: Hwnd, output: *mut u16, capacity: i32) -> i32 {
        let title = "SyntheticClass".encode_utf16().collect::<Vec<_>>();
        assert!(capacity as usize > title.len());
        std::ptr::copy_nonoverlapping(title.as_ptr(), output, title.len());
        *output.add(title.len()) = 0;
        title.len() as i32
    }
}

mod focus {
    mod drop_to_back { // PRODUCTION_EXACT_HANDOFF
    }
    mod entry_menu {
        // PRODUCTION_ENTRY_MENU_FOCUS

        #[cfg(test)]
        mod tests {
            use super::*;
            use crate::{api, tauri::WebviewWindow};
            fn main() -> WebviewWindow {
                WebviewWindow {
                    owner: 200,
                    available: true,
                }
            }

            #[test]
            fn captures_live_external_identity_and_title_without_an_os_request() {
                api::reset();
                let target = EntryMenuFocus::capture().unwrap();
                assert_eq!(target.title, "Synthetic target");
                assert!(target.is_current());
                api::with(|s| assert_eq!(s.sets, 0));
            }

            #[test]
            fn rejects_self_null_and_invalid_identity_before_reading_title() {
                for kind in 0..4 {
                    api::reset();
                    api::with(|s| match kind {
                        0 => s.process = std::process::id(),
                        1 => s.foreground = 0,
                        2 => s.thread = 0,
                        _ => s.process = 0,
                    });
                    assert!(EntryMenuFocus::capture().is_none());
                }
            }

            #[test]
            fn rejects_unbounded_empty_or_changed_during_read_capture() {
                for kind in 0..3 {
                    api::reset();
                    api::with(|s| match kind {
                        0 => s.title.clear(),
                        1 => s.title = "X".repeat(4097),
                        _ => s.changed_during_read = true,
                    });
                    assert!(EntryMenuFocus::capture().is_none());
                }
            }

            #[test]
            fn restores_popup_owner_to_captured_target_and_checks_result() {
                api::reset();
                let target = EntryMenuFocus::capture().unwrap();
                api::with(|s| s.foreground = 200);
                assert!(target.restore(&main()));
                api::with(|s| assert_eq!((s.foreground, s.sets), (100, 1)));
                assert!(target.restore(&main()));
                api::with(|s| assert_eq!(s.sets, 1));
            }

            #[test]
            fn refuses_another_application_foreground_or_missing_main_window() {
                api::reset();
                let target = EntryMenuFocus::capture().unwrap();
                api::with(|s| s.foreground = 300);
                assert!(!target.restore(&main()));
                api::with(|s| {
                    assert_eq!(s.sets, 0);
                    s.foreground = 200;
                });
                assert!(!target.restore(&WebviewWindow {
                    owner: 200,
                    available: false
                }));
                api::with(|s| assert_eq!(s.sets, 0));
            }

            #[test]
            fn windows_refusal_does_not_retry_or_claim_restoration() {
                api::reset();
                let target = EntryMenuFocus::capture().unwrap();
                api::with(|s| {
                    s.foreground = 200;
                    s.refuse = true;
                });
                assert!(!target.restore(&main()));
                api::with(|s| assert_eq!((s.foreground, s.sets), (200, 1)));
            }

            #[test]
            fn rejects_reused_changed_or_unusable_target_before_restore() {
                for kind in 0..7 {
                    api::reset();
                    let target = EntryMenuFocus::capture().unwrap();
                    api::with(|s| {
                        s.foreground = 200;
                        match kind {
                            0 => s.process += 1,
                            1 => s.thread += 1,
                            2 => s.title.push('X'),
                            3 => s.alive = false,
                            4 => s.visible = false,
                            5 => s.enabled = false,
                            _ => s.iconic = true,
                        }
                    });
                    assert!(!target.restore(&main()));
                    api::with(|s| assert_eq!(s.sets, 0));
                }
            }

            #[test]
            fn current_guard_rejects_foreground_or_title_identity_changed_between_tokens() {
                api::reset();
                let target = EntryMenuFocus::capture().unwrap();
                assert!(target.is_current());
                api::with(|s| s.foreground = 300);
                assert!(!target.is_current());
                api::with(|s| {
                    s.foreground = 100;
                    s.title = "Synthetic alternate".into();
                });
                assert!(!target.is_current());
                api::with(|s| assert_eq!(s.sets, 0));
            }

            #[test]
            fn popup_lease_admits_only_main_or_the_still_valid_captured_target() {
                api::reset();
                let target = EntryMenuFocus::capture().unwrap();
                for (foreground, allowed) in [(100, true), (200, true), (300, false)] {
                    api::with(|s| s.foreground = foreground);
                    assert_eq!(
                        entry_menu_popup_foreground_allowed(&main(), Some(&target)),
                        allowed
                    );
                }
                api::with(|s| {
                    s.foreground = 200;
                    s.process += 1;
                });
                assert!(!entry_menu_popup_foreground_allowed(&main(), Some(&target)));
                api::with(|s| assert_eq!(s.sets, 0));
            }

            #[test]
            fn popup_without_external_target_has_no_third_party_focus_exemption() {
                api::reset();
                for (foreground, allowed) in [(200, true), (100, false), (300, false)] {
                    api::with(|s| s.foreground = foreground);
                    assert_eq!(entry_menu_popup_foreground_allowed(&main(), None), allowed);
                }
            }
            #[test]
            fn actual_exact_handoff_binds_metadata_before_single_activation_and_never_substitutes_foreground(
            ) {
                api::reset();
                api::with(|s| s.foreground = 200);
                let mut binds = 0;
                let target = EntryMenuFocus::handoff_from(
                    &main(),
                    || true,
                    |focus| {
                        binds += 1;
                        assert_eq!(focus.title, "Synthetic target");
                        api::with(|s| assert_eq!((s.foreground, s.sets), (200, 0)));
                        true
                    },
                )
                .unwrap()
                .unwrap();
                assert_eq!(binds, 1);
                assert!(target.is_current());
                api::with(|s| assert_eq!((s.foreground, s.sets), (100, 1)));
                assert!(EntryMenuFocus::handoff_from(
                    &main(),
                    || true,
                    |_| panic!("must not rebind a third-party foreground")
                )
                .unwrap()
                .is_none());
                api::with(|s| assert_eq!(s.sets, 1));
            }
            #[test]
            fn actual_exact_handoff_refuses_reused_title_thread_process_ineligible_or_redirected_target_after_bind(
            ) {
                for kind in 0..9 {
                    api::reset();
                    api::with(|s| s.foreground = 200);
                    let mut binds = 0;
                    assert!(EntryMenuFocus::handoff_from(
                        &main(),
                        || true,
                        |_| {
                            binds += 1;
                            api::with(|s| match kind {
                                0 => s.title.push('X'),
                                1 => s.thread += 1,
                                2 => s.process += 1,
                                3 => s.alive = false,
                                4 => s.visible = false,
                                5 => s.enabled = false,
                                6 => s.iconic = true,
                                7 => s.foreground = 300,
                                _ => s.refuse = true,
                            });
                            true
                        }
                    )
                    .unwrap()
                    .is_none());
                    assert_eq!(binds, 1);
                    api::with(|s| assert_eq!(s.sets, usize::from(kind == 8)));
                }
                api::reset();
                api::with(|s| s.foreground = 200);
                assert!(EntryMenuFocus::handoff_from(
                    &main(),
                    || false,
                    |_| panic!("stale origin must not bind")
                )
                .unwrap()
                .is_none());
                api::with(|s| assert_eq!(s.sets, 0));
            }
            #[test]
            fn actual_keyboard_layout_reads_captured_thread_and_rechecks_exact_identity_after_query(
            ) {
                api::reset();
                let target = EntryMenuFocus::capture().unwrap();
                assert_eq!(target.keyboard_layout(), Some(20));
                api::with(|s| s.layout = 0);
                assert_eq!(target.keyboard_layout(), None);
                api::with(|s| {
                    s.layout = 20;
                    s.changed_during_layout_read = true
                });
                assert_eq!(target.keyboard_layout(), None);
                api::with(|s| assert_eq!(s.sets, 0));
            }
        }
    }
    pub(crate) use entry_menu::EntryMenuFocus;
}
