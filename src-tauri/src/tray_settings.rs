//! Saved, nonsecret tray policy. Native visibility observes the main window.

#[cfg(target_os = "windows")]
mod windows;

use crate::config::ConfigStore;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};
use tauri::{
    image::Image,
    tray::{MouseButton, MouseButtonState, TrayIconEvent},
    Manager,
};

#[derive(Default)]
struct TrayState {
    visibility_supported: AtomicBool,
    queued: AtomicBool,
    dirty: AtomicBool,
    hide_pending: AtomicBool,
    applied: Mutex<(Option<bool>, Option<bool>)>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Capabilities {
    show_only_if_trayed: bool,
    gray_icon: bool,
    single_click_default: bool,
}

#[tauri::command]
pub(crate) fn tray_icon_capabilities(window: tauri::WebviewWindow) -> Capabilities {
    let app = window.app_handle();
    let available = window.label() == "main" && app.tray_by_id(crate::TRAY_ID).is_some();
    Capabilities {
        show_only_if_trayed: available
            && app
                .try_state::<TrayState>()
                .is_some_and(|state| state.visibility_supported.load(Ordering::Acquire)),
        gray_icon: available && app.default_window_icon().is_some(),
        single_click_default: available && cfg!(target_os = "windows"),
    }
}

pub(crate) fn install(app: &tauri::AppHandle) {
    if !app.manage(TrayState::default()) {
        return;
    }
    #[cfg(target_os = "windows")]
    windows::install(app);
    request_sync(app);
}

/// Coalesce bursts and reread saved policy on the UI thread, never in WndProc.
pub(crate) fn request_sync(app: &tauri::AppHandle) {
    let Some(state) = app.try_state::<TrayState>() else {
        return;
    };
    state.dirty.store(true, Ordering::Release);
    if state.queued.swap(true, Ordering::AcqRel) {
        return;
    }
    let request = SyncRequest {
        app: app.clone(),
        retry: false,
    };
    // Tauri executes run_on_main_thread inline on the main thread. Transfer
    // scheduling to Tokio first so WndProc never reads config or calls tray APIs.
    tauri::async_runtime::spawn(async move {
        let action_app = request.app.clone();
        let _ = action_app.run_on_main_thread(move || {
            let mut request = request;
            if let Some(state) = request.app.try_state::<TrayState>() {
                state.dirty.store(false, Ordering::Release);
            }
            apply(&request.app);
            request.retry = true;
        });
    });
}

struct SyncRequest {
    app: tauri::AppHandle,
    retry: bool,
}
impl Drop for SyncRequest {
    fn drop(&mut self) {
        if let Some(state) = self.app.try_state::<TrayState>() {
            state.queued.store(false, Ordering::Release);
            if self.retry && state.dirty.load(Ordering::Acquire) {
                request_sync(&self.app);
            }
        }
    }
}

fn gray_image(icon: &Image<'_>) -> Option<Image<'static>> {
    let bytes = usize::try_from(icon.width())
        .ok()?
        .checked_mul(usize::try_from(icon.height()).ok()?)?
        .checked_mul(4)?;
    if bytes == 0 || bytes > 4 * 1024 * 1024 || icon.rgba().len() != bytes {
        return None;
    }
    let mut rgba = icon.rgba().to_vec();
    for pixel in rgba.chunks_exact_mut(4) {
        let gray = ((u32::from(pixel[0]) * 299
            + u32::from(pixel[1]) * 587
            + u32::from(pixel[2]) * 114
            + 500)
            / 1000) as u8;
        pixel[..3].fill(gray);
    }
    Some(Image::new_owned(rgba, icon.width(), icon.height()))
}

fn apply(app: &tauri::AppHandle) {
    let Some(tray) = app.tray_by_id(crate::TRAY_ID) else {
        return;
    };
    let Some(state) = app.try_state::<TrayState>() else {
        return;
    };
    let Some(config) = app.try_state::<ConfigStore>() else {
        return;
    };
    let Ok(policy) = config.tray_preferences() else {
        let _ = ensure_visible(app);
        return;
    };
    let gray = policy.gray_icon;
    let visible = if policy.show_only_if_trayed
        && state.visibility_supported.load(Ordering::Acquire)
        && !state.hide_pending.load(Ordering::Acquire)
    {
        app.get_webview_window("main")
            .and_then(|window| window.is_visible().ok())
            .map(|visible| !visible)
            .unwrap_or(true)
    } else {
        true
    };
    let Ok(previous) = state.applied.lock().map(|applied| *applied) else {
        return;
    };
    // Tauri may dispatch synchronously. Never keep the cache lock across APIs.
    if previous.0 != Some(gray) {
        if let Some(icon) = app.default_window_icon() {
            let icon = if gray {
                gray_image(icon)
            } else {
                Some(icon.clone())
            };
            if icon.is_some() && tray.set_icon(icon).is_ok() {
                if let Ok(mut applied) = state.applied.lock() {
                    applied.0 = Some(gray);
                }
            }
        }
    }
    if previous.1 != Some(visible) && tray.set_visible(visible).is_ok() {
        if let Ok(mut applied) = state.applied.lock() {
            applied.1 = Some(visible);
        }
    }
}

/// Refuse hiding if the user's return path cannot be displayed first.
pub(crate) fn ensure_visible(app: &tauri::AppHandle) -> Result<(), String> {
    let tray = app
        .tray_by_id(crate::TRAY_ID)
        .ok_or("WINDOW_ACTION_UNAVAILABLE")?;
    tray.set_visible(true)
        .map_err(|_| "WINDOW_ACTION_UNAVAILABLE")?;
    if let Some(state) = app.try_state::<TrayState>() {
        if let Ok(mut applied) = state.applied.lock() {
            applied.1 = Some(true);
        }
    }
    Ok(())
}

/// Keep the return tray reserved until a hide succeeds or is refused.
pub(crate) fn prepare_hide(app: &tauri::AppHandle) -> Result<(), String> {
    if let Some(state) = app.try_state::<TrayState>() {
        state.hide_pending.store(true, Ordering::Release);
    }
    if let Err(error) = ensure_visible(app) {
        finish_hide(app);
        return Err(error);
    }
    Ok(())
}
pub(crate) fn finish_hide(app: &tauri::AppHandle) {
    if let Some(state) = app.try_state::<TrayState>() {
        state.hide_pending.store(false, Ordering::Release);
    }
    request_sync(app);
}

pub(crate) fn default_action(app: &tauri::AppHandle, event: &TrayIconEvent) -> bool {
    if !cfg!(target_os = "windows") {
        // Tauri's double-click event is Windows-only. Keep existing behavior
        // elsewhere and disable this preference there instead of a dead switch.
        return matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
        );
    }
    let Some(store) = app.try_state::<ConfigStore>() else {
        return false;
    };
    let Ok(policy) = store.tray_preferences() else {
        return false;
    };
    let single = policy.single_click_default;
    match event {
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } => single,
        TrayIconEvent::DoubleClick {
            button: MouseButton::Left,
            ..
        } => !single,
        _ => false,
    }
}
