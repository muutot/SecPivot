//! KeePass AceTrayIcon preferences. UI handles remain on the main thread;
//! background observation reads only visibility and three nonsecret flags.

use tauri::Manager;

#[cfg(target_os = "windows")]
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};

#[cfg(target_os = "windows")]
#[derive(Default, Clone, Copy)]
struct Applied {
    gray: Option<bool>,
    visible: Option<bool>,
}

#[cfg(target_os = "windows")]
struct TrayPreferencesRuntime {
    color: tauri::image::Image<'static>,
    gray: tauri::image::Image<'static>,
    applied: Mutex<Applied>,
    refresh_pending: AtomicBool,
    hide_pending: AtomicBool,
}

pub(crate) fn supported(app: &tauri::AppHandle) -> bool {
    cfg!(target_os = "windows") && app.tray_by_id(crate::TRAY_ID).is_some()
}

/// Windows emits both click kinds; consume exactly the configured kind.
pub(crate) fn activates(app: &tauri::AppHandle, event: &tauri::tray::TrayIconEvent) -> bool {
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconEvent};
    #[cfg(target_os = "windows")]
    {
        let Some(store) = app.try_state::<crate::config::ConfigStore>() else {
            return false;
        };
        let Ok(preferences) = store.tray_preferences() else {
            return false;
        };
        match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } => preferences.single_click_default,
            TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } => !preferences.single_click_default,
            _ => false,
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = app;
        matches!(
            event,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
        )
    }
}

#[cfg(target_os = "windows")]
fn gray_icon(icon: &tauri::image::Image<'_>) -> tauri::image::Image<'static> {
    let mut rgba = icon.rgba().to_vec();
    for pixel in rgba.chunks_exact_mut(4) {
        let gray = ((299 * u32::from(pixel[0])
            + 587 * u32::from(pixel[1])
            + 114 * u32::from(pixel[2])
            + 500)
            / 1000) as u8;
        pixel[..3].fill(gray);
    }
    tauri::image::Image::new_owned(rgba, icon.width(), icon.height())
}

pub(crate) fn start(app: &tauri::AppHandle) {
    #[cfg(target_os = "windows")]
    {
        if !supported(app) {
            return;
        }
        let Some(icon) = app.default_window_icon() else {
            return;
        };
        app.manage(TrayPreferencesRuntime {
            color: tauri::image::Image::new_owned(
                icon.rgba().to_vec(),
                icon.width(),
                icon.height(),
            ),
            gray: gray_icon(icon),
            applied: Mutex::new(Applied::default()),
            refresh_pending: AtomicBool::new(false),
            hide_pending: AtomicBool::new(false),
        });
        sync(app);
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_millis(500));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                interval.tick().await;
                // Tauri has no visibility event. Observe hidden/show paths from
                // window controls, single-instance and external commands too.
                sync(&app);
            }
        });
    }
    #[cfg(not(target_os = "windows"))]
    let _ = app;
}

/// At most one outstanding main-thread callback even during a modal dialog.
pub(crate) fn sync(app: &tauri::AppHandle) {
    #[cfg(target_os = "windows")]
    {
        let Some(runtime) = app.try_state::<TrayPreferencesRuntime>() else {
            return;
        };
        if runtime.refresh_pending.swap(true, Ordering::AcqRel) {
            return;
        }
        let current = app.clone();
        if app
            .run_on_main_thread(move || {
                sync_now(&current);
                if let Some(runtime) = current.try_state::<TrayPreferencesRuntime>() {
                    runtime.refresh_pending.store(false, Ordering::Release);
                }
            })
            .is_err()
        {
            runtime.refresh_pending.store(false, Ordering::Release);
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = app;
}

#[cfg(target_os = "windows")]
fn sync_now(app: &tauri::AppHandle) {
    let Some(runtime) = app.try_state::<TrayPreferencesRuntime>() else {
        return;
    };
    let Some(store) = app.try_state::<crate::config::ConfigStore>() else {
        return;
    };
    let Ok(preferences) = store.tray_preferences() else {
        return;
    };
    let Some(tray) = app.tray_by_id(crate::TRAY_ID) else {
        return;
    };
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let Ok(window_visible) = window.is_visible() else {
        return;
    };
    let visible = !preferences.show_only_if_trayed
        || !window_visible
        || runtime.hide_pending.load(Ordering::Acquire);
    let Ok(previous) = runtime.applied.lock().map(|state| *state) else {
        return;
    };
    // Do not hold a mutex across a Tauri dispatch.
    if previous.gray != Some(preferences.gray_icon) {
        let icon = if preferences.gray_icon {
            &runtime.gray
        } else {
            &runtime.color
        };
        if tray.set_icon(Some(icon.clone())).is_ok() {
            if let Ok(mut state) = runtime.applied.lock() {
                state.gray = Some(preferences.gray_icon);
            }
        }
    }
    if previous.visible != Some(visible) && tray.set_visible(visible).is_ok() {
        if let Ok(mut state) = runtime.applied.lock() {
            state.visible = Some(visible);
        }
    }
}

/// Reserve a visible recovery/quit entry before hiding the main window.
/// Every caller must call finish_hide after either success or refusal.
pub(crate) fn prepare_hide(app: &tauri::AppHandle) -> Result<(), String> {
    let tray = app
        .tray_by_id(crate::TRAY_ID)
        .ok_or("WINDOW_ACTION_UNAVAILABLE")?;
    #[cfg(target_os = "windows")]
    {
        if let Some(runtime) = app.try_state::<TrayPreferencesRuntime>() {
            runtime.hide_pending.store(true, Ordering::Release);
        }
        if tray.set_visible(true).is_err() {
            finish_hide(app);
            return Err("WINDOW_ACTION_UNAVAILABLE".into());
        }
        if let Some(runtime) = app.try_state::<TrayPreferencesRuntime>() {
            if let Ok(mut state) = runtime.applied.lock() {
                state.visible = Some(true);
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = tray;
    Ok(())
}

pub(crate) fn finish_hide(app: &tauri::AppHandle) {
    #[cfg(target_os = "windows")]
    if let Some(runtime) = app.try_state::<TrayPreferencesRuntime>() {
        runtime.hide_pending.store(false, Ordering::Release);
    }
    sync(app);
}
