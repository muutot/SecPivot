//! Independent main-only search admission; caller abandonment cancels the worker.
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use tauri::Manager;

type Current = Arc<Mutex<Option<(uuid::Uuid, Arc<AtomicBool>)>>>;
#[derive(Default)]
pub(crate) struct NativeAdvancedSearchState {
    current: Current,
    validation: Arc<AtomicBool>,
}
struct ValidationPermit(Arc<AtomicBool>);
impl Drop for ValidationPermit {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}
struct CallerPermit {
    id: uuid::Uuid,
    cancelled: Arc<AtomicBool>,
    current: Current,
}
impl NativeAdvancedSearchState {
    fn begin_validation(&self) -> Result<ValidationPermit, String> {
        self.validation
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| "ADVANCED_SEARCH_BUSY".to_owned())?;
        Ok(ValidationPermit(self.validation.clone()))
    }
    fn begin(&self, id: uuid::Uuid) -> Result<CallerPermit, String> {
        let cancelled = Arc::new(AtomicBool::new(false));
        let previous = self
            .current
            .lock()
            .map_err(|_| "ADVANCED_SEARCH_UNAVAILABLE")?
            .replace((id, cancelled.clone()));
        if let Some((_, previous)) = previous {
            previous.store(true, Ordering::Release);
        }
        Ok(CallerPermit {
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
impl Drop for CallerPermit {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Release);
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
        .ok_or_else(|| "ADVANCED_SEARCH_INVALID_REQUEST".into())
}
fn safe_error(error: String) -> String {
    match error.as_str() {
        "QUICK_FIND_LIMIT" => "ADVANCED_SEARCH_LIMIT".into(),
        "QUICK_FIND_CANCELLED" => "ADVANCED_SEARCH_CANCELLED".into(),
        "QUICK_FIND_REGEX_INVALID" => "ADVANCED_SEARCH_REGEX_INVALID".into(),
        _ if error.starts_with("ADVANCED_SEARCH_") => error,
        _ if error.starts_with("DUPLICATE_PASSWORD_FIND_") => error,
        _ if error.starts_with("PASSWORD_QUALITY_FIND_") => error,
        _ if error.starts_with("SIMILAR_PASSWORD_FIND_") => error,
        _ if error.starts_with("HISTORY_EVENT_FIND_") => error,
        "DATABASE_CHANGE_LOG_INVALID" | "DATABASE_CHANGE_LOG_LIMIT" => error,
        _ => "ADVANCED_SEARCH_UNAVAILABLE".into(),
    }
}

#[tauri::command]
pub(crate) async fn validate_advanced_search_query(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, NativeAdvancedSearchState>,
    query: crate::config::AdvancedSearchQuery,
) -> Result<(), String> {
    let query = crate::vault::AdvancedSearchRequest(query);
    if window.label() != "main" {
        return Err("ADVANCED_SEARCH_MAIN_ONLY".into());
    }
    let permit = state.begin_validation()?;
    // Retain admission until the actual worker ends, even if its caller drops.
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        crate::vault::validate_native_advanced_search(&query.0).map_err(safe_error)
    })
    .await
    .map_err(|_| "ADVANCED_SEARCH_UNAVAILABLE".to_owned())?
}

#[tauri::command]
pub(crate) async fn advanced_search_entries(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    query: crate::config::AdvancedSearchQuery,
    session_id: String,
    revision: u64,
    request_id: String,
) -> Result<crate::vault::NativeAdvancedSearchResult, String> {
    let query = crate::vault::AdvancedSearchRequest(query);
    if window.label() != "main" {
        return Err("ADVANCED_SEARCH_MAIN_ONLY".into());
    }
    let permit = app
        .state::<NativeAdvancedSearchState>()
        .begin(self::request_id(&request_id)?)?;
    // Capture active identity before queueing, so switching away and back cannot
    // admit an old request into the same textual session ID.
    let (origin, active_end) = {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot.try_lock().map_err(|_| "ADVANCED_SEARCH_BUSY")?;
        if sessions.active_id().as_deref() != Some(session_id.as_str()) || sessions.is_closing() {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        (
            active.advanced_search_origin(revision)?,
            sessions.watch_active_end(|| {}),
        )
    };
    let cancelled = permit.cancelled.clone();
    let result = tokio::task::spawn_blocking(move || {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot
            .try_lock()
            .map_err(|_| "ADVANCED_SEARCH_BUSY".to_owned())?;
        let is_cancelled = || {
            cancelled.load(Ordering::Acquire) || !active_end.is_pending() || sessions.is_closing()
        };
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        if sessions.active_id().as_deref() != Some(session_id.as_str())
            || !active.entry_menu_origin_matches(origin)
        {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        let result = active
            .native_advanced_search(&query.0, revision, &is_cancelled)
            .map_err(safe_error)?;
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        Ok(result)
    })
    .await
    .map_err(|_| "ADVANCED_SEARCH_UNAVAILABLE".to_owned())?;
    // Keep the owning permit on the async caller, rather than moving it into
    // spawn_blocking. Drop/abort of this future invalidates a running worker.
    drop(permit);
    result
}

/// Fixed expiry searches share the advanced-search caller/cancel slot.
#[tauri::command]
pub(crate) async fn find_expiry_entries(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    range: crate::vault::ExpiryFindRange,
    session_id: String,
    revision: u64,
    request_id: String,
) -> Result<crate::vault::NativeAdvancedSearchResult, String> {
    if window.label() != "main" {
        return Err("ADVANCED_SEARCH_MAIN_ONLY".into());
    }
    let permit = app
        .state::<NativeAdvancedSearchState>()
        .begin(self::request_id(&request_id)?)?;
    // Capture active identity before queueing, so switching away and back cannot
    // admit an old request into the same textual session ID.
    let (origin, active_end) = {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot.try_lock().map_err(|_| "ADVANCED_SEARCH_BUSY")?;
        if sessions.active_id().as_deref() != Some(session_id.as_str()) || sessions.is_closing() {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        (
            active.advanced_search_origin(revision)?,
            sessions.watch_active_end(|| {}),
        )
    };
    let window = crate::vault::ExpiryFindWindow::capture(range)?;
    let cancelled = permit.cancelled.clone();
    let result = tokio::task::spawn_blocking(move || {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot
            .try_lock()
            .map_err(|_| "ADVANCED_SEARCH_BUSY".to_owned())?;
        let is_cancelled = || {
            cancelled.load(Ordering::Acquire) || !active_end.is_pending() || sessions.is_closing()
        };
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        if sessions.active_id().as_deref() != Some(session_id.as_str())
            || !active.entry_menu_origin_matches(origin)
        {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        let result = active
            .find_expiry_entries(&window, revision, &is_cancelled)
            .map_err(safe_error)?;
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        Ok(result)
    })
    .await
    .map_err(|_| "ADVANCED_SEARCH_UNAVAILABLE".to_owned())?;
    // Keep the owning permit on the async caller, rather than moving it into
    // spawn_blocking. Drop/abort of this future invalidates a running worker.
    drop(permit);
    result
}

/// Duplicate reports share the source-bound search caller/cancel slot.
#[tauri::command]
pub(crate) async fn find_duplicate_passwords(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session_id: String,
    revision: u64,
    request_id: String,
) -> Result<crate::vault::DuplicatePasswordFindResult, String> {
    if window.label() != "main" {
        return Err("ADVANCED_SEARCH_MAIN_ONLY".into());
    }
    let permit = app
        .state::<NativeAdvancedSearchState>()
        .begin(self::request_id(&request_id)?)?;
    // Capture active identity before queueing, so switching away and back cannot
    // admit an old request into the same textual session ID.
    let (origin, active_end) = {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot.try_lock().map_err(|_| "ADVANCED_SEARCH_BUSY")?;
        if sessions.active_id().as_deref() != Some(session_id.as_str()) || sessions.is_closing() {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        (
            active.advanced_search_origin(revision)?,
            sessions.watch_active_end(|| {}),
        )
    };
    let cancelled = permit.cancelled.clone();
    let result = tokio::task::spawn_blocking(move || {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot
            .try_lock()
            .map_err(|_| "ADVANCED_SEARCH_BUSY".to_owned())?;
        let is_cancelled = || {
            cancelled.load(Ordering::Acquire) || !active_end.is_pending() || sessions.is_closing()
        };
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        if sessions.active_id().as_deref() != Some(session_id.as_str())
            || !active.entry_menu_origin_matches(origin)
        {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        let result = active
            .find_duplicate_passwords(revision, &is_cancelled)
            .map_err(safe_error)?;
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        Ok(result)
    })
    .await
    .map_err(|_| "ADVANCED_SEARCH_UNAVAILABLE".to_owned())?;
    // Keep the owning permit on the async caller, rather than moving it into
    // spawn_blocking. Drop/abort of this future invalidates a running worker.
    drop(permit);
    result
}

/// Password quality reports share the source-bound search caller/cancel slot.
#[tauri::command]
pub(crate) async fn find_password_quality(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session_id: String,
    revision: u64,
    request_id: String,
) -> Result<crate::vault::PasswordQualityFindResult, String> {
    if window.label() != "main" {
        return Err("ADVANCED_SEARCH_MAIN_ONLY".into());
    }
    let permit = app
        .state::<NativeAdvancedSearchState>()
        .begin(self::request_id(&request_id)?)?;
    // Capture active identity before queueing, so switching away and back cannot
    // admit an old request into the same textual session ID.
    let (origin, active_end) = {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot.try_lock().map_err(|_| "ADVANCED_SEARCH_BUSY")?;
        if sessions.active_id().as_deref() != Some(session_id.as_str()) || sessions.is_closing() {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        (
            active.advanced_search_origin(revision)?,
            sessions.watch_active_end(|| {}),
        )
    };
    let cancelled = permit.cancelled.clone();
    let result = tokio::task::spawn_blocking(move || {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot
            .try_lock()
            .map_err(|_| "ADVANCED_SEARCH_BUSY".to_owned())?;
        let is_cancelled = || {
            cancelled.load(Ordering::Acquire) || !active_end.is_pending() || sessions.is_closing()
        };
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        if sessions.active_id().as_deref() != Some(session_id.as_str())
            || !active.entry_menu_origin_matches(origin)
        {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        let result = active
            .find_password_quality(revision, &is_cancelled)
            .map_err(safe_error)?;
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        Ok(result)
    })
    .await
    .map_err(|_| "ADVANCED_SEARCH_UNAVAILABLE".to_owned())?;
    // Keep the owning permit on the async caller, rather than moving it into
    // spawn_blocking. Drop/abort of this future invalidates a running worker.
    drop(permit);
    result
}

/// Pair and cluster reports share the source-bound search caller/cancel slot.
#[tauri::command]
pub(crate) async fn find_similar_passwords(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    mode: crate::vault::SimilarPasswordFindMode,
    session_id: String,
    revision: u64,
    request_id: String,
) -> Result<crate::vault::SimilarPasswordFindResult, String> {
    if window.label() != "main" {
        return Err("ADVANCED_SEARCH_MAIN_ONLY".into());
    }
    let permit = app
        .state::<NativeAdvancedSearchState>()
        .begin(self::request_id(&request_id)?)?;
    // Capture active identity before queueing, so switching away and back cannot
    // admit an old request into the same textual session ID.
    let (origin, active_end) = {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot.try_lock().map_err(|_| "ADVANCED_SEARCH_BUSY")?;
        if sessions.active_id().as_deref() != Some(session_id.as_str()) || sessions.is_closing() {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        (
            active.advanced_search_origin(revision)?,
            sessions.watch_active_end(|| {}),
        )
    };
    let cancelled = permit.cancelled.clone();
    let result = tokio::task::spawn_blocking(move || {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot
            .try_lock()
            .map_err(|_| "ADVANCED_SEARCH_BUSY".to_owned())?;
        let is_cancelled = || {
            cancelled.load(Ordering::Acquire) || !active_end.is_pending() || sessions.is_closing()
        };
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        if sessions.active_id().as_deref() != Some(session_id.as_str())
            || !active.entry_menu_origin_matches(origin)
        {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        let result = active
            .find_similar_passwords(mode, revision, &is_cancelled)
            .map_err(safe_error)?;
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        Ok(result)
    })
    .await
    .map_err(|_| "ADVANCED_SEARCH_UNAVAILABLE".to_owned())?;
    // Keep the owning permit on the async caller, rather than moving it into
    // spawn_blocking. Drop/abort of this future invalidates a running worker.
    drop(permit);
    result
}

/// The database change journal shares the source-bound search caller/cancel slot.
#[tauri::command]
pub(crate) async fn find_database_changes(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session_id: String,
    revision: u64,
    request_id: String,
) -> Result<crate::vault::DatabaseChangeLog, String> {
    if window.label() != "main" {
        return Err("ADVANCED_SEARCH_MAIN_ONLY".into());
    }
    let permit = app
        .state::<NativeAdvancedSearchState>()
        .begin(self::request_id(&request_id)?)?;
    let (origin, active_end) = {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot.try_lock().map_err(|_| "ADVANCED_SEARCH_BUSY")?;
        if sessions.active_id().as_deref() != Some(session_id.as_str()) || sessions.is_closing() {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        (
            active.advanced_search_origin(revision)?,
            sessions.watch_active_end(|| {}),
        )
    };
    let cancelled = permit.cancelled.clone();
    let result = tokio::task::spawn_blocking(move || {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot
            .try_lock()
            .map_err(|_| "ADVANCED_SEARCH_BUSY".to_owned())?;
        let is_cancelled = || {
            cancelled.load(Ordering::Acquire) || !active_end.is_pending() || sessions.is_closing()
        };
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        if sessions.active_id().as_deref() != Some(session_id.as_str())
            || !active.entry_menu_origin_matches(origin)
        {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        let result = active.database_change_log(revision).map_err(safe_error)?;
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        Ok(result)
    })
    .await
    .map_err(|_| "ADVANCED_SEARCH_UNAVAILABLE".to_owned())?;
    drop(permit);
    result
}

/// History event reports share the source-bound search caller/cancel slot.
#[tauri::command]
pub(crate) async fn find_history_events(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session_id: String,
    revision: u64,
    request_id: String,
) -> Result<crate::vault::HistoryEventFindResult, String> {
    if window.label() != "main" {
        return Err("ADVANCED_SEARCH_MAIN_ONLY".into());
    }
    let permit = app
        .state::<NativeAdvancedSearchState>()
        .begin(self::request_id(&request_id)?)?;
    // Capture active identity before queueing, so switching away and back cannot
    // admit an old request into the same textual session ID.
    let (origin, active_end) = {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot.try_lock().map_err(|_| "ADVANCED_SEARCH_BUSY")?;
        if sessions.active_id().as_deref() != Some(session_id.as_str()) || sessions.is_closing() {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        (
            active.advanced_search_origin(revision)?,
            sessions.watch_active_end(|| {}),
        )
    };
    let cancelled = permit.cancelled.clone();
    let result = tokio::task::spawn_blocking(move || {
        let sessions = app.state::<crate::vault::VaultSessions>();
        let slot = app.state::<Mutex<crate::vault::VaultSession>>();
        let active = slot
            .try_lock()
            .map_err(|_| "ADVANCED_SEARCH_BUSY".to_owned())?;
        let is_cancelled = || {
            cancelled.load(Ordering::Acquire) || !active_end.is_pending() || sessions.is_closing()
        };
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        if sessions.active_id().as_deref() != Some(session_id.as_str())
            || !active.entry_menu_origin_matches(origin)
        {
            return Err("ADVANCED_SEARCH_STALE".into());
        }
        let result = active
            .find_history_events(revision, &is_cancelled)
            .map_err(safe_error)?;
        if is_cancelled() {
            return Err("ADVANCED_SEARCH_CANCELLED".into());
        }
        Ok(result)
    })
    .await
    .map_err(|_| "ADVANCED_SEARCH_UNAVAILABLE".to_owned())?;
    // Keep the owning permit on the async caller, rather than moving it into
    // spawn_blocking. Drop/abort of this future invalidates a running worker.
    drop(permit);
    result
}

#[tauri::command]
pub(crate) fn cancel_advanced_search(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, NativeAdvancedSearchState>,
    request_id: String,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("ADVANCED_SEARCH_MAIN_ONLY".into());
    }
    state.cancel(self::request_id(&request_id)?);
    Ok(())
}
