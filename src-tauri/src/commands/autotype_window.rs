//! Main-only metadata for bounded Auto-Type focus-lock exemptions.
use crate::platform::autotype::window;

fn main_only(main: &tauri::WebviewWindow) -> Result<(), String> {
    if main.label() == "main" {
        Ok(())
    } else {
        Err("AUTOTYPE_WINDOW_UNAVAILABLE".into())
    }
}

#[tauri::command]
pub(crate) fn autotype_window_supported(main: tauri::WebviewWindow) -> Result<bool, String> {
    main_only(&main)?;
    Ok(window::supported())
}

#[tauri::command]
pub(crate) fn autotype_layout_supported(main: tauri::WebviewWindow) -> Result<bool, String> {
    main_only(&main)?;
    Ok(crate::platform::autotype::layout::supported())
}

#[tauri::command]
pub(crate) fn autotype_focus_lease(
    main: tauri::WebviewWindow,
    app: tauri::AppHandle,
    session_id: String,
) -> Result<Option<window::FocusLease>, String> {
    main_only(&main)?;
    Ok(window::focus_lease(&app, &session_id))
}
