//! Compatibility entry points for the single saved tray-policy runtime.
//! Configuration keeps its original nonsecret TrayPreferences getter.

pub(crate) fn supported(app: &tauri::AppHandle) -> bool {
    cfg!(target_os = "windows") && app.tray_by_id(crate::TRAY_ID).is_some()
}
pub(crate) fn activates(app: &tauri::AppHandle, event: &tauri::tray::TrayIconEvent) -> bool {
    crate::tray_settings::default_action(app, event)
}
pub(crate) fn start(app: &tauri::AppHandle) {
    crate::tray_settings::install(app);
}
pub(crate) fn sync(app: &tauri::AppHandle) {
    crate::tray_settings::request_sync(app);
}
pub(crate) fn prepare_hide(app: &tauri::AppHandle) -> Result<(), String> {
    crate::tray_settings::prepare_hide(app)
}
pub(crate) fn finish_hide(app: &tauri::AppHandle) {
    crate::tray_settings::finish_hide(app);
}
