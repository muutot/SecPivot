//! Main-window list projection with one cancellable current request.

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use tauri::Manager;

type Cancellation = (uuid::Uuid, Arc<AtomicBool>);
type CurrentProjection = Arc<Mutex<Option<Cancellation>>>;

#[derive(Default)]
pub(crate) struct EntryListValuesState {
    current: CurrentProjection,
}

struct Permit {
    id: uuid::Uuid,
    cancelled: Arc<AtomicBool>,
    current: CurrentProjection,
}

impl EntryListValuesState {
    fn begin(&self, id: uuid::Uuid) -> Result<Permit, String> {
        let cancelled = Arc::new(AtomicBool::new(false));
        let previous = self
            .current
            .lock()
            .map_err(|_| "ENTRY_LIST_UNAVAILABLE")?
            .replace((id, cancelled.clone()));
        if let Some((_, previous)) = previous {
            previous.store(true, Ordering::Release);
        }
        Ok(Permit {
            id,
            cancelled,
            current: self.current.clone(),
        })
    }
    fn cancel(&self, id: uuid::Uuid) {
        if let Ok(mut current) = self.current.lock() {
            if current
                .as_ref()
                .is_some_and(|(current_id, _)| *current_id == id)
            {
                if let Some((_, cancelled)) = current.take() {
                    cancelled.store(true, Ordering::Release);
                }
            }
        }
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        if let Ok(mut current) = self.current.lock() {
            if current.as_ref().is_some_and(|(id, cancelled)| {
                *id == self.id && Arc::ptr_eq(cancelled, &self.cancelled)
            }) {
                current.take();
            }
        }
    }
}

fn request_id(value: &str) -> Result<uuid::Uuid, String> {
    uuid::Uuid::parse_str(value)
        .ok()
        .filter(|id| id.get_version_num() == 4)
        .ok_or_else(|| "ENTRY_LIST_INVALID_REQUEST".into())
}

#[tauri::command]
pub(crate) async fn entry_list_values(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session_id: String,
    revision: u64,
    entry_ids: Vec<String>,
    column_ids: Vec<String>,
    request_id: String,
) -> Result<crate::vault::EntryListValuesResult, String> {
    if window.label() != "main" {
        return Err("ENTRY_LIST_MAIN_ONLY".into());
    }
    if entry_ids.len() > 256 || column_ids.len() > 32 {
        return Err("ENTRY_LIST_INVALID_REQUEST".into());
    }
    let permit = app
        .state::<EntryListValuesState>()
        .begin(self::request_id(&request_id)?)?;
    tokio::task::spawn_blocking(move || {
        let options = app
            .state::<crate::config::ConfigStore>()
            .entry_list_deref_settings()?;
        let sessions = app.state::<crate::vault::VaultSessions>();
        let session = app.state::<Mutex<crate::vault::VaultSession>>();
        let mut active = session.try_lock().map_err(|_| "ENTRY_LIST_BUSY")?;
        sessions
            .with_session_mut(&mut active, Some(&session_id), |session| {
                session.entry_list_values(&entry_ids, &column_ids, options, revision, &|| {
                    permit.cancelled.load(Ordering::Acquire) || sessions.quick_find_closing()
                })
            })
            .map_err(|error| {
                if error.starts_with("ENTRY_LIST_") {
                    error
                } else {
                    "ENTRY_LIST_UNAVAILABLE".into()
                }
            })
    })
    .await
    .map_err(|_| "ENTRY_LIST_UNAVAILABLE".to_owned())?
}

#[tauri::command]
pub(crate) fn cancel_entry_list_values(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, EntryListValuesState>,
    request_id: String,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("ENTRY_LIST_MAIN_ONLY".into());
    }
    state.cancel(self::request_id(&request_id)?);
    Ok(())
}
