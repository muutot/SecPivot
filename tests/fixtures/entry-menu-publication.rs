#![allow(dead_code, non_snake_case)]

mod tauri {
    pub struct AppHandle;
    pub struct WebviewWindow;
}
mod crypto {
    use sha2::{Digest, Sha256};
    pub fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
        Sha256::digest(bytes).into()
    }
}
mod vault {
    pub mod exchange {
        pub const CLIP_FORMAT_ENTRIES: &str = "synthetic-entry-format";
    }
}
mod windows_sys {
    pub mod Win32 {
        pub mod System {
            pub mod DataExchange {
                pub unsafe fn GetClipboardSequenceNumber() -> u32 {
                    crate::platform::clipboard::sequence()
                }
            }
        }
    }
}

mod platform {
    pub mod clipboard {
        use std::sync::{
            atomic::{AtomicBool, AtomicU32, Ordering},
            Mutex,
        };
        static TEXT: Mutex<Option<String>> = Mutex::new(None);
        static SEQUENCE: AtomicU32 = AtomicU32::new(1);
        static OPEN: AtomicBool = AtomicBool::new(false);
        static FAIL_WRITE: AtomicBool = AtomicBool::new(false);
        static ZERO_SEQUENCE: AtomicBool = AtomicBool::new(false);
        struct Open;
        impl Open {
            fn acquire() -> Self {
                assert!(
                    !OPEN.swap(true, Ordering::SeqCst),
                    "recursive clipboard access"
                );
                Self
            }
        }
        impl Drop for Open {
            fn drop(&mut self) {
                OPEN.store(false, Ordering::SeqCst);
            }
        }
        pub fn reset() {
            assert!(!OPEN.load(Ordering::SeqCst));
            *TEXT.lock().unwrap() = None;
            SEQUENCE.store(1, Ordering::SeqCst);
            FAIL_WRITE.store(false, Ordering::SeqCst);
            ZERO_SEQUENCE.store(false, Ordering::SeqCst);
        }
        pub fn sequence() -> u32 {
            SEQUENCE.load(Ordering::SeqCst)
        }
        pub fn contents() -> Option<String> {
            TEXT.lock().unwrap().clone()
        }
        pub fn external_copy(text: &str) {
            assert!(!OPEN.load(Ordering::SeqCst));
            *TEXT.lock().unwrap() = Some(text.to_owned());
            SEQUENCE.fetch_add(1, Ordering::SeqCst);
        }
        pub fn fail_next_write() {
            FAIL_WRITE.store(true, Ordering::SeqCst);
        }
        pub fn zero_next_sequence() {
            ZERO_SEQUENCE.store(true, Ordering::SeqCst);
        }
        pub fn write_clipboard_text_committed<T>(
            text: &str,
            commit: impl FnOnce() -> Result<T, String>,
        ) -> Result<T, String> {
            if FAIL_WRITE.swap(false, Ordering::SeqCst) {
                return Err("synthetic-write-refused".into());
            }
            let mut slot = TEXT.lock().unwrap();
            let _open = Open::acquire();
            *slot = Some(text.to_owned());
            if ZERO_SEQUENCE.swap(false, Ordering::SeqCst) {
                SEQUENCE.store(0, Ordering::SeqCst);
            } else {
                SEQUENCE.fetch_add(1, Ordering::SeqCst);
            }
            match commit() {
                Ok(value) => Ok(value),
                Err(error) => {
                    assert!(OPEN.load(Ordering::SeqCst));
                    *slot = None;
                    SEQUENCE.fetch_add(1, Ordering::SeqCst);
                    Err(error)
                }
            }
        }
        pub fn read_clipboard_text() -> Result<Option<String>, String> {
            Ok(contents())
        }
        pub fn clear_clipboard() -> Result<(), String> {
            let mut slot = TEXT.lock().unwrap();
            let _open = Open::acquire();
            *slot = None;
            SEQUENCE.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }
        pub fn clear_clipboard_text_if(
            predicate: impl FnOnce(Option<&str>) -> bool,
        ) -> Result<bool, String> {
            let mut slot = TEXT.lock().unwrap();
            let _open = Open::acquire();
            if !predicate(slot.as_deref()) {
                return Ok(false);
            }
            *slot = None;
            SEQUENCE.fetch_add(1, Ordering::SeqCst);
            Ok(true)
        }
        pub fn read_clipboard_bytes(_: &str) -> Result<Option<Vec<u8>>, String> {
            Ok(None)
        }
        pub fn clear_clipboard_bytes_if(
            _: &str,
            _: impl FnOnce(Option<&[u8]>) -> bool,
        ) -> Result<bool, String> {
            Ok(false)
        }
    }
}

mod commands {
    pub mod window_copy {
        use super::clipboard::CopyWindowOrigin;
        pub struct Actions;
        impl Actions {
            pub fn clear(&self) {}
        }
        pub fn actions() -> &'static Actions {
            &Actions
        }
        pub fn clear_generation(_: u64) {}
        pub fn conditional_clear_generation() -> Option<u64> {
            None
        }
        pub fn conditional_cleared(_: Option<u64>) {}
        pub fn record_copy(
            _: &crate::tauri::AppHandle,
            _: &crate::tauri::WebviewWindow,
            _: Option<CopyWindowOrigin>,
            _: u64,
            _: u64,
        ) -> Option<String> {
            assert!(
                super::clipboard::fixture_publication_unlocked(),
                "renderer vault admission must not retain publication mutex"
            );
            None
        }
    }
    mod clipboard {
        // PRODUCTION_CLIPBOARD_COMMANDS

        pub(super) fn fixture_publication_unlocked() -> bool {
            PUBLICATION.try_lock().is_ok()
        }

        #[cfg(test)]
        mod tests {
            use super::*;
            use crate::platform::clipboard as api;
            fn reset() {
                PUBLICATION.lock().unwrap().native = None;
                wipe_scheduler().reset_fixture();
                api::reset();
            }
            fn renderer(text: &str) -> Result<Option<String>, String> {
                clipboard_schedule_wipe(
                    crate::tauri::AppHandle,
                    crate::tauri::WebviewWindow,
                    text.into(),
                    1800,
                    None,
                )
            }
            fn task(text: &str, sequence: Option<u32>) -> WipeTask {
                WipeTask {
                    format: ClipboardFormat::Text,
                    fingerprint: WipeFingerprint::from_bytes(text.as_bytes()),
                    sequence,
                }
            }

            #[test]
            fn delayed_renderer_schedule_and_timer_cannot_replace_equal_native_copy() {
                reset();
                api::external_copy("synthetic-same");
                renderer("synthetic-same").unwrap();
                let old = wipe_scheduler().reserve().unwrap();
                let current = copy_native_text("synthetic-same", 1800).unwrap();
                assert_eq!(
                    renderer("synthetic-same").unwrap_err(),
                    "CLIPBOARD_COPY_REPLACED"
                );
                assert!(is_current_native_copy(current));
                let hash = crate::crypto::sha256_bytes(b"synthetic-same");
                assert_eq!(clipboard_clear_if_matches(hash).unwrap(), Some(false));
                perform_wipe(wipe_scheduler(), old, task("synthetic-same", None));
                assert_eq!(api::contents().as_deref(), Some("synthetic-same"));
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn replacement_native_copy_preserves_equal_text_from_old_worker_and_action() {
                reset();
                let old = copy_native_text("synthetic-same", 1800).unwrap();
                let old_sequence = api::sequence();
                let current = copy_native_text("synthetic-same", 1800).unwrap();
                assert!(!with_current_native_copy(old, || panic!(
                    "old window action ran"
                )));
                perform_wipe(
                    wipe_scheduler(),
                    old,
                    task("synthetic-same", Some(old_sequence)),
                );
                assert_eq!(api::contents().as_deref(), Some("synthetic-same"));
                let current_sequence = api::sequence();
                assert!(with_current_native_copy(current, || true));
                perform_wipe(
                    wipe_scheduler(),
                    current,
                    task("synthetic-same", Some(current_sequence)),
                );
                assert!(api::contents().is_none());
                assert!(!is_current_native_copy(current));
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn identical_external_copy_changes_sequence_and_is_preserved_by_native_worker() {
                reset();
                let current = copy_native_text("synthetic-same", 1800).unwrap();
                let captured = api::sequence();
                api::external_copy("synthetic-same");
                assert!(!is_current_native_copy(current));
                assert!(!with_current_native_copy(current, || panic!(
                    "foreign-copy window action ran"
                )));
                perform_wipe(
                    wipe_scheduler(),
                    current,
                    task("synthetic-same", Some(captured)),
                );
                assert_eq!(api::contents().as_deref(), Some("synthetic-same"));
                renderer("synthetic-same").unwrap();
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn failed_native_write_preserves_prior_generation_and_pending_wipe() {
                reset();
                let old = copy_native_text("synthetic-prior", 1800).unwrap();
                let sequence = api::sequence();
                api::fail_next_write();
                assert_eq!(
                    copy_native_text("synthetic-next", 1800).unwrap_err(),
                    "synthetic-write-refused"
                );
                assert!(wipe_scheduler().is_current(old));
                assert!(is_current_native_copy(old));
                perform_wipe(
                    wipe_scheduler(),
                    old,
                    task("synthetic-prior", Some(sequence)),
                );
                assert!(api::contents().is_none());
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn invalid_publication_sequence_refuses_commit_and_clears_under_same_lock() {
                reset();
                api::zero_next_sequence();
                assert_eq!(
                    copy_native_text("synthetic-next", 1800).unwrap_err(),
                    "CLIPBOARD_SEQUENCE_UNAVAILABLE"
                );
                assert!(api::contents().is_none());
                assert!(PUBLICATION.lock().unwrap().native.is_none());
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn zero_second_native_copy_still_blocks_old_renderer_and_explicit_cancel_revokes_it() {
                reset();
                let current = copy_native_text("synthetic-no-timer", 0).unwrap();
                assert!(is_current_native_copy(current));
                assert_eq!(
                    renderer("synthetic-no-timer").unwrap_err(),
                    "CLIPBOARD_COPY_REPLACED"
                );
                clipboard_cancel_scheduled_wipe().unwrap();
                assert!(!is_current_native_copy(current));
                assert_eq!(api::contents().as_deref(), Some("synthetic-no-timer"));
                clipboard_clear().unwrap();
                assert!(api::contents().is_none());
            }

            #[test]
            fn renderer_recording_releases_publication_before_vault_admission() {
                reset();
                api::external_copy("synthetic-renderer");
                renderer("synthetic-renderer").unwrap();
                assert!(fixture_publication_unlocked());
                clipboard_cancel_scheduled_wipe().unwrap();
            }
        }
    }
}
