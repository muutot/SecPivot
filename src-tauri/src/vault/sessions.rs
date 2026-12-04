//! Multi-database session registry (tabs backend).
//!
//! The app keeps exactly one `VaultSession` in managed state — the *backend
//! active* session used by browser integration and the global hotkey. Opening
//! another vault parks the previous active session here under a generated
//! `sessionId`, so several databases stay decrypted in memory at once. Every
//! renderer-originated vault command resolves its captured `sessionId`
//! (omission remains a compatibility fallback to backend active); closing the
//! active session promotes the most recently parked one. Long
//! prepare/persist/complete commands retain the originating id through every
//! phase so a tab switch cannot redirect completion.

use super::{SessionInfo, VaultOpenResult, VaultSession, VaultState};
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

/// Longest a writer waits for the process-local persistence gate before giving
/// up. A remote save can hold the gate for roughly four minutes (a 120s conflict
/// check plus a 120s upload), so an unbounded wait was the failure mode: the
/// caller blocked forever and, because it waits on a condition variable, it
/// also occupied a `spawn_blocking` thread for that whole time.
const PERSISTENCE_WAIT_TIMEOUT: Duration = Duration::from_secs(90);

/// Reported when the gate is still held after the wait budget is spent.
const WAIT_EXPIRED: &str = "另一项保存仍在进行中，请稍候再试";

#[derive(Default)]
struct PersistenceGate {
    busy: Mutex<bool>,
    ready: Condvar,
}

impl PersistenceGate {
    /// Take the gate, or fail with a user-facing message when a writer has held
    /// it for longer than [`PERSISTENCE_WAIT_TIMEOUT`].
    fn acquire(self: &Arc<Self>) -> Result<PersistencePermit, String> {
        let mut busy = self.busy.lock().unwrap_or_else(|error| error.into_inner());
        let deadline = Instant::now() + PERSISTENCE_WAIT_TIMEOUT;
        while *busy {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(WAIT_EXPIRED.to_owned());
            }
            let (guard, timeout) = self
                .ready
                .wait_timeout(busy, remaining)
                .unwrap_or_else(|error| error.into_inner());
            busy = guard;
            if timeout.timed_out() && *busy {
                return Err(WAIT_EXPIRED.to_owned());
            }
        }
        *busy = true;
        Ok(PersistencePermit { gate: self.clone() })
    }
}

/// Owned process-local permit covering one vault prepare/persist/complete
/// transaction. It is deliberately independent of the session mutex so slow
/// KDF/network work stays lock-free while stale snapshots cannot overtake one
/// another and overwrite a newer successful persist.
pub(crate) struct PersistencePermit {
    gate: Arc<PersistenceGate>,
}

impl Drop for PersistencePermit {
    fn drop(&mut self) {
        let mut busy = self
            .gate
            .busy
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        *busy = false;
        self.gate.ready.notify_one();
    }
}

#[derive(Default)]
struct SessionsInner {
    /// Non-active sessions, keyed by generated id. The active session lives in
    /// the app's `Mutex<VaultSession>` and is never duplicated here.
    parked: HashMap<String, VaultSession>,
    /// Parked ids in park order; the last entry is the next promoted session.
    order: Vec<String>,
    /// Id of the session currently held by the active `VaultSession`.
    active_id: Option<String>,
    /// Runtime URL-match mode shared by every current and future session.
    /// This mirrors `rpc.matchByRegistrableDomain`; keeping it on the
    /// registry prevents parked or newly opened tabs from reverting to the
    /// `VaultSession` default.
    match_registrable_domain: bool,
    /// KeePassRPC SRP session-key lifetime in seconds (`0` = never), mirroring
    /// `rpc.sessionTimeoutSecs`; same registry-level reasoning as the match
    /// mode above.
    rpc_session_timeout_secs: u64,
    local_backup: crate::config::LocalBackupSettings,
    next_id: u64,
}

impl SessionsInner {
    fn alloc_id(&mut self) -> String {
        self.next_id += 1;
        format!("s{}", self.next_id)
    }
}

/// Run `operation` with a panic converted into `Err(on_panic)`.
///
/// `with_session_mut` and friends run the caller-supplied closure *while holding*
/// the registry mutex, and their callers already hold the active-session mutex.
/// An unwinding closure therefore poisons both, and every later `lock()` on this
/// path maps the poison to "数据库锁已损坏" — the app keeps rendering but every
/// vault operation fails until restart. The bridge and RPC servers already guard
/// their handlers for exactly this reason (`bridge/server.rs` keeps the guard
/// outside the `catch_unwind` closure for the same reason); the IPC command path
/// did not, so this brings it in line.
fn run_guarded<T, E>(operation: impl FnOnce() -> Result<T, E>, on_panic: E) -> Result<T, E> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(operation)) {
        Ok(result) => result,
        Err(_) => {
            eprintln!("[vault] session operation panicked; reported as a command error");
            Err(on_panic)
        }
    }
}

/// Managed state backing multi-database tabs. All methods follow the lock
/// order `active mutex -> registry` so callers that hold the active session
/// lock first never deadlock against registry operations.
#[derive(Default)]
pub struct VaultSessions {
    inner: Mutex<SessionsInner>,
    persistence: Arc<PersistenceGate>,
    pub(super) closing: std::sync::atomic::AtomicBool,
    active_end: super::session_end::SessionEndSignals,
}

impl VaultSessions {
    /// Nonsecret complete workspace identity. Caller holds the active mutex;
    /// closing admission may already be set while checking the same identity.
    pub(crate) fn workspace_lock_origins(
        &self,
        active: &VaultSession,
    ) -> Result<Vec<(String, uuid::Uuid)>, String> {
        let inner = self.inner.lock().map_err(|_| "SYSTEM_LOCK_UNAVAILABLE")?;
        let mut origins = Vec::new();
        if let Some(id) = inner.active_id.as_ref().filter(|_| active.is_open()) {
            origins.push((id.clone(), active.history_lifetime));
        }
        for (id, session) in &inner.parked {
            if session.is_open() {
                origins.push((id.clone(), session.history_lifetime));
            }
        }
        if origins.len() > 1024 {
            return Err("SYSTEM_LOCK_LIMIT".into());
        }
        origins.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        Ok(origins)
    }
    /// WndProc admission skips a busy registry instead of waiting. The active
    /// mutex is already held; bound allocation before copying any session IDs.
    #[cfg(target_os = "windows")]
    pub(crate) fn try_workspace_lock_origins(
        &self,
        active: &VaultSession,
    ) -> Option<Vec<(String, uuid::Uuid)>> {
        let inner = self.inner.try_lock().ok()?;
        if inner.parked.len() > 1024 {
            return None;
        }
        let mut origins = Vec::with_capacity(inner.parked.len() + 1);
        if let Some(id) = inner.active_id.as_ref().filter(|_| active.is_open()) {
            if id.is_empty() || id.len() > 128 {
                return None;
            }
            origins.push((id.clone(), active.history_lifetime));
        }
        for (id, session) in &inner.parked {
            if session.is_open() {
                if id.is_empty() || id.len() > 128 {
                    return None;
                }
                origins.push((id.clone(), session.history_lifetime));
            }
        }
        if origins.len() > 1024 {
            return None;
        }
        origins.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        Some(origins)
    }

    /// Input origins remain valid in either the active or parked slot. The
    /// caller holds the active mutex, and any close admission stops input.
    #[cfg(desktop)]
    pub(crate) fn autotype_origin_current(
        &self,
        active: &VaultSession,
        origin: (uuid::Uuid, u64),
    ) -> bool {
        if self.closing.load(std::sync::atomic::Ordering::Acquire) {
            return false;
        }
        let Ok(inner) = self.inner.lock() else {
            return false;
        };
        let matches =
            |session: &VaultSession| session.is_open() && session.autotype_origin() == origin;
        matches(active) || inner.parked.values().any(matches)
    }

    pub(crate) fn entry_menu_action_allowed(&self) -> bool {
        !self.closing.load(std::sync::atomic::Ordering::Acquire)
    }
    /// Caller holds the active mutex. All open databases are projected under
    /// one registry read; no active switching or credential reads occur.
    pub(crate) fn entry_menu_databases(
        &self,
        active: &VaultSession,
    ) -> Result<Vec<super::entry_menu::EntryMenuDatabase>, String> {
        if self.closing.load(std::sync::atomic::Ordering::Acquire) {
            return Err("VAULT_CLOSE_BUSY:".into());
        }
        let inner = self.inner.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        let mut remaining = super::entry_menu::MAX_MENU_NODES;
        let mut databases = Vec::new();
        if let Some(id) = &inner.active_id {
            if active.is_open() {
                databases.push(active.entry_menu_database(id, &mut remaining)?);
            }
        }
        for id in &inner.order {
            if let Some(session) = inner.parked.get(id).filter(|session| session.is_open()) {
                databases.push(session.entry_menu_database(id, &mut remaining)?);
            }
        }
        Ok(databases)
    }

    /// Repeated close-after-copy admission can inspect a parked origin without
    /// activating it. The caller holds the active mutex before this registry.
    pub(crate) fn entry_menu_origin_current(
        &self,
        active: &VaultSession,
        session_id: &str,
        origin: (uuid::Uuid, u64),
    ) -> bool {
        let Ok(inner) = self.inner.lock() else {
            return false;
        };
        if inner.active_id.as_deref() == Some(session_id) {
            active.entry_menu_origin_matches(origin)
        } else {
            inner
                .parked
                .get(session_id)
                .is_some_and(|session| session.entry_menu_origin_matches(origin))
        }
    }
    pub(crate) fn is_closing(&self) -> bool {
        self.closing.load(std::sync::atomic::Ordering::Acquire)
    }

    pub(crate) fn quick_find_closing(&self) -> bool {
        self.closing.load(std::sync::atomic::Ordering::Acquire)
    }
    /// Background checks skip busy writers instead of delaying an explicit save.
    pub(crate) fn try_acquire_persistence(&self) -> Option<PersistencePermit> {
        let mut busy = self
            .persistence
            .busy
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if *busy {
            return None;
        }
        *busy = true;
        Some(PersistencePermit {
            gate: self.persistence.clone(),
        })
    }
    /// Runtime preference snapshot for active, parked and future local saves.
    pub(crate) fn set_local_backup(
        &self,
        active: &mut VaultSession,
        settings: &crate::config::LocalBackupSettings,
    ) -> Result<(), String> {
        let mut inner = self.inner.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        active.local_backup = settings.clone();
        for session in inner.parked.values_mut() {
            session.local_backup = settings.clone();
        }
        inner.local_backup = settings.clone();
        Ok(())
    }
    /// Caller holds the active mutex. Unlike display summaries, failure is
    /// explicit so a poisoned registry cannot look like an empty workspace.
    pub(crate) fn close_session_ids(&self) -> Result<Vec<String>, String> {
        let inner = self.inner.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        let mut ids: Vec<_> = inner
            .active_id
            .iter()
            .chain(inner.parked.keys())
            .cloned()
            .collect();
        ids.sort();
        Ok(ids)
    }

    /// Caller holds the active mutex. Keep registry admission locked while an
    /// empty-workspace cleanup runs, so a late open cannot inherit its effects.
    #[cfg(desktop)]
    pub(crate) fn with_empty_workspace<T>(
        &self,
        active: &VaultSession,
        action: impl FnOnce() -> T,
    ) -> Option<T> {
        let inner = self.inner.lock().ok()?;
        if active.is_open() || inner.active_id.is_some() || !inner.parked.is_empty() {
            return None;
        }
        let result = action();
        drop(inner);
        Some(result)
    }
    /// Observe this active lifetime, with no key/password in observer state.
    /// Caller must hold the active mutex. Callbacks never acquire vault/lifetime
    /// locks and run after the registry and observer mutexes are released.
    pub(crate) fn watch_active_end(
        &self,
        callback: impl FnOnce() + Send + 'static,
    ) -> Arc<super::SessionEndSignal> {
        self.active_end.watch(callback)
    }

    /// Serialize prepare/persist/complete transactions across every runtime
    /// writer. The permit does not hold either session lock, so UI reads and
    /// in-memory edits remain responsive while storage work runs.
    pub(crate) fn acquire_persistence(&self) -> Result<PersistencePermit, String> {
        self.persistence.acquire()
    }

    /// Async acquisition uses the blocking pool while waiting on the process-
    /// local condition variable; the owned permit can then span `.await`.
    /// The wait is bounded, so a stalled remote save cannot pin a blocking-pool
    /// thread indefinitely.
    pub(crate) async fn acquire_persistence_async(&self) -> Result<PersistencePermit, String> {
        let gate = self.persistence.clone();
        tokio::task::spawn_blocking(move || gate.acquire())
            .await
            .map_err(|error| format!("数据库持久化门禁任务异常: {error}"))?
    }

    /// Apply the configured URL-match mode to the active slot, every parked
    /// session and all sessions opened later. The caller holds the active
    /// mutex first, preserving the registry's global lock order.
    pub(crate) fn set_match_registrable_domain(
        &self,
        active: &mut VaultSession,
        enabled: bool,
    ) -> Result<(), String> {
        let mut inner = self.inner.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        active.match_registrable_domain = enabled;
        for session in inner.parked.values_mut() {
            session.match_registrable_domain = enabled;
        }
        inner.match_registrable_domain = enabled;
        Ok(())
    }

    /// Apply the configured SRP session-key lifetime to the active slot,
    /// every parked session and all sessions opened later. Lowering the
    /// timeout re-arms the countdown immediately; raising it or setting `0`
    /// clears a pending expiry.
    pub(crate) fn set_rpc_session_timeout(
        &self,
        active: &mut VaultSession,
        secs: u64,
    ) -> Result<(), String> {
        let mut inner = self.inner.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        active.rpc_session_timeout_secs = secs;
        for session in inner.parked.values_mut() {
            session.rpc_session_timeout_secs = secs;
            session.reset_rpc_key_expiry();
        }
        inner.rpc_session_timeout_secs = secs;
        active.reset_rpc_key_expiry();
        Ok(())
    }

    /// Id of the backend-active session. Browser integration, RPC and the
    /// global hotkey intentionally use only this session; renderer commands
    /// should instead pass their captured tab id to `with_session_mut`.
    pub(crate) fn active_id(&self) -> Option<String> {
        self.inner
            .lock()
            .ok()
            .and_then(|inner| inner.active_id.clone())
    }

    /// Run one operation against a stable session id. Long-running commands
    /// use this for both their prepare and completion phases so switching tabs
    /// while persistence is in flight cannot complete against a different
    /// active database.
    pub(crate) fn with_session_mut<T>(
        &self,
        active: &mut VaultSession,
        session_id: Option<&str>,
        operation: impl FnOnce(&mut VaultSession) -> Result<T, String>,
    ) -> Result<T, String> {
        self.with_resolved_session_mut(active, session_id, operation)
            .map(|(_, result)| result)
    }

    /// Variant of `with_session_mut` for subsystems with their own structured
    /// error type (for example KeePassRPC JSON-RPC errors). Registry lookup
    /// failures are mapped by the caller without flattening operation errors.
    pub(crate) fn with_session_mut_result<T, E>(
        &self,
        active: &mut VaultSession,
        session_id: &str,
        map_registry_error: impl Fn(String) -> E,
        operation: impl FnOnce(&mut VaultSession) -> Result<T, E>,
    ) -> Result<T, E> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| map_registry_error("数据库锁已损坏".to_owned()))?;
        if inner.active_id.as_deref() == Some(session_id) {
            run_guarded(
                || operation(active),
                map_registry_error("数据库操作内部错误".to_owned()),
            )
        } else {
            let session = inner
                .parked
                .get_mut(session_id)
                .ok_or_else(|| map_registry_error("找不到数据库会话".to_owned()))?;
            run_guarded(
                || operation(session),
                map_registry_error("数据库操作内部错误".to_owned()),
            )
        }
    }

    /// Resolve the default active session exactly once and return its stable
    /// id together with the operation result. Prepare phases use this when the
    /// IPC argument is omitted, then pass the returned id to every later
    /// completion/failure phase.
    pub(crate) fn with_resolved_session_mut<T>(
        &self,
        active: &mut VaultSession,
        session_id: Option<&str>,
        operation: impl FnOnce(&mut VaultSession) -> Result<T, String>,
    ) -> Result<(String, T), String> {
        let mut inner = self.inner.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        let target = match session_id {
            Some(id) => id.to_owned(),
            None => inner
                .active_id
                .clone()
                .ok_or_else(|| "没有打开的数据库".to_owned())?,
        };
        let result = if inner.active_id.as_deref() == Some(target.as_str()) {
            run_guarded(|| operation(active), "数据库操作内部错误".to_owned())?
        } else {
            let session = inner
                .parked
                .get_mut(&target)
                .ok_or_else(|| "找不到数据库会话".to_owned())?;
            run_guarded(|| operation(session), "数据库操作内部错误".to_owned())?
        };
        Ok((target, result))
    }

    /// Export while reserving every open database/mirror destination. The
    /// active and registry locks keep that location set stable through writing.
    pub(crate) fn with_export_session<T>(
        &self,
        active: &mut VaultSession,
        session_id: &str,
        operation: impl FnOnce(&mut VaultSession, &[std::path::PathBuf]) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut inner = self
            .inner
            .lock()
            .map_err(|_| "EXPORT_CANCELLED".to_owned())?;
        let mut locations = active.export_reserved_paths();
        for parked in inner.parked.values() {
            locations.extend(parked.export_reserved_paths());
        }
        if inner.active_id.as_deref() == Some(session_id) {
            run_guarded(
                || operation(active, &locations),
                "EXPORT_KDBX_FAILED".to_owned(),
            )
        } else {
            let target = inner.parked.get_mut(session_id).ok_or("EXPORT_CANCELLED")?;
            run_guarded(
                || operation(target, &locations),
                "EXPORT_KDBX_FAILED".to_owned(),
            )
        }
    }

    /// Resolve an optional renderer id to a stable session id without running
    /// an operation. Deferred capabilities use this to validate ownership
    /// before acquiring the addressed session for their mutation.
    pub(crate) fn resolve_id(&self, session_id: Option<&str>) -> Result<String, String> {
        let inner = self.inner.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        match session_id {
            Some(id) if inner.active_id.as_deref() == Some(id) || inner.parked.contains_key(id) => {
                Ok(id.to_owned())
            }
            Some(_) => Err("找不到数据库会话".to_owned()),
            None => inner
                .active_id
                .clone()
                .ok_or_else(|| "没有打开的数据库".to_owned()),
        }
    }

    /// Adopt a freshly opened database as the active session. The previously
    /// active session (if any) is parked under a new id and stays decrypted.
    /// `adopt` runs on a fresh session first, so a failed open leaves the
    /// current active session untouched.
    pub fn open(
        &self,
        active: &mut VaultSession,
        adopt: impl FnOnce(&mut VaultSession) -> Result<VaultState, String>,
    ) -> Result<VaultOpenResult, String> {
        // A session owns credentials before registry insertion. Wipe them on
        // adoption failure, registry poison or unwind until ownership transfers.
        struct Unregistered(VaultSession);
        impl Drop for Unregistered {
            fn drop(&mut self) {
                self.0.close();
            }
        }
        let mut pending = Unregistered(VaultSession::default());
        let fresh = &mut pending.0;
        let state = adopt(fresh)?;
        let mut inner = self.inner.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        fresh.match_registrable_domain = inner.match_registrable_domain;
        fresh.rpc_session_timeout_secs = inner.rpc_session_timeout_secs;
        fresh.local_backup = inner.local_backup.clone();
        // `close_all(..., keep_rpc = true)` leaves the active slot as a
        // locked RPC-key carrier. Move those keys only after the next vault
        // has opened successfully; a failed unlock must keep them available
        // for retry, while bridge keys and vault secrets were already wiped.
        if inner.active_id.is_none() && !active.is_open() {
            fresh.rpc_keys = std::mem::take(&mut active.rpc_keys);
            // Unlock: restart the session-key countdown from now.
            fresh.reset_rpc_key_expiry();
        }
        // Park the current active session under its existing id so ids stay
        // stable for the frontend across tab switches.
        if let Some(current_id) = inner.active_id.take() {
            inner
                .parked
                .insert(current_id.clone(), std::mem::take(active));
            inner.order.push(current_id);
        }
        let id = inner.alloc_id();
        *active = std::mem::take(fresh);
        inner.active_id = Some(id.clone());
        drop(inner);
        self.active_end.finish();
        Ok(VaultOpenResult {
            session_id: id,
            state,
        })
    }

    /// Close the addressed session (default: active). Closing the active
    /// session promotes the most recently parked one, so at least one vault
    /// stays open when others remain.
    pub fn close(
        &self,
        active: &mut VaultSession,
        session_id: Option<&str>,
    ) -> Result<String, String> {
        let mut inner = self.inner.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        let target = match session_id {
            Some(id) => id.to_owned(),
            None => inner
                .active_id
                .clone()
                .ok_or_else(|| "没有打开的数据库".to_owned())?,
        };
        if inner.active_id.as_deref() == Some(target.as_str()) {
            // Closing a tab discards that session permanently. The
            // keep-after-lock setting applies only to the lock lifecycle.
            active.close();
            inner.active_id = None;
            if let Some(promoted) = inner.order.pop() {
                if let Some(session) = inner.parked.remove(&promoted) {
                    *active = session;
                    inner.active_id = Some(promoted);
                }
            }
            drop(inner);
            self.active_end.finish();
            Ok(target)
        } else {
            let mut removed = inner
                .parked
                .remove(&target)
                .ok_or_else(|| "找不到数据库会话".to_owned())?;
            inner.order.retain(|id| id != &target);
            removed.close();
            Ok(target)
        }
    }

    /// Close every open session (active + parked) and wipe secrets. Used by
    /// the lock path so idle/manual lock never leaves other tabs decrypted.
    pub fn close_all(&self, active: &mut VaultSession, keep_rpc: bool) -> Result<(), String> {
        let mut inner = self.inner.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        if keep_rpc {
            active.close_keeping_rpc_session();
        } else {
            active.close();
        }
        for (_, mut session) in inner.parked.drain() {
            // RPC intentionally serves only the active tab. Parked keys
            // cannot be reused after lock and must be explicitly wiped.
            session.close();
        }
        inner.order.clear();
        inner.active_id = None;
        drop(inner);
        self.active_end.finish();
        Ok(())
    }

    /// Read the addressed session's state (default: active). The active
    /// session's own id resolves to the active session too — the frontend
    /// always addresses the current tab by its id, so rejecting it would
    /// break every post-mutation refresh (reported as "找不到数据库会话"
    /// after a favicon download).
    pub fn state(
        &self,
        active: &mut VaultSession,
        session_id: Option<&str>,
    ) -> Result<Option<VaultState>, String> {
        match session_id {
            Some(id) => {
                let mut inner = self.inner.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
                if inner.active_id.as_deref() == Some(id) {
                    return active.state();
                }
                let session = inner
                    .parked
                    .get_mut(id)
                    .ok_or_else(|| "找不到数据库会话".to_owned())?;
                session.state()
            }
            None => active.state(),
        }
    }

    /// Switch the active session to a parked one: the current active session
    /// is parked under its existing id and the addressed parked session moves
    /// into the active slot. Returns the newly active state.
    pub fn switch_active(
        &self,
        active: &mut VaultSession,
        session_id: &str,
    ) -> Result<VaultState, String> {
        let mut inner = self.inner.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
        // Switching is idempotent. Frontend requests are serialized, but an
        // already-completed topology change (open/close or a retried invoke)
        // may make the requested id active before this call reaches us.
        if inner.active_id.as_deref() == Some(session_id) {
            return active.state()?.ok_or_else(|| "数据库会话未打开".to_owned());
        }
        // Remove the target in one step so no second lookup can diverge from
        // the existence check; validation happens on the removed session so a
        // failure must put it back before returning.
        let mut target = inner
            .parked
            .remove(session_id)
            .ok_or_else(|| "找不到数据库会话".to_owned())?;
        // Validate before mutating so a failure leaves both sessions intact.
        let state = match target.state() {
            Ok(Some(state)) => state,
            Ok(None) => {
                inner.parked.insert(session_id.to_owned(), target);
                return Err("数据库会话未打开".to_owned());
            }
            Err(e) => {
                inner.parked.insert(session_id.to_owned(), target);
                return Err(e);
            }
        };
        if let Some(current_id) = inner.active_id.take() {
            inner
                .parked
                .insert(current_id.clone(), std::mem::take(active));
            inner.order.push(current_id);
        }
        *active = target;
        inner.active_id = Some(session_id.to_owned());
        inner.order.retain(|id| id != session_id);
        drop(inner);
        self.active_end.finish();
        Ok(state)
    }

    /// All open sessions for the tab bar: active first, then parked in park
    /// order.
    pub fn list(&self, active: &VaultSession) -> Vec<SessionInfo> {
        let inner = match self.inner.lock() {
            Ok(inner) => inner,
            Err(_) => return Vec::new(),
        };
        let mut sessions = Vec::new();
        if let (Some(id), Some((path, file_name, dirty))) =
            (inner.active_id.as_ref(), active.tab_summary())
        {
            sessions.push(SessionInfo {
                session_id: id.clone(),
                file_name,
                path,
                dirty,
            });
        }
        for id in &inner.order {
            if let Some(session) = inner.parked.get(id) {
                if let Some((path, file_name, dirty)) = session.tab_summary() {
                    sessions.push(SessionInfo {
                        session_id: id.clone(),
                        file_name,
                        path,
                        dirty,
                    });
                }
            }
        }
        sessions
    }

    /// Whether any session (active or parked) is open.
    pub fn any_open(&self, active: &VaultSession) -> bool {
        let has_parked = self
            .inner
            .lock()
            .map(|inner| !inner.parked.is_empty() || inner.active_id.is_some())
            .unwrap_or(false);
        has_parked || active.is_open()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vault::{
        persist_remote_refresh, persist_save, persist_save_with_db, DatabaseSettingsPatch,
        EntryInput, RemoteMode, WritableDatabaseCipher, DEFAULT_BACKUP_TEMPLATE,
    };
    use tempfile::TempDir;

    #[test]
    fn inactive_close_idempotent_switch_and_failed_changes_keep_active_observers() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        let parked = registry
            .open(&mut active, create_vault(&dir, "first.kdbx"))
            .unwrap()
            .session_id;
        let current = registry
            .open(&mut active, create_vault(&dir, "second.kdbx"))
            .unwrap()
            .session_id;
        let ended = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let count = Arc::clone(&ended);
        let signal = registry.watch_active_end(move || {
            count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        });
        assert!(registry
            .open(&mut active, |_| Err("synthetic open failure".into()))
            .is_err());
        assert!(registry.switch_active(&mut active, "missing").is_err());
        registry.switch_active(&mut active, &current).unwrap();
        registry.close(&mut active, Some(&parked)).unwrap();
        assert!(signal.is_pending());
        assert_eq!(ended.load(std::sync::atomic::Ordering::Relaxed), 0);
        registry.close_all(&mut active, true).unwrap();
        registry.close_all(&mut active, true).unwrap();
        assert!(!signal.is_pending());
        drop(signal);
        assert_eq!(ended.load(std::sync::atomic::Ordering::Relaxed), 1);
    }

    #[test]
    fn observer_runs_outside_registry_lock_and_panic_does_not_poison_active_vault() {
        let dir = TempDir::new().unwrap();
        let registry = Arc::new(VaultSessions::default());
        let active = Mutex::new(VaultSession::default());
        registry
            .open(
                &mut active.lock().unwrap(),
                create_vault(&dir, "first.kdbx"),
            )
            .unwrap();
        let weak = Arc::downgrade(&registry);
        let notified = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let observed = Arc::clone(&notified);
        let signal = registry.watch_active_end(move || {
            let registry = weak.upgrade().unwrap();
            assert!(registry.inner.try_lock().is_ok());
            observed.store(true, std::sync::atomic::Ordering::Relaxed);
            panic!("synthetic observer failure");
        });
        registry
            .close_all(&mut active.lock().unwrap(), false)
            .unwrap();
        assert!(notified.load(std::sync::atomic::Ordering::Relaxed));
        assert!(!signal.is_pending());
        registry
            .open(&mut active.lock().unwrap(), create_vault(&dir, "next.kdbx"))
            .unwrap();
    }

    #[test]
    fn persistence_gate_serializes_runtime_writers() {
        let registry = Arc::new(VaultSessions::default());
        let first = registry.acquire_persistence().expect("first permit");
        let (attempting_tx, attempting_rx) = std::sync::mpsc::channel();
        let (entered_tx, entered_rx) = std::sync::mpsc::channel();
        let registry_worker = registry.clone();
        let worker = std::thread::spawn(move || {
            attempting_tx.send(()).unwrap();
            // Unwrap: holding the `Result` would drop the permit immediately and
            // the gate would not actually be taken.
            let _second = registry_worker
                .acquire_persistence()
                .expect("second permit");
            entered_tx.send(()).unwrap();
        });

        attempting_rx.recv().unwrap();
        assert!(entered_rx
            .recv_timeout(std::time::Duration::from_millis(25))
            .is_err());
        drop(first);
        entered_rx
            .recv_timeout(std::time::Duration::from_secs(1))
            .unwrap();
        worker.join().unwrap();
    }

    #[test]
    fn a_panicking_operation_does_not_poison_the_registry() {
        // The registry mutex is held while the caller's closure runs, and the
        // caller already holds the active-session mutex. Without a panic guard
        // one unwinding operation poisons both, and every later vault command
        // fails with "数据库锁已损坏" until the app restarts.
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        registry
            .open(&mut active, create_vault(&dir, "panic.kdbx"))
            .unwrap();

        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            registry.with_session_mut(&mut active, None, |_target| -> Result<(), String> {
                panic!("simulated protocol bug")
            })
        }));
        // The panic is converted into a command error, not left to unwind out of
        // the registry lock.
        assert!(
            matches!(outcome, Ok(Err(message)) if message == "数据库操作内部错误"),
            "a panic must surface as an error, not unwind past the lock"
        );

        // Both the registry and the active session must still be usable.
        assert!(registry.any_open(&active));
        assert!(registry.active_id().is_some());
        assert!(registry.state(&mut active, None).unwrap().is_some());
        // A later command on the same session still works.
        registry
            .with_session_mut(&mut active, None, |target| {
                Ok(target.tab_summary().is_some())
            })
            .unwrap();
    }

    #[test]
    fn a_panicking_operation_reports_an_error_on_the_result_path() {
        use crate::rpc::RpcError;
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        let session_id = registry
            .open(&mut active, create_vault(&dir, "panic-result.kdbx"))
            .unwrap()
            .session_id;
        let outcome = registry.with_session_mut_result(
            &mut active,
            &session_id,
            RpcError::InvalidMessage,
            |_target| -> Result<(), RpcError> { panic!("simulated protocol bug") },
        );
        assert!(
            matches!(outcome, Err(RpcError::InvalidMessage(message)) if message == "数据库操作内部错误"),
            "a panic must surface as a structured error, not a poisoned lock"
        );
        assert!(registry.state(&mut active, None).unwrap().is_some());
    }

    fn create_vault<'a>(
        dir: &'a TempDir,
        name: &'a str,
    ) -> impl FnOnce(&mut VaultSession) -> Result<VaultState, String> + 'a {
        move |fresh| {
            let path = dir.path().join(name);
            fresh.create(&path, "master", "Aes", "Aes256", "None", None)
        }
    }

    #[test]
    fn keyfile_adoption_refusal_and_unwind_keep_the_registered_session() {
        let dir = TempDir::new().unwrap();
        let keyfile = dir.path().join("synthetic-factor.key");
        let candidate_path = dir.path().join("candidate.kdbx");
        std::fs::write(&keyfile, [5u8; 32]).unwrap();
        let mut candidate = VaultSession::default();
        candidate
            .create(
                &candidate_path,
                "synthetic-new",
                "Aes",
                "Aes256",
                "None",
                Some(&keyfile),
            )
            .unwrap();
        candidate.close();
        let candidate_bytes = std::fs::read(&candidate_path).unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        let registered = registry
            .open(&mut active, create_vault(&dir, "active.kdbx"))
            .unwrap();
        let previous = active.require_db().unwrap().clone();
        let previous_path = active.path.clone();
        for unwind in [false, true] {
            let attempt = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                registry.open(&mut active, |fresh| {
                    fresh.open(&candidate_path, "synthetic-new", Some(&keyfile))?;
                    assert!(fresh.is_open());
                    if unwind {
                        panic!("synthetic refusal after keyfile adoption");
                    }
                    Err("synthetic refusal after keyfile adoption".into())
                })
            }));
            if unwind {
                assert!(attempt.is_err());
            } else {
                assert!(attempt.unwrap().is_err());
            }
            assert_eq!(active.require_db().unwrap(), &previous);
            assert_eq!(active.path, previous_path);
            assert!(active.password.as_deref() == Some("master"));
            assert!(active.keyfile.is_none());
            let inner = registry.inner.lock().unwrap();
            assert_eq!(
                inner.active_id.as_deref(),
                Some(registered.session_id.as_str())
            );
            assert!(inner.parked.is_empty());
            assert!(inner.order.is_empty());
            assert_eq!(std::fs::read(&candidate_path).unwrap(), candidate_bytes);
        }
        registry.close_all(&mut active, false).unwrap();
    }

    #[test]
    fn opening_second_vault_parks_first_and_close_promotes() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();

        let first = registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        assert_eq!(active.state().unwrap().unwrap().file_name, "a.kdbx");
        assert!(registry.any_open(&active));

        let second = registry
            .open(&mut active, create_vault(&dir, "b.kdbx"))
            .unwrap();
        assert_eq!(active.state().unwrap().unwrap().file_name, "b.kdbx");
        assert_ne!(first.session_id, second.session_id);
        // The parked first session is still readable by id.
        let parked = registry
            .state(&mut active, Some(&first.session_id))
            .unwrap()
            .unwrap();
        assert_eq!(parked.file_name, "a.kdbx");
        // Closing the active session promotes the parked one.
        registry
            .close(&mut active, Some(&second.session_id))
            .unwrap();
        let promoted = registry.state(&mut active, None).unwrap().unwrap();
        assert_eq!(promoted.file_name, "a.kdbx");
        assert!(registry.any_open(&active));

        registry.close(&mut active, None).unwrap();
        assert!(registry.state(&mut active, None).unwrap().is_none());
        assert!(!registry.any_open(&active));
    }

    #[test]
    fn state_resolves_the_active_sessions_own_id() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();

        let first = registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        // Addressing the active session by its own id must work (the
        // frontend always passes the current tab's id); with several tabs
        // open the active id is not in `parked`.
        let current = registry
            .state(&mut active, Some(&first.session_id))
            .unwrap()
            .unwrap();
        assert_eq!(current.file_name, "a.kdbx");

        let second = registry
            .open(&mut active, create_vault(&dir, "b.kdbx"))
            .unwrap();
        let current = registry
            .state(&mut active, Some(&second.session_id))
            .unwrap()
            .unwrap();
        assert_eq!(current.file_name, "b.kdbx");
        // The now-parked first session still resolves by its id.
        let parked = registry
            .state(&mut active, Some(&first.session_id))
            .unwrap()
            .unwrap();
        assert_eq!(parked.file_name, "a.kdbx");
    }

    #[test]
    fn close_parked_keeps_active_and_unknown_ids_error() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();

        let first = registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        let second = registry
            .open(&mut active, create_vault(&dir, "b.kdbx"))
            .unwrap();
        // Closing the parked first session leaves the active second intact.
        registry
            .close(&mut active, Some(&first.session_id))
            .unwrap();
        let current = registry.state(&mut active, None).unwrap().unwrap();
        assert_eq!(current.file_name, "b.kdbx");

        assert!(registry.close(&mut active, Some("s999")).is_err());
        assert!(registry.state(&mut active, Some("s999")).is_err());
        // Ids stay stable when a session is parked and promoted.
        assert_eq!(first.session_id, "s1");
        assert_eq!(second.session_id, "s2");
    }

    #[test]
    fn failed_open_does_not_disturb_active_session() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();

        let err = registry
            .open(&mut active, |_fresh| Err("拒绝打开".to_owned()))
            .unwrap_err();
        assert_eq!(err, "拒绝打开");
        let current = registry.state(&mut active, None).unwrap().unwrap();
        assert_eq!(current.file_name, "a.kdbx");
        assert!(registry.any_open(&active));
    }

    #[test]
    fn switch_active_swaps_parked_and_active_with_stable_ids() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        let first = registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        let second = registry
            .open(&mut active, create_vault(&dir, "b.kdbx"))
            .unwrap();

        // Switch back to the first (parked) session.
        let state = registry
            .switch_active(&mut active, &first.session_id)
            .unwrap();
        assert_eq!(state.file_name, "a.kdbx");
        assert_eq!(
            registry
                .state(&mut active, None)
                .unwrap()
                .unwrap()
                .file_name,
            "a.kdbx"
        );
        // The previously active second session is now parked under its id.
        let parked = registry
            .state(&mut active, Some(&second.session_id))
            .unwrap()
            .unwrap();
        assert_eq!(parked.file_name, "b.kdbx");

        // Switch back; ids stay stable.
        let state = registry
            .switch_active(&mut active, &second.session_id)
            .unwrap();
        assert_eq!(state.file_name, "b.kdbx");
        assert!(registry
            .switch_active(&mut active, &first.session_id)
            .is_ok());
        assert!(registry
            .switch_active(&mut active, &second.session_id)
            .is_ok());

        // Unknown ids are rejected without mutation; the already-active id is
        // an idempotent success so retries cannot disturb the registry.
        assert!(registry.switch_active(&mut active, "s999").is_err());
        assert_eq!(
            registry
                .state(&mut active, None)
                .unwrap()
                .unwrap()
                .file_name,
            "b.kdbx"
        );
        assert_eq!(
            registry
                .switch_active(&mut active, &second.session_id)
                .unwrap()
                .file_name,
            "b.kdbx"
        );
        assert_eq!(
            registry
                .state(&mut active, None)
                .unwrap()
                .unwrap()
                .file_name,
            "b.kdbx"
        );
    }

    #[test]
    fn list_sessions_orders_active_first_and_reports_dirty() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        let first = registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        let second = registry
            .open(&mut active, create_vault(&dir, "b.kdbx"))
            .unwrap();

        // Dirty the active (second) session.
        active
            .add_entry(&EntryInput {
                group_uuid: crate::vault::ROOT_GROUP_UUID.to_owned(),
                title: "login".into(),
                username: "u".into(),
                password: "p".into(),
                url: String::new(),
                notes: String::new(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: Vec::new(),
                attachments: Vec::new(),
            })
            .unwrap();

        let sessions = registry.list(&active);
        assert_eq!(sessions.len(), 2);
        assert_eq!(sessions[0].session_id, second.session_id);
        assert_eq!(sessions[0].file_name, "b.kdbx");
        assert!(sessions[0].dirty);
        assert_eq!(sessions[1].session_id, first.session_id);
        assert_eq!(sessions[1].file_name, "a.kdbx");
        assert!(!sessions[1].dirty);

        // Switching keeps the tab order (new active first).
        registry
            .switch_active(&mut active, &first.session_id)
            .unwrap();
        let sessions = registry.list(&active);
        assert_eq!(sessions[0].session_id, first.session_id);
        assert!(!sessions[0].dirty);
        assert_eq!(sessions[1].session_id, second.session_id);
        assert!(sessions[1].dirty);
    }

    #[test]
    fn long_save_completion_stays_bound_to_originating_session() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        let first = registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        active
            .add_entry(&EntryInput {
                group_uuid: crate::vault::ROOT_GROUP_UUID.to_owned(),
                title: "a-entry".into(),
                username: "u".into(),
                password: "p".into(),
                url: String::new(),
                notes: String::new(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: Vec::new(),
                attachments: Vec::new(),
            })
            .unwrap();
        let second = registry
            .open(&mut active, create_vault(&dir, "b.kdbx"))
            .unwrap();
        active
            .add_entry(&EntryInput {
                group_uuid: crate::vault::ROOT_GROUP_UUID.to_owned(),
                title: "b-entry".into(),
                username: "u".into(),
                password: "p".into(),
                url: String::new(),
                notes: String::new(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: Vec::new(),
                attachments: Vec::new(),
            })
            .unwrap();

        registry
            .switch_active(&mut active, &first.session_id)
            .unwrap();
        let (originating_id, job) = registry
            .with_resolved_session_mut(&mut active, None, |target| target.prepare_save(false))
            .unwrap();
        assert_eq!(originating_id, first.session_id);
        let revision = job.revision;

        // Simulate the user switching tabs while disk/network persistence is
        // running outside the active-session lock.
        registry
            .switch_active(&mut active, &second.session_id)
            .unwrap();
        let new_hash = persist_save(job).unwrap();
        registry
            .with_session_mut(&mut active, Some(&originating_id), |target| {
                target.complete_save(revision, new_hash)
            })
            .unwrap();

        let current = registry
            .state(&mut active, Some(&second.session_id))
            .unwrap()
            .unwrap();
        assert!(current.dirty, "the newly active vault must stay dirty");
        let saved = registry
            .state(&mut active, Some(&first.session_id))
            .unwrap()
            .unwrap();
        assert!(
            !saved.dirty,
            "the originating parked vault must be marked saved"
        );
    }

    #[test]
    fn remote_refresh_completion_stays_bound_to_originating_session() {
        let dir = TempDir::new().unwrap();
        let local_dir = dir.path().join("mirror");
        let source = dir.path().join("remote-source.kdbx");
        let mut seed = VaultSession::default();
        seed.create(&source, "pw", "Aes", "Aes256", "None", None)
            .unwrap();
        let storage = crate::remote::MemoryStorage::default();
        storage.seed("vaults/a.kdbx", std::fs::read(&source).unwrap());

        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        let remote = registry
            .open(&mut active, |fresh| {
                fresh.open_remote(
                    std::sync::Arc::new(storage),
                    "vaults/a.kdbx",
                    "pw",
                    None,
                    RemoteMode::InMemory,
                    &local_dir,
                    3,
                    DEFAULT_BACKUP_TEMPLATE,
                )
            })
            .unwrap();
        let local = registry
            .open(&mut active, create_vault(&dir, "local.kdbx"))
            .unwrap();

        let (originating_id, job) = registry
            .with_resolved_session_mut(&mut active, Some(&remote.session_id), |target| {
                target.prepare_remote_refresh()
            })
            .unwrap();
        let revision = job.revision;
        let downloaded = persist_remote_refresh(job).unwrap();
        assert_eq!(
            registry.active_id().as_deref(),
            Some(local.session_id.as_str())
        );

        registry
            .with_session_mut(&mut active, Some(&originating_id), |target| {
                target.complete_remote_refresh(revision, downloaded)
            })
            .unwrap();

        assert_eq!(
            registry.active_id().as_deref(),
            Some(local.session_id.as_str())
        );
        assert_eq!(
            registry
                .state(&mut active, Some(&remote.session_id))
                .unwrap()
                .unwrap()
                .file_name,
            "a.kdbx"
        );
        assert_eq!(
            registry
                .state(&mut active, Some(&local.session_id))
                .unwrap()
                .unwrap()
                .file_name,
            "local.kdbx"
        );
    }

    #[test]
    fn database_settings_completion_stays_bound_to_originating_session() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        let first = registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        let second = registry
            .open(&mut active, create_vault(&dir, "b.kdbx"))
            .unwrap();
        let patch = DatabaseSettingsPatch {
            cipher: Some(WritableDatabaseCipher::ChaCha20),
            ..Default::default()
        };

        let (originating_id, job) = registry
            .with_resolved_session_mut(&mut active, Some(&first.session_id), |target| {
                target.prepare_database_settings_update(&patch)
            })
            .unwrap();
        let revision = job.revision;
        let (db, new_hash) = persist_save_with_db(job).unwrap();
        registry
            .with_session_mut(&mut active, Some(&originating_id), |target| {
                target.complete_database_settings_update(&patch, revision, db, new_hash)
            })
            .unwrap();

        assert_eq!(
            registry.active_id().as_deref(),
            Some(second.session_id.as_str())
        );
        assert_eq!(
            registry
                .with_session_mut(&mut active, Some(&first.session_id), |target| {
                    Ok(target.database_settings()?.unwrap().cipher)
                })
                .unwrap(),
            "ChaCha20"
        );
        assert_eq!(
            active.database_settings().unwrap().unwrap().cipher,
            "Aes256"
        );
    }

    #[test]
    fn rpc_write_completion_stays_bound_to_originating_session() {
        use crate::rpc::{RpcFieldWrite, RpcLoginWrite, RpcWriteRequest};
        use crate::vault::persist_rpc_write;

        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        let first = registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        let second = registry
            .open(&mut active, create_vault(&dir, "b.kdbx"))
            .unwrap();
        registry
            .switch_active(&mut active, &first.session_id)
            .unwrap();

        let login = RpcLoginWrite {
            title: "RPC-A".to_owned(),
            urls: vec!["https://rpc-a.example".to_owned()],
            http_realm: String::new(),
            icon_image_data: String::new(),
            form_field_list: vec![
                RpcFieldWrite {
                    id: "u".to_owned(),
                    name: "user".to_owned(),
                    display_name: "User".to_owned(),
                    field_type: "FFTusername".to_owned(),
                    value: "alice".to_owned(),
                    page: 0,
                },
                RpcFieldWrite {
                    id: "p".to_owned(),
                    name: "password".to_owned(),
                    display_name: "Password".to_owned(),
                    field_type: "FFTpassword".to_owned(),
                    value: "rpc-secret".to_owned(),
                    page: 0,
                },
            ],
        };
        let job = registry
            .with_session_mut_result(
                &mut active,
                &first.session_id,
                |error| error,
                |target| {
                    target
                        .prepare_rpc_write(RpcWriteRequest::Add {
                            login,
                            parent_uuid: String::new(),
                        })
                        .map_err(|error| format!("{error:?}"))
                },
            )
            .unwrap();

        registry
            .switch_active(&mut active, &second.session_id)
            .unwrap();
        let persisted = persist_rpc_write(job).unwrap();
        registry
            .with_session_mut_result(
                &mut active,
                &first.session_id,
                |error| error,
                |target| {
                    target
                        .complete_rpc_write(persisted)
                        .map_err(|error| format!("{error:?}"))
                },
            )
            .unwrap();

        assert_eq!(
            registry.active_id().as_deref(),
            Some(second.session_id.as_str())
        );
        let first_state = registry
            .state(&mut active, Some(&first.session_id))
            .unwrap()
            .unwrap();
        assert!(first_state
            .root
            .entries
            .iter()
            .any(|entry| entry.title == "RPC-A"));
        let second_state = registry
            .state(&mut active, Some(&second.session_id))
            .unwrap()
            .unwrap();
        assert!(second_state.root.entries.is_empty());
    }

    #[test]
    fn addressed_mutation_isolates_identical_vault_copies() {
        let dir = TempDir::new().unwrap();
        let source = dir.path().join("source.kdbx");
        let copy = dir.path().join("copy.kdbx");

        // Create one database with an entry, save it, then duplicate the file.
        // Both sessions therefore contain the exact same entry/group UUIDs —
        // the case where an incorrectly routed command can silently succeed.
        let mut seed = VaultSession::default();
        seed.create(&source, "master", "Aes", "Aes256", "None", None)
            .unwrap();
        let seeded = seed
            .add_entry(&EntryInput {
                group_uuid: crate::vault::ROOT_GROUP_UUID.to_owned(),
                title: "same-entry".into(),
                username: "u".into(),
                password: "p".into(),
                url: String::new(),
                notes: String::new(),
                totp: None,
                expires: None,
                custom_icon: None,
                custom_icon_fallback: None,
                icon: Some(None),
                color: None,
                tags: None,
                custom_fields: Vec::new(),
                attachments: Vec::new(),
            })
            .unwrap();
        let uuid = seeded.root.entries[0].uuid.clone();
        seed.save().unwrap();
        std::fs::copy(&source, &copy).unwrap();
        seed.close();

        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        let first = registry
            .open(&mut active, |fresh| fresh.open(&source, "master", None))
            .unwrap();
        let second = registry
            .open(&mut active, |fresh| fresh.open(&copy, "master", None))
            .unwrap();
        assert_eq!(
            registry.active_id().as_deref(),
            Some(second.session_id.as_str())
        );

        registry
            .with_session_mut(&mut active, Some(&first.session_id), |target| {
                target.toggle_favorite_delta(&uuid).map(|_| ())
            })
            .unwrap();

        let first_state = registry
            .state(&mut active, Some(&first.session_id))
            .unwrap()
            .unwrap();
        let second_state = registry
            .state(&mut active, Some(&second.session_id))
            .unwrap()
            .unwrap();
        assert!(first_state.root.entries[0].favorite);
        assert!(!second_state.root.entries[0].favorite);
    }

    #[test]
    fn close_all_locks_every_session_and_clears_registry() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        let first = registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        let second = registry
            .open(&mut active, create_vault(&dir, "b.kdbx"))
            .unwrap();
        assert!(registry.any_open(&active));

        registry.close_all(&mut active, false).unwrap();
        assert!(!active.is_open());
        assert!(registry
            .state(&mut active, Some(&first.session_id))
            .is_err());
        assert!(registry
            .state(&mut active, Some(&second.session_id))
            .is_err());
        assert!(!registry.any_open(&active));
        assert!(registry.list(&active).is_empty());

        // A fresh open after lock starts from an empty registry.
        let again = registry
            .open(&mut active, create_vault(&dir, "c.kdbx"))
            .unwrap();
        assert_eq!(again.session_id, "s3");
    }

    #[test]
    fn closing_a_tab_always_wipes_its_rpc_keys() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();
        let opened = registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        active.rpc_keys.insert("kee".into(), vec![7; 32]);

        registry
            .close(&mut active, Some(&opened.session_id))
            .unwrap();

        assert!(!active.is_open());
        assert!(active.rpc_keys.is_empty());
    }

    #[test]
    fn lock_keeps_only_active_rpc_keys_and_transfers_them_after_unlock() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();

        registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        active.rpc_keys.insert("parked-client".into(), vec![1; 32]);
        registry
            .open(&mut active, create_vault(&dir, "b.kdbx"))
            .unwrap();
        active.rpc_keys.insert("active-client".into(), vec![2; 32]);

        registry.close_all(&mut active, true).unwrap();
        assert!(!active.is_open());
        assert_eq!(active.rpc_keys.get("active-client"), Some(&vec![2; 32]));
        assert!(!active.rpc_keys.contains_key("parked-client"));

        // A failed unlock leaves the retained key available for retry.
        assert!(registry
            .open(&mut active, |_fresh| Err("wrong password".to_owned()))
            .is_err());
        assert!(active.rpc_keys.contains_key("active-client"));

        registry
            .open(&mut active, create_vault(&dir, "reopened.kdbx"))
            .unwrap();
        assert!(active.is_open());
        assert_eq!(active.rpc_keys.get("active-client"), Some(&vec![2; 32]));
        assert!(!active.rpc_keys.contains_key("parked-client"));
    }

    #[test]
    fn rpc_session_timeout_applies_everywhere_and_resets_on_unlock() {
        use crate::rpc::RpcHost;
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();

        // Configured before any vault opens: future sessions inherit it.
        registry.set_rpc_session_timeout(&mut active, 3600).unwrap();
        registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        assert_eq!(active.rpc_session_timeout_secs, 3600);

        // Registering a key arms the countdown.
        active.register_rpc_key("kee", vec![7; 32]);
        let armed = active.rpc_keys_expiry.unwrap();

        // Lock keeps the keys; unlock restarts the countdown from now.
        registry.close_all(&mut active, true).unwrap();
        registry
            .open(&mut active, create_vault(&dir, "b.kdbx"))
            .unwrap();
        assert_eq!(active.rpc_keys.get("kee"), Some(&vec![7; 32]));
        let reset = active.rpc_keys_expiry.unwrap();
        assert!(reset >= armed);

        // The setting reaches parked sessions too, and `0` clears expiry.
        let parked_id = registry
            .open(&mut active, create_vault(&dir, "c.kdbx"))
            .unwrap()
            .session_id;
        registry.set_rpc_session_timeout(&mut active, 0).unwrap();
        registry
            .with_session_mut(&mut active, Some(&parked_id), |session| {
                assert_eq!(session.rpc_session_timeout_secs, 0);
                session.register_rpc_key("kee2", vec![8; 32]);
                assert!(session.rpc_keys_expiry.is_none());
                Ok(())
            })
            .unwrap();
    }

    #[test]
    fn url_match_mode_updates_active_parked_switched_and_future_sessions() {
        let dir = TempDir::new().unwrap();
        let registry = VaultSessions::default();
        let mut active = VaultSession::default();

        // Startup/config synchronization happens before the first vault is
        // opened, so a future fresh session must inherit the configured mode.
        registry
            .set_match_registrable_domain(&mut active, true)
            .unwrap();
        let first = registry
            .open(&mut active, create_vault(&dir, "a.kdbx"))
            .unwrap();
        assert!(active.match_registrable_domain);

        let second = registry
            .open(&mut active, create_vault(&dir, "b.kdbx"))
            .unwrap();
        assert!(active.match_registrable_domain);
        assert!(registry
            .with_session_mut(&mut active, Some(&first.session_id), |session| {
                Ok(session.match_registrable_domain)
            })
            .unwrap());

        // A later settings change reaches both the active and parked slots,
        // and switching cannot resurrect the old value.
        registry
            .set_match_registrable_domain(&mut active, false)
            .unwrap();
        assert!(!active.match_registrable_domain);
        assert!(!registry
            .with_session_mut(&mut active, Some(&first.session_id), |session| {
                Ok(session.match_registrable_domain)
            })
            .unwrap());
        registry
            .switch_active(&mut active, &first.session_id)
            .unwrap();
        assert!(!active.match_registrable_domain);
        assert!(!registry
            .with_session_mut(&mut active, Some(&second.session_id), |session| {
                Ok(session.match_registrable_domain)
            })
            .unwrap());

        registry
            .set_match_registrable_domain(&mut active, true)
            .unwrap();
        let third = registry
            .open(&mut active, create_vault(&dir, "c.kdbx"))
            .unwrap();
        assert!(active.match_registrable_domain);
        assert!(registry
            .with_session_mut(&mut active, Some(&first.session_id), |session| {
                Ok(session.match_registrable_domain)
            })
            .unwrap());
        assert!(registry
            .with_session_mut(&mut active, Some(&second.session_id), |session| {
                Ok(session.match_registrable_domain)
            })
            .unwrap());
        assert_eq!(
            registry.active_id().as_deref(),
            Some(third.session_id.as_str())
        );
    }
}
