//! Native newer-version confirmation with no credentials in dialog state.
//! The async caller owns credentials until confirmation has completed.

use crate::{
    config::ConfigStore,
    vault::{self, VaultSession, VaultSessions},
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, OnceLock,
};
use tauri::Manager;

#[derive(Clone)]
pub(crate) struct OpenOrigin {
    current: Arc<AtomicBool>,
    ended: Arc<vault::SessionEndSignal>,
}

/// Only this owner invalidates an abandoned command. Worker clones are views.
pub(crate) struct OpenGuard(OpenOrigin);

impl OpenGuard {
    pub(crate) fn capture(
        vaults: &VaultSessions,
        active: &Mutex<VaultSession>,
    ) -> Result<Self, String> {
        let _active = active.lock().map_err(|_| vault::open_file::CANCELLED)?;
        if vaults.is_closing() {
            return Err(vault::open_file::CANCELLED.into());
        }
        let current = Arc::new(AtomicBool::new(true));
        let observe = current.clone();
        let ended = vaults.watch_active_end(move || {
            observe.store(false, Ordering::Release);
        });
        Ok(Self(OpenOrigin { current, ended }))
    }

    pub(crate) fn origin(&self) -> OpenOrigin {
        self.0.clone()
    }
}

impl Drop for OpenGuard {
    fn drop(&mut self) {
        self.0.current.store(false, Ordering::Release);
    }
}

impl OpenOrigin {
    /// Called again under the active lock immediately before adoption.
    pub(crate) fn ensure_current(&self, vaults: &VaultSessions) -> Result<(), String> {
        if self.current.load(Ordering::Acquire) && self.ended.is_pending() && !vaults.is_closing() {
            Ok(())
        } else {
            Err(vault::open_file::CANCELLED.into())
        }
    }
}

static DIALOG_SLOT: OnceLock<Arc<tokio::sync::Semaphore>> = OnceLock::new();
fn reserve_dialog() -> Result<tokio::sync::OwnedSemaphorePermit, String> {
    DIALOG_SLOT
        .get_or_init(|| Arc::new(tokio::sync::Semaphore::new(1)))
        .clone()
        .try_acquire_owned()
        .map_err(|_| vault::open_file::CANCELLED.to_owned())
}

pub(crate) async fn authorize(
    app: &tauri::AppHandle,
    config: &ConfigStore,
    vaults: &VaultSessions,
    origin: &OpenOrigin,
    file: vault::open_file::CapturedOpenFile,
) -> Result<vault::open_file::AuthorizedOpenFile, String> {
    origin.ensure_current(vaults)?;
    let Some(version) = file.newer_version() else {
        return file.authorize(false);
    };
    let settings = config.get()?;
    if !settings.general.show_db_open_unk_ver_dialog {
        return file.authorize(true);
    }
    let english = settings.general.language == "en";
    drop(settings);
    let text = if english {
        format!("This database uses KDBX {}.{}, which is newer than the supported KDBX 4.1 format. Unknown features may not be read correctly. This version cannot currently be saved by SecPivot. Continue opening?", version.major, version.minor)
    } else {
        format!("此数据库使用 KDBX {}.{}，高于当前支持的 KDBX 4.1。未知特性可能无法正确读取，SecPivot 当前也无法保存此版本。是否继续打开？", version.major, version.minor)
    };
    // The callback/worker owns the activity through the actual modal lifetime;
    // cancelling this future drops its encrypted input and caller credentials.
    let approved = prompt(app.clone(), text, origin.clone()).await?;
    origin.ensure_current(vaults)?;
    file.authorize(approved)
}

#[cfg(target_os = "windows")]
async fn prompt(app: tauri::AppHandle, text: String, origin: OpenOrigin) -> Result<bool, String> {
    let slot = reserve_dialog()?;
    let activity = super::vault_close::DialogActivity::new(app.clone());
    tauri::async_runtime::spawn_blocking(move || {
        let _slot = slot;
        let _activity = activity;
        if origin
            .ensure_current(&app.state::<VaultSessions>())
            .is_err()
        {
            return false;
        }
        let Some(window) = app.get_webview_window("main") else {
            return false;
        };
        let Ok(parent) = window.hwnd() else {
            return false;
        };
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        let body: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
        let title: Vec<u16> = "SecPivot".encode_utf16().chain(Some(0)).collect();
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            MessageBoxW, IDYES, MB_DEFBUTTON2, MB_ICONWARNING, MB_YESNO,
        };
        // The plugin does not expose a default button. Use the Windows API to
        // require default-No, just like the official KeePass prompt.
        unsafe {
            MessageBoxW(
                parent.0 as _,
                body.as_ptr(),
                title.as_ptr(),
                MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
            ) == IDYES
        }
    })
    .await
    .map_err(|_| vault::open_file::CANCELLED.to_owned())
}

#[cfg(not(target_os = "windows"))]
async fn prompt(app: tauri::AppHandle, text: String, origin: OpenOrigin) -> Result<bool, String> {
    use tauri_plugin_dialog::{
        DialogExt, MessageDialogButtons, MessageDialogKind, MessageDialogResult,
    };
    let slot = reserve_dialog()?;
    origin.ensure_current(&app.state::<VaultSessions>())?;
    let activity = super::vault_close::DialogActivity::new(app.clone());
    let english = app.state::<ConfigStore>().get()?.general.language == "en";
    let (decline, open, cancel) = if english {
        ("Do not open", "Open", "Cancel")
    } else {
        ("不打开", "打开", "取消")
    };
    #[allow(unused_mut)]
    let mut dialog = app
        .dialog()
        .message(text)
        .title("SecPivot")
        .kind(MessageDialogKind::Warning)
        // First action declines. Closing/Escape remain genuine cancellation,
        // instead of remapping the platform's Cancel result to approval.
        .buttons(MessageDialogButtons::YesNoCancelCustom(
            decline.into(),
            open.into(),
            cancel.into(),
        ));
    #[cfg(desktop)]
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.parent(&window);
    }
    let (send, receive) = tokio::sync::oneshot::channel();
    dialog.show_with_result(move |result| {
        let _slot = slot;
        let _activity = activity;
        let approved = matches!(result, MessageDialogResult::No)
            || matches!(result, MessageDialogResult::Custom(ref label) if label == open);
        let _ = send.send(approved);
    });
    Ok(receive.await.unwrap_or(false))
}
