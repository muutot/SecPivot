//! Capture the TCATO receiver before queuing a worker; never retarget later.
pub(crate) struct TcatoDestination {
    #[cfg(target_os = "windows")]
    handle: usize,
    #[cfg(target_os = "windows")]
    foreground: usize,
    #[cfg(target_os = "windows")]
    process: u32,
    #[cfg(target_os = "windows")]
    thread: u32,
}

pub(crate) fn capture_tcato_destination() -> Result<TcatoDestination, String> {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, GetWindow, GetWindowThreadProcessId, IsWindowVisible, GW_HWNDNEXT,
        };
        // SAFETY: bounded Win32 queries; no handle is dereferenced.
        unsafe {
            let foreground = GetForegroundWindow();
            if foreground.is_null() {
                return Err("AUTOTYPE_DESTINATION_UNAVAILABLE".into());
            }
            let mut handle = foreground;
            if super::foreground_is_tcato(handle) {
                let mut next = GetWindow(handle, GW_HWNDNEXT);
                let mut attempts = 0;
                while !next.is_null() && attempts < 32 {
                    if IsWindowVisible(next) != 0 && !super::foreground_is_tcato(next) {
                        handle = next;
                        break;
                    }
                    next = GetWindow(next, GW_HWNDNEXT);
                    attempts += 1;
                }
            }
            let mut process = 0;
            let thread = GetWindowThreadProcessId(handle, &mut process);
            if thread == 0 || process == 0 || process == std::process::id() {
                return Err("AUTOTYPE_DESTINATION_UNAVAILABLE".into());
            }
            let destination = TcatoDestination {
                handle: handle as usize,
                foreground: foreground as usize,
                process,
                thread,
            };
            if !destination.is_current() {
                return Err("AUTOTYPE_DESTINATION_UNAVAILABLE".into());
            }
            Ok(destination)
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(TcatoDestination {})
    }
}

impl TcatoDestination {
    #[cfg(target_os = "windows")]
    pub(crate) fn handle(&self) -> usize {
        self.handle
    }

    pub(crate) fn is_current(&self) -> bool {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                GetForegroundWindow, GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible,
            };
            // SAFETY: revalidate opaque HWND/PID/thread and the original focus.
            unsafe {
                let handle = self.handle as _;
                let foreground = GetForegroundWindow() as usize;
                let allowed = foreground == self.handle
                    || (foreground == self.foreground
                        && super::foreground_is_tcato(self.foreground as _));
                let mut process = 0;
                allowed
                    && IsWindow(handle) != 0
                    && IsWindowVisible(handle) != 0
                    && IsWindowEnabled(handle) != 0
                    && IsIconic(handle) == 0
                    && GetWindowThreadProcessId(handle, &mut process) == self.thread
                    && process == self.process
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            true
        }
    }
}
