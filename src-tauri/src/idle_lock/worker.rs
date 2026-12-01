//! One process-owned timer. No WebView polling, credential payload or input hook.

use super::IdleLockState;
#[cfg(desktop)]
use super::Pending;
#[cfg(desktop)]
use std::sync::atomic::Ordering;
#[cfg(desktop)]
use tauri::Emitter;
use tauri::Manager;

#[cfg(desktop)]
const EVENT: &str = "background-idle-lock";

#[cfg(desktop)]
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Notification {
    request_id: String,
    phase: &'static str,
    closed_session_ids: Vec<String>,
}

pub(crate) fn install(app: &tauri::AppHandle) {
    #[cfg(desktop)]
    {
        let control = app.state::<IdleLockState>().control.clone();
        if control.started.swap(true, Ordering::AcqRel) {
            return;
        }
        let worker_app = app.clone();
        let worker_control = control.clone();
        let result = std::thread::Builder::new()
            .name("secpivot-idle-lock".into())
            .spawn(move || {
                let _lifetime = WorkerLifetime {
                    control: worker_control.clone(),
                    app: worker_app.clone(),
                };
                // All waiting happens on this dedicated thread, never on Tauri's
                // event loop or one blocking-pool task per polling interval.
                while wait(&worker_control) {
                    if let Ok(Some(id)) = super::poll(&worker_app) {
                        if let Some(attempt) = Attempt::begin(worker_app.clone(), id) {
                            tauri::async_runtime::spawn(async move {
                                attempt.run().await;
                            });
                        }
                    }
                }
            });
        if result.is_err() {
            control.started.store(false, Ordering::Release);
        }
    }
    #[cfg(not(desktop))]
    let _ = app;
}

#[cfg(desktop)]
struct WorkerLifetime {
    control: std::sync::Arc<super::WorkerControl>,
    app: tauri::AppHandle,
}

#[cfg(desktop)]
impl Drop for WorkerLifetime {
    fn drop(&mut self) {
        self.control.started.store(false, Ordering::Release);
        let _ = self
            .app
            .emit_to("main", "background-idle-capability", false);
    }
}

#[cfg(desktop)]
fn wait(control: &super::WorkerControl) -> bool {
    let Ok(stopped) = control.stopped.lock() else {
        return false;
    };
    let Ok((stopped, _)) =
        control
            .wake
            .wait_timeout_while(stopped, std::time::Duration::from_secs(1), |stopped| {
                !*stopped
            })
    else {
        return false;
    };
    !*stopped
}

pub(crate) fn stop(app: &tauri::AppHandle) {
    let Some(state) = app.try_state::<IdleLockState>() else {
        return;
    };
    if let Ok(mut stopped) = state.control.stopped.lock() {
        *stopped = true;
        state.control.wake.notify_all();
    };
}

#[cfg(desktop)]
struct Attempt {
    app: tauri::AppHandle,
    id: String,
    closed_ids: Vec<String>,
    finished: bool,
}

#[cfg(desktop)]
impl Attempt {
    fn begin(app: tauri::AppHandle, id: String) -> Option<Self> {
        let closed_ids = {
            let state = app.try_state::<IdleLockState>()?;
            let mut pending = state.pending.lock().ok()?;
            if pending.running {
                return None;
            }
            let ticket = pending.ticket.as_ref().filter(|ticket| ticket.id == id)?;
            let ids = ticket.origins.iter().map(|(id, _)| id.clone()).collect();
            pending.running = true;
            ids
        };
        let attempt = Self {
            app,
            id,
            closed_ids,
            finished: false,
        };
        attempt.notify("closing", Vec::new());
        Some(attempt)
    }

    fn notify(&self, phase: &'static str, closed_session_ids: Vec<String>) {
        let _ = self.app.emit_to(
            "main",
            EVENT,
            Notification {
                request_id: self.id.clone(),
                phase,
                closed_session_ids,
            },
        );
    }

    async fn run(mut self) {
        let result = self.close().await;
        match result {
            Ok(()) => self.notify("closed", self.closed_ids.clone()),
            Err(error) => {
                // Partial saves can succeed even when the overall close fails.
                self.notify("retained", Vec::new());
                if !error.starts_with(crate::vault::close::CANCELLED)
                    && !error.starts_with(crate::vault::close::BUSY)
                {
                    show_failure(&self.app).await;
                }
            }
        }
        self.finished = true;
    }

    async fn close(&self) -> Result<(), String> {
        let keep_rpc = {
            let settings = self.app.state::<crate::config::ConfigStore>().get()?;
            let exiting = settings.security.always_exit_instead_of_locking
                || settings.security.exit_instead_of_locking_after_time;
            !exiting && settings.rpc.keep_session_after_lock
        };
        let paths = {
            let active = self
                .app
                .state::<std::sync::Mutex<crate::vault::VaultSession>>();
            let active = active.try_lock().map_err(|_| crate::vault::close::BUSY)?;
            self.app
                .state::<crate::vault::VaultSessions>()
                .list(&active)
                .into_iter()
                .filter(|tab| self.closed_ids.contains(&tab.session_id))
                .map(|tab| tab.path)
                .collect::<Vec<_>>()
        };
        crate::commands::vault_close::close_workspace_for_idle(&self.app, &self.id, keep_rpc)
            .await?;
        // Post-close ownership/credential cleanup runs only while the complete
        // workspace is still empty. Opening takes the same active/registry locks.
        {
            let active = self
                .app
                .state::<std::sync::Mutex<crate::vault::VaultSession>>();
            if let Ok(active) = active.try_lock() {
                self.app
                    .state::<crate::vault::VaultSessions>()
                    .with_empty_workspace(&active, || {
                        let _ = crate::commands::clipboard::clear_our_copy_on_lock(&self.app);
                        if self
                            .app
                            .state::<crate::config::ConfigStore>()
                            .get()
                            .is_ok_and(|settings| !settings.security.remember_password)
                        {
                            for path in &paths {
                                let _ = crate::platform::credential::forget(path);
                            }
                        }
                    });
            };
        }
        if !crate::exit::request_after_lock(&self.app, true) {
            let app = self.app.clone();
            let action_app = app.clone();
            let _ = app.run_on_main_thread(move || {
                let Ok(settings) = action_app.state::<crate::config::ConfigStore>().get() else {
                    return;
                };
                if !settings.security.minimize_after_locking {
                    return;
                }
                let active = action_app.state::<std::sync::Mutex<crate::vault::VaultSession>>();
                let Ok(active) = active.try_lock() else {
                    return;
                };
                action_app
                    .state::<crate::vault::VaultSessions>()
                    .with_empty_workspace(&active, || {
                        if let Some(window) = action_app.get_webview_window("main") {
                            let _ = window.minimize();
                        }
                    });
            });
        }
        Ok(())
    }
}

#[cfg(desktop)]
impl Drop for Attempt {
    fn drop(&mut self) {
        if !self.finished {
            self.notify("retained", Vec::new());
        }
        if let Some(state) = self.app.try_state::<IdleLockState>() {
            if let Ok(mut pending) = state.pending.lock() {
                // Begin the next period after the whole attempt/prompt settles,
                // including cancellation, failure, caller abort and unwind.
                *pending = Pending::default();
            }
        }
    }
}

#[cfg(desktop)]
async fn show_failure(app: &tauri::AppHandle) {
    use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
    let english = app
        .state::<crate::config::ConfigStore>()
        .get()
        .is_ok_and(|settings| settings.general.language == "en");
    let message = if english {
        "Could not lock the databases. Sessions remain open; review your changes and try again."
    } else {
        "无法锁定数据库。会话仍保持打开，请检查修改后重试。"
    };
    let activity = crate::commands::vault_close::DialogActivity::new(app.clone());
    let mut dialog = app
        .dialog()
        .message(message)
        .title("SecPivot")
        .kind(MessageDialogKind::Error);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        dialog = dialog.parent(&window);
    }
    let (send, receive) = tokio::sync::oneshot::channel();
    dialog.show_with_result(move |_| {
        let _ = send.send(());
    });
    let _ = receive.await;
    drop(activity);
}
