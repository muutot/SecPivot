//! Main-thread subclass observes messages while preserving the original WndProc.

use super::{message_reason, notify, SystemLockState, REMOTE, SESSION, SUSPEND};
use std::sync::atomic::Ordering;
use tauri::Manager;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};

type SubclassProc = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM, usize, usize) -> LRESULT;
#[link(name = "comctl32")]
unsafe extern "system" {
    fn SetWindowSubclass(hwnd: HWND, callback: Option<SubclassProc>, id: usize, data: usize)
        -> i32;
    fn RemoveWindowSubclass(hwnd: HWND, callback: Option<SubclassProc>, id: usize) -> i32;
    fn DefSubclassProc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT;
}
#[link(name = "wtsapi32")]
unsafe extern "system" {
    fn WTSRegisterSessionNotification(hwnd: HWND, flags: u32) -> i32;
    fn WTSUnRegisterSessionNotification(hwnd: HWND) -> i32;
}

const SUBCLASS_ID: usize = 0x53504c4b;
const WM_NCDESTROY: u32 = 0x0082;
struct Hook {
    app: tauri::AppHandle,
    registered: bool,
}

pub(super) fn install(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let hook = Box::new(Hook {
        app: app.clone(),
        registered: false,
    });
    let raw = Box::into_raw(hook);
    // SAFETY: setup runs on the HWND's owning main thread. The installed
    // subclass owns this box until WM_NCDESTROY; failure returns ownership here.
    unsafe {
        if SetWindowSubclass(hwnd.0, Some(window_proc), SUBCLASS_ID, raw as usize) == 0 {
            drop(Box::from_raw(raw));
            return;
        }
        let registered = WTSRegisterSessionNotification(hwnd.0, 0) != 0; // this session only
        (*raw).registered = registered;
        app.state::<SystemLockState>().supported.store(
            SUSPEND | if registered { SESSION | REMOTE } else { 0 },
            Ordering::Release,
        );
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    data: usize,
) -> LRESULT {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
        process_message(hwnd, message, wparam, lparam, data)
    }))
    .unwrap_or_else(|_| unsafe { DefSubclassProc(hwnd, message, wparam, lparam) })
}

unsafe fn process_message(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    data: usize,
) -> LRESULT {
    if data == 0 {
        return unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
    }
    // SAFETY: data is the one installed Hook box. No foreign message payload
    // or pointer is read; only message id and scalar wparam classify the event.
    let hook = unsafe { &*(data as *const Hook) };
    if message == WM_NCDESTROY {
        hook.app
            .state::<SystemLockState>()
            .supported
            .store(0, Ordering::Release);
        if let Ok(mut pending) = hook.app.state::<SystemLockState>().ticket.lock() {
            pending.take();
        }
        unsafe {
            if hook.registered {
                let _ = WTSUnRegisterSessionNotification(hwnd);
            }
            let _ = RemoveWindowSubclass(hwnd, Some(window_proc), SUBCLASS_ID);
            let result = DefSubclassProc(hwnd, message, wparam, lparam);
            drop(Box::from_raw(data as *mut Hook));
            return result;
        }
    }
    notify(&hook.app, message_reason(message, wparam));
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}
