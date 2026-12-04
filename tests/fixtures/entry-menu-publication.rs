#![allow(dead_code, non_snake_case)]

mod tauri {
    pub struct AppHandle;
    pub struct WebviewWindow;
    pub struct State<'a, T>(pub &'a T);
    impl<T> std::ops::Deref for State<'_, T> {
        type Target = T;
        fn deref(&self) -> &T { self.0 }
    }
    pub trait Manager {
        fn state<T: Default>(&self) -> T;
    }
    impl Manager for AppHandle {
        fn state<T: Default>(&self) -> T {
            T::default()
        }
    }
}
mod config {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    static ENABLED: AtomicBool = AtomicBool::new(true);
    static ERROR: AtomicBool = AtomicBool::new(false);
    static READS: AtomicU32 = AtomicU32::new(0);
    static CLIPBOARD_PREFS: std::sync::Mutex<(bool, bool, u64)> = std::sync::Mutex::new((true, true, 0));
    #[derive(Default)]
    pub struct ConfigStore;
    impl ConfigStore {
        pub fn clipboard_preferences(&self) -> Result<(crate::platform::clipboard::ClipboardPrivacy, u64), String> {
            READS.fetch_add(1, Ordering::SeqCst);
            if ERROR.load(Ordering::SeqCst) { return Err("synthetic-config-refused".into()); }
            let (no_persist, viewer_ignore, seconds) = *CLIPBOARD_PREFS.lock().unwrap();
            Ok((crate::platform::clipboard::ClipboardPrivacy { no_persist, viewer_ignore }, seconds))
        }
        pub fn clipboard_lock_enabled(&self) -> Result<bool, String> {
            self.clipboard_exit_enabled()
        }
        pub fn clipboard_exit_enabled(&self) -> Result<bool, String> {
            READS.fetch_add(1, Ordering::SeqCst);
            if ERROR.load(Ordering::SeqCst) {
                Err("synthetic-config-refused".into())
            } else {
                Ok(ENABLED.load(Ordering::SeqCst))
            }
        }
    }
    pub fn reset() {
        set(true, false);
        READS.store(0, Ordering::SeqCst);
        *CLIPBOARD_PREFS.lock().unwrap() = (true, true, 0);
    }
    pub fn set(enabled: bool, error: bool) {
        ENABLED.store(enabled, Ordering::SeqCst);
        ERROR.store(error, Ordering::SeqCst);
    }
    pub fn reads() -> u32 {
        READS.load(Ordering::SeqCst)
    }
    pub fn set_clipboard(privacy: crate::platform::clipboard::ClipboardPrivacy, seconds: u64) {
        *CLIPBOARD_PREFS.lock().unwrap() = (privacy.no_persist, privacy.viewer_ignore, seconds);
    }
}
mod crypto {
    use sha2::{Digest, Sha256};
    pub fn sha256_bytes(bytes: &[u8]) -> [u8; 32] {
        Sha256::digest(bytes).into()
    }
}
mod vault {
    pub mod exchange {
        pub const CLIP_FORMAT_ENTRY: &str = "synthetic-single-entry-format";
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
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub struct ClipboardPrivacy { pub no_persist: bool, pub viewer_ignore: bool }
        impl Default for ClipboardPrivacy {
            fn default() -> Self { Self { no_persist: true, viewer_ignore: true } }
        }
        use std::sync::{
            atomic::{AtomicBool, AtomicU32, Ordering},
            Mutex,
        };
        static TEXT: Mutex<Option<String>> = Mutex::new(None);
        static BINARY: Mutex<Option<Vec<u8>>> = Mutex::new(None);
        static SINGLE_BINARY: Mutex<Option<Vec<u8>>> = Mutex::new(None);
        fn binary_slot(format: &str) -> &'static Mutex<Option<Vec<u8>>> {
            match format {
                crate::vault::exchange::CLIP_FORMAT_ENTRY => &SINGLE_BINARY,
                crate::vault::exchange::CLIP_FORMAT_ENTRIES => &BINARY,
                _ => panic!("unrecognized synthetic format"),
            }
        }
        static SEQUENCE: AtomicU32 = AtomicU32::new(1);
        static OPEN: AtomicBool = AtomicBool::new(false);
        static FAIL_WRITE: AtomicBool = AtomicBool::new(false);
        static ZERO_SEQUENCE: AtomicBool = AtomicBool::new(false);
        static FAIL_CLEAR: AtomicBool = AtomicBool::new(false);
        static CLEAR_CALLS: AtomicU32 = AtomicU32::new(0);
        static CLEARED: AtomicU32 = AtomicU32::new(0);
        static PRIVACY: Mutex<Option<ClipboardPrivacy>> = Mutex::new(None);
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
            *BINARY.lock().unwrap() = None;
            *SINGLE_BINARY.lock().unwrap() = None;
            SEQUENCE.store(1, Ordering::SeqCst);
            FAIL_WRITE.store(false, Ordering::SeqCst);
            ZERO_SEQUENCE.store(false, Ordering::SeqCst);
            FAIL_CLEAR.store(false, Ordering::SeqCst);
            CLEAR_CALLS.store(0, Ordering::SeqCst);
            CLEARED.store(0, Ordering::SeqCst);
            *PRIVACY.lock().unwrap() = None;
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
            *BINARY.lock().unwrap() = None;
            *SINGLE_BINARY.lock().unwrap() = None;
            SEQUENCE.fetch_add(1, Ordering::SeqCst);
        }
        pub fn external_copy_bytes(bytes: &[u8]) {
            assert!(!OPEN.load(Ordering::SeqCst));
            *TEXT.lock().unwrap() = None;
            *BINARY.lock().unwrap() = Some(bytes.to_vec());
            *SINGLE_BINARY.lock().unwrap() = None;
            SEQUENCE.fetch_add(1, Ordering::SeqCst);
        }
        pub fn external_copy_format(format: &str, bytes: &[u8]) {
            assert!(!OPEN.load(Ordering::SeqCst));
            *TEXT.lock().unwrap() = None;
            *BINARY.lock().unwrap() = None;
            *SINGLE_BINARY.lock().unwrap() = None;
            *binary_slot(format).lock().unwrap() = Some(bytes.to_vec());
            SEQUENCE.fetch_add(1, Ordering::SeqCst);
        }
        pub fn add_format(format: &str, bytes: &[u8]) {
            assert!(!OPEN.load(Ordering::SeqCst));
            *binary_slot(format).lock().unwrap() = Some(bytes.to_vec());
            SEQUENCE.fetch_add(1, Ordering::SeqCst);
        }
        pub fn format_contents(format: &str) -> Option<Vec<u8>> {
            binary_slot(format).lock().unwrap().clone()
        }
        pub fn binary_contents() -> Option<Vec<u8>> {
            BINARY.lock().unwrap().clone()
        }
        pub fn fail_next_clear() {
            FAIL_CLEAR.store(true, Ordering::SeqCst);
        }
        pub fn clear_calls() -> u32 {
            CLEAR_CALLS.load(Ordering::SeqCst)
        }
        pub fn cleared() -> u32 {
            CLEARED.load(Ordering::SeqCst)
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
            *BINARY.lock().unwrap() = None;
            *SINGLE_BINARY.lock().unwrap() = None;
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
        pub fn write_clipboard_text_committed_with_privacy<T>(
            text: &str,
            privacy: ClipboardPrivacy,
            commit: impl FnOnce() -> Result<T, String>,
        ) -> Result<T, String> {
            *PRIVACY.lock().unwrap() = Some(privacy);
            write_clipboard_text_committed(text, commit)
        }
        pub fn privacy() -> Option<ClipboardPrivacy> { *PRIVACY.lock().unwrap() }
        pub fn write_clipboard_bytes_committed_with_privacy<T>(
            format: &str, bytes: &[u8], privacy: ClipboardPrivacy,
            commit: impl FnOnce() -> Result<T, String>,
        ) -> Result<T, String> {
            let destination = binary_slot(format);
            if FAIL_WRITE.swap(false, Ordering::SeqCst) {
                return Err("synthetic-write-refused".into());
            }
            *PRIVACY.lock().unwrap() = Some(privacy);
            let mut slot = destination.lock().unwrap();
            let _open = Open::acquire();
            if format == crate::vault::exchange::CLIP_FORMAT_ENTRY {
                *BINARY.lock().unwrap() = None;
            } else { *SINGLE_BINARY.lock().unwrap() = None; }
            *slot = Some(bytes.to_vec());
            *TEXT.lock().unwrap() = None;
            if ZERO_SEQUENCE.swap(false, Ordering::SeqCst) {
                SEQUENCE.store(0, Ordering::SeqCst);
            } else { SEQUENCE.fetch_add(1, Ordering::SeqCst); }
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
            CLEAR_CALLS.fetch_add(1, Ordering::SeqCst);
            if !predicate(slot.as_deref()) {
                return Ok(false);
            }
            if FAIL_CLEAR.swap(false, Ordering::SeqCst) {
                return Err("synthetic-clear-refused".into());
            }
            *slot = None;
            CLEARED.fetch_add(1, Ordering::SeqCst);
            SEQUENCE.fetch_add(1, Ordering::SeqCst);
            Ok(true)
        }
        pub struct ClipboardBytes {
            pub format: &'static str,
            pub bytes: zeroize::Zeroizing<Vec<u8>>,
            pub sequence: u32,
        }
        pub fn read_clipboard_bytes_preferred(
            preferred: &'static str, fallback: &'static str,
        ) -> Result<Option<ClipboardBytes>, String> {
            let _open = Open::acquire();
            for format in [preferred, fallback] {
                if let Some(bytes) = format_contents(format) {
                    return Ok(Some(ClipboardBytes { format, bytes: zeroize::Zeroizing::new(bytes), sequence: sequence() }));
                }
            }
            Ok(None)
        }
        pub fn read_clipboard_bytes(format: &str) -> Result<Option<Vec<u8>>, String> {
            Ok(format_contents(format))
        }
        pub fn clear_clipboard_bytes_if(
            format: &str,
            predicate: impl FnOnce(Option<&[u8]>) -> bool,
        ) -> Result<bool, String> {
            let mut slot = binary_slot(format).lock().unwrap();
            let _open = Open::acquire();
            CLEAR_CALLS.fetch_add(1, Ordering::SeqCst);
            if !predicate(slot.as_deref()) {
                return Ok(false);
            }
            if FAIL_CLEAR.swap(false, Ordering::SeqCst) {
                return Err("synthetic-clear-refused".into());
            }
            *slot = None;
            *TEXT.lock().unwrap() = None;
            if format == crate::vault::exchange::CLIP_FORMAT_ENTRY {
                *BINARY.lock().unwrap() = None;
            } else { *SINGLE_BINARY.lock().unwrap() = None; }
            CLEARED.fetch_add(1, Ordering::SeqCst);
            SEQUENCE.fetch_add(1, Ordering::SeqCst);
            Ok(true)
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
                let mut publication = PUBLICATION.lock().unwrap();
                publication.native = None;
                publication.owned = None;
                drop(publication);
                wipe_scheduler().reset_fixture();
                api::reset();
                crate::config::reset();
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
            fn renderer_native_write_consumes_saved_policies_and_commits_before_window_admission() {
                for no_persist in [false, true] {
                    for viewer_ignore in [false, true] {
                        reset();
                        let privacy = api::ClipboardPrivacy { no_persist, viewer_ignore };
                        crate::config::set_clipboard(privacy, 0);
                        let config = crate::config::ConfigStore;
                        let receipt = clipboard_write_text(
                            crate::tauri::AppHandle, crate::tauri::WebviewWindow,
                            crate::tauri::State(&config), "synthetic-native-renderer".into(),
                            Some(CopyWindowOrigin { token: "synthetic-ticket".into(), session_id: "synthetic-session".into() }),
                        ).unwrap().unwrap();
                        assert!(clipboard_privacy_supported());
                        assert_eq!(receipt.clear_seconds, 0);
                        assert_eq!(receipt.window_token.as_deref(), Some("synthetic-ticket"));
                        assert_eq!(api::privacy(), Some(privacy));
                        assert_eq!(api::contents().as_deref(), Some("synthetic-native-renderer"));
                        assert_eq!(crate::config::reads(), 1);
                        let publication = PUBLICATION.lock().unwrap();
                        assert!(publication.native_is_current());
                        let (generation, task) = publication.owned.as_ref().unwrap();
                        assert!(wipe_scheduler().is_current(*generation));
                        assert_eq!(task.sequence, Some(api::sequence()));
                        assert!(task.fingerprint.matches(Some(b"synthetic-native-renderer")));
                    }
                }
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn refused_saved_policy_leaves_existing_publication_unchanged() {
                reset();
                let generation = copy_native_text("synthetic-previous", 0).unwrap();
                crate::config::set(true, true);
                let config = crate::config::ConfigStore;
                assert_eq!(clipboard_write_text(
                    crate::tauri::AppHandle, crate::tauri::WebviewWindow,
                    crate::tauri::State(&config), "synthetic-refused".into(), None,
                ).err().unwrap(), "synthetic-config-refused");
                assert_eq!(api::contents().as_deref(), Some("synthetic-previous"));
                assert!(is_current_native_copy(generation));
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn binary_native_publication_commits_saved_policy_sequence_and_wipe_before_reply() {
                for no_persist in [false, true] {
                    for viewer_ignore in [false, true] {
                        reset();
                        let privacy = api::ClipboardPrivacy { no_persist, viewer_ignore };
                        let bytes = b"synthetic-binary-entry";
                        copy_native_entries(bytes, 1800, privacy).unwrap();
                        assert_eq!(api::privacy(), Some(privacy));
                        assert_eq!(api::binary_contents().as_deref(), Some(bytes.as_slice()));
                        let (generation, wipe) = {
                            let publication = PUBLICATION.lock().unwrap();
                            assert!(publication.native_is_current());
                            let (generation, task) = publication.owned.as_ref().unwrap();
                            assert!(matches!(task.format, ClipboardFormat::Entries));
                            assert_eq!(task.sequence, Some(api::sequence()));
                            assert!(task.fingerprint.matches(Some(bytes)));
                            (*generation, task.clone())
                        };
                        assert!(is_current_native_copy(generation));
                        assert_eq!(clipboard_schedule_exchange_wipe(1800).unwrap_err(), "CLIPBOARD_COPY_REPLACED");
                        assert!(wipe_scheduler().is_current(generation));
                        perform_wipe(wipe_scheduler(), generation, wipe);
                        assert!(api::binary_contents().is_none());
                    }
                }
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn text_and_binary_native_generations_cannot_clear_each_others_replacements() {
                reset();
                let text_generation = copy_native_text("synthetic-text", 1800).unwrap();
                let text_sequence = api::sequence();
                let bytes = b"synthetic-entry";
                copy_native_entries(bytes, 1800, api::ClipboardPrivacy::default()).unwrap();
                let (binary_generation, binary_task) = PUBLICATION.lock().unwrap().owned.clone().unwrap();
                perform_wipe(wipe_scheduler(), text_generation, task("synthetic-text", Some(text_sequence)));
                assert_eq!(api::binary_contents().as_deref(), Some(bytes.as_slice()));
                copy_native_text("synthetic-latest-text", 1800).unwrap();
                perform_wipe(wipe_scheduler(), binary_generation, binary_task);
                assert_eq!(api::contents().as_deref(), Some("synthetic-latest-text"));
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn external_equal_binary_payload_survives_old_native_timer_and_approved_exit() {
                reset();
                let bytes = b"synthetic-external-equal";
                copy_native_entries(bytes, 0, api::ClipboardPrivacy::default()).unwrap();
                let (generation, wipe) = PUBLICATION.lock().unwrap().owned.clone().unwrap();
                api::external_copy_bytes(bytes);
                assert!(!is_current_native_copy(generation));
                perform_wipe(wipe_scheduler(), generation, wipe);
                assert_eq!(api::binary_contents().as_deref(), Some(bytes.as_slice()));
                assert!(!clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                assert_eq!(api::binary_contents().as_deref(), Some(bytes.as_slice()));
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn failed_binary_write_preserves_old_copy_and_commit_errors_rollback_binary() {
                reset();
                let previous = copy_native_text("synthetic-previous", 1800).unwrap();
                api::fail_next_write();
                assert_eq!(copy_native_entries(b"synthetic-refused", 1800, api::ClipboardPrivacy::default()).unwrap_err(), "synthetic-write-refused");
                assert!(is_current_native_copy(previous));
                assert_eq!(api::contents().as_deref(), Some("synthetic-previous"));
                reset();
                api::zero_next_sequence();
                assert_eq!(copy_native_entries(b"synthetic-sequence-refused", 1800, api::ClipboardPrivacy::default()).unwrap_err(), "CLIPBOARD_SEQUENCE_UNAVAILABLE");
                assert!(api::binary_contents().is_none());
                assert!(PUBLICATION.lock().unwrap().owned.is_none());
                reset();
                assert!(copy_native_entries(b"synthetic-deadline-refused", u64::MAX, api::ClipboardPrivacy::default()).is_err());
                assert!(api::binary_contents().is_none());
                assert!(PUBLICATION.lock().unwrap().native.is_none());
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn zero_interval_native_binary_copy_retains_only_owned_fingerprint_for_exit() {
                reset();
                copy_native_entries(b"synthetic-zero-interval", 0, api::ClipboardPrivacy::default()).unwrap();
                assert!(clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                assert!(api::binary_contents().is_none());
                assert!(PUBLICATION.lock().unwrap().owned.is_none());
                assert!(!clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                clipboard_cancel_scheduled_wipe().unwrap();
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

            #[test]
            fn approved_exit_respects_saved_flag_and_clears_owned_zero_delay_text() {
                for enabled in [false, true] {
                    reset();
                    let generation = copy_native_text("synthetic-exit", 0).unwrap();
                    crate::config::set(enabled, false);
                    assert_eq!(
                        clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap(),
                        enabled
                    );
                    assert_eq!(crate::config::reads(), 1);
                    assert_eq!(api::clear_calls(), u32::from(enabled));
                    assert_eq!(api::cleared(), u32::from(enabled));
                    assert_eq!(api::contents().is_none(), enabled);
                    assert_eq!(is_current_native_copy(generation), !enabled);
                    assert_eq!(PUBLICATION.lock().unwrap().owned.is_some(), !enabled);
                    clipboard_cancel_scheduled_wipe().unwrap();
                }
            }

            #[test]
            fn approved_exit_preserves_changed_and_identical_foreign_native_text() {
                for foreign in ["synthetic-exit", "synthetic-foreign"] {
                    reset();
                    copy_native_text("synthetic-exit", 0).unwrap();
                    api::external_copy(foreign);
                    let sequence = api::sequence();
                    assert!(!clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                    assert_eq!(api::contents().as_deref(), Some(foreign));
                    assert_eq!(api::sequence(), sequence);
                    assert_eq!(api::cleared(), 0);
                    assert!(PUBLICATION.lock().unwrap().owned.is_none());
                    clipboard_cancel_scheduled_wipe().unwrap();
                }
            }

            #[test]
            fn config_failure_uses_enabled_default_but_absent_and_stale_ownership_do_no_io() {
                reset();
                crate::config::set(false, true);
                assert!(!clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                assert_eq!(api::clear_calls(), 0);
                let old = copy_native_text("synthetic-exit", 0).unwrap();
                let newer = wipe_scheduler().reserve().unwrap();
                assert_ne!(old, newer);
                assert!(!clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                assert_eq!(api::clear_calls(), 0);
                assert_eq!(api::contents().as_deref(), Some("synthetic-exit"));
                copy_native_text("synthetic-current", 0).unwrap();
                assert!(clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                assert_eq!(api::cleared(), 1);
                assert!(api::contents().is_none());
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn approved_exit_clear_failure_retains_ownership_for_explicit_or_timer_retry() {
                for timer_retry in [false, true] {
                    reset();
                    let generation = copy_native_text("synthetic-exit", 1800).unwrap();
                    let sequence = api::sequence();
                    api::fail_next_clear();
                    assert_eq!(
                        clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap_err(),
                        "synthetic-clear-refused"
                    );
                    assert_eq!(api::contents().as_deref(), Some("synthetic-exit"));
                    assert_eq!(api::sequence(), sequence);
                    assert_eq!(api::cleared(), 0);
                    assert_eq!(
                        PUBLICATION
                            .lock()
                            .unwrap()
                            .owned
                            .as_ref()
                            .map(|(id, _)| *id),
                        Some(generation)
                    );
                    assert!(is_current_native_copy(generation));
                    if timer_retry {
                        perform_wipe(
                            wipe_scheduler(),
                            generation,
                            task("synthetic-exit", Some(sequence)),
                        );
                    } else {
                        assert!(clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                    }
                    assert!(api::contents().is_none());
                    assert_eq!(api::cleared(), 1);
                    assert!(PUBLICATION.lock().unwrap().owned.is_none());
                    assert!(!is_current_native_copy(generation));
                    clipboard_cancel_scheduled_wipe().unwrap();
                }
            }

            #[test]
            fn renderer_text_has_content_ownership_without_claiming_external_identical_copy_sequence(
            ) {
                for foreign in ["synthetic-renderer", "synthetic-foreign"] {
                    reset();
                    api::external_copy("synthetic-renderer");
                    clipboard_schedule_wipe(
                        crate::tauri::AppHandle,
                        crate::tauri::WebviewWindow,
                        "synthetic-renderer".into(),
                        0,
                        None,
                    )
                    .unwrap();
                    api::external_copy(foreign);
                    let expected = foreign == "synthetic-renderer";
                    assert_eq!(
                        clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap(),
                        expected
                    );
                    assert_eq!(api::cleared(), u32::from(expected));
                    assert_eq!(api::contents().is_none(), expected);
                    clipboard_cancel_scheduled_wipe().unwrap();
                }
            }

            #[test]
            fn binary_exit_checks_flag_content_and_retry_using_only_synthetic_bytes() {
                for scenario in 0..4 {
                    reset();
                    api::external_copy_bytes(&[0, 17, 255]);
                    clipboard_schedule_exchange_wipe(0).unwrap();
                    match scenario {
                        0 => crate::config::set(false, false),
                        1 => api::external_copy_bytes(&[0, 18, 255]),
                        2 => api::fail_next_clear(),
                        _ => {}
                    }
                    let result = clear_our_copy_on_exit(&crate::tauri::AppHandle);
                    if scenario == 2 {
                        assert_eq!(result.unwrap_err(), "synthetic-clear-refused");
                        assert_eq!(api::binary_contents(), Some(vec![0, 17, 255]));
                        assert!(PUBLICATION.lock().unwrap().owned.is_some());
                        assert!(clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                    } else {
                        assert_eq!(result.unwrap(), scenario == 3);
                    }
                    if scenario == 0 {
                        assert_eq!(api::clear_calls(), 0);
                    }
                    assert_eq!(api::cleared(), u32::from(scenario >= 2));
                    assert_eq!(
                        api::binary_contents(),
                        match scenario {
                            0 => Some(vec![0, 17, 255]),
                            1 => Some(vec![0, 18, 255]),
                            _ => None,
                        }
                    );
                    clipboard_cancel_scheduled_wipe().unwrap();
                }
            }
            #[test]
            fn both_official_formats_commit_exact_policy_sequence_and_timer_ownership() {
                use crate::vault::exchange::{CLIP_FORMAT_ENTRY, CLIP_FORMAT_ENTRIES};
                for format in [CLIP_FORMAT_ENTRY, CLIP_FORMAT_ENTRIES] {
                    for no_persist in [false, true] {
                        for viewer_ignore in [false, true] {
                            reset();
                            let privacy = api::ClipboardPrivacy { no_persist, viewer_ignore };
                            let bytes = b"synthetic-selected-format";
                            copy_native_entries_with_format(format, bytes, 1800, privacy).unwrap();
                            assert_eq!(api::privacy(), Some(privacy));
                            assert_eq!(api::format_contents(format).as_deref(), Some(bytes.as_slice()));
                            let (generation, wipe) = PUBLICATION.lock().unwrap().owned.clone().unwrap();
                            assert_eq!(matches!(wipe.format, ClipboardFormat::Entry), format == CLIP_FORMAT_ENTRY);
                            assert_eq!(wipe.sequence, Some(api::sequence()));
                            assert!(wipe.fingerprint.matches(Some(bytes)));
                            assert!(is_current_native_copy(generation));
                            assert_eq!(clipboard_schedule_exchange_wipe(1800).unwrap_err(), "CLIPBOARD_COPY_REPLACED");
                            perform_wipe(wipe_scheduler(), generation, wipe);
                            assert!(api::format_contents(format).is_none());
                            assert!(PUBLICATION.lock().unwrap().owned.is_none());
                        }
                    }
                }
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn single_and_multiple_native_generations_preserve_equal_replacements() {
                use crate::vault::exchange::{CLIP_FORMAT_ENTRY, CLIP_FORMAT_ENTRIES};
                for (old, latest) in [(CLIP_FORMAT_ENTRY, CLIP_FORMAT_ENTRIES), (CLIP_FORMAT_ENTRIES, CLIP_FORMAT_ENTRY)] {
                    reset();
                    let bytes = b"synthetic-equal-frames";
                    copy_native_entries_with_format(old, bytes, 1800, api::ClipboardPrivacy::default()).unwrap();
                    let (generation, wipe) = PUBLICATION.lock().unwrap().owned.clone().unwrap();
                    copy_native_entries_with_format(latest, bytes, 0, api::ClipboardPrivacy::default()).unwrap();
                    perform_wipe(wipe_scheduler(), generation, wipe);
                    assert_eq!(api::format_contents(latest).as_deref(), Some(bytes.as_slice()));
                    assert!(api::format_contents(old).is_none());
                    assert!(clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                    assert!(api::format_contents(latest).is_none());
                    assert!(!clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                }
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn equal_foreign_frames_in_either_format_survive_old_timer_and_exit() {
                use crate::vault::exchange::{CLIP_FORMAT_ENTRY, CLIP_FORMAT_ENTRIES};
                for owned in [CLIP_FORMAT_ENTRY, CLIP_FORMAT_ENTRIES] {
                    for foreign in [CLIP_FORMAT_ENTRY, CLIP_FORMAT_ENTRIES] {
                        reset();
                        let bytes = b"synthetic-foreign-frame";
                        copy_native_entries_with_format(owned, bytes, 0, api::ClipboardPrivacy::default()).unwrap();
                        let (generation, wipe) = PUBLICATION.lock().unwrap().owned.clone().unwrap();
                        api::external_copy_format(foreign, bytes);
                        perform_wipe(wipe_scheduler(), generation, wipe);
                        assert_eq!(api::format_contents(foreign).as_deref(), Some(bytes.as_slice()));
                        assert!(!clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                        assert_eq!(api::format_contents(foreign).as_deref(), Some(bytes.as_slice()));
                        assert_eq!(api::cleared(), 0);
                    }
                }
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn invalid_format_and_single_entry_commit_failures_never_report_success() {
                use crate::vault::exchange::CLIP_FORMAT_ENTRY;
                reset();
                let previous = copy_native_text("synthetic-existing", 0).unwrap();
                assert_eq!(copy_native_entries_with_format("synthetic-unregistered-format", b"synthetic-refused", 0, api::ClipboardPrivacy::default()).unwrap_err(), "CLIPBOARD_EXCHANGE_FORMAT_INVALID");
                assert_eq!(api::contents().as_deref(), Some("synthetic-existing"));
                assert!(is_current_native_copy(previous));
                api::fail_next_write();
                assert_eq!(copy_native_entries_with_format(CLIP_FORMAT_ENTRY, b"synthetic-refused", 1800, api::ClipboardPrivacy::default()).unwrap_err(), "synthetic-write-refused");
                assert!(is_current_native_copy(previous));
                reset();
                api::zero_next_sequence();
                assert_eq!(copy_native_entries_with_format(CLIP_FORMAT_ENTRY, b"synthetic-zero-sequence", 1800, api::ClipboardPrivacy::default()).unwrap_err(), "CLIPBOARD_SEQUENCE_UNAVAILABLE");
                assert!(api::format_contents(CLIP_FORMAT_ENTRY).is_none());
                assert!(PUBLICATION.lock().unwrap().owned.is_none());
                reset();
                assert!(copy_native_entries_with_format(CLIP_FORMAT_ENTRY, b"synthetic-invalid-deadline", u64::MAX, api::ClipboardPrivacy::default()).is_err());
                assert!(api::format_contents(CLIP_FORMAT_ENTRY).is_none());
                assert!(PUBLICATION.lock().unwrap().native.is_none());
                clipboard_cancel_scheduled_wipe().unwrap();
            }

            #[test]
            fn legacy_exchange_schedule_captures_preferred_format_and_foreign_sequence() {
                use crate::vault::exchange::{CLIP_FORMAT_ENTRY, CLIP_FORMAT_ENTRIES};
                for both in [false, true] {
                    reset();
                    api::external_copy_format(CLIP_FORMAT_ENTRY, b"synthetic-single");
                    if both { api::add_format(CLIP_FORMAT_ENTRIES, b"synthetic-multiple"); }
                    clipboard_schedule_exchange_wipe(0).unwrap();
                    let (generation, wipe) = PUBLICATION.lock().unwrap().owned.clone().unwrap();
                    let expected = if both { CLIP_FORMAT_ENTRIES } else { CLIP_FORMAT_ENTRY };
                    assert_eq!(matches!(wipe.format, ClipboardFormat::Entries), both);
                    assert_eq!(wipe.sequence, Some(api::sequence()));
                    let bytes = api::format_contents(expected).unwrap();
                    api::external_copy_format(expected, &bytes);
                    perform_wipe(wipe_scheduler(), generation, wipe);
                    assert!(!clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                    assert_eq!(api::format_contents(expected), Some(bytes));
                    assert_eq!(api::cleared(), 0);
                }
                reset();
                api::external_copy_format(CLIP_FORMAT_ENTRY, b"synthetic-zero-interval-single");
                clipboard_schedule_exchange_wipe(0).unwrap();
                assert!(clear_our_copy_on_exit(&crate::tauri::AppHandle).unwrap());
                assert!(api::format_contents(CLIP_FORMAT_ENTRY).is_none());
                clipboard_cancel_scheduled_wipe().unwrap();
            }

        }
    }
}
