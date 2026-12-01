//! Bounded, best-effort handoff to the next eligible window in Windows Z-order.
//! No window titles, clipboard contents or vault data are retained.

#[cfg(any(target_os = "windows", test))]
const MAX_WINDOWS: usize = 512;

#[cfg(any(target_os = "windows", test))]
#[derive(Clone, Copy, PartialEq, Eq)]
struct WindowInfo {
    process_id: u32,
    visible: bool,
    enabled: bool,
    titled: bool,
    minimized: bool,
    excluded_style: bool,
    shell: bool,
}

#[cfg(any(target_os = "windows", test))]
impl WindowInfo {
    fn eligible(self, own_process: u32) -> bool {
        self.process_id != 0
            && self.process_id != own_process
            && self.visible
            && self.enabled
            && self.titled
            && !self.minimized
            && !self.excluded_style
            && !self.shell
    }
}

#[cfg(any(target_os = "windows", test))]
trait WindowApi {
    fn foreground(&self) -> usize;
    fn next(&self, window: usize) -> usize;
    fn info(&self, window: usize) -> Option<WindowInfo>;
    fn activate(&self, window: usize) -> bool;
}

#[cfg(any(target_os = "windows", test))]
fn handoff(api: &impl WindowApi, origin: usize, own_process: u32) -> bool {
    handoff_if(api, origin, own_process, || true)
}

#[cfg(any(target_os = "windows", test))]
fn handoff_if(
    api: &impl WindowApi,
    origin: usize,
    own_process: u32,
    current: impl Fn() -> bool,
) -> bool {
    if origin == 0
        || api.foreground() != origin
        || api.info(origin).is_none_or(|i| i.process_id != own_process)
    {
        return false;
    }
    let mut seen = std::collections::HashSet::from([origin]);
    let mut previous = origin;
    for _ in 0..MAX_WINDOWS {
        let candidate = api.next(previous);
        if candidate == 0 || !seen.insert(candidate) {
            return false;
        }
        previous = candidate;
        let Some(info) = api.info(candidate).filter(|i| i.eligible(own_process)) else {
            continue;
        };
        // The window may disappear, change ownership or lose eligibility during
        // enumeration. Refuse a stale candidate rather than forcing activation.
        if api.info(candidate) != Some(info) || api.foreground() != origin || !current() {
            return false;
        }
        return api.activate(candidate);
    }
    false
}

/// True means Windows accepted the activation request, not a guarantee about
/// the destination's later focus behavior. No target/refused activation is false.
pub(crate) fn drop_main_to_back(window: &tauri::WebviewWindow) -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
        let hwnd = window.hwnd().map_err(|_| "WINDOW_ACTION_UNAVAILABLE")?;
        Ok(handoff(
            &native::Windows,
            hwnd.0 as usize,
            std::process::id(),
        ))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
        Err("WINDOW_ACTION_UNAVAILABLE".into())
    }
}

pub(crate) fn drop_main_to_back_if(
    window: &tauri::WebviewWindow,
    current: impl Fn() -> bool,
) -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
        let hwnd = window.hwnd().map_err(|_| "WINDOW_ACTION_UNAVAILABLE")?;
        Ok(handoff_if(
            &native::Windows,
            hwnd.0 as usize,
            std::process::id(),
            current,
        ))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (window, current);
        Err("WINDOW_ACTION_UNAVAILABLE".into())
    }
}

/// Auto-Type binds a selected window before activation; unlike the cosmetic
/// drop action, it requires the exact destination to remain current afterwards.
#[cfg(target_os = "windows")]
pub(super) fn handoff_target_if(
    main: &tauri::WebviewWindow,
    current: impl Fn() -> bool,
    mut bind: impl FnMut(&super::EntryMenuFocus) -> bool,
) -> Result<Option<super::EntryMenuFocus>, String> {
    let origin = main.hwnd().map_err(|_| "WINDOW_ACTION_UNAVAILABLE")?.0 as usize;
    let api = native::Windows;
    let own_process = std::process::id();
    if origin == 0
        || api.foreground() != origin
        || !current()
        || api
            .info(origin)
            .is_none_or(|info| info.process_id != own_process)
    {
        return Ok(None);
    }
    let mut seen = std::collections::HashSet::from([origin]);
    let mut previous = origin;
    for _ in 0..MAX_WINDOWS {
        let candidate = api.next(previous);
        if candidate == 0 || !seen.insert(candidate) {
            return Ok(None);
        }
        previous = candidate;
        let Some(info) = api
            .info(candidate)
            .filter(|info| info.eligible(own_process))
        else {
            continue;
        };
        let Some(focus) = super::EntryMenuFocus::capture_window(candidate) else {
            return Ok(None);
        };
        if api.info(candidate) != Some(info)
            || !focus.valid()
            || api.foreground() != origin
            || !current()
            || !bind(&focus)
        {
            return Ok(None);
        }
        // Binding may publish a native focus lease. Recheck the original main
        // and exact candidate after that callback, before the only OS request.
        if api.info(candidate) != Some(info)
            || !focus.valid()
            || api.foreground() != origin
            || !current()
            || !api.activate(candidate)
            || !focus.is_current()
            || !current()
        {
            return Ok(None);
        }
        return Ok(Some(focus));
    }
    Ok(None)
}

#[cfg(target_os = "windows")]
mod native {
    use super::{WindowApi, WindowInfo};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetShellWindow, GetWindow, GetWindowLongW,
        GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible,
        SetForegroundWindow, GWL_EXSTYLE, GWL_STYLE, GW_HWNDNEXT, WS_DISABLED, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW,
    };

    pub(super) struct Windows;

    impl WindowApi for Windows {
        fn foreground(&self) -> usize {
            // SAFETY: Win32 query; the returned handle is never dereferenced.
            unsafe { GetForegroundWindow() as usize }
        }

        fn next(&self, window: usize) -> usize {
            // SAFETY: Win32 validates the opaque handle. The caller bounds the
            // traversal and detects cycles if Z-order changes concurrently.
            unsafe { GetWindow(window as _, GW_HWNDNEXT) as usize }
        }

        fn info(&self, window: usize) -> Option<WindowInfo> {
            let hwnd = window as _;
            // SAFETY: Queries validate the opaque HWND. Class-name output is
            // bounded by our live buffer; no window title is read.
            unsafe {
                if IsWindow(hwnd) == 0 {
                    return None;
                }
                let mut process_id = 0;
                if GetWindowThreadProcessId(hwnd, &mut process_id) == 0 {
                    return None;
                }
                let mut class_name = [0u16; 256];
                let len = GetClassNameW(hwnd, class_name.as_mut_ptr(), class_name.len() as i32);
                if len <= 0 {
                    return None;
                }
                let class = String::from_utf16_lossy(&class_name[..len as usize]);
                let shell = hwnd == GetShellWindow()
                    || [
                        "Shell_TrayWnd",
                        "Shell_SecondaryTrayWnd",
                        "Progman",
                        "WorkerW",
                    ]
                    .iter()
                    .any(|name| class.eq_ignore_ascii_case(name));
                Some(WindowInfo {
                    process_id,
                    visible: IsWindowVisible(hwnd) != 0,
                    enabled: GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_DISABLED == 0,
                    titled: GetWindowTextLengthW(hwnd) > 0,
                    minimized: IsIconic(hwnd) != 0,
                    excluded_style: GetWindowLongW(hwnd, GWL_EXSTYLE) as u32
                        & (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW)
                        != 0,
                    shell,
                })
            }
        }

        fn activate(&self, window: usize) -> bool {
            // SAFETY: A current eligible HWND was revalidated immediately before
            // this request. Windows may refuse it; never force/retry focus.
            unsafe { SetForegroundWindow(window as _) != 0 }
        }
    }
}

#[cfg(test)]
mod tests;
