//! Main-only bounded character selection. Events/query return metadata;
//! source text is available only from the explicit reveal reply.
use crate::platform::autotype::picking::prompt;

fn main_only(window: &tauri::WebviewWindow) -> Result<(), String> {
    if window.label() == "main" {
        Ok(())
    } else {
        Err("AUTOTYPE_CHARACTER_SELECTION_UNAVAILABLE".into())
    }
}

#[tauri::command]
pub(crate) fn char_picker_supported(window: tauri::WebviewWindow) -> Result<bool, String> {
    main_only(&window)?;
    Ok(prompt::supported())
}

#[tauri::command]
pub(crate) fn char_picker_current(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
) -> Result<Option<prompt::Request>, String> {
    main_only(&window)?;
    prompt::current(&app)
}

#[tauri::command]
pub(crate) fn char_picker_focus_lease(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
) -> Result<Option<prompt::FocusLease>, String> {
    main_only(&window)?;
    prompt::focus_lease(&app)
}

#[tauri::command]
pub(crate) fn char_picker_reply(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    id: String,
    indices: Vec<usize>,
    hidden: bool,
    accept: bool,
) -> Result<prompt::Preview, String> {
    main_only(&window)?;
    prompt::reply(&app, &id, indices, hidden, accept)
}

#[tauri::command]
pub(crate) fn char_picker_cancel(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    id: String,
) -> Result<(), String> {
    main_only(&window)?;
    prompt::cancel(&app, &id);
    Ok(())
}
