//! Main-only cancellable Quick Find IPC. All query strings remain transient.
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use tauri::Manager;
use zeroize::Zeroizing;

type QueryCancellation = (uuid::Uuid, Arc<AtomicBool>);
type CurrentQuery = Arc<Mutex<Option<QueryCancellation>>>;

#[derive(Default)]
pub(crate) struct QuickFindState {
    current: CurrentQuery,
}

impl QuickFindState {
    fn begin(&self, id: uuid::Uuid) -> Result<QueryPermit, String> {
        let cancelled = Arc::new(AtomicBool::new(false));
        let previous = self
            .current
            .lock()
            .map_err(|_| "QUICK_FIND_UNAVAILABLE".to_owned())?
            .replace((id, cancelled.clone()));
        if let Some((_, previous)) = previous {
            previous.store(true, Ordering::Release);
        }
        Ok(QueryPermit {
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

struct QueryPermit {
    id: uuid::Uuid,
    cancelled: Arc<AtomicBool>,
    current: CurrentQuery,
}
impl QueryPermit {
    fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}
impl Drop for QueryPermit {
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
        .ok_or_else(|| "QUICK_FIND_INVALID_REQUEST".to_owned())
}

#[tauri::command]
pub(crate) async fn quick_find_entries(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    query: String,
    session_id: String,
    revision: u64,
    request_id: String,
) -> Result<crate::vault::QuickFindResult, String> {
    let query = Zeroizing::new(query);
    if window.label() != "main" {
        return Err("QUICK_FIND_MAIN_ONLY".to_owned());
    }
    let id = self::request_id(&request_id)?;
    let permit = app.state::<QuickFindState>().begin(id)?;
    tokio::task::spawn_blocking(move || {
        // A query superseded while this worker was queued must not contend for
        // the session lock or the settings store; only the newest one runs.
        if permit.is_cancelled()
            || app
                .state::<crate::vault::VaultSessions>()
                .quick_find_closing()
        {
            return Err("QUICK_FIND_CANCELLED".to_owned());
        }
        let options = app
            .state::<crate::config::ConfigStore>()
            .quick_find_settings()?;
        let sessions = app.state::<crate::vault::VaultSessions>();
        let session = app.state::<Mutex<crate::vault::VaultSession>>();
        let mut active = session
            .try_lock()
            .map_err(|_| "QUICK_FIND_BUSY".to_owned())?;
        sessions
            .with_session_mut(&mut active, Some(&session_id), |session| {
                session.quick_find(&query, options, revision, &|| {
                    permit.is_cancelled() || sessions.quick_find_closing()
                })
            })
            .map_err(|error| {
                if error.starts_with("QUICK_FIND_") {
                    error
                } else {
                    "QUICK_FIND_UNAVAILABLE".to_owned()
                }
            })
    })
    .await
    .map_err(|_| "QUICK_FIND_UNAVAILABLE".to_owned())?
}

#[tauri::command]
pub(crate) fn cancel_quick_find(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, QuickFindState>,
    request_id: String,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("QUICK_FIND_MAIN_ONLY".to_owned());
    }
    state.cancel(self::request_id(&request_id)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_query_cancels_the_previous_one_and_stale_permits_never_clear_it() {
        let state = QuickFindState::default();
        let first = state.begin(uuid::Uuid::new_v4()).unwrap();
        assert!(!first.is_cancelled());
        let second = state.begin(uuid::Uuid::new_v4()).unwrap();
        assert!(
            first.is_cancelled(),
            "beginning a newer query cancels the older one"
        );
        assert!(!second.is_cancelled());
        // A stale permit dropping must leave the newer query registered.
        drop(first);
        assert!(state.current.lock().unwrap().is_some());
        assert!(!second.is_cancelled());
        drop(second);
        assert!(
            state.current.lock().unwrap().is_none(),
            "the last permit clears the slot"
        );
    }

    #[test]
    fn cancel_only_targets_the_matching_request() {
        let state = QuickFindState::default();
        let permit = state.begin(uuid::Uuid::new_v4()).unwrap();
        let unrelated = uuid::Uuid::new_v4();
        state.cancel(unrelated);
        assert!(
            !permit.is_cancelled(),
            "an unrelated id leaves the running query alone"
        );
        assert!(state.current.lock().unwrap().is_some());
        state.cancel(permit.id);
        assert!(permit.is_cancelled());
        assert!(state.current.lock().unwrap().is_none());
    }

    #[test]
    fn request_ids_must_be_version_four_uuids() {
        assert!(request_id("not-a-uuid").is_err());
        let nil = uuid::Uuid::nil();
        assert!(
            request_id(&nil.to_string()).is_err(),
            "the nil UUID has no version"
        );
        let valid = uuid::Uuid::new_v4();
        assert_eq!(request_id(&valid.to_string()).unwrap(), valid);
    }
}
