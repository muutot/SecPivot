//! Native close prompt and workspace adapter; no renderer is required to save
//! safely on tray quit or window close.
//! The native idle worker also uses the admitted workspace transaction below.

use crate::{
    config::ConfigStore,
    vault::{
        close::{CloseDecision, ClosePrompt, CloseTarget},
        VaultSession, VaultSessions,
    },
};
use std::sync::Mutex;
use tauri::{Emitter, Manager};
use tauri_plugin_dialog::{
    DialogExt, MessageDialogButtons, MessageDialogKind, MessageDialogResult,
};

pub(crate) async fn prompt(
    app: tauri::AppHandle,
    request: ClosePrompt,
) -> Result<CloseDecision, String> {
    let activity = DialogActivity::new(app.clone());
    let english = app.state::<ConfigStore>().native_dialog_english()?;
    let (save, discard, cancel, text) = if english {
        (
            "Save",
            "Discard",
            "Cancel",
            format!("Save changes to “{}” before closing?", request.file_name),
        )
    } else {
        (
            "保存",
            "放弃",
            "取消",
            format!("关闭“{}”前是否保存修改？", request.file_name),
        )
    };
    #[allow(unused_mut)] // Desktop sets the parent; mobile has no parent API.
    let mut dialog = app
        .dialog()
        .message(text)
        .title("SecPivot")
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::YesNoCancelCustom(
            save.into(),
            discard.into(),
            cancel.into(),
        ));
    #[cfg(desktop)]
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        dialog = dialog.parent(&window);
    }
    let (send, receive) = tokio::sync::oneshot::channel();
    dialog.show_with_result(move |result| {
        let _activity = activity;
        let _ = send.send(result);
    });
    Ok(decision(
        receive.await.unwrap_or(MessageDialogResult::Cancel),
        save,
        discard,
    ))
}

/// Native dialogs borrow focus; they must not trigger focus-loss locking.
/// The lease can move into a dialog callback and contains no vault data.
static DIALOG_COUNT: Mutex<usize> = Mutex::new(0);
pub(crate) struct DialogActivity(tauri::AppHandle);
impl DialogActivity {
    #[cfg(target_os = "windows")]
    pub(crate) fn is_active() -> bool {
        DIALOG_COUNT.try_lock().map_or(true, |count| *count != 0)
    }

    pub(crate) fn new(app: tauri::AppHandle) -> Self {
        let mut count = DIALOG_COUNT
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if *count == 0 {
            let _ = app.emit("vault-close-dialog", true);
        }
        *count += 1;
        Self(app)
    }
}
impl Drop for DialogActivity {
    fn drop(&mut self) {
        let mut count = DIALOG_COUNT
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        *count = count.saturating_sub(1);
        if *count == 0 {
            let _ = self.0.emit("vault-close-dialog", false);
        }
    }
}

fn decision(result: MessageDialogResult, save: &str, discard: &str) -> CloseDecision {
    match result {
        MessageDialogResult::Yes => CloseDecision::Save,
        MessageDialogResult::No => CloseDecision::Discard,
        MessageDialogResult::Custom(label) if label == save => CloseDecision::Save,
        MessageDialogResult::Custom(label) if label == discard => CloseDecision::Discard,
        _ => CloseDecision::Cancel,
    }
}

pub(crate) async fn close_workspace(app: &tauri::AppHandle, keep_rpc: bool) -> Result<(), String> {
    #[cfg(desktop)]
    crate::platform::autotype::cancel_replay();
    let config = app.state::<ConfigStore>().get()?;
    crate::vault::close::close_with_save(
        &app.state::<VaultSessions>(),
        &app.state::<Mutex<VaultSession>>(),
        CloseTarget::All { keep_rpc },
        config.security.auto_save_on_close,
        |request| prompt(app.clone(), request),
    )
    .await?;
    super::vault::cleanup_closed_workspace(app);
    Ok(())
}

/// Android background transitions cannot wait for a renderer prompt. Save dirty
/// sessions first, then close every session in one native transaction. A save
/// failure retains the session for data safety and is reported after resume.
#[cfg(target_os = "android")]
pub(crate) async fn close_workspace_for_mobile_background(
    app: &tauri::AppHandle,
    request_id: &str,
) -> Result<(), String> {
    let ticket = crate::mobile_background_lock::take(app, request_id)
        .ok_or(crate::vault::close::CANCELLED)?;
    let vaults = app.state::<VaultSessions>();
    crate::vault::close::close_with_save_admitted(
        &vaults,
        &app.state::<Mutex<VaultSession>>(),
        CloseTarget::All { keep_rpc: false },
        true,
        |_| async { Ok::<CloseDecision, String>(CloseDecision::Save) },
        |active| {
            if ticket.current(&vaults, active) {
                Ok(())
            } else {
                Err(crate::vault::close::CANCELLED.into())
            }
        },
    )
    .await?;
    super::vault::cleanup_closed_workspace(app);
    Ok(())
}

/// Validate complete workspace lifetimes before snapshots and before wipe.
pub(crate) async fn close_workspace_for_idle(
    app: &tauri::AppHandle,
    token: &str,
    keep_rpc: bool,
) -> Result<(), String> {
    let ticket = crate::idle_lock::take(app, token).ok_or(crate::vault::close::CANCELLED)?;
    let mut admitted = false;
    #[cfg(desktop)]
    crate::platform::autotype::cancel_replay();
    let config = app.state::<ConfigStore>().get()?;
    let vaults = app.state::<VaultSessions>();
    crate::vault::close::close_with_save_admitted(
        &vaults,
        &app.state::<Mutex<VaultSession>>(),
        CloseTarget::All { keep_rpc },
        config.security.auto_save_on_close,
        |request| prompt(app.clone(), request),
        |active| {
            if (!admitted && !ticket.ready(app)) || !ticket.current(app, &vaults, active) {
                return Err(crate::vault::close::CANCELLED.into());
            }
            // Prompting/saving may take time and is itself system activity.
            // Once admitted, only policy and workspace lifetimes guard wipe.
            admitted = true;
            Ok(())
        },
    )
    .await?;
    super::vault::cleanup_closed_workspace(app);
    Ok(())
}

/// Validate complete workspace lifetimes before snapshots and before wipe.
/// Saves may change revisions; the existing close transaction checks edits.
pub(crate) async fn close_workspace_for_system(
    app: &tauri::AppHandle,
    window: &tauri::WebviewWindow,
    token: &str,
    keep_rpc: bool,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err(crate::vault::close::CANCELLED.into());
    }
    close_workspace_for_system_native(app, token, keep_rpc).await
}

/// Native system events use the same admitted close without a renderer command.
pub(crate) async fn close_workspace_for_system_native(
    app: &tauri::AppHandle,
    token: &str,
    keep_rpc: bool,
) -> Result<(), String> {
    let ticket = crate::system_lock::take(app, token).ok_or(crate::vault::close::CANCELLED)?;
    let auto_save = app.state::<ConfigStore>().native_lock_preferences(false)?.0;
    let vaults = app.state::<VaultSessions>();
    let mut admitted = false;
    crate::vault::close::close_with_save_admitted(
        &vaults,
        &app.state::<Mutex<VaultSession>>(),
        CloseTarget::All { keep_rpc },
        auto_save,
        |request| prompt(app.clone(), request),
        |active| {
            if !admitted {
                if !ticket.ready() {
                    return Err(crate::vault::close::CANCELLED.into());
                }
                #[cfg(target_os = "windows")]
                if DialogActivity::is_active()
                    || ticket.window_minimize_only()
                        && crate::system_lock::window_state_auto_blocked()
                {
                    return Err(crate::vault::close::CANCELLED.into());
                }
            }
            if !ticket.current(app, &vaults, active) {
                return Err(crate::vault::close::CANCELLED.into());
            }
            #[cfg(desktop)]
            if !admitted {
                crate::platform::autotype::cancel_replay();
            }
            admitted = true;
            Ok(())
        },
    )
    .await?;
    super::vault::cleanup_closed_workspace(app);
    Ok(())
}

/// Clear owned clipboard/credentials and apply current lock policy only while
/// the complete workspace is still empty. System locks are not timed locks.
#[cfg(desktop)]
pub(crate) fn finish_background_lock(app: &tauri::AppHandle, paths: &[String], timed: bool) {
    {
        let active_state = app.state::<Mutex<VaultSession>>();
        if let Ok(active) = active_state.try_lock() {
            app.state::<VaultSessions>()
                .with_empty_workspace(&active, || {
                    let _ = super::clipboard::clear_our_copy_on_lock(app);
                    if app
                        .state::<ConfigStore>()
                        .native_lock_preferences(timed)
                        .is_ok_and(|(_, _, remember, _)| !remember)
                    {
                        for path in paths {
                            let _ = crate::platform::credential::forget(path);
                        }
                    }
                });
        };
    }
    if !crate::exit::request_after_lock(app, timed) {
        let action_app = app.clone();
        let _ = app.run_on_main_thread(move || {
            if !action_app
                .state::<ConfigStore>()
                .native_lock_preferences(timed)
                .is_ok_and(|(_, _, _, minimize)| minimize)
            {
                return;
            }
            let active_state = action_app.state::<Mutex<VaultSession>>();
            let Ok(active) = active_state.try_lock() else {
                return;
            };
            action_app
                .state::<VaultSessions>()
                .with_empty_workspace(&active, || {
                    if let Some(window) = action_app.get_webview_window("main") {
                        let _ = crate::system_lock::minimize_automatically(&window);
                    }
                });
        });
    }
}

pub(crate) async fn show_background_lock_failure(app: &tauri::AppHandle) {
    let english = app
        .state::<ConfigStore>()
        .native_dialog_english()
        .unwrap_or(false);
    let message = if english {
        "Could not lock the databases. Sessions remain open; review your changes and try again."
    } else {
        "无法锁定数据库。会话仍保持打开，请检查修改后重试。"
    };
    let activity = DialogActivity::new(app.clone());
    #[allow(unused_mut)]
    let mut dialog = app
        .dialog()
        .message(message)
        .title("SecPivot")
        .kind(MessageDialogKind::Error);
    #[cfg(desktop)]
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        dialog = dialog.parent(&window);
    }
    let (send, receive) = tokio::sync::oneshot::channel();
    dialog.show_with_result(move |_| {
        // The actual native dialog owns the focus lease, including caller abort.
        let _activity = activity;
        let _ = send.send(());
    });
    let _ = receive.await;
}

#[cfg(desktop)]
pub(crate) async fn close_workspace_after_copy(
    app: &tauri::AppHandle,
    window: &tauri::WebviewWindow,
    token: &str,
    keep_rpc: bool,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("WINDOW_ACTION_UNAVAILABLE".into());
    }
    crate::platform::autotype::cancel_replay();
    let config = app.state::<ConfigStore>().get()?;
    if !cfg!(target_os = "windows")
        || !(config.general.drop_to_back_after_clipboard_copy
            || config.general.minimize_after_clipboard_copy)
    {
        return close_workspace(app, keep_rpc).await;
    }
    let vaults = app.state::<VaultSessions>();
    let mut ticket: Option<super::window_copy::Ticket> = None;
    crate::vault::close::close_with_save_admitted(
        &vaults,
        &app.state::<Mutex<VaultSession>>(),
        CloseTarget::All { keep_rpc },
        config.security.auto_save_on_close,
        |request| prompt(app.clone(), request),
        |active| {
            if ticket.is_none() {
                ticket = super::window_copy::actions().take(token, &vaults, active);
            }
            if ticket
                .as_ref()
                .is_some_and(|ticket| ticket.origin_is_current(&vaults, active))
            {
                Ok(())
            } else {
                Err(crate::vault::close::CANCELLED.into())
            }
        },
    )
    .await?;
    super::vault::cleanup_closed_workspace(app);
    if let Some(ticket) = ticket {
        if !config.security.always_exit_instead_of_locking {
            super::window_copy::finish_locked(window, ticket.permit);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_results_require_explicit_save_or_discard_and_default_to_cancel() {
        for (save, discard) in [("Save", "Discard"), ("保存", "放弃")] {
            assert!(decision(MessageDialogResult::Yes, save, discard) == CloseDecision::Save);
            assert!(
                decision(MessageDialogResult::Custom(save.into()), save, discard)
                    == CloseDecision::Save
            );
            assert!(decision(MessageDialogResult::No, save, discard) == CloseDecision::Discard);
            assert!(
                decision(MessageDialogResult::Custom(discard.into()), save, discard)
                    == CloseDecision::Discard
            );
            for result in [
                MessageDialogResult::Cancel,
                MessageDialogResult::Ok,
                MessageDialogResult::Custom("unknown".into()),
            ] {
                assert!(decision(result, save, discard) == CloseDecision::Cancel);
            }
        }
    }
}
