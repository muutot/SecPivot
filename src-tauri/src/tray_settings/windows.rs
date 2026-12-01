//! Independent main-thread visibility hook; no field data or input capture.

use super::{request_sync, TrayState};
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
const SUBCLASS_ID: usize = 0x53505452;
const WM_SHOWWINDOW: u32 = 0x0018;
const WM_NCDESTROY: u32 = 0x0082;
struct Hook {
    app: tauri::AppHandle,
}

pub(super) fn install(app: &tauri::AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let Ok(hwnd) = window.hwnd() else {
        return;
    };
    let raw = Box::into_raw(Box::new(Hook { app: app.clone() }));
    // SAFETY: setup owns the HWND thread. The subclass retains this box until
    // WM_NCDESTROY, or failed registration immediately returns ownership.
    unsafe {
        if SetWindowSubclass(hwnd.0, Some(window_proc), SUBCLASS_ID, raw as usize) == 0 {
            drop(Box::from_raw(raw));
        } else {
            app.state::<TrayState>()
                .visibility_supported
                .store(true, Ordering::Release);
        }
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
    // SAFETY: data is our installed Hook box; no foreign pointer is dereferenced.
    let hook = unsafe { &*(data as *const Hook) };
    if message == WM_NCDESTROY {
        hook.app
            .state::<TrayState>()
            .visibility_supported
            .store(false, Ordering::Release);
        unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(window_proc), SUBCLASS_ID);
            let result = DefSubclassProc(hwnd, message, wparam, lparam);
            drop(Box::from_raw(data as *mut Hook));
            return result;
        }
    }
    let app = (message == WM_SHOWWINDOW).then(|| hook.app.clone());
    let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
    // Original processing can reenter destruction. Retain only the AppHandle,
    // never access the borrowed Hook box after calling the original procedure.
    if let Some(app) = app {
        request_sync(&app);
    }
    result
}
