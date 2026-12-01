//! Read-only screen-reader detection. Explicit optimization remains available
//! on every platform; this command never changes system accessibility settings.

#[tauri::command]
pub(crate) fn screen_reader_active(window: tauri::WebviewWindow) -> Result<Option<bool>, String> {
    if window.label() != "main" {
        return Err("Screen-reader detection is available only in the main window".into());
    }
    Ok(detected_screen_reader())
}

fn detected_screen_reader() -> Option<bool> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SystemParametersInfoW, SPI_GETSCREENREADER,
        };
        let mut active = 0_i32;
        // SPI_GETSCREENREADER writes one BOOL. Flags zero is a read, without
        // configuration persistence or broadcasting a setting change.
        let success = unsafe {
            SystemParametersInfoW(SPI_GETSCREENREADER, 0, (&mut active as *mut i32).cast(), 0)
        };
        (success != 0).then_some(active != 0)
    }
    #[cfg(not(windows))]
    {
        None
    }
}
