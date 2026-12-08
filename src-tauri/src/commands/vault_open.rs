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

/// Caller-owned cancellation, independent of whether the addressed session
/// is currently active. Worker views never keep the request owner alive.
pub(crate) struct OperationGuard(Arc<AtomicBool>);
impl OperationGuard {
    pub(crate) fn new() -> Self {
        Self(Arc::new(AtomicBool::new(true)))
    }
    pub(crate) fn bind(&self, id: String, source: (uuid::Uuid, u64, [u8; 32])) -> OperationOrigin {
        OperationOrigin {
            current: self.0.clone(),
            id,
            lifetime: source.0,
            revision: source.1,
            hash: source.2,
        }
    }
}
impl Drop for OperationGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
#[derive(Clone)]
pub(crate) struct OperationOrigin {
    current: Arc<AtomicBool>,
    id: String,
    lifetime: uuid::Uuid,
    revision: u64,
    hash: [u8; 32],
}
impl OperationOrigin {
    pub(crate) fn ensure_target(&self, target: &VaultSession) -> Result<(), String> {
        if !self.current.load(Ordering::Acquire)
            || target.source_read_origin()? != (self.lifetime, self.revision, self.hash)
        {
            return Err(vault::open_file::CANCELLED.into());
        }
        Ok(())
    }
    /// A committed upload retains the existing stale-revision/base-hash policy.
    /// Completion may address a still-live dirty origin without discarding edits.
    pub(crate) fn ensure_lifetime(&self, target: &VaultSession) -> Result<(), String> {
        if self.current.load(Ordering::Acquire) && target.has_lifetime(self.lifetime) {
            Ok(())
        } else {
            Err(vault::open_file::CANCELLED.into())
        }
    }
    pub(crate) fn ensure_current(&self, app: &tauri::AppHandle) -> Result<(), String> {
        let vaults = app.state::<VaultSessions>();
        if vaults.is_closing() {
            return Err(vault::open_file::CANCELLED.into());
        }
        let session = app.state::<Mutex<VaultSession>>();
        let mut active = session.lock().map_err(|_| vault::open_file::CANCELLED)?;
        vaults.with_session_mut(&mut active, Some(&self.id), |target| {
            self.ensure_target(target)
        })
    }
}

#[derive(Clone, Copy)]
pub(crate) enum SourcePurpose {
    Read,
    Merge,
    ReloadMerge,
}

pub(crate) async fn authorize(
    app: &tauri::AppHandle,
    config: &ConfigStore,
    vaults: &VaultSessions,
    origin: &OpenOrigin,
    file: vault::open_file::CapturedOpenFile,
) -> Result<vault::open_file::AuthorizedOpenFile, String> {
    authorize_checked(
        app,
        config,
        file,
        origin.current.clone(),
        SourcePurpose::Read,
        || origin.ensure_current(vaults),
    )
    .await
}
pub(crate) async fn authorize_source(
    app: &tauri::AppHandle,
    config: &ConfigStore,
    origin: &OperationOrigin,
    file: vault::open_file::CapturedOpenFile,
    purpose: SourcePurpose,
) -> Result<vault::open_file::AuthorizedOpenFile, String> {
    authorize_checked(app, config, file, origin.current.clone(), purpose, || {
        origin.ensure_current(app)
    })
    .await
}
async fn authorize_checked(
    app: &tauri::AppHandle,
    config: &ConfigStore,
    file: vault::open_file::CapturedOpenFile,
    current: Arc<AtomicBool>,
    purpose: SourcePurpose,
    admitted: impl Fn() -> Result<(), String>,
) -> Result<vault::open_file::AuthorizedOpenFile, String> {
    admitted()?;
    let Some(version) = file.newer_version() else {
        return file.authorize(false);
    };
    let settings = config.get()?;
    if !settings.general.show_db_open_unk_ver_dialog {
        return file.authorize(true);
    }
    let english = settings.general.language == "en";
    drop(settings);
    let detail=match (english,purpose) {
        (true,SourcePurpose::Read)=>"Features this version adds are dropped on load: saving afterwards writes a KDBX 4.1 file without them. Back up the original first. Continue reading this database?",
        (false,SourcePurpose::Read)=>"此版本新增的特性在打开后即被丢弃，之后保存会写出不含这些特性的 KDBX 4.1 文件。请先备份原文件。是否继续读取此数据库？",
        (true,SourcePurpose::Merge)=>"Unknown source features may not be preserved. The merged output uses the current database's destination format, and may replace this newer source file. Continue merging?",
        (false,SourcePurpose::Merge)=>"未知来源特性可能无法保留。合并输出使用当前数据库的目标格式，可能覆盖此较新版本的来源文件。是否继续合并？",
        (true,SourcePurpose::ReloadMerge)=>"Unknown source features may not be preserved. The in-memory merge uses the current database's destination format. A later save may replace this newer source file. Continue merging in memory?",
        (false,SourcePurpose::ReloadMerge)=>"未知来源特性可能无法保留。内存合并使用当前数据库的目标格式，后续保存可能覆盖此较新版本的来源文件。是否继续在内存中合并？",
    };
    let text = if english {
        format!(
            "This database uses KDBX {}.{}, which is newer than the supported KDBX 4.1 format. {}",
            version.major, version.minor, detail
        )
    } else {
        format!(
            "此数据库使用 KDBX {}.{}，高于当前支持的 KDBX 4.1。{}",
            version.major, version.minor, detail
        )
    };
    let approved = prompt(app.clone(), text, current).await?;
    admitted()?;
    if !approved {
        return Err(vault::open_file::DECLINED.into());
    }
    file.authorize(true)
}

/// Shared native dialog for URL commands. Expanded entry values never enter
/// the dialog text, renderer, or metadata. The returned flag is rechecked at launch.
pub(crate) async fn confirm_url_command(
    app: &tauri::AppHandle,
    config: &ConfigStore,
    vaults: &VaultSessions,
    origin: &OpenOrigin,
    program_label: Option<&str>,
) -> Result<bool, String> {
    origin.ensure_current(vaults)?;
    let settings = config.get()?;
    let enabled = settings.general.show_cmd_uri_confirm_dialog;
    let english = settings.general.language == "en";
    drop(settings);
    if enabled {
        let text = if english {
            "This URL override will start an external program. Its arguments may contain entry data, including a password. Run the configured program?"
        } else {
            "此网址覆盖将启动外部程序。参数可能包含条目数据，包括密码。是否运行所配置的程序？"
        };
        let text = match program_label {
            Some(label) if english => format!("Program: {label}\n\n{text}"),
            Some(label) => format!("程序：{label}\n\n{text}"),
            None => text.to_owned(),
        };
        let approved = prompt(app.clone(), text, origin.current.clone()).await?;
        origin.ensure_current(vaults)?;
        if !approved {
            return Err(vault::open_file::CANCELLED.into());
        }
    }
    origin.ensure_current(vaults)?;
    Ok(enabled)
}

#[cfg(target_os = "windows")]
async fn prompt(
    app: tauri::AppHandle,
    text: String,
    current: Arc<AtomicBool>,
) -> Result<bool, String> {
    let slot = reserve_dialog()?;
    let activity = super::vault_close::DialogActivity::new(app.clone());
    tauri::async_runtime::spawn_blocking(move || {
        let _slot = slot;
        let _activity = activity;
        if !current.load(Ordering::Acquire) || app.state::<VaultSessions>().is_closing() {
            return Err(vault::open_file::CANCELLED.to_owned());
        }
        let Some(window) = app.get_webview_window("main") else {
            return Err(vault::open_file::CANCELLED.to_owned());
        };
        let Ok(parent) = window.hwnd() else {
            return Err(vault::open_file::CANCELLED.to_owned());
        };
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        let body: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
        let title: Vec<u16> = "SecPivot".encode_utf16().chain(Some(0)).collect();
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            MessageBoxW, IDNO, IDYES, MB_DEFBUTTON2, MB_ICONWARNING, MB_YESNO,
        };
        // The plugin does not expose a default button. Use the Windows API to
        // require default-No, just like the official KeePass prompt.
        match unsafe {
            MessageBoxW(
                parent.0 as _,
                body.as_ptr(),
                title.as_ptr(),
                MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
            )
        } {
            IDYES => Ok(true),
            IDNO => Ok(false),
            _ => Err(vault::open_file::CANCELLED.to_owned()),
        }
    })
    .await
    .map_err(|_| vault::open_file::CANCELLED.to_owned())?
}

#[cfg(not(target_os = "windows"))]
async fn prompt(
    app: tauri::AppHandle,
    text: String,
    current: Arc<AtomicBool>,
) -> Result<bool, String> {
    use tauri_plugin_dialog::{
        DialogExt, MessageDialogButtons, MessageDialogKind, MessageDialogResult,
    };
    let slot = reserve_dialog()?;
    if !current.load(Ordering::Acquire) || app.state::<VaultSessions>().is_closing() {
        return Err(vault::open_file::CANCELLED.into());
    }
    let activity = super::vault_close::DialogActivity::new(app.clone());
    let english = app.state::<ConfigStore>().get()?.general.language == "en";
    let (decline, open, cancel) = if english {
        ("Decline", "Continue", "Cancel")
    } else {
        ("拒绝", "继续", "取消")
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
        let decision = match result {
            MessageDialogResult::No => Ok(true),
            MessageDialogResult::Yes => Ok(false),
            MessageDialogResult::Custom(label) if label == open => Ok(true),
            MessageDialogResult::Custom(label) if label == decline => Ok(false),
            _ => Err(vault::open_file::CANCELLED.to_owned()),
        };
        let _ = send.send(decision);
    });
    receive
        .await
        .unwrap_or_else(|_| Err(vault::open_file::CANCELLED.to_owned()))
}
