//! Short-lived native popup destination. Opaque HWNDs are never dereferenced.

#[derive(Clone)]
pub(crate) struct EntryMenuFocus {
    #[cfg(target_os = "windows")]
    window: usize,
    #[cfg(target_os = "windows")]
    process: u32,
    #[cfg(target_os = "windows")]
    thread: u32,
    pub(crate) title: String,
}

impl EntryMenuFocus {
    pub(crate) fn capture() -> Option<Self> {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
            // SAFETY: Query only; the opaque HWND is never dereferenced.
            let window = unsafe { GetForegroundWindow() as usize };
            let focus = Self::capture_window(window)?;
            focus.is_current().then_some(focus)
        }
        #[cfg(not(target_os = "windows"))]
        {
            None
        }
    }

    /// Capture the enumerated destination before activation, retaining its
    /// exact HWND/process/thread/title identity across the handoff.
    #[cfg(target_os = "windows")]
    pub(super) fn capture_window(window: usize) -> Option<Self> {
        use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
        let mut process = 0;
        // SAFETY: Read-only identity query and live output.
        let thread = unsafe { GetWindowThreadProcessId(window as _, &mut process) };
        if window == 0 || thread == 0 || process == 0 || process == std::process::id() {
            return None;
        }
        let focus = Self {
            window,
            process,
            thread,
            title: read_title(window)?,
        };
        focus.valid().then_some(focus)
    }

    /// Install native metadata before activating the exact selected window.
    /// Refusal never retries, re-enumerates or substitutes a new foreground.
    #[cfg(target_os = "windows")]
    pub(crate) fn handoff_from(
        main: &tauri::WebviewWindow,
        current: impl Fn() -> bool,
        bind: impl FnMut(&Self) -> bool,
    ) -> Result<Option<Self>, String> {
        super::drop_to_back::handoff_target_if(main, current, bind)
    }

    pub(crate) fn is_current(&self) -> bool {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
            // SAFETY: Read-only opaque-handle query.
            unsafe { GetForegroundWindow() as usize == self.window && self.valid() }
        }
        #[cfg(not(target_os = "windows"))]
        {
            false
        }
    }

    /// The target HKL is metadata from the captured thread, never a request to
    /// alter the target application's input language or process-wide layout.
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub(crate) fn keyboard_layout(&self) -> Option<usize> {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
            if !self.is_current() {
                return None;
            }
            // SAFETY: Query only for the captured, validated thread identity.
            let layout = unsafe { GetKeyboardLayout(self.thread) as usize };
            (layout != 0 && self.is_current()).then_some(layout)
        }
        #[cfg(not(target_os = "windows"))]
        {
            None
        }
    }

    /// Popup ownership can activate main. Restore only the captured window,
    /// and refuse to steal focus after the user has chosen another application.
    pub(crate) fn restore(&self, main: &tauri::WebviewWindow) -> bool {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                GetForegroundWindow, SetForegroundWindow,
            };
            let Ok(owner) = main.hwnd() else {
                return false;
            };
            // SAFETY: Destination and foreground identity are rechecked before
            // the bounded OS request. Windows refusal never triggers a retry.
            unsafe {
                let foreground = GetForegroundWindow() as usize;
                if !self.valid() || (foreground != self.window && foreground != owner.0 as usize) {
                    return false;
                }
                if foreground != self.window && SetForegroundWindow(self.window as _) == 0 {
                    return false;
                }
            }
            self.is_current()
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = main;
            false
        }
    }

    #[cfg(target_os = "windows")]
    pub(super) fn valid(&self) -> bool {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible,
        };
        // SAFETY: Queries validate the captured opaque HWND and live outputs.
        unsafe {
            let hwnd = self.window as _;
            let mut process = 0;
            IsWindow(hwnd) != 0
                && IsWindowVisible(hwnd) != 0
                && IsWindowEnabled(hwnd) != 0
                && IsIconic(hwnd) == 0
                && GetWindowThreadProcessId(hwnd, &mut process) == self.thread
                && process == self.process
                && read_title(self.window).as_deref() == Some(self.title.as_str())
        }
    }
}

/// Native popup focus is scoped to its main owner or the captured destination.
/// Choosing any third-party window revokes the focus-lock exemption.
pub(crate) fn entry_menu_popup_foreground_allowed(
    main: &tauri::WebviewWindow,
    focus: Option<&EntryMenuFocus>,
) -> bool {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
        let Ok(owner) = main.hwnd() else {
            return false;
        };
        // SAFETY: Read-only comparison of validated opaque window handles.
        unsafe {
            let foreground = GetForegroundWindow() as usize;
            if let Some(focus) = focus {
                focus.valid() && (foreground == focus.window || foreground == owner.0 as usize)
            } else {
                foreground == owner.0 as usize
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (main, focus);
        false
    }
}

#[cfg(target_os = "windows")]
fn read_title(window: usize) -> Option<String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowTextLengthW, GetWindowTextW};
    // SAFETY: Bounded live UTF-16 buffer, opaque HWND is validated by Win32.
    unsafe {
        let length = GetWindowTextLengthW(window as _);
        if !(1..=4096).contains(&length) {
            return None;
        }
        let mut buffer = vec![0u16; (length + 1) as usize];
        let read = GetWindowTextW(window as _, buffer.as_mut_ptr(), buffer.len() as i32);
        if read != length {
            return None;
        }
        Some(String::from_utf16_lossy(&buffer[..read as usize]))
    }
}
