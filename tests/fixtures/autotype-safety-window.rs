#![allow(non_snake_case)]

use std::sync::{Mutex, OnceLock};

struct State {
    foreground_calls: usize,
    identity_calls: usize,
    handle: usize,
    final_handle: usize,
    valid: bool,
    process: u32,
    final_process: u32,
    thread: u32,
    final_thread: u32,
    title: Vec<u16>,
    reported_len: Option<i32>,
    reported_read: Option<i32>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            foreground_calls: 0,
            identity_calls: 0,
            handle: 100,
            final_handle: 100,
            valid: true,
            process: 42,
            final_process: 42,
            thread: 7,
            final_thread: 7,
            title: "Synthetic window".encode_utf16().collect(),
            reported_len: None,
            reported_read: None,
        }
    }
}

fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(State::default()))
}

mod windows_sys {
    pub mod Win32 {
        pub mod UI {
            pub mod WindowsAndMessaging {
                use crate::state;
                use std::ffi::c_void;

                pub unsafe fn GetForegroundWindow() -> *mut c_void {
                    let mut s = state().lock().unwrap();
                    let handle = if s.foreground_calls == 0 {
                        s.handle
                    } else {
                        s.final_handle
                    };
                    s.foreground_calls += 1;
                    handle as *mut c_void
                }
                pub unsafe fn IsWindow(_: *mut c_void) -> i32 {
                    i32::from(state().lock().unwrap().valid)
                }
                pub unsafe fn GetWindowThreadProcessId(_: *mut c_void, process: *mut u32) -> u32 {
                    let mut s = state().lock().unwrap();
                    let (pid, thread) = if s.identity_calls == 0 {
                        (s.process, s.thread)
                    } else {
                        (s.final_process, s.final_thread)
                    };
                    s.identity_calls += 1;
                    *process = pid;
                    thread
                }
                pub unsafe fn GetWindowTextLengthW(_: *mut c_void) -> i32 {
                    let s = state().lock().unwrap();
                    s.reported_len.unwrap_or(s.title.len() as i32)
                }
                pub unsafe fn GetWindowTextW(
                    _: *mut c_void,
                    output: *mut u16,
                    capacity: i32,
                ) -> i32 {
                    let s = state().lock().unwrap();
                    assert_eq!(capacity, 4098);
                    let count = s.title.len().min(capacity as usize - 1);
                    std::ptr::copy_nonoverlapping(s.title.as_ptr(), output, count);
                    *output.add(count) = 0;
                    s.reported_read.unwrap_or(count as i32)
                }
            }
        }
    }
}

mod safety {
    // PRODUCTION_AUTOTYPE_SNAPSHOT

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::{state, State};

        fn acquire(change: impl FnOnce(&mut State)) -> Option<WindowSnapshot> {
            {
                let mut s = state().lock().unwrap();
                *s = State::default();
                change(&mut s);
            }
            foreground_snapshot()
        }

        #[test]
        fn stable_snapshot_captures_exact_handle_process_thread_and_title() {
            let snapshot = acquire(|_| {}).unwrap();
            assert_eq!(snapshot.identity.handle, 100);
            assert_eq!(snapshot.identity.process, 42);
            assert_eq!(snapshot.identity.thread, 7);
            assert_eq!(snapshot.title, "Synthetic window");
            assert_eq!(state().lock().unwrap().identity_calls, 2);
            assert_eq!(state().lock().unwrap().foreground_calls, 2);
        }

        #[test]
        fn missing_invalid_or_unknown_initial_window_identity_is_refused() {
            for failed in 0..4 {
                assert!(acquire(|s| match failed {
                    0 => s.handle = 0,
                    1 => s.valid = false,
                    2 => s.process = 0,
                    _ => s.thread = 0,
                })
                .is_none());
            }
        }

        #[test]
        fn changed_foreground_or_reused_process_or_thread_is_refused_after_read() {
            for failed in 0..5 {
                assert!(acquire(|s| match failed {
                    0 => s.final_handle = 200,
                    1 => s.final_process = 43,
                    2 => s.final_thread = 8,
                    3 => s.final_handle = 0,
                    _ => s.final_process = 0,
                })
                .is_none());
            }
        }

        #[test]
        fn invalid_or_oversized_declared_lengths_and_read_results_are_refused() {
            for len in [-1, 4097, i32::MAX] {
                assert!(acquire(|s| s.reported_len = Some(len)).is_none());
            }
            for read in [-1, 4097, i32::MAX] {
                assert!(acquire(|s| s.reported_read = Some(read)).is_none());
            }
        }

        #[test]
        fn failed_nonempty_read_is_refused_but_stable_empty_title_is_valid() {
            assert!(acquire(|s| s.reported_read = Some(0)).is_none());
            let snapshot = acquire(|s| s.title.clear()).unwrap();
            assert_eq!(snapshot.title, "");
        }

        #[test]
        fn title_growth_between_length_and_read_is_allowed_only_within_bound() {
            let snapshot = acquire(|s| {
                s.reported_len = Some(1);
                s.title = "S".repeat(4096).encode_utf16().collect();
            })
            .unwrap();
            assert_eq!(snapshot.title.len(), 4096);
            assert!(acquire(|s| {
                s.reported_len = Some(1);
                s.title = "S".repeat(4097).encode_utf16().collect();
            })
            .is_none());
            assert_eq!(
                acquire(|s| s.reported_len = Some(0)).unwrap().title,
                "Synthetic window"
            );
        }

        #[test]
        fn utf8_byte_bound_refuses_large_unicode_titles_without_silent_truncation() {
            assert!(acquire(|s| s.title = "界".repeat(1366).encode_utf16().collect()).is_none());
            let snapshot =
                acquire(|s| s.title = "界".repeat(1365).encode_utf16().collect()).unwrap();
            assert_eq!(snapshot.title.len(), 4095);
        }

        #[test]
        fn surrogate_pair_is_preserved_and_lone_surrogate_is_lossy_without_overread() {
            assert_eq!(
                acquire(|s| s.title = vec![0xD83D, 0xDE00]).unwrap().title,
                "😀"
            );
            assert_eq!(acquire(|s| s.title = vec![0xD800]).unwrap().title, "�");
        }
    }
}
