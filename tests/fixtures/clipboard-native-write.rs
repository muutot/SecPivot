#![allow(dead_code, unused_imports, non_snake_case, non_upper_case_globals)]

// The complete production platform module uses this fake Win32 import root.
// Handles identify live-owned registry allocations; GlobalLock returns their
// still-owned aligned storage. No released memory or OS clipboard is accessed.
mod windows_sys {
    pub mod Win32 {
        pub mod Foundation {
            pub use crate::api::GlobalFree;
            pub type HGLOBAL = *mut std::ffi::c_void;
            pub type HWND = *mut std::ffi::c_void;
        }
        pub mod System {
            pub mod Memory {
                pub use crate::api::{GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
                pub const GMEM_MOVEABLE: u32 = 2;
                pub const GMEM_ZEROINIT: u32 = 64;
            }
            pub mod DataExchange {
                pub use crate::api::{
                    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardSequenceNumber,
                    IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW,
                    SetClipboardData,
                };
            }
        }
        pub mod UI {
            pub mod WindowsAndMessaging {
                pub use crate::api::{CreateWindowExW, DestroyWindow};
                pub const HWND_MESSAGE: super::super::Foundation::HWND =
                    (-3isize) as super::super::Foundation::HWND;
            }
        }
    }
}

mod api {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::ffi::c_void;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Failure {
        None,
        Owner,
        Allocate,
        Lock,
        Open,
        Empty,
        Publish,
        RegisterAt(usize),
        AllocateAt(usize),
        LockAt(usize),
        PublishAt(usize),
    }
    struct Allocation {
        data: Vec<u64>,
        len: usize,
        locks: usize,
        transferred: bool,
    }
    pub struct State {
        pub failure: Failure,
        allocations: BTreeMap<usize, Allocation>,
        next: usize,
        pub open: bool,
        pub owner_live: bool,
        owner: usize,
        pub opens: usize,
        pub closes: usize,
        pub empties: usize,
        pub publications: usize,
        pub creates: usize,
        pub destroys: usize,
        pub freed_zeroed: Vec<bool>,
        pub posted: Option<Vec<u8>>,
        pub posted_format: Option<u32>,
        pub clipboard_changed: bool,
        pub formats: BTreeMap<u32, Vec<u8>>,
        pub format_names: BTreeMap<u32, String>,
        format_handles: BTreeMap<u32, usize>,
        pub reads: Vec<u32>,
        pub sequence: u32,
        pub publication_order: Vec<u32>,
        registrations: usize,
        allocation_calls: usize,
        pub lock_calls: usize,
    }
    impl State {
        pub fn new(failure: Failure) -> Self {
            Self {
                failure,
                allocations: BTreeMap::new(),
                next: 1,
                open: false,
                owner_live: false,
                owner: 0,
                opens: 0,
                closes: 0,
                empties: 0,
                publications: 0,
                creates: 0,
                destroys: 0,
                freed_zeroed: vec![],
                posted: None,
                posted_format: None,
                clipboard_changed: false,
                formats: BTreeMap::new(),
                format_names: BTreeMap::new(),
                format_handles: BTreeMap::new(),
                reads: vec![],
                sequence: 7,
                publication_order: vec![],
                registrations: 0,
                allocation_calls: 0,
                lock_calls: 0,
            }
        }
        pub fn owned_allocations(&self) -> usize {
            self.allocations.values().filter(|v| !v.transferred).count()
        }
    }
    thread_local! { static STATE: RefCell<State> = RefCell::new(State::new(Failure::None)); }
    pub fn reset(failure: Failure) {
        STATE.with(|s| *s.borrow_mut() = State::new(failure));
    }
    pub fn inspect(f: impl FnOnce(&State)) {
        STATE.with(|s| f(&s.borrow()));
    }
    fn with<T>(f: impl FnOnce(&mut State) -> T) -> T {
        STATE.with(|s| f(&mut s.borrow_mut()))
    }
    pub fn seed_format(name: &str, bytes: &[u8], reported_len: usize) {
        assert!(bytes.len() <= 128, "synthetic read fixture only");
        let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
        let format = unsafe { RegisterClipboardFormatW(wide.as_ptr()) };
        with(|s| {
            assert!(!s.open);
            let handle = s.next;
            s.next += 1;
            let mut data = vec![0u64; bytes.len().div_ceil(8).max(1)];
            // SAFETY: Copy only the bounded synthetic bytes into live storage.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    bytes.as_ptr(),
                    data.as_mut_ptr().cast(),
                    bytes.len(),
                );
            }
            s.allocations.insert(
                handle,
                Allocation {
                    data,
                    len: reported_len,
                    locks: 0,
                    transferred: true,
                },
            );
            s.formats.insert(format, bytes.to_vec());
            s.format_handles.insert(format, handle);
        });
    }
    pub fn advertise_unreadable(name: &str) {
        let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
        let format = unsafe { RegisterClipboardFormatW(wide.as_ptr()) };
        with(|s| {
            assert!(!s.open);
            s.formats.insert(format, vec![]);
        });
    }
    pub fn set_sequence(sequence: u32) {
        with(|s| {
            assert!(!s.open);
            s.sequence = sequence;
        });
    }
    pub unsafe fn CreateWindowExW(
        _: u32,
        class: *const u16,
        _: *const u16,
        _: u32,
        _: i32,
        _: i32,
        _: i32,
        _: i32,
        parent: *mut c_void,
        _: *mut c_void,
        _: *mut c_void,
        _: *const c_void,
    ) -> *mut c_void {
        assert!(!class.is_null());
        assert_eq!(parent as isize, -3, "writer owner must be message-only");
        with(|s| {
            s.creates += 1;
            if s.failure == Failure::Owner {
                return std::ptr::null_mut();
            }
            assert!(!s.owner_live);
            s.owner_live = true;
            123usize as *mut c_void
        })
    }
    pub unsafe fn DestroyWindow(owner: *mut c_void) -> i32 {
        assert_eq!(owner as usize, 123);
        with(|s| {
            assert!(s.owner_live);
            assert!(!s.open);
            s.owner_live = false;
            s.destroys += 1;
            1
        })
    }
    pub unsafe fn OpenClipboard(owner: *mut c_void) -> i32 {
        with(|s| {
            s.opens += 1;
            if s.failure == Failure::Open {
                return 0;
            }
            assert!(!s.open);
            if !owner.is_null() {
                assert!(s.owner_live);
            }
            s.open = true;
            s.owner = owner as usize;
            1
        })
    }
    pub unsafe fn CloseClipboard() -> i32 {
        with(|s| {
            assert!(s.open);
            assert!(s
                .allocations
                .values()
                .all(|v| !v.transferred || v.locks == 0));
            s.open = false;
            s.closes += 1;
            1
        })
    }
    pub unsafe fn EmptyClipboard() -> i32 {
        with(|s| {
            assert!(s.open);
            s.empties += 1;
            if s.failure == Failure::Empty {
                return 0;
            }
            s.clipboard_changed = true;
            s.posted = None;
            s.formats.clear();
            s.format_handles.clear();
            1
        })
    }
    pub unsafe fn GlobalAlloc(flags: u32, len: usize) -> *mut c_void {
        assert_eq!(flags, 66);
        assert!(len <= 128, "fixture never creates resource pressure");
        with(|s| {
            s.allocation_calls += 1;
            if s.failure == Failure::Allocate
                || s.failure == Failure::AllocateAt(s.allocation_calls)
            {
                return std::ptr::null_mut();
            }
            let id = s.next;
            s.next += 1;
            s.allocations.insert(
                id,
                Allocation {
                    data: vec![0; len.div_ceil(8)],
                    len,
                    locks: 0,
                    transferred: false,
                },
            );
            id as *mut c_void
        })
    }
    pub unsafe fn GlobalLock(handle: *mut c_void) -> *mut c_void {
        with(|s| {
            s.lock_calls += 1;
            if s.failure == Failure::Lock || s.failure == Failure::LockAt(s.lock_calls) {
                return std::ptr::null_mut();
            }
            let v = s
                .allocations
                .get_mut(&(handle as usize))
                .expect("live allocation");
            v.locks += 1;
            v.data.as_mut_ptr().cast()
        })
    }
    pub unsafe fn GlobalUnlock(handle: *mut c_void) -> i32 {
        with(|s| {
            let v = s
                .allocations
                .get_mut(&(handle as usize))
                .expect("live allocation");
            assert!(v.locks > 0);
            v.locks -= 1;
            0
        })
    }
    pub unsafe fn GlobalFree(handle: *mut c_void) -> *mut c_void {
        with(|s| {
            let v = s
                .allocations
                .remove(&(handle as usize))
                .expect("live allocation");
            assert!(!v.transferred, "successful publication belongs to OS");
            assert_eq!(v.locks, 0);
            let bytes = std::slice::from_raw_parts(v.data.as_ptr().cast::<u8>(), v.len);
            s.freed_zeroed.push(bytes.iter().all(|v| *v == 0));
            std::ptr::null_mut()
        })
    }
    pub unsafe fn GlobalSize(handle: *mut c_void) -> usize {
        with(|s| {
            s.allocations
                .get(&(handle as usize))
                .expect("live allocation")
                .len
        })
    }
    pub unsafe fn SetClipboardData(format: u32, handle: *mut c_void) -> *mut c_void {
        with(|s| {
            assert!(s.open);
            s.publications += 1;
            // Win32 explicitly rejects SetClipboardData after OpenClipboard(NULL)
            // followed by EmptyClipboard. This is contract simulation, not a
            // claim that an actual native clipboard was exercised.
            s.publication_order.push(format);
            if s.owner == 0
                || s.failure == Failure::Publish
                || s.failure == Failure::PublishAt(s.publications)
            {
                return std::ptr::null_mut();
            }
            let v = s
                .allocations
                .get_mut(&(handle as usize))
                .expect("live allocation");
            v.transferred = true;
            s.posted =
                Some(std::slice::from_raw_parts(v.data.as_ptr().cast::<u8>(), v.len).to_vec());
            s.posted_format = Some(format);
            s.formats.insert(format, s.posted.clone().unwrap());
            s.format_handles.insert(format, handle as usize);
            handle
        })
    }
    pub unsafe fn RegisterClipboardFormatW(name: *const u16) -> u32 {
        assert!(!name.is_null());
        let mut units = Vec::new();
        for i in 0..128 {
            let unit = *name.add(i);
            if unit == 0 {
                break;
            }
            units.push(unit);
        }
        let name = String::from_utf16(&units).unwrap();
        with(|s| {
            assert!(!s.open, "register formats before opening the clipboard");
            s.registrations += 1;
            if s.failure == Failure::RegisterAt(s.registrations) {
                return 0;
            }
            if let Some((&id, _)) = s
                .format_names
                .iter()
                .find(|(_, n)| n.as_str() == name.as_str())
            {
                return id;
            }
            let id = 100 + s.format_names.len() as u32;
            s.format_names.insert(id, name);
            id
        })
    }
    pub unsafe fn GetClipboardData(format: u32) -> *mut c_void {
        with(|s| {
            assert!(s.open, "read under the existing native lock");
            s.reads.push(format);
            s.format_handles.get(&format).copied().unwrap_or(0) as *mut c_void
        })
    }
    pub unsafe fn IsClipboardFormatAvailable(format: u32) -> i32 {
        with(|s| {
            assert!(s.open);
            i32::from(s.formats.contains_key(&format))
        })
    }
    pub unsafe fn GetClipboardSequenceNumber() -> u32 {
        with(|s| {
            assert!(s.open, "sequence belongs to the same read lock");
            s.sequence
        })
    }
}

// PRODUCTION_CLIPBOARD

#[cfg(test)]
mod tests {
    use super::{
        api::{self, Failure},
        clipboard,
    };
    fn plain() -> clipboard::ClipboardPrivacy {
        clipboard::ClipboardPrivacy {
            no_persist: false,
            viewer_ignore: false,
        }
    }
    fn copy(binary: bool) -> Result<(), String> {
        if binary {
            clipboard::write_clipboard_bytes_with_privacy(
                "synthetic-format",
                &[0, 255, 42, 0],
                plain(),
            )
        } else {
            clipboard::write_clipboard_text_committed_with_privacy("synthetic🔑", plain(), || {
                Ok(())
            })
        }
    }
    fn failure_case(binary: bool, failure: Failure, before_open: bool, before_publish: bool) {
        api::reset(failure);
        assert!(
            copy(binary).is_err(),
            "{failure:?} must not publish success"
        );
        api::inspect(|s| {
            assert_eq!(
                s.owned_allocations(),
                0,
                "{failure:?} must free owned allocation"
            );
            assert!(!s.open);
            assert!(!s.owner_live);
            assert!(
                s.freed_zeroed.iter().all(|v| *v),
                "owned copied bytes must wipe before free"
            );
            assert!(s.posted.is_none());
            if before_open {
                assert_eq!(s.opens, 0);
                assert!(!s.clipboard_changed);
            }
            if before_publish {
                assert_eq!(s.publications, 0);
            }
        });
    }
    fn successful_case(binary: bool) {
        api::reset(Failure::None);
        assert!(copy(binary).is_ok());
        api::inspect(|s| {
            assert_eq!(s.owned_allocations(), 0);
            assert!(!s.open);
            assert!(!s.owner_live);
            assert_eq!(
                (
                    s.creates,
                    s.destroys,
                    s.opens,
                    s.closes,
                    s.empties,
                    s.publications
                ),
                (1, 1, 1, 1, 1, 1)
            );
            assert!(
                s.freed_zeroed.is_empty(),
                "transferred memory must not free"
            );
            let text: Vec<u8> = "synthetic🔑"
                .encode_utf16()
                .chain([0])
                .flat_map(u16::to_le_bytes)
                .collect();
            let expected: &[u8] = if binary { &[0, 255, 42, 0] } else { &text };
            assert_eq!(s.posted.as_deref(), Some(expected));
            assert_eq!(s.posted_format, Some(if binary { 100 } else { 13 }));
        });
    }
    #[test]
    fn text_success_uses_live_owner_and_transfers_once() {
        successful_case(false);
    }
    #[test]
    fn binary_success_uses_live_owner_and_transfers_once() {
        successful_case(true);
    }
    #[test]
    fn text_owner_failure_never_opens_clipboard() {
        failure_case(false, Failure::Owner, true, true);
    }
    #[test]
    fn binary_owner_failure_never_opens_clipboard() {
        failure_case(true, Failure::Owner, true, true);
    }
    #[test]
    fn text_allocation_failure_preserves_clipboard() {
        failure_case(false, Failure::Allocate, true, true);
    }
    #[test]
    fn binary_allocation_failure_preserves_clipboard() {
        failure_case(true, Failure::Allocate, true, true);
    }
    #[test]
    fn text_lock_failure_frees_zero_initialized_storage() {
        failure_case(false, Failure::Lock, true, true);
    }
    #[test]
    fn binary_lock_failure_frees_zero_initialized_storage() {
        failure_case(true, Failure::Lock, true, true);
    }
    #[test]
    fn text_open_failure_releases_prepared_bytes_and_owner() {
        failure_case(false, Failure::Open, false, true);
    }
    #[test]
    fn binary_open_failure_releases_prepared_bytes_and_owner() {
        failure_case(true, Failure::Open, false, true);
    }
    #[test]
    fn text_empty_failure_never_attempts_publication() {
        failure_case(false, Failure::Empty, false, true);
    }
    #[test]
    fn binary_empty_failure_never_attempts_publication() {
        failure_case(true, Failure::Empty, false, true);
    }
    #[test]
    fn text_publication_failure_wipes_and_frees_owned_bytes() {
        failure_case(false, Failure::Publish, false, false);
    }
    #[test]
    fn binary_publication_failure_wipes_and_frees_owned_bytes() {
        failure_case(true, Failure::Publish, false, false);
    }

    #[test]
    fn committed_text_callback_runs_once_after_publication_before_unlock() {
        api::reset(Failure::None);
        let mut called = 0;
        let value = clipboard::write_clipboard_text_committed_with_privacy(
            "synthetic-commit",
            plain(),
            || {
                called += 1;
                api::inspect(|s| {
                    assert!(s.open);
                    assert!(s.owner_live);
                    assert_eq!(s.publications, 1);
                    assert_eq!(s.closes, 0);
                    assert!(s.posted.is_some());
                });
                Ok(47u64)
            },
        )
        .unwrap();
        assert_eq!((value, called), (47, 1));
        api::inspect(|s| {
            assert!(!s.open);
            assert_eq!((s.empties, s.closes), (1, 1));
        });
    }

    #[test]
    fn failed_commit_clears_published_text_before_releasing_same_lock() {
        api::reset(Failure::None);
        let result = clipboard::write_clipboard_text_committed_with_privacy(
            "synthetic-commit",
            plain(),
            || {
                api::inspect(|s| {
                    assert!(s.open);
                    assert_eq!(s.publications, 1);
                });
                Err::<(), _>("synthetic-commit-refused".into())
            },
        );
        assert_eq!(result.unwrap_err(), "synthetic-commit-refused");
        api::inspect(|s| {
            assert!(s.posted.is_none());
            assert_eq!((s.opens, s.closes, s.empties, s.publications), (1, 1, 2, 1));
            assert!(!s.open);
            assert!(
                s.freed_zeroed.is_empty(),
                "published memory belongs to the simulated OS"
            );
        });
    }

    #[test]
    fn write_failures_never_commit_wipe_ownership() {
        for failure in [
            Failure::Owner,
            Failure::Allocate,
            Failure::Lock,
            Failure::Open,
            Failure::Empty,
            Failure::Publish,
        ] {
            api::reset(failure);
            let mut called = false;
            assert!(clipboard::write_clipboard_text_committed_with_privacy(
                "synthetic-commit",
                plain(),
                || {
                    called = true;
                    Ok(())
                }
            )
            .is_err());
            assert!(!called, "{failure:?} must not replace scheduling ownership");
        }
    }

    fn private_copy(binary: bool, privacy: clipboard::ClipboardPrivacy) -> Result<(), String> {
        if binary {
            clipboard::write_clipboard_bytes_with_privacy(
                "synthetic-format",
                &[0, 255, 42, 0],
                privacy,
            )
        } else {
            clipboard::write_clipboard_text_committed_with_privacy("synthetic🔑", privacy, || {
                Ok(())
            })
        }
    }

    #[test]
    fn all_privacy_combinations_publish_exact_formats_before_text_and_binary() {
        for binary in [false, true] {
            for no_persist in [false, true] {
                for viewer_ignore in [false, true] {
                    api::reset(Failure::None);
                    private_copy(
                        binary,
                        clipboard::ClipboardPrivacy {
                            no_persist,
                            viewer_ignore,
                        },
                    )
                    .unwrap();
                    api::inspect(|s| {
                        let payload = if binary { 100 } else { 13 };
                        assert_eq!(s.publication_order.last(), Some(&payload));
                        let mut expected = std::collections::BTreeMap::new();
                        if viewer_ignore {
                            expected.insert(
                                "Clipboard Viewer Ignore",
                                "SecPivot"
                                    .encode_utf16()
                                    .chain([0])
                                    .flat_map(u16::to_le_bytes)
                                    .collect::<Vec<_>>(),
                            );
                        }
                        if no_persist {
                            expected.insert(
                                "ExcludeClipboardContentFromMonitorProcessing",
                                vec![1, 0, 0, 0],
                            );
                            expected.insert("CanUploadToCloudClipboard", vec![0, 0, 0, 0]);
                            expected.insert("CanIncludeInClipboardHistory", vec![0, 0, 0, 0]);
                        }
                        assert_eq!(s.formats.len(), expected.len() + 1);
                        for (name, bytes) in expected {
                            let (&id, _) = s
                                .format_names
                                .iter()
                                .find(|(_, n)| n.as_str() == name)
                                .unwrap();
                            assert_eq!(s.formats.get(&id), Some(&bytes));
                            assert_ne!(id, payload);
                            assert!(
                                s.publication_order[..s.publication_order.len() - 1].contains(&id)
                            );
                        }
                        assert_eq!((s.opens, s.closes, s.empties), (1, 1, 1));
                        assert_eq!(s.owned_allocations(), 0);
                        assert!(!s.open && !s.owner_live);
                    });
                }
            }
        }
    }

    #[test]
    fn default_wrappers_request_both_privacy_formats() {
        for binary in [false, true] {
            api::reset(Failure::None);
            if binary {
                clipboard::write_clipboard_bytes("synthetic-format", &[42]).unwrap();
            } else {
                clipboard::write_clipboard_text("synthetic-default").unwrap();
            }
            api::inspect(|s| assert_eq!(s.formats.len(), 5));
        }
    }

    #[test]
    fn preparation_failure_preserves_foreign_copy_and_wipes_every_owned_buffer() {
        for binary in [false, true] {
            for position in 1..=5 {
                for failure in [
                    Failure::AllocateAt(position),
                    Failure::LockAt(position),
                    Failure::RegisterAt(position),
                ] {
                    // Text has four registered privacy formats; binary has five.
                    if !binary && failure == Failure::RegisterAt(5) {
                        continue;
                    }
                    api::reset(failure);
                    assert!(private_copy(binary, clipboard::ClipboardPrivacy::default()).is_err());
                    api::inspect(|s| {
                        assert_eq!((s.opens, s.publications), (0, 0));
                        assert!(!s.clipboard_changed);
                        assert!(s.formats.is_empty());
                        assert_eq!(s.owned_allocations(), 0);
                        assert!(s.freed_zeroed.iter().all(|v| *v));
                        assert!(!s.owner_live);
                    });
                }
            }
        }
    }

    #[test]
    fn publication_failure_rolls_back_same_lock_and_never_posts_unprotected_secret() {
        for binary in [false, true] {
            for position in 1..=5 {
                api::reset(Failure::PublishAt(position));
                assert!(private_copy(binary, clipboard::ClipboardPrivacy::default()).is_err());
                api::inspect(|s| {
                    assert_eq!(
                        (s.opens, s.closes, s.empties, s.publications),
                        (1, 1, 2, position)
                    );
                    assert!(s.formats.is_empty());
                    assert!(s.posted.is_none());
                    assert_eq!(s.owned_allocations(), 0);
                    assert!(s.freed_zeroed.iter().all(|v| *v));
                    assert!(!s.open && !s.owner_live);
                    let payload = if binary { 100 } else { 13 };
                    if position < 5 {
                        assert!(!s.publication_order.contains(&payload));
                    }
                });
            }
        }
    }

    #[test]
    fn failed_private_commit_clears_every_format_without_freeing_os_owned_memory() {
        api::reset(Failure::None);
        let result = clipboard::write_clipboard_text_committed_with_privacy(
            "synthetic-commit",
            clipboard::ClipboardPrivacy::default(),
            || {
                api::inspect(|s| {
                    assert!(s.open);
                    assert_eq!(s.formats.len(), 5);
                });
                Err::<(), _>("synthetic-private-commit-refused".into())
            },
        );
        assert_eq!(result.unwrap_err(), "synthetic-private-commit-refused");
        api::inspect(|s| {
            assert_eq!((s.opens, s.closes, s.empties), (1, 1, 2));
            assert!(s.formats.is_empty());
            assert!(s.freed_zeroed.is_empty());
            assert_eq!(s.owned_allocations(), 0);
        });
    }

    #[test]
    fn committed_binary_callback_runs_once_with_all_formats_under_same_lock() {
        api::reset(Failure::None);
        let mut called = 0;
        let value = clipboard::write_clipboard_bytes_committed_with_privacy(
            "synthetic-format",
            &[0, 255, 42],
            clipboard::ClipboardPrivacy::default(),
            || {
                called += 1;
                api::inspect(|s| {
                    assert!(s.open && s.owner_live);
                    assert_eq!((s.publications, s.closes), (5, 0));
                    assert_eq!(s.formats.get(&100), Some(&vec![0, 255, 42]));
                });
                Ok(71u64)
            },
        )
        .unwrap();
        assert_eq!((value, called), (71, 1));
        api::inspect(|s| assert_eq!((s.opens, s.closes, s.empties), (1, 1, 1)));
    }

    #[test]
    fn failed_binary_commit_clears_payload_and_metadata_before_unlock() {
        api::reset(Failure::None);
        let result = clipboard::write_clipboard_bytes_committed_with_privacy(
            "synthetic-format",
            &[0, 255, 42],
            clipboard::ClipboardPrivacy::default(),
            || {
                api::inspect(|s| {
                    assert!(s.open);
                    assert_eq!(s.formats.len(), 5);
                });
                Err::<(), _>("synthetic-binary-commit-refused".into())
            },
        );
        assert_eq!(result.unwrap_err(), "synthetic-binary-commit-refused");
        api::inspect(|s| {
            assert_eq!((s.opens, s.closes, s.empties), (1, 1, 2));
            assert!(s.formats.is_empty());
            assert!(s.freed_zeroed.is_empty());
            assert_eq!(s.owned_allocations(), 0);
        });
    }
    #[test]
    fn preferred_entry_read_uses_one_lock_and_one_captured_sequence() {
        api::reset(Failure::None);
        api::seed_format("Entries-F", b"synthetic-preferred", 19);
        api::seed_format("Entry-F", b"synthetic-fallback", 18);
        let result = clipboard::read_clipboard_bytes_preferred("Entries-F", "Entry-F")
            .unwrap()
            .unwrap();
        assert_eq!(result.format, "Entries-F");
        assert_eq!(result.bytes.as_slice(), b"synthetic-preferred");
        assert_eq!(result.sequence, 7);
        api::inspect(|s| {
            assert_eq!((s.opens, s.closes, s.empties), (1, 1, 0));
            assert_eq!(s.reads, vec![100]);
            assert_eq!(s.formats.len(), 2);
            assert!(!s.open);
        });
    }

    #[test]
    fn single_entry_fallback_is_read_only_when_preferred_format_is_absent() {
        api::reset(Failure::None);
        api::seed_format("Entry-F", b"synthetic-single", 16);
        let result = clipboard::read_clipboard_bytes_preferred("Entries-F", "Entry-F")
            .unwrap()
            .unwrap();
        assert_eq!(result.format, "Entry-F");
        assert_eq!(result.bytes.as_slice(), b"synthetic-single");
        api::inspect(|s| {
            assert_eq!((s.opens, s.closes), (1, 1));
            assert_eq!(s.reads, vec![100]);
        });
        api::reset(Failure::None);
        assert!(
            clipboard::read_clipboard_bytes_preferred("Entries-F", "Entry-F")
                .unwrap()
                .is_none()
        );
        api::inspect(|s| {
            assert_eq!((s.opens, s.closes), (1, 1));
            assert!(s.reads.is_empty());
        });
    }

    #[test]
    fn advertised_unreadable_preferred_entry_format_never_falls_back() {
        api::reset(Failure::None);
        api::advertise_unreadable("Entries-F");
        api::seed_format("Entry-F", b"synthetic-fallback", 18);
        assert_eq!(
            clipboard::read_clipboard_bytes_preferred("Entries-F", "Entry-F")
                .err()
                .unwrap(),
            "CLIPBOARD_FORMAT_UNREADABLE"
        );
        api::inspect(|s| {
            assert_eq!(s.reads, vec![100]);
            assert_eq!((s.opens, s.closes), (1, 1));
            assert_eq!(s.formats.len(), 2);
        });
    }

    #[test]
    fn invalid_preferred_entry_size_refuses_before_locking_or_fallback() {
        for len in [0, 64 * 1024 * 1024 + 1] {
            api::reset(Failure::None);
            api::seed_format("Entries-F", b"synthetic-invalid-size", len);
            api::seed_format("Entry-F", b"synthetic-fallback", 18);
            assert!(clipboard::read_clipboard_bytes_preferred("Entries-F", "Entry-F").is_err());
            api::inspect(|s| {
                assert_eq!(s.reads, vec![100]);
                assert_eq!(s.lock_calls, 0);
                assert_eq!((s.opens, s.closes, s.empties), (1, 1, 0));
            });
        }
    }

    #[test]
    fn preferred_entry_lock_failure_never_reads_the_other_format() {
        api::reset(Failure::Lock);
        api::seed_format("Entries-F", b"synthetic-preferred", 19);
        api::seed_format("Entry-F", b"synthetic-fallback", 18);
        assert!(clipboard::read_clipboard_bytes_preferred("Entries-F", "Entry-F").is_err());
        api::inspect(|s| {
            assert_eq!(s.reads, vec![100]);
            assert_eq!((s.opens, s.closes), (1, 1));
            assert_eq!(s.lock_calls, 1);
        });
    }

    #[test]
    fn zero_entry_read_sequence_refuses_without_fallback_or_clear() {
        api::reset(Failure::None);
        api::seed_format("Entries-F", b"synthetic-preferred", 19);
        api::seed_format("Entry-F", b"synthetic-fallback", 18);
        api::set_sequence(0);
        assert_eq!(
            clipboard::read_clipboard_bytes_preferred("Entries-F", "Entry-F")
                .err()
                .unwrap(),
            "CLIPBOARD_SEQUENCE_UNAVAILABLE"
        );
        api::inspect(|s| {
            assert_eq!(s.reads, vec![100]);
            assert_eq!((s.opens, s.closes, s.empties), (1, 1, 0));
        });
    }

    #[test]
    fn entry_format_registration_failure_performs_no_clipboard_read() {
        for at in [1, 2] {
            api::reset(Failure::RegisterAt(at));
            assert!(clipboard::read_clipboard_bytes_preferred("Entries-F", "Entry-F").is_err());
            api::inspect(|s| {
                assert_eq!(s.opens, 0);
                assert!(s.reads.is_empty());
            });
        }
    }
}
