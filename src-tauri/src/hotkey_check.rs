//! KeePass HotKeyManager.CheckCtrlAltA, with a non-mutating Windows probe.

use crate::config::ConfigStore;
use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HotkeyWarning {
    pub layout_id: String,
    pub character: String,
    pub shortcut: String,
}

fn is_ctrl_alt_a(value: &str) -> bool {
    value.parse::<Shortcut>().is_ok_and(|shortcut| {
        shortcut.key == Code::KeyA && shortcut.mods == (Modifiers::CONTROL | Modifiers::ALT)
    })
}

#[cfg(any(target_os = "windows", test))]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn non_mutating_probe_supported(major: u32, minor: u32, build: u32) -> bool {
    major > 10 || (major == 10 && (minor > 0 || build >= 14_393))
}

#[cfg(any(target_os = "windows", test))]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn conflict_character(units: &[u16]) -> Option<String> {
    let text = String::from_utf16(units).ok()?;
    if text.is_empty() || text.ends_with(['a', 'A']) {
        return None;
    }
    // A keyboard mapping is display data, never markup. Keep control/bidi
    // characters out of the warning, as official KeePass does for controls.
    if text.chars().any(|ch| ch.is_control() || matches!(ch, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')) {
        Some("?".to_owned())
    } else {
        Some(text)
    }
}

#[tauri::command]
pub(crate) fn check_auto_type_hotkey(
    window: tauri::WebviewWindow,
    store: tauri::State<'_, ConfigStore>,
) -> Result<Option<HotkeyWarning>, String> {
    if window.label() != "main" {
        return Err("HOTKEY_CHECK_MAIN_ONLY".to_owned());
    }
    let (enabled, shortcut) = store.hotkey_warning_settings()?;
    if !enabled
        || !is_ctrl_alt_a(&shortcut)
        || !window.is_visible().unwrap_or(false)
        || !window.is_focused().unwrap_or(false)
    {
        return Ok(None);
    }
    #[cfg(target_os = "windows")]
    {
        Ok(probe(&window).map(|(layout_id, character)| HotkeyWarning {
            layout_id,
            character,
            shortcut,
        }))
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(None)
    }
}

#[cfg(target_os = "windows")]
fn probe(window: &tauri::WebviewWindow) -> Option<(String, String)> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyboardLayout, MapVirtualKeyExW, ToUnicodeEx, MAPVK_VK_TO_VSC, VK_CONTROL, VK_MENU,
        VK_NUMLOCK, VK_RMENU,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };

    #[repr(C)]
    struct OsVersion {
        size: u32,
        major: u32,
        minor: u32,
        build: u32,
        platform: u32,
        service_pack: [u16; 128],
    }
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(version: *mut OsVersion) -> i32;
    }
    let mut version = OsVersion {
        size: std::mem::size_of::<OsVersion>() as u32,
        major: 0,
        minor: 0,
        build: 0,
        platform: 0,
        service_pack: [0; 128],
    };
    // SAFETY: correctly sized writable RTL_OSVERSIONINFOW; no key state or
    // user data is read. RtlGetVersion avoids manifest-dependent version lies.
    if unsafe { RtlGetVersion(&mut version) } < 0
        || !non_mutating_probe_supported(version.major, version.minor, version.build)
    {
        return None;
    }
    let hwnd = window.hwnd().ok()?.0 as windows_sys::Win32::Foundation::HWND;
    // SAFETY: the live main HWND supplies its own UI thread's layout; querying
    // foreground/layout never reads actual key-down state or injects input.
    let (thread, layout) = unsafe {
        if GetForegroundWindow() != hwnd {
            return None;
        }
        let thread = GetWindowThreadProcessId(hwnd, std::ptr::null_mut());
        if thread == 0 {
            return None;
        }
        (thread, GetKeyboardLayout(thread))
    };
    if layout.is_null() || ((layout as usize & 0xffff) & 0x3ff) != 0x15 {
        return None;
    }
    let mut state = [0u8; 256];
    state[VK_CONTROL as usize] = 0x80;
    state[VK_MENU as usize] = 0x80;
    state[VK_RMENU as usize] = 0x80;
    state[VK_NUMLOCK as usize] = 1;
    let mut output = [0u16; 8];
    // SAFETY: fixed arrays have the exact API bounds. Flag 4 is used only on
    // Windows 10 1607+ where it guarantees no dead-key/keyboard-state mutation.
    let count = unsafe {
        let scan = MapVirtualKeyExW(u32::from(b'A'), MAPVK_VK_TO_VSC, layout);
        if scan == 0 {
            return None;
        }
        ToUnicodeEx(
            u32::from(b'A'),
            scan,
            state.as_ptr(),
            output.as_mut_ptr(),
            output.len() as i32,
            4,
            layout,
        )
    };
    let len = count.unsigned_abs() as usize;
    if len == 0 || len > output.len() {
        return None;
    }
    // A layout/focus change while probing invalidates the display result.
    if unsafe { GetForegroundWindow() != hwnd || GetKeyboardLayout(thread) != layout } {
        return None;
    }
    conflict_character(&output[..len])
        .map(|character| (format!("{:x}", layout as usize), character))
}
