//! Synthetic command-lifetime fixture. The entire current maintenance command,
//! actual process-local PersistenceGate/Permit and async acquisition are injected
//! unchanged. Only Tauri API roots/command attributes are adapted. Vault mutation
//! is a bounded synthetic worker seam; no user vault/provider/clipboard is used.
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    mpsc, Arc, Mutex,
};
use std::time::Duration;

struct Observation {
    started: tokio::sync::Notify,
    receiver: Mutex<Option<mpsc::Receiver<()>>>,
    publications: AtomicUsize,
    outcome: Outcome,
    revision: AtomicUsize,
    checks: AtomicUsize,
    requests: Mutex<Vec<String>>,
}
#[derive(Clone, Copy)]
enum Outcome {
    Success,
    Refused,
    Panic,
}
impl Observation {
    fn new(outcome: Outcome) -> (Arc<Self>, mpsc::Sender<()>) {
        let (release, receiver) = mpsc::channel();
        (
            Arc::new(Self {
                started: tokio::sync::Notify::new(),
                receiver: Mutex::new(Some(receiver)),
                publications: AtomicUsize::new(0),
                outcome,
                revision: AtomicUsize::new(7),
                checks: AtomicUsize::new(0),
                requests: Mutex::new(Vec::new()),
            }),
            release,
        )
    }
}

mod vault {
    use super::*;
    use std::sync::Condvar;
    use std::time::Instant;
    // PRODUCTION_PERSISTENCE_GATE
    pub(crate) struct VaultSessions {
        persistence: Arc<PersistenceGate>,
    }
    impl Default for VaultSessions {
        fn default() -> Self {
            Self {
                persistence: Arc::default(),
            }
        }
    }
    impl VaultSessions {
        // PRODUCTION_ASYNC_ACQUISITION
        pub(crate) fn busy(&self) -> bool {
            *self.persistence.busy.lock().unwrap()
        }
    }
    pub(crate) struct VaultSession {
        observation: Arc<Observation>,
    }
    impl VaultSession {
        pub(crate) fn new(observation: Arc<Observation>) -> Self {
            Self { observation }
        }
        pub(crate) fn check_database_maintenance(
            &self,
            revision: u64,
            lifetime: uuid::Uuid,
        ) -> Result<(), String> {
            self.observation.checks.fetch_add(1, Ordering::SeqCst);
            if revision != self.observation.revision.load(Ordering::SeqCst) as u64
                || lifetime != uuid::Uuid::nil()
            {
                return Err("synthetic source mismatch".into());
            }
            Ok(())
        }
        pub(crate) fn maintain_database(
            &mut self,
            kind: DatabaseMaintenanceKind,
            revision: u64,
            lifetime: uuid::Uuid,
        ) -> Result<DatabaseMaintenanceResult, String> {
            self.maintain_database_with_history_days(kind, revision, lifetime, None)
        }
        pub(crate) fn maintain_database_with_history_days(
            &mut self,
            kind: DatabaseMaintenanceKind,
            revision: u64,
            lifetime: uuid::Uuid,
            days: Option<u32>,
        ) -> Result<DatabaseMaintenanceResult, String> {
            self.check_database_maintenance(revision, lifetime)?;
            self.observation
                .requests
                .lock()
                .unwrap()
                .push(format!("maintenance:{:?}:{:?}", kind, days));
            self.work()?;
            Ok(DatabaseMaintenanceResult {
                deleted: 0,
                changed: 5,
            })
        }
        pub(crate) fn work(&self) -> Result<(), String> {
            let receiver = self.observation.receiver.lock().unwrap().take().unwrap();
            self.observation.started.notify_one();
            receiver
                .recv_timeout(Duration::from_secs(2))
                .expect("bounded fixture release");
            match self.observation.outcome {
                Outcome::Refused => Err("synthetic refusal".into()),
                Outcome::Panic => panic!("synthetic worker panic"),
                Outcome::Success => {
                    self.observation.publications.fetch_add(1, Ordering::SeqCst);
                    Ok(())
                }
            }
        }
    }

    #[derive(Clone, Copy, Debug)]
    pub(crate) enum EntryTagOperation {
        Add,
        Remove,
    }
    #[derive(Clone, Copy, Debug)]
    pub(crate) enum EntryExpiryAction {
        Now,
        Never,
    }
    #[derive(Debug)]
    pub(crate) enum EntryIconSelection {
        BuiltIn { index: u32 },
        Custom { uuid: String },
    }
    pub(crate) struct EntryTagOffer {
        pub(crate) token: String,
        pub(crate) revision: u64,
    }
    pub(crate) type EntryQuickEditOffer = EntryTagOffer;
    pub(crate) type EntryTagResult = DatabaseMaintenanceResult;
    pub(crate) type EntryQuickEditResult = DatabaseMaintenanceResult;
    pub(crate) mod entry_tags {
        fn parse_entry_id(value: &str) -> Result<uuid::Uuid, String> {
            uuid::Uuid::parse_str(value).map_err(|_| "synthetic UUID parser refusal".into())
        }
        // PRODUCTION_TAG_ADMISSION
    }
    impl VaultSession {
        pub(crate) fn entry_tag_offer(&self, revision: u64) -> Result<EntryTagOffer, String> {
            self.check_database_maintenance(revision, uuid::Uuid::nil())?;
            Ok(EntryTagOffer {
                token: uuid::Uuid::nil().to_string(),
                revision,
            })
        }
        pub(crate) fn entry_quick_edit_offer(
            &self,
            revision: u64,
        ) -> Result<EntryQuickEditOffer, String> {
            self.entry_tag_offer(revision)
        }
        pub(crate) fn check_entry_tag_origin(
            &self,
            revision: u64,
            token: uuid::Uuid,
        ) -> Result<(), String> {
            self.check_database_maintenance(revision, token)
        }
        pub(crate) fn check_entry_quick_edit_origin(
            &self,
            revision: u64,
            token: uuid::Uuid,
        ) -> Result<(), String> {
            self.check_database_maintenance(revision, token)
        }
        fn entry_work(
            &self,
            request: String,
            revision: u64,
            token: uuid::Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.check_database_maintenance(revision, token)?;
            self.observation.requests.lock().unwrap().push(request);
            self.work()?;
            Ok(DatabaseMaintenanceResult {
                deleted: 0,
                changed: 5,
            })
        }
        pub(crate) fn mutate_entry_tags(
            &mut self,
            ids: &[String],
            tags: &[String],
            operation: EntryTagOperation,
            revision: u64,
            token: uuid::Uuid,
        ) -> Result<EntryTagResult, String> {
            self.entry_work(
                format!("tags:{ids:?}:{tags:?}:{operation:?}"),
                revision,
                token,
            )
        }
        pub(crate) fn set_entries_expiry(
            &mut self,
            ids: &[String],
            action: EntryExpiryAction,
            revision: u64,
            token: uuid::Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.entry_work(format!("expiry:{ids:?}:{action:?}"), revision, token)
        }
        pub(crate) fn set_entries_color(
            &mut self,
            ids: &[String],
            color: Option<&str>,
            revision: u64,
            token: uuid::Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.entry_work(format!("color:{ids:?}:{color:?}"), revision, token)
        }
        pub(crate) fn set_entries_icon(
            &mut self,
            ids: &[String],
            selection: &EntryIconSelection,
            revision: u64,
            token: uuid::Uuid,
        ) -> Result<EntryQuickEditResult, String> {
            self.entry_work(format!("icon:{ids:?}:{selection:?}"), revision, token)
        }
    }
    #[derive(Debug)]
    pub(crate) enum DatabaseMaintenanceKind {
        RepairTags,
        OldHistory,
    }
    #[derive(Debug)]
    pub(crate) struct DatabaseMaintenanceResult {
        pub(crate) deleted: usize,
        pub(crate) changed: usize,
    }
}
mod tauri {
    use super::*;
    #[derive(Clone)]
    pub(crate) struct AppHandle {
        pub(crate) vaults: Arc<vault::VaultSessions>,
        pub(crate) session: Arc<Mutex<vault::VaultSession>>,
    }
    pub(crate) struct State<'a, T>(&'a T);
    impl<'a, T> State<'a, T> {
        pub(crate) fn inner(&self) -> &'a T {
            self.0
        }
    }
    impl<T> std::ops::Deref for State<'_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            self.0
        }
    }
    pub(crate) trait Resource {
        fn from_app(app: &AppHandle) -> &Self;
    }
    impl Resource for vault::VaultSessions {
        fn from_app(app: &AppHandle) -> &Self {
            &app.vaults
        }
    }
    impl Resource for Mutex<vault::VaultSession> {
        fn from_app(app: &AppHandle) -> &Self {
            &app.session
        }
    }
    pub(crate) trait Manager {
        fn state<T: Resource>(&self) -> State<'_, T>;
    }
    impl Manager for AppHandle {
        fn state<T: Resource>(&self) -> State<'_, T> {
            State(T::from_app(self))
        }
    }
    pub(crate) mod async_runtime {
        use super::*;

        // A controllable Tauri scheduling boundary creates a real queued Tokio
        // worker only after the actual async persistence acquisition completes.
        static QUEUE: std::sync::OnceLock<Mutex<Option<mpsc::Receiver<()>>>> =
            std::sync::OnceLock::new();
        pub(crate) fn queue_next(receiver: mpsc::Receiver<()>) {
            *QUEUE.get_or_init(|| Mutex::new(None)).lock().unwrap() = Some(receiver);
        }
        pub(crate) fn spawn_blocking<F, R>(operation: F) -> tokio::task::JoinHandle<R>
        where
            F: FnOnce() -> R + Send + 'static,
            R: Send + 'static,
        {
            let release = QUEUE
                .get_or_init(|| Mutex::new(None))
                .lock()
                .unwrap()
                .take();
            if let Some(release) = release {
                let (started, wait_started) = mpsc::channel();
                tokio::task::spawn_blocking(move || {
                    started.send(()).unwrap();
                    release.recv_timeout(Duration::from_secs(2)).unwrap();
                });
                wait_started.recv_timeout(Duration::from_secs(2)).unwrap();
            }
            tokio::task::spawn_blocking(operation)
        }
    }
}
mod commands {
    use super::*;
    fn with_vault_session<T>(
        _: &vault::VaultSessions,
        session: &Mutex<vault::VaultSession>,
        id: Option<&str>,
        operation: impl FnOnce(&mut vault::VaultSession) -> Result<T, String>,
    ) -> Result<T, String> {
        if id != Some("synthetic-session") {
            return Err("synthetic owner mismatch".into());
        }
        let mut target = session.lock().map_err(|_| "synthetic poison".to_owned())?;
        operation(&mut target)
    }
    // PRODUCTION_ENTRY_COMMANDS
    pub(crate) mod maintenance {
        use super::with_vault_session;
        use crate::tauri::Manager;
        use crate::vault::{
            DatabaseMaintenanceKind, DatabaseMaintenanceResult, VaultSession, VaultSessions,
        };
        use std::sync::{Arc, Mutex, OnceLock};
        use uuid::Uuid;
        // PRODUCTION_MAINTENANCE_COMMAND
    }
}
fn fixture(outcome: Outcome) -> (tauri::AppHandle, Arc<Observation>, mpsc::Sender<()>) {
    let (observation, release) = Observation::new(outcome);
    let app = tauri::AppHandle {
        vaults: Arc::default(),
        session: Arc::new(Mutex::new(vault::VaultSession::new(observation.clone()))),
    };
    (app, observation, release)
}
async fn run(app: tauri::AppHandle) -> Result<vault::DatabaseMaintenanceResult, String> {
    use tauri::Manager;
    commands::maintenance::maintain_database(
        app.clone(),
        app.state(),
        app.state(),
        "synthetic-session".into(),
        vault::DatabaseMaintenanceKind::RepairTags,
        7,
        uuid::Uuid::nil().to_string(),
        None,
    )
    .await
}
async fn until_idle(app: &tauri::AppHandle) {
    tokio::time::timeout(Duration::from_secs(2), async {
        while app.vaults.busy() || Arc::strong_count(&app.vaults) > 1 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    })
    .await
    .unwrap();
}
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn repair_tags_command_forwards_kind_and_changed_list_count() {
    let (app, observation, release) = fixture(Outcome::Success);
    let caller = tokio::spawn(run(app.clone()));
    tokio::time::timeout(Duration::from_secs(2), observation.started.notified())
        .await
        .unwrap();
    release.send(()).unwrap();
    let result = caller.await.unwrap().unwrap();
    assert_eq!((result.deleted, result.changed), (0, 5));
    until_idle(&app).await;
    assert_eq!(observation.publications.load(Ordering::SeqCst), 1);
}
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn caller_abort_keeps_actual_persistence_permit_until_worker_publication() {
    let (app, observation, release) = fixture(Outcome::Success);
    let caller = tokio::spawn(run(app.clone()));
    tokio::time::timeout(Duration::from_secs(2), observation.started.notified())
        .await
        .unwrap();
    assert!(app.vaults.busy());
    caller.abort();
    assert!(caller.await.unwrap_err().is_cancelled());
    assert_eq!(observation.publications.load(Ordering::SeqCst), 0);
    assert!(
        app.vaults.busy(),
        "caller cancellation released persistence while worker still owns publication"
    );
    release.send(()).unwrap();
    until_idle(&app).await;
    assert_eq!(observation.publications.load(Ordering::SeqCst), 1);
}
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn refused_and_panicking_workers_release_the_actual_permit_without_publication() {
    for outcome in [Outcome::Refused, Outcome::Panic] {
        let (app, observation, release) = fixture(outcome);
        let caller = tokio::spawn(run(app.clone()));
        tokio::time::timeout(Duration::from_secs(2), observation.started.notified())
            .await
            .unwrap();
        assert!(app.vaults.busy());
        release.send(()).unwrap();
        assert!(caller.await.unwrap().is_err());
        until_idle(&app).await;
        assert_eq!(observation.publications.load(Ordering::SeqCst), 0);
    }
}
