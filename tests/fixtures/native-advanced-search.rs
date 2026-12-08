//! Complete current command module; only Tauri command attributes/import roots
//! adapt. Real Tokio caller/worker lifetimes run against synthetic vault seams.
//! No user vault, OS provider, shared clipboard or native input is accessed.
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc, Arc, Mutex,
};
use std::time::Duration;

struct Observation {
    started: tokio::sync::Notify,
    release: Mutex<Option<mpsc::Receiver<()>>>,
    calls: AtomicUsize,
    completed: AtomicBool,
    cancelled: AtomicBool,
    outcome: Outcome,
}
enum Outcome {
    Success,
    Refused(&'static str),
    Panic,
}
impl Observation {
    fn new(outcome: Outcome) -> (Arc<Self>, mpsc::Sender<()>) {
        let (release, receiver) = mpsc::channel();
        (
            Arc::new(Self {
                started: tokio::sync::Notify::new(),
                release: Mutex::new(Some(receiver)),
                calls: AtomicUsize::new(0),
                completed: AtomicBool::new(false),
                cancelled: AtomicBool::new(false),
                outcome,
            }),
            release,
        )
    }
}
mod config {
    pub(crate) struct AdvancedSearchQuery;
}
mod vault {
    use super::*;
    mod expiry_window {
        // PRODUCTION_EXPIRY_WINDOW_MODULE
    }
    pub(crate) use expiry_window::{ExpiryFindRange, ExpiryFindWindow};
    /// Synthetic seam: the change journal is not exercised by this fixture.
    #[derive(serde::Serialize)]
    #[serde(rename_all = "camelCase")]
    pub(crate) struct DatabaseChangeLog {
        pub revision: u64,
        pub records: Vec<serde_json::Value>,
    }
    static VALIDATION: Mutex<Option<Arc<Observation>>> = Mutex::new(None);
    pub(crate) fn observe_validation(observation: Arc<Observation>) {
        *VALIDATION.lock().unwrap() = Some(observation);
    }
    pub(crate) fn validate_native_advanced_search(
        _: &config::AdvancedSearchQuery,
    ) -> Result<(), String> {
        let observation = VALIDATION.lock().unwrap().as_ref().unwrap().clone();
        observation.calls.fetch_add(1, Ordering::AcqRel);
        observation.started.notify_one();
        if let Some(release) = observation.release.lock().unwrap().take() {
            release.recv_timeout(Duration::from_secs(3)).unwrap();
        }
        observation.completed.store(true, Ordering::Release);
        match observation.outcome {
            Outcome::Success => Ok(()),
            Outcome::Refused(code) => Err(code.into()),
            Outcome::Panic => panic!("synthetic validation panic"),
        }
    }
    pub(crate) struct AdvancedSearchRequest(pub(crate) config::AdvancedSearchQuery);
    #[derive(Debug, PartialEq)]
    pub(crate) struct NativeAdvancedSearchResult {
        pub(crate) revision: u64,
        pub(crate) entry_ids: Vec<String>,
    }
    // PRODUCTION_REPORT_METADATA_MODULE
    #[derive(Clone, Copy)]
    pub(crate) struct Origin(u64, u64);
    pub(crate) struct ActiveEnd(Arc<AtomicBool>);
    impl ActiveEnd {
        pub(crate) fn is_pending(&self) -> bool {
            self.0.load(Ordering::Acquire)
        }
    }
    pub(crate) struct VaultSessions {
        pub(crate) active: Mutex<Option<String>>,
        pub(crate) closing: AtomicBool,
        pub(crate) watched: AtomicBool,
        pending: Mutex<Arc<AtomicBool>>,
    }
    impl Default for VaultSessions {
        fn default() -> Self {
            Self {
                active: Mutex::new(Some("synthetic-session".into())),
                closing: AtomicBool::new(false),
                watched: AtomicBool::new(false),
                pending: Mutex::new(Arc::new(AtomicBool::new(true))),
            }
        }
    }
    impl VaultSessions {
        pub(crate) fn active_id(&self) -> Option<String> {
            self.active.lock().unwrap().clone()
        }
        pub(crate) fn is_closing(&self) -> bool {
            self.closing.load(Ordering::Acquire)
        }
        pub(crate) fn watch_active_end(&self, _: impl FnOnce()) -> ActiveEnd {
            let end = ActiveEnd(self.pending.lock().unwrap().clone());
            self.watched.store(true, Ordering::Release);
            end
        }
        pub(crate) fn switch(&self, id: &str) {
            self.pending.lock().unwrap().store(false, Ordering::Release);
            *self.pending.lock().unwrap() = Arc::new(AtomicBool::new(true));
            *self.active.lock().unwrap() = Some(id.into());
        }
    }
    pub(crate) struct VaultSession {
        pub(crate) lifetime: u64,
        pub(crate) revision: u64,
        observation: Arc<Observation>,
    }
    impl VaultSession {
        /// Synthetic seam: the change journal is not exercised by this fixture.
        pub(crate) fn database_change_log(
            &self,
            revision: u64,
        ) -> Result<crate::vault::DatabaseChangeLog, String> {
            if revision != self.revision {
                return Err("DATABASE_CHANGE_LOG_STALE".into());
            }
            Ok(crate::vault::DatabaseChangeLog {
                revision,
                records: Vec::new(),
            })
        }
        pub(crate) fn advanced_search_origin(&self, revision: u64) -> Result<Origin, String> {
            if revision != self.revision {
                return Err("ADVANCED_SEARCH_STALE".into());
            }
            Ok(Origin(self.lifetime, self.revision))
        }
        pub(crate) fn entry_menu_origin_matches(&self, origin: Origin) -> bool {
            origin.0 == self.lifetime && origin.1 == self.revision
        }
        pub(crate) fn find_expiry_entries(
            &self,
            window: &ExpiryFindWindow,
            revision: u64,
            cancelled: &impl Fn() -> bool,
        ) -> Result<NativeAdvancedSearchResult, String> {
            // The command executes the actual fallible clock/window implementation;
            // domain metadata behavior belongs to the real VaultSession lib tests.
            let _ = window;
            self.native_advanced_search(&config::AdvancedSearchQuery, revision, cancelled)
        }
        pub(crate) fn find_duplicate_passwords(
            &self,
            revision: u64,
            cancelled: &impl Fn() -> bool,
        ) -> Result<DuplicatePasswordFindResult, String> {
            self.native_advanced_search(&config::AdvancedSearchQuery, revision, cancelled)?;
            Ok(DuplicatePasswordFindResult {
                revision,
                groups: vec![vec!["synthetic-first".into(), "synthetic-second".into()]],
            })
        }
        pub(crate) fn find_password_quality(
            &self,
            revision: u64,
            cancelled: &impl Fn() -> bool,
        ) -> Result<PasswordQualityFindResult, String> {
            self.native_advanced_search(&config::AdvancedSearchQuery, revision, cancelled)?;
            Ok(PasswordQualityFindResult {
                revision,
                model: "synthetic-quality-v1",
                rows: vec![
                    PasswordQualityFindRow {
                        entry_id: "synthetic-first".into(),
                        quality: 0,
                    },
                    PasswordQualityFindRow {
                        entry_id: "synthetic-second".into(),
                        quality: 42,
                    },
                ],
            })
        }
        #[cfg(feature = "similar-password-find")]
        pub(crate) fn find_similar_passwords(
            &self,
            mode: SimilarPasswordFindMode,
            revision: u64,
            cancelled: &impl Fn() -> bool,
        ) -> Result<SimilarPasswordFindResult, String> {
            self.native_advanced_search(&config::AdvancedSearchQuery, revision, cancelled)?;
            let (pairs, clusters) = match mode {
                SimilarPasswordFindMode::Pairs => (
                    vec![SimilarPasswordFindPair {
                        entry_a: "synthetic-first".into(),
                        entry_b: "synthetic-second".into(),
                        similarity: 0.5,
                    }],
                    vec![],
                ),
                SimilarPasswordFindMode::Clusters => (
                    vec![],
                    vec![SimilarPasswordFindCluster {
                        center_id: "synthetic-first".into(),
                        centrality: 0.5,
                        members: vec![
                            SimilarPasswordFindMember {
                                entry_id: "synthetic-first".into(),
                                similarity: 1.0,
                            },
                            SimilarPasswordFindMember {
                                entry_id: "synthetic-second".into(),
                                similarity: 0.5,
                            },
                        ],
                        above90: 1,
                        above70: 1,
                        above50: 2,
                    }],
                ),
            };
            Ok(SimilarPasswordFindResult {
                revision,
                mode,
                pairs,
                clusters,
            })
        }
        pub(crate) fn find_history_events(
            &self,
            revision: u64,
            cancelled: &impl Fn() -> bool,
        ) -> Result<HistoryEventFindResult, String> {
            self.native_advanced_search(&config::AdvancedSearchQuery, revision, cancelled)?;
            Ok(HistoryEventFindResult {
                revision,
                events: vec![
                    HistoryEventFindEvent {
                        entry_id: "synthetic-first".into(),
                        ordinal: 1,
                        time: "2026-12-04T03:02:01.000000001Z".into(),
                        created: false,
                        changes: vec![
                            HistoryEventChange {
                                kind: "password",
                                name: None,
                                change: "modified",
                            },
                            HistoryEventChange {
                                kind: "customField",
                                name: Some("Synthetic Field".into()),
                                change: "added",
                            },
                            HistoryEventChange {
                                kind: "attachment",
                                name: Some("synthetic.txt".into()),
                                change: "removed",
                            },
                        ],
                    },
                    HistoryEventFindEvent {
                        entry_id: "synthetic-first".into(),
                        ordinal: 0,
                        time: "2026-12-03T03:02:01.000000000Z".into(),
                        created: true,
                        changes: vec![],
                    },
                    HistoryEventFindEvent {
                        entry_id: "synthetic-second".into(),
                        ordinal: 0,
                        time: "2026-12-02T03:02:01.000000000Z".into(),
                        created: true,
                        changes: vec![],
                    },
                ],
            })
        }
        pub(crate) fn native_advanced_search(
            &self,
            _: &config::AdvancedSearchQuery,
            revision: u64,
            cancelled: &impl Fn() -> bool,
        ) -> Result<NativeAdvancedSearchResult, String> {
            self.observation.calls.fetch_add(1, Ordering::SeqCst);
            self.observation.started.notify_one();
            self.observation
                .release
                .lock()
                .unwrap()
                .take()
                .unwrap()
                .recv_timeout(Duration::from_secs(3))
                .expect("bounded synthetic worker release");
            self.observation
                .cancelled
                .store(cancelled(), Ordering::Release);
            self.observation.completed.store(true, Ordering::Release);
            match self.observation.outcome {
                Outcome::Success => Ok(NativeAdvancedSearchResult {
                    revision,
                    entry_ids: vec!["synthetic-id".into()],
                }),
                Outcome::Refused(error) => Err(error.into()),
                Outcome::Panic => panic!("synthetic worker panic"),
            }
        }
    }
    pub(crate) fn session(observation: Arc<Observation>) -> VaultSession {
        VaultSession {
            lifetime: 4,
            revision: 7,
            observation,
        }
    }
}
mod tauri {
    use super::*;
    #[derive(Clone)]
    pub(crate) struct AppHandle {
        pub(crate) vaults: Arc<vault::VaultSessions>,
        pub(crate) session: Arc<Mutex<vault::VaultSession>>,
        pub(crate) search: Arc<command::NativeAdvancedSearchState>,
    }
    pub(crate) struct WebviewWindow(pub(crate) &'static str);
    impl WebviewWindow {
        pub(crate) fn label(&self) -> &str {
            self.0
        }
    }
    pub(crate) struct State<'a, T>(&'a T);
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
    impl Resource for command::NativeAdvancedSearchState {
        fn from_app(app: &AppHandle) -> &Self {
            &app.search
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
}
mod command {
    // PRODUCTION_ADVANCED_SEARCH_MODULE
    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::{config, tauri, vault, Observation, Outcome};
        use std::sync::mpsc;
        use std::time::Duration;
        fn fixture(outcome: Outcome) -> (tauri::AppHandle, Arc<Observation>, mpsc::Sender<()>) {
            let (observation, release) = Observation::new(outcome);
            (
                tauri::AppHandle {
                    vaults: Arc::default(),
                    session: Arc::new(Mutex::new(vault::session(observation.clone()))),
                    search: Arc::default(),
                },
                observation,
                release,
            )
        }
        async fn run(
            app: tauri::AppHandle,
            id: String,
        ) -> Result<vault::NativeAdvancedSearchResult, String> {
            advanced_search_entries(
                app,
                tauri::WebviewWindow("main"),
                config::AdvancedSearchQuery,
                "synthetic-session".into(),
                7,
                id,
            )
            .await
        }
        async fn run_expiry(
            app: tauri::AppHandle,
            id: String,
        ) -> Result<vault::NativeAdvancedSearchResult, String> {
            find_expiry_entries(
                app,
                tauri::WebviewWindow("main"),
                vault::ExpiryFindRange::Future,
                "synthetic-session".into(),
                7,
                id,
            )
            .await
        }
        async fn wait(flag: impl Fn() -> bool) {
            tokio::time::timeout(Duration::from_secs(3), async {
                while !flag() {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            })
            .await
            .unwrap();
        }
        async fn validate(app: tauri::AppHandle) -> Result<(), String> {
            validate_advanced_search_query(
                tauri::WebviewWindow("main"),
                app.state(),
                config::AdvancedSearchQuery,
            )
            .await
        }
        #[derive(Clone, Copy, Debug)]
        enum Report {
            Duplicate,
            Quality,
            #[cfg(feature = "similar-password-find")]
            Pairs,
            #[cfg(feature = "similar-password-find")]
            Clusters,
            History,
        }
        impl Report {
            fn variants() -> Vec<Self> {
                let reports = vec![Self::Duplicate, Self::Quality];
                #[cfg(feature = "similar-password-find")]
                let reports = {
                    let mut reports = reports;
                    reports.extend([Self::Pairs, Self::Clusters]);
                    reports
                };
                let mut reports = reports;
                reports.push(Self::History);
                reports
            }
            fn limit_error(self) -> &'static str {
                match self {
                    Self::Duplicate => "DUPLICATE_PASSWORD_FIND_LIMIT",
                    Self::Quality => "PASSWORD_QUALITY_FIND_LIMIT",
                    #[cfg(feature = "similar-password-find")]
                    Self::Pairs | Self::Clusters => "SIMILAR_PASSWORD_FIND_LIMIT",
                    Self::History => "HISTORY_EVENT_FIND_LIMIT",
                }
            }
            fn expected(self) -> serde_json::Value {
                match self {
                    Self::Duplicate => serde_json::json!({
                        "revision": 7, "groups": [["synthetic-first", "synthetic-second"]],
                    }),
                    Self::Quality => serde_json::json!({
                        "revision": 7, "model": "synthetic-quality-v1",
                        "rows": [
                            {"entryId": "synthetic-first", "quality": 0},
                            {"entryId": "synthetic-second", "quality": 42},
                        ],
                    }),
                    #[cfg(feature = "similar-password-find")]
                    Self::Pairs => serde_json::json!({
                        "revision": 7, "mode": "pairs", "clusters": [],
                        "pairs": [{"entryA": "synthetic-first", "entryB": "synthetic-second", "similarity": 0.5}],
                    }),
                    #[cfg(feature = "similar-password-find")]
                    Self::Clusters => serde_json::json!({
                        "revision": 7, "mode": "clusters", "pairs": [],
                        "clusters": [{
                            "centerId": "synthetic-first", "centrality": 0.5,
                            "members": [
                                {"entryId": "synthetic-first", "similarity": 1.0},
                                {"entryId": "synthetic-second", "similarity": 0.5},
                            ],
                            "above90": 1, "above70": 1, "above50": 2,
                        }],
                    }),
                    Self::History => serde_json::json!({
                        "revision": 7,
                        "events": [
                            {
                                "entryId": "synthetic-first", "ordinal": 1,
                                "time": "2026-12-04T03:02:01.000000001Z", "created": false,
                                "changes": [
                                    {"kind": "password", "name": null, "change": "modified"},
                                    {"kind": "customField", "name": "Synthetic Field", "change": "added"},
                                    {"kind": "attachment", "name": "synthetic.txt", "change": "removed"},
                                ],
                            },
                            {
                                "entryId": "synthetic-first", "ordinal": 0,
                                "time": "2026-12-03T03:02:01.000000000Z", "created": true,
                                "changes": [],
                            },
                            {
                                "entryId": "synthetic-second", "ordinal": 0,
                                "time": "2026-12-02T03:02:01.000000000Z", "created": true,
                                "changes": [],
                            },
                        ],
                    }),
                }
            }
        }
        async fn dispatch_report(
            app: tauri::AppHandle,
            report: Report,
            label: &'static str,
            session_id: String,
            revision: u64,
            id: String,
        ) -> Result<serde_json::Value, String> {
            match report {
                Report::History => find_history_events(
                    app,
                    tauri::WebviewWindow(label),
                    session_id,
                    revision,
                    id,
                )
                .await
                .map(|result| serde_json::to_value(result).unwrap()),
                Report::Duplicate => find_duplicate_passwords(
                    app,
                    tauri::WebviewWindow(label),
                    session_id,
                    revision,
                    id,
                )
                .await
                .map(|result| serde_json::to_value(result).unwrap()),
                Report::Quality => find_password_quality(
                    app,
                    tauri::WebviewWindow(label),
                    session_id,
                    revision,
                    id,
                )
                .await
                .map(|result| serde_json::to_value(result).unwrap()),
                #[cfg(feature = "similar-password-find")]
                Report::Pairs | Report::Clusters => find_similar_passwords(
                    app,
                    tauri::WebviewWindow(label),
                    match report {
                        Report::Pairs => vault::SimilarPasswordFindMode::Pairs,
                        Report::Clusters => vault::SimilarPasswordFindMode::Clusters,
                        _ => unreachable!(),
                    },
                    session_id,
                    revision,
                    id,
                )
                .await
                .map(|result| serde_json::to_value(result).unwrap()),
            }
        }
        async fn run_report(
            app: tauri::AppHandle,
            report: Report,
            id: String,
        ) -> Result<serde_json::Value, String> {
            dispatch_report(app, report, "main", "synthetic-session".into(), 7, id).await
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn report_actual_dtos_serialize_only_complete_metadata_and_release_owner() {
            for report in Report::variants() {
                let (app, observation, release) = fixture(Outcome::Success);
                let caller = tokio::spawn(run_report(
                    app.clone(),
                    report,
                    uuid::Uuid::new_v4().to_string(),
                ));
                tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                    .await
                    .unwrap();
                release.send(()).unwrap();
                assert_eq!(
                    caller.await.unwrap().unwrap(),
                    report.expected(),
                    "{report:?}"
                );
                assert_eq!(observation.calls.load(Ordering::Acquire), 1);
                assert!(!observation.cancelled.load(Ordering::Acquire));
                assert!(app.search.current.lock().unwrap().is_none());
                assert_eq!(app.session.lock().unwrap().revision, 7);
                assert_eq!(app.session.lock().unwrap().lifetime, 4);
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn report_main_and_exact_request_admission_preserve_existing_owner() {
            for report in Report::variants() {
                let (app, observation, _) = fixture(Outcome::Success);
                let permit = app.search.begin(uuid::Uuid::new_v4()).unwrap();
                assert_eq!(
                    dispatch_report(
                        app.clone(),
                        report,
                        "overlay",
                        "synthetic-session".into(),
                        7,
                        uuid::Uuid::new_v4().to_string()
                    )
                    .await
                    .unwrap_err(),
                    "ADVANCED_SEARCH_MAIN_ONLY",
                );
                for id in [
                    "invalid".into(),
                    uuid::Uuid::nil().to_string(),
                    uuid::Uuid::from_u128(1).to_string(),
                ] {
                    assert_eq!(
                        run_report(app.clone(), report, id).await.unwrap_err(),
                        "ADVANCED_SEARCH_INVALID_REQUEST"
                    );
                    assert!(!permit.cancelled.load(Ordering::Acquire));
                }
                assert!(!permit.cancelled.load(Ordering::Acquire));
                assert_eq!(observation.calls.load(Ordering::Acquire), 0);
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn report_busy_revision_closing_and_active_sources_refuse_before_domain() {
            for report in Report::variants() {
                let (app, observation, _) = fixture(Outcome::Success);
                let held = app.session.lock().unwrap();
                assert_eq!(
                    run_report(app.clone(), report, uuid::Uuid::new_v4().to_string())
                        .await
                        .unwrap_err(),
                    "ADVANCED_SEARCH_BUSY"
                );
                drop(held);
                app.session.lock().unwrap().revision = 8;
                assert_eq!(
                    run_report(app.clone(), report, uuid::Uuid::new_v4().to_string())
                        .await
                        .unwrap_err(),
                    "ADVANCED_SEARCH_STALE"
                );
                app.session.lock().unwrap().revision = 7;
                app.vaults.closing.store(true, Ordering::Release);
                assert_eq!(
                    run_report(app.clone(), report, uuid::Uuid::new_v4().to_string())
                        .await
                        .unwrap_err(),
                    "ADVANCED_SEARCH_STALE"
                );
                app.vaults.closing.store(false, Ordering::Release);
                app.vaults.switch("other");
                assert_eq!(
                    run_report(app.clone(), report, uuid::Uuid::new_v4().to_string())
                        .await
                        .unwrap_err(),
                    "ADVANCED_SEARCH_STALE"
                );
                assert_eq!(observation.calls.load(Ordering::Acquire), 0);
                assert!(app.search.current.lock().unwrap().is_none());
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn report_running_abort_and_explicit_cancel_refuse_publication() {
            for report in Report::variants() {
                for abort in [false, true] {
                    let (app, observation, release) = fixture(Outcome::Success);
                    let id = uuid::Uuid::new_v4().to_string();
                    let caller = tokio::spawn(run_report(app.clone(), report, id.clone()));
                    tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                        .await
                        .unwrap();
                    if abort {
                        caller.abort();
                        assert!(caller.await.unwrap_err().is_cancelled());
                        release.send(()).unwrap();
                    } else {
                        cancel_advanced_search(tauri::WebviewWindow("main"), app.state(), id)
                            .unwrap();
                        release.send(()).unwrap();
                        assert_eq!(
                            caller.await.unwrap().unwrap_err(),
                            "ADVANCED_SEARCH_CANCELLED"
                        );
                    }
                    wait(|| observation.completed.load(Ordering::Acquire)).await;
                    assert!(observation.cancelled.load(Ordering::Acquire));
                    assert_eq!(observation.calls.load(Ordering::Acquire), 1);
                    assert!(app.search.current.lock().unwrap().is_none());
                }
            }
        }
        #[test]
        fn report_queued_revision_lifetime_active_end_busy_and_abort_refuse_domain() {
            for report in Report::variants() {
                for change in ["revision", "lifetime", "away-back", "busy", "abort"] {
                    let runtime = tokio::runtime::Builder::new_multi_thread()
                        .worker_threads(1)
                        .max_blocking_threads(1)
                        .enable_all()
                        .build()
                        .unwrap();
                    runtime.block_on(async {
                        let (ready_tx, ready_rx) = tokio::sync::oneshot::channel();
                        let (block_tx, block_rx) = mpsc::channel();
                        let blocker = tokio::task::spawn_blocking(move || {
                            ready_tx.send(()).unwrap();
                            block_rx.recv_timeout(Duration::from_secs(3)).unwrap();
                        });
                        ready_rx.await.unwrap();
                        let (app, observation, _) = fixture(Outcome::Success);
                        let caller = tokio::spawn(run_report(
                            app.clone(),
                            report,
                            uuid::Uuid::new_v4().to_string(),
                        ));
                        wait(|| app.vaults.watched.load(Ordering::Acquire)).await;
                        let mut held = None;
                        match change {
                            "revision" => app.session.lock().unwrap().revision += 1,
                            "lifetime" => app.session.lock().unwrap().lifetime += 1,
                            "away-back" => {
                                app.vaults.switch("other");
                                app.vaults.switch("synthetic-session");
                            }
                            "busy" => held = Some(app.session.lock().unwrap()),
                            "abort" => {}
                            _ => unreachable!(),
                        }
                        if change == "abort" {
                            caller.abort();
                            assert!(caller.await.unwrap_err().is_cancelled());
                            block_tx.send(()).unwrap();
                            wait(|| Arc::strong_count(&app.vaults) == 1).await;
                        } else {
                            block_tx.send(()).unwrap();
                            let expected = match change {
                                "away-back" => "ADVANCED_SEARCH_CANCELLED",
                                "busy" => "ADVANCED_SEARCH_BUSY",
                                _ => "ADVANCED_SEARCH_STALE",
                            };
                            assert_eq!(
                                caller.await.unwrap().unwrap_err(),
                                expected,
                                "{report:?}/{change}"
                            );
                        }
                        drop(held);
                        blocker.await.unwrap();
                        assert_eq!(
                            observation.calls.load(Ordering::Acquire),
                            0,
                            "{report:?}/{change}"
                        );
                        assert!(app.search.current.lock().unwrap().is_none());
                    });
                }
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn report_fixed_error_categories_and_worker_panic_release_owner() {
            for report in Report::variants() {
                for (outcome, expected) in [
                    (Outcome::Refused(report.limit_error()), report.limit_error()),
                    (
                        Outcome::Refused("QUICK_FIND_LIMIT"),
                        "ADVANCED_SEARCH_LIMIT",
                    ),
                    (
                        Outcome::Refused("QUICK_FIND_CANCELLED"),
                        "ADVANCED_SEARCH_CANCELLED",
                    ),
                    (
                        Outcome::Refused("synthetic opaque report failure"),
                        "ADVANCED_SEARCH_UNAVAILABLE",
                    ),
                    (Outcome::Panic, "ADVANCED_SEARCH_UNAVAILABLE"),
                ] {
                    let (app, observation, release) = fixture(outcome);
                    let caller = tokio::spawn(run_report(
                        app.clone(),
                        report,
                        uuid::Uuid::new_v4().to_string(),
                    ));
                    tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                        .await
                        .unwrap();
                    release.send(()).unwrap();
                    assert_eq!(caller.await.unwrap().unwrap_err(), expected, "{report:?}");
                    assert_eq!(observation.calls.load(Ordering::Acquire), 1);
                    assert!(app.search.current.lock().unwrap().is_none());
                }
            }
        }
        #[test]
        fn report_cross_replacement_preserves_new_actual_caller_owner() {
            for report in Report::variants() {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(1)
                    .max_blocking_threads(1)
                    .enable_all()
                    .build()
                    .unwrap();
                runtime.block_on(async {
                    let (ready_tx, ready_rx) = tokio::sync::oneshot::channel();
                    let (block_tx, block_rx) = mpsc::channel();
                    let blocker = tokio::task::spawn_blocking(move || {
                        ready_tx.send(()).unwrap();
                        block_rx.recv_timeout(Duration::from_secs(3)).unwrap();
                    });
                    ready_rx.await.unwrap();
                    let (app, observation, release) = fixture(Outcome::Success);
                    let first = tokio::spawn(run_report(
                        app.clone(),
                        report,
                        uuid::Uuid::new_v4().to_string(),
                    ));
                    wait(|| app.vaults.watched.load(Ordering::Acquire)).await;
                    let old = app.search.current.lock().unwrap().as_ref().unwrap().clone();
                    app.vaults.watched.store(false, Ordering::Release);
                    let next = match report {
                        Report::Duplicate => Report::Quality,
                        _ => Report::Duplicate,
                    };
                    let second = tokio::spawn(run_report(
                        app.clone(),
                        next,
                        uuid::Uuid::new_v4().to_string(),
                    ));
                    wait(|| app.vaults.watched.load(Ordering::Acquire)).await;
                    let current = app.search.current.lock().unwrap().as_ref().unwrap().clone();
                    assert!(old.1.load(Ordering::Acquire));
                    assert!(!current.1.load(Ordering::Acquire));
                    block_tx.send(()).unwrap();
                    blocker.await.unwrap();
                    assert_eq!(
                        first.await.unwrap().unwrap_err(),
                        "ADVANCED_SEARCH_CANCELLED"
                    );
                    assert!(!current.1.load(Ordering::Acquire));
                    tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                        .await
                        .unwrap();
                    release.send(()).unwrap();
                    assert_eq!(second.await.unwrap().unwrap(), next.expected());
                    assert_eq!(observation.calls.load(Ordering::Acquire), 1);
                    assert!(app.search.current.lock().unwrap().is_none());
                });
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn history_requested_session_and_missing_active_refuse_before_domain() {
            let (app, observation, _) = fixture(Outcome::Success);
            for session_id in ["", "other-synthetic-session"] {
                assert_eq!(
                    dispatch_report(
                        app.clone(),
                        Report::History,
                        "main",
                        session_id.into(),
                        7,
                        uuid::Uuid::new_v4().to_string(),
                    )
                    .await
                    .unwrap_err(),
                    "ADVANCED_SEARCH_STALE"
                );
                assert!(app.search.current.lock().unwrap().is_none());
            }
            *app.vaults.active.lock().unwrap() = None;
            assert_eq!(
                run_report(app.clone(), Report::History, uuid::Uuid::new_v4().to_string())
                    .await
                    .unwrap_err(),
                "ADVANCED_SEARCH_STALE"
            );
            assert_eq!(observation.calls.load(Ordering::Acquire), 0);
            assert!(!app.vaults.watched.load(Ordering::Acquire));
            assert!(app.search.current.lock().unwrap().is_none());
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn history_running_active_end_and_closing_refuse_complete_publication() {
            for closing in [false, true] {
                let (app, observation, release) = fixture(Outcome::Success);
                let caller = tokio::spawn(run_report(
                    app.clone(),
                    Report::History,
                    uuid::Uuid::new_v4().to_string(),
                ));
                tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                    .await
                    .unwrap();
                if closing {
                    app.vaults.closing.store(true, Ordering::Release);
                } else {
                    app.vaults.switch("other");
                    app.vaults.switch("synthetic-session");
                }
                release.send(()).unwrap();
                assert_eq!(
                    caller.await.unwrap().unwrap_err(),
                    "ADVANCED_SEARCH_CANCELLED"
                );
                assert!(observation.completed.load(Ordering::Acquire));
                assert!(observation.cancelled.load(Ordering::Acquire));
                assert_eq!(observation.calls.load(Ordering::Acquire), 1);
                assert!(app.search.current.lock().unwrap().is_none());
                assert_eq!(app.session.lock().unwrap().revision, 7);
                assert_eq!(app.session.lock().unwrap().lifetime, 4);
            }
        }
        #[test]
        fn history_queued_cancel_closing_and_active_identity_guard_the_complete_body() {
            for change in ["cancel", "unrelated-cancel", "closing", "missing-active", "active-id"] {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(1)
                    .max_blocking_threads(1)
                    .enable_all()
                    .build()
                    .unwrap();
                runtime.block_on(async {
                    let (ready_tx, ready_rx) = tokio::sync::oneshot::channel();
                    let (block_tx, block_rx) = mpsc::channel();
                    let blocker = tokio::task::spawn_blocking(move || {
                        ready_tx.send(()).unwrap();
                        block_rx.recv_timeout(Duration::from_secs(3)).unwrap();
                    });
                    ready_rx.await.unwrap();
                    let (app, observation, release) = fixture(Outcome::Success);
                    let id = uuid::Uuid::new_v4().to_string();
                    let caller = tokio::spawn(run_report(app.clone(), Report::History, id.clone()));
                    wait(|| app.vaults.watched.load(Ordering::Acquire)).await;
                    match change {
                        "cancel" => cancel_advanced_search(
                            tauri::WebviewWindow("main"), app.state(), id,
                        ).unwrap(),
                        "unrelated-cancel" => cancel_advanced_search(
                            tauri::WebviewWindow("main"), app.state(),
                            uuid::Uuid::new_v4().to_string(),
                        ).unwrap(),
                        "closing" => app.vaults.closing.store(true, Ordering::Release),
                        "missing-active" => *app.vaults.active.lock().unwrap() = None,
                        "active-id" => *app.vaults.active.lock().unwrap() = Some("other".into()),
                        _ => unreachable!(),
                    }
                    assert_eq!(observation.calls.load(Ordering::Acquire), 0, "{change}");
                    // Supply success to the domain seam only after the queued source
                    // change; every refusal still has to bypass that seam entirely.
                    release.send(()).unwrap();
                    block_tx.send(()).unwrap();
                    blocker.await.unwrap();
                    let result = caller.await.unwrap();
                    if change == "unrelated-cancel" {
                        assert_eq!(result.unwrap(), Report::History.expected());
                        assert_eq!(observation.calls.load(Ordering::Acquire), 1);
                        assert!(!observation.cancelled.load(Ordering::Acquire));
                    } else {
                        assert_eq!(
                            result.unwrap_err(),
                            match change {
                                "cancel" | "closing" => "ADVANCED_SEARCH_CANCELLED",
                                _ => "ADVANCED_SEARCH_STALE",
                            },
                            "{change}"
                        );
                        assert_eq!(observation.calls.load(Ordering::Acquire), 0, "{change}");
                        assert!(!observation.completed.load(Ordering::Acquire));
                    }
                    assert!(app.search.current.lock().unwrap().is_none());
                });
            }
        }
        #[derive(Clone, Copy, Debug)]
        enum OtherSearch {
            Advanced,
            Expiry,
            Report(Report),
        }
        impl OtherSearch {
            fn variants() -> Vec<Self> {
                let mut commands = vec![Self::Advanced, Self::Expiry];
                commands.extend(Report::variants().into_iter().filter_map(|report| {
                    if matches!(report, Report::History) { None } else { Some(Self::Report(report)) }
                }));
                commands
            }
            fn expected(self) -> serde_json::Value {
                match self {
                    Self::Advanced | Self::Expiry => serde_json::json!({
                        "revision": 7, "entryIds": ["synthetic-id"],
                    }),
                    Self::Report(report) => report.expected(),
                }
            }
        }
        async fn run_other_search(
            app: tauri::AppHandle,
            command: OtherSearch,
            id: String,
        ) -> Result<serde_json::Value, String> {
            match command {
                OtherSearch::Advanced => run(app, id).await.map(|result| serde_json::json!({
                    "revision": result.revision, "entryIds": result.entry_ids,
                })),
                OtherSearch::Expiry => run_expiry(app, id).await.map(|result| serde_json::json!({
                    "revision": result.revision, "entryIds": result.entry_ids,
                })),
                OtherSearch::Report(report) => run_report(app, report, id).await,
            }
        }
        #[test]
        fn history_same_request_id_cross_replacement_preserves_each_actual_command_owner() {
            for command in OtherSearch::variants() {
                for history_first in [false, true] {
                    let runtime = tokio::runtime::Builder::new_multi_thread()
                        .worker_threads(1)
                        .max_blocking_threads(1)
                        .enable_all()
                        .build()
                        .unwrap();
                    runtime.block_on(async {
                        let (ready_tx, ready_rx) = tokio::sync::oneshot::channel();
                        let (block_tx, block_rx) = mpsc::channel();
                        let blocker = tokio::task::spawn_blocking(move || {
                            ready_tx.send(()).unwrap();
                            block_rx.recv_timeout(Duration::from_secs(3)).unwrap();
                        });
                        ready_rx.await.unwrap();
                        let (app, observation, release) = fixture(Outcome::Success);
                        let id = uuid::Uuid::new_v4().to_string();
                        let first_app = app.clone();
                        let first_id = id.clone();
                        let first = tokio::spawn(async move {
                            if history_first {
                                run_report(first_app, Report::History, first_id).await
                            } else {
                                run_other_search(first_app, command, first_id).await
                            }
                        });
                        wait(|| app.vaults.watched.load(Ordering::Acquire)).await;
                        let old = app.search.current.lock().unwrap().as_ref().unwrap().clone();
                        app.vaults.watched.store(false, Ordering::Release);
                        let second_app = app.clone();
                        let second = tokio::spawn(async move {
                            if history_first {
                                run_other_search(second_app, command, id).await
                            } else {
                                run_report(second_app, Report::History, id).await
                            }
                        });
                        wait(|| app.vaults.watched.load(Ordering::Acquire)).await;
                        let current = app.search.current.lock().unwrap().as_ref().unwrap().clone();
                        assert_eq!(old.0, current.0);
                        assert!(!Arc::ptr_eq(&old.1, &current.1));
                        assert!(old.1.load(Ordering::Acquire));
                        assert!(!current.1.load(Ordering::Acquire));
                        block_tx.send(()).unwrap();
                        blocker.await.unwrap();
                        assert_eq!(
                            first.await.unwrap().unwrap_err(),
                            "ADVANCED_SEARCH_CANCELLED",
                            "{command:?}/{history_first}"
                        );
                        assert!(!current.1.load(Ordering::Acquire));
                        assert!(app.search.current.lock().unwrap().as_ref().is_some_and(|owner| {
                            owner.0 == current.0 && Arc::ptr_eq(&owner.1, &current.1)
                        }));
                        tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                            .await
                            .unwrap();
                        release.send(()).unwrap();
                        assert_eq!(
                            second.await.unwrap().unwrap(),
                            if history_first { command.expected() } else { Report::History.expected() },
                            "{command:?}/{history_first}"
                        );
                        assert_eq!(observation.calls.load(Ordering::Acquire), 1);
                        assert!(!observation.cancelled.load(Ordering::Acquire));
                        assert!(app.search.current.lock().unwrap().is_none());
                    });
                }
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn history_actual_limit_date_and_unavailable_categories_release_owner() {
            for code in [
                "HISTORY_EVENT_FIND_LIMIT",
                "HISTORY_EVENT_FIND_DATE_UNAVAILABLE",
                "HISTORY_EVENT_FIND_UNAVAILABLE",
            ] {
                let (app, observation, release) = fixture(Outcome::Refused(code));
                let caller = tokio::spawn(run_report(
                    app.clone(), Report::History, uuid::Uuid::new_v4().to_string(),
                ));
                tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                    .await
                    .unwrap();
                release.send(()).unwrap();
                assert_eq!(caller.await.unwrap().unwrap_err(), code);
                assert_eq!(observation.calls.load(Ordering::Acquire), 1);
                assert!(observation.completed.load(Ordering::Acquire));
                assert!(!observation.cancelled.load(Ordering::Acquire));
                assert!(app.search.current.lock().unwrap().is_none());
            }
        }
        #[test]
        fn complete_validation_main_busy_and_search_owners_are_independent() {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            runtime.block_on(async {
                let (app, _, _) = fixture(Outcome::Success);
                let (observation, release) = Observation::new(Outcome::Success);
                vault::observe_validation(observation.clone());
                let search = app.search.begin(uuid::Uuid::new_v4()).unwrap();
                assert_eq!(
                    validate_advanced_search_query(
                        tauri::WebviewWindow("settings"),
                        app.state(),
                        config::AdvancedSearchQuery
                    )
                    .await
                    .unwrap_err(),
                    "ADVANCED_SEARCH_MAIN_ONLY"
                );
                assert!(!app.search.validation.load(Ordering::Acquire));
                assert_eq!(observation.calls.load(Ordering::Acquire), 0);
                let task = tokio::spawn(validate(app.clone()));
                observation.started.notified().await;
                assert_eq!(
                    validate(app.clone()).await.unwrap_err(),
                    "ADVANCED_SEARCH_BUSY"
                );
                assert!(!search.cancelled.load(Ordering::Acquire));
                cancel_advanced_search(
                    tauri::WebviewWindow("main"),
                    app.state(),
                    search.id.to_string(),
                )
                .unwrap();
                assert!(search.cancelled.load(Ordering::Acquire));
                assert!(app.search.validation.load(Ordering::Acquire));
                release.send(()).unwrap();
                task.await.unwrap().unwrap();
                assert!(!app.search.validation.load(Ordering::Acquire));
                assert_eq!(observation.calls.load(Ordering::Acquire), 1);
            });
        }
        #[test]
        fn complete_validation_running_abort_retains_permit_until_real_worker_completion() {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            runtime.block_on(async {
                let (app, _, _) = fixture(Outcome::Success);
                let (observation, release) = Observation::new(Outcome::Success);
                vault::observe_validation(observation.clone());
                let task = tokio::spawn(validate(app.clone()));
                observation.started.notified().await;
                task.abort();
                assert!(task.await.unwrap_err().is_cancelled());
                assert_eq!(
                    validate(app.clone()).await.unwrap_err(),
                    "ADVANCED_SEARCH_BUSY"
                );
                release.send(()).unwrap();
                wait(|| observation.completed.load(Ordering::Acquire)).await;
                wait(|| !app.search.validation.load(Ordering::Acquire)).await;
                assert_eq!(observation.calls.load(Ordering::Acquire), 1);
            });
        }
        #[test]
        fn complete_validation_queued_caller_abort_cannot_release_or_replace_the_worker_slot() {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .worker_threads(1)
                .max_blocking_threads(1)
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async {
                let (queued_release, queued_receiver) = mpsc::channel();
                let (started, queued_started) = mpsc::channel();
                let blocker = tokio::task::spawn_blocking(move || {
                    started.send(()).unwrap();
                    queued_receiver
                        .recv_timeout(Duration::from_secs(3))
                        .unwrap();
                });
                queued_started.recv_timeout(Duration::from_secs(3)).unwrap();
                let (app, _, _) = fixture(Outcome::Success);
                let (observation, release) = Observation::new(Outcome::Success);
                vault::observe_validation(observation.clone());
                let task = tokio::spawn(validate(app.clone()));
                wait(|| app.search.validation.load(Ordering::Acquire)).await;
                task.abort();
                assert!(task.await.unwrap_err().is_cancelled());
                assert_eq!(observation.calls.load(Ordering::Acquire), 0);
                assert_eq!(
                    validate(app.clone()).await.unwrap_err(),
                    "ADVANCED_SEARCH_BUSY"
                );
                queued_release.send(()).unwrap();
                blocker.await.unwrap();
                observation.started.notified().await;
                assert_eq!(
                    validate(app.clone()).await.unwrap_err(),
                    "ADVANCED_SEARCH_BUSY"
                );
                release.send(()).unwrap();
                wait(|| !app.search.validation.load(Ordering::Acquire)).await;
                assert_eq!(observation.calls.load(Ordering::Acquire), 1);
            });
        }
        #[test]
        fn complete_validation_errors_and_panic_release_actual_admission_with_fixed_categories() {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            runtime.block_on(async {
                let (app, _, _) = fixture(Outcome::Success);
                for (outcome, code) in [
                    (
                        Outcome::Refused("QUICK_FIND_REGEX_INVALID"),
                        "ADVANCED_SEARCH_REGEX_INVALID",
                    ),
                    (
                        Outcome::Refused("QUICK_FIND_LIMIT"),
                        "ADVANCED_SEARCH_LIMIT",
                    ),
                    (
                        Outcome::Refused("ADVANCED_SEARCH_INVALID_QUERY"),
                        "ADVANCED_SEARCH_INVALID_QUERY",
                    ),
                    (
                        Outcome::Refused("synthetic unknown failure"),
                        "ADVANCED_SEARCH_UNAVAILABLE",
                    ),
                    (Outcome::Panic, "ADVANCED_SEARCH_UNAVAILABLE"),
                ] {
                    let (observation, release) = Observation::new(outcome);
                    vault::observe_validation(observation.clone());
                    release.send(()).unwrap();
                    assert_eq!(validate(app.clone()).await.unwrap_err(), code);
                    assert!(!app.search.validation.load(Ordering::Acquire));
                }
                let (observation, release) = Observation::new(Outcome::Success);
                vault::observe_validation(observation);
                release.send(()).unwrap();
                validate(app.clone()).await.unwrap();
            });
        }
        #[test]
        fn exact_request_identity_and_main_admission_preserve_existing_owner() {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            runtime.block_on(async {
                let (app, observation, _) = fixture(Outcome::Success);
                let permit = app.search.begin(uuid::Uuid::new_v4()).unwrap();
                for id in ["invalid".to_owned(), uuid::Uuid::nil().to_string()] {
                    assert_eq!(
                        run(app.clone(), id.clone()).await.unwrap_err(),
                        "ADVANCED_SEARCH_INVALID_REQUEST"
                    );
                    assert_eq!(
                        cancel_advanced_search(tauri::WebviewWindow("main"), app.state(), id)
                            .unwrap_err(),
                        "ADVANCED_SEARCH_INVALID_REQUEST"
                    );
                }
                assert_eq!(
                    advanced_search_entries(
                        app.clone(),
                        tauri::WebviewWindow("overlay"),
                        config::AdvancedSearchQuery,
                        "synthetic-session".into(),
                        7,
                        uuid::Uuid::new_v4().to_string()
                    )
                    .await
                    .unwrap_err(),
                    "ADVANCED_SEARCH_MAIN_ONLY"
                );
                assert_eq!(
                    cancel_advanced_search(
                        tauri::WebviewWindow("overlay"),
                        app.state(),
                        uuid::Uuid::new_v4().to_string()
                    )
                    .unwrap_err(),
                    "ADVANCED_SEARCH_MAIN_ONLY"
                );
                assert!(!permit.cancelled.load(Ordering::Acquire));
                assert_eq!(observation.calls.load(Ordering::SeqCst), 0);
            });
        }
        #[test]
        fn caller_permit_pointer_identity_rejects_same_id_aba_and_unrelated_cancel() {
            let state = NativeAdvancedSearchState::default();
            let id = uuid::Uuid::new_v4();
            let old = state.begin(id).unwrap();
            let current = state.begin(id).unwrap();
            assert!(old.cancelled.load(Ordering::Acquire));
            drop(old);
            assert!(!current.cancelled.load(Ordering::Acquire));
            assert!(state.current.lock().unwrap().is_some());
            state.cancel(uuid::Uuid::new_v4());
            assert!(!current.cancelled.load(Ordering::Acquire));
            state.cancel(id);
            assert!(current.cancelled.load(Ordering::Acquire));
            assert!(state.current.lock().unwrap().is_none());
            let replacement = state.begin(id).unwrap();
            drop(current);
            assert!(!replacement.cancelled.load(Ordering::Acquire));
            assert!(state.current.lock().unwrap().is_some());
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn busy_stale_and_closing_refusals_never_enter_domain_worker() {
            let (app, observation, _) = fixture(Outcome::Success);
            let guard = app.session.lock().unwrap();
            assert_eq!(
                run(app.clone(), uuid::Uuid::new_v4().to_string())
                    .await
                    .unwrap_err(),
                "ADVANCED_SEARCH_BUSY"
            );
            drop(guard);
            app.session.lock().unwrap().revision = 8;
            assert_eq!(
                run(app.clone(), uuid::Uuid::new_v4().to_string())
                    .await
                    .unwrap_err(),
                "ADVANCED_SEARCH_STALE"
            );
            app.session.lock().unwrap().revision = 7;
            app.vaults.closing.store(true, Ordering::Release);
            assert_eq!(
                run(app.clone(), uuid::Uuid::new_v4().to_string())
                    .await
                    .unwrap_err(),
                "ADVANCED_SEARCH_STALE"
            );
            app.vaults.closing.store(false, Ordering::Release);
            app.vaults.switch("other");
            assert_eq!(
                run(app.clone(), uuid::Uuid::new_v4().to_string())
                    .await
                    .unwrap_err(),
                "ADVANCED_SEARCH_STALE"
            );
            assert_eq!(observation.calls.load(Ordering::SeqCst), 0);
            assert!(app.search.current.lock().unwrap().is_none());
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn abort_and_explicit_cancel_invalidate_running_worker_and_postmatch_publication() {
            for abort in [false, true] {
                let (app, observation, release) = fixture(Outcome::Success);
                let id = uuid::Uuid::new_v4().to_string();
                let caller = tokio::spawn(run(app.clone(), id.clone()));
                tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                    .await
                    .unwrap();
                if abort {
                    caller.abort();
                    assert!(caller.await.unwrap_err().is_cancelled());
                    release.send(()).unwrap();
                } else {
                    cancel_advanced_search(tauri::WebviewWindow("main"), app.state(), id).unwrap();
                    release.send(()).unwrap();
                    assert_eq!(
                        caller.await.unwrap().unwrap_err(),
                        "ADVANCED_SEARCH_CANCELLED"
                    );
                }
                wait(|| observation.completed.load(Ordering::Acquire)).await;
                assert!(observation.cancelled.load(Ordering::Acquire));
                assert!(app.search.current.lock().unwrap().is_none());
            }
        }
        #[test]
        fn queued_worker_captures_revision_lifetime_active_end_and_busy_state() {
            for change in ["revision", "lifetime", "away-back", "busy", "abort"] {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(1)
                    .max_blocking_threads(1)
                    .enable_all()
                    .build()
                    .unwrap();
                runtime.block_on(async {
                    let (started, ready) = tokio::sync::oneshot::channel();
                    let (release_blocker, blocked) = mpsc::channel();
                    let blocker = tokio::task::spawn_blocking(move || {
                        started.send(()).unwrap();
                        blocked.recv_timeout(Duration::from_secs(3)).unwrap();
                    });
                    ready.await.unwrap();
                    let (app, observation, _) = fixture(Outcome::Success);
                    let caller = tokio::spawn(run(app.clone(), uuid::Uuid::new_v4().to_string()));
                    wait(|| app.vaults.watched.load(Ordering::Acquire)).await;
                    // A queued worker owns AppHandle only after the complete command
                    // has captured origin/watch and submitted spawn_blocking.
                    let mut held = None;
                    match change {
                        "revision" => app.session.lock().unwrap().revision += 1,
                        "lifetime" => app.session.lock().unwrap().lifetime += 1,
                        "away-back" => {
                            app.vaults.switch("other");
                            app.vaults.switch("synthetic-session");
                        }
                        "busy" => held = Some(app.session.lock().unwrap()),
                        "abort" => {}
                        _ => unreachable!(),
                    }
                    if change == "abort" {
                        caller.abort();
                        assert!(caller.await.unwrap_err().is_cancelled());
                        release_blocker.send(()).unwrap();
                        wait(|| Arc::strong_count(&app.vaults) == 1).await;
                    } else {
                        release_blocker.send(()).unwrap();
                        let expected = match change {
                            "away-back" => "ADVANCED_SEARCH_CANCELLED",
                            "busy" => "ADVANCED_SEARCH_BUSY",
                            _ => "ADVANCED_SEARCH_STALE",
                        };
                        assert_eq!(caller.await.unwrap().unwrap_err(), expected, "{change}");
                    }
                    drop(held);
                    blocker.await.unwrap();
                    assert_eq!(observation.calls.load(Ordering::SeqCst), 0, "{change}");
                    assert!(app.search.current.lock().unwrap().is_none());
                });
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn safe_domain_errors_and_worker_panic_release_actual_caller_owner() {
            for (outcome, expected) in [
                (
                    Outcome::Refused("QUICK_FIND_LIMIT"),
                    "ADVANCED_SEARCH_LIMIT",
                ),
                (
                    Outcome::Refused("QUICK_FIND_CANCELLED"),
                    "ADVANCED_SEARCH_CANCELLED",
                ),
                (
                    Outcome::Refused("QUICK_FIND_REGEX_INVALID"),
                    "ADVANCED_SEARCH_REGEX_INVALID",
                ),
                (
                    Outcome::Refused("ADVANCED_SEARCH_STALE"),
                    "ADVANCED_SEARCH_STALE",
                ),
                (
                    Outcome::Refused("synthetic opaque failure"),
                    "ADVANCED_SEARCH_UNAVAILABLE",
                ),
                (Outcome::Panic, "ADVANCED_SEARCH_UNAVAILABLE"),
            ] {
                let (app, observation, release) = fixture(outcome);
                let caller = tokio::spawn(run(app.clone(), uuid::Uuid::new_v4().to_string()));
                tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                    .await
                    .unwrap();
                release.send(()).unwrap();
                assert_eq!(caller.await.unwrap().unwrap_err(), expected);
                assert!(app.search.current.lock().unwrap().is_none());
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn successful_command_returns_only_ids_and_releases_owner() {
            let (app, observation, release) = fixture(Outcome::Success);
            let caller = tokio::spawn(run(app.clone(), uuid::Uuid::new_v4().to_string()));
            tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                .await
                .unwrap();
            release.send(()).unwrap();
            assert_eq!(
                caller.await.unwrap().unwrap(),
                vault::NativeAdvancedSearchResult {
                    revision: 7,
                    entry_ids: vec!["synthetic-id".into()]
                }
            );
            assert!(!observation.cancelled.load(Ordering::Acquire));
            assert!(app.search.current.lock().unwrap().is_none());
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn expiry_busy_stale_and_closing_refusals_never_enter_domain_worker() {
            let (app, observation, _) = fixture(Outcome::Success);
            let guard = app.session.lock().unwrap();
            assert_eq!(
                run_expiry(app.clone(), uuid::Uuid::new_v4().to_string())
                    .await
                    .unwrap_err(),
                "ADVANCED_SEARCH_BUSY"
            );
            drop(guard);
            app.session.lock().unwrap().revision = 8;
            assert_eq!(
                run_expiry(app.clone(), uuid::Uuid::new_v4().to_string())
                    .await
                    .unwrap_err(),
                "ADVANCED_SEARCH_STALE"
            );
            app.session.lock().unwrap().revision = 7;
            app.vaults.closing.store(true, Ordering::Release);
            assert_eq!(
                run_expiry(app.clone(), uuid::Uuid::new_v4().to_string())
                    .await
                    .unwrap_err(),
                "ADVANCED_SEARCH_STALE"
            );
            app.vaults.closing.store(false, Ordering::Release);
            app.vaults.switch("other");
            assert_eq!(
                run_expiry(app.clone(), uuid::Uuid::new_v4().to_string())
                    .await
                    .unwrap_err(),
                "ADVANCED_SEARCH_STALE"
            );
            assert_eq!(observation.calls.load(Ordering::SeqCst), 0);
            assert!(app.search.current.lock().unwrap().is_none());
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn expiry_abort_and_explicit_cancel_invalidate_running_worker_and_postmatch_publication(
        ) {
            for abort in [false, true] {
                let (app, observation, release) = fixture(Outcome::Success);
                let id = uuid::Uuid::new_v4().to_string();
                let caller = tokio::spawn(run_expiry(app.clone(), id.clone()));
                tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                    .await
                    .unwrap();
                if abort {
                    caller.abort();
                    assert!(caller.await.unwrap_err().is_cancelled());
                    release.send(()).unwrap();
                } else {
                    cancel_advanced_search(tauri::WebviewWindow("main"), app.state(), id).unwrap();
                    release.send(()).unwrap();
                    assert_eq!(
                        caller.await.unwrap().unwrap_err(),
                        "ADVANCED_SEARCH_CANCELLED"
                    );
                }
                wait(|| observation.completed.load(Ordering::Acquire)).await;
                assert!(observation.cancelled.load(Ordering::Acquire));
                assert!(app.search.current.lock().unwrap().is_none());
            }
        }
        #[test]
        fn expiry_queued_worker_captures_revision_lifetime_active_end_and_busy_state() {
            for change in ["revision", "lifetime", "away-back", "busy", "abort"] {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(1)
                    .max_blocking_threads(1)
                    .enable_all()
                    .build()
                    .unwrap();
                runtime.block_on(async {
                    let (started, ready) = tokio::sync::oneshot::channel();
                    let (release_blocker, blocked) = mpsc::channel();
                    let blocker = tokio::task::spawn_blocking(move || {
                        started.send(()).unwrap();
                        blocked.recv_timeout(Duration::from_secs(3)).unwrap();
                    });
                    ready.await.unwrap();
                    let (app, observation, _) = fixture(Outcome::Success);
                    let caller =
                        tokio::spawn(run_expiry(app.clone(), uuid::Uuid::new_v4().to_string()));
                    wait(|| app.vaults.watched.load(Ordering::Acquire)).await;
                    // A queued worker owns AppHandle only after the complete command
                    // has captured origin/watch and submitted spawn_blocking.
                    let mut held = None;
                    match change {
                        "revision" => app.session.lock().unwrap().revision += 1,
                        "lifetime" => app.session.lock().unwrap().lifetime += 1,
                        "away-back" => {
                            app.vaults.switch("other");
                            app.vaults.switch("synthetic-session");
                        }
                        "busy" => held = Some(app.session.lock().unwrap()),
                        "abort" => {}
                        _ => unreachable!(),
                    }
                    if change == "abort" {
                        caller.abort();
                        assert!(caller.await.unwrap_err().is_cancelled());
                        release_blocker.send(()).unwrap();
                        wait(|| Arc::strong_count(&app.vaults) == 1).await;
                    } else {
                        release_blocker.send(()).unwrap();
                        let expected = match change {
                            "away-back" => "ADVANCED_SEARCH_CANCELLED",
                            "busy" => "ADVANCED_SEARCH_BUSY",
                            _ => "ADVANCED_SEARCH_STALE",
                        };
                        assert_eq!(caller.await.unwrap().unwrap_err(), expected, "{change}");
                    }
                    drop(held);
                    blocker.await.unwrap();
                    assert_eq!(observation.calls.load(Ordering::SeqCst), 0, "{change}");
                    assert!(app.search.current.lock().unwrap().is_none());
                });
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn expiry_safe_domain_errors_and_worker_panic_release_actual_caller_owner() {
            for (outcome, expected) in [
                (
                    Outcome::Refused("QUICK_FIND_LIMIT"),
                    "ADVANCED_SEARCH_LIMIT",
                ),
                (
                    Outcome::Refused("QUICK_FIND_CANCELLED"),
                    "ADVANCED_SEARCH_CANCELLED",
                ),
                (
                    Outcome::Refused("QUICK_FIND_REGEX_INVALID"),
                    "ADVANCED_SEARCH_REGEX_INVALID",
                ),
                (
                    Outcome::Refused("ADVANCED_SEARCH_STALE"),
                    "ADVANCED_SEARCH_STALE",
                ),
                (
                    Outcome::Refused("synthetic opaque failure"),
                    "ADVANCED_SEARCH_UNAVAILABLE",
                ),
                (Outcome::Panic, "ADVANCED_SEARCH_UNAVAILABLE"),
            ] {
                let (app, observation, release) = fixture(outcome);
                let caller =
                    tokio::spawn(run_expiry(app.clone(), uuid::Uuid::new_v4().to_string()));
                tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                    .await
                    .unwrap();
                release.send(()).unwrap();
                assert_eq!(caller.await.unwrap().unwrap_err(), expected);
                assert!(app.search.current.lock().unwrap().is_none());
            }
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn expiry_successful_command_returns_only_ids_and_releases_owner() {
            let (app, observation, release) = fixture(Outcome::Success);
            let caller = tokio::spawn(run_expiry(app.clone(), uuid::Uuid::new_v4().to_string()));
            tokio::time::timeout(Duration::from_secs(3), observation.started.notified())
                .await
                .unwrap();
            release.send(()).unwrap();
            assert_eq!(
                caller.await.unwrap().unwrap(),
                vault::NativeAdvancedSearchResult {
                    revision: 7,
                    entry_ids: vec!["synthetic-id".into()]
                }
            );
            assert!(!observation.cancelled.load(Ordering::Acquire));
            assert!(app.search.current.lock().unwrap().is_none());
        }
        #[tokio::test(flavor = "multi_thread", worker_threads = 1)]
        async fn expiry_all_nine_clock_queries_and_uuid_main_admission_preserve_owner() {
            for range in [
                vault::ExpiryFindRange::Expired,
                vault::ExpiryFindRange::Day1,
                vault::ExpiryFindRange::Day2,
                vault::ExpiryFindRange::Day3,
                vault::ExpiryFindRange::Week1,
                vault::ExpiryFindRange::Week2,
                vault::ExpiryFindRange::Month1,
                vault::ExpiryFindRange::Month2,
                vault::ExpiryFindRange::Future,
            ] {
                let (app, observation, release) = fixture(Outcome::Success);
                release.send(()).unwrap();
                let result = find_expiry_entries(
                    app.clone(),
                    tauri::WebviewWindow("main"),
                    range,
                    "synthetic-session".into(),
                    7,
                    uuid::Uuid::new_v4().to_string(),
                )
                .await
                .unwrap();
                assert_eq!(result.revision, 7);
                assert_eq!(result.entry_ids, vec!["synthetic-id"]);
                assert_eq!(observation.calls.load(Ordering::Acquire), 1);
                assert!(app.search.current.lock().unwrap().is_none());
            }
            let (app, observation, _) = fixture(Outcome::Success);
            let permit = app.search.begin(uuid::Uuid::new_v4()).unwrap();
            for id in [
                "invalid".to_string(),
                uuid::Uuid::nil().to_string(),
                uuid::Uuid::from_u128(1).to_string(),
            ] {
                assert_eq!(
                    run_expiry(app.clone(), id).await.unwrap_err(),
                    "ADVANCED_SEARCH_INVALID_REQUEST"
                );
                assert!(!permit.cancelled.load(Ordering::Acquire));
            }
            assert_eq!(
                find_expiry_entries(
                    app.clone(),
                    tauri::WebviewWindow("overlay"),
                    vault::ExpiryFindRange::Future,
                    "synthetic-session".into(),
                    7,
                    uuid::Uuid::new_v4().to_string()
                )
                .await
                .unwrap_err(),
                "ADVANCED_SEARCH_MAIN_ONLY"
            );
            assert!(!permit.cancelled.load(Ordering::Acquire));
            assert_eq!(observation.calls.load(Ordering::Acquire), 0);
        }
        #[test]
        fn expiry_advanced_cross_replacement_uses_same_actual_caller_permit() {
            for first_expiry in [false, true] {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(1)
                    .max_blocking_threads(1)
                    .enable_all()
                    .build()
                    .unwrap();
                runtime.block_on(async {
                    let (ready_tx, ready_rx) = tokio::sync::oneshot::channel();
                    let (block_tx, block_rx) = mpsc::channel();
                    let block = tokio::task::spawn_blocking(move || {
                        ready_tx.send(()).unwrap();
                        block_rx.recv_timeout(Duration::from_secs(3)).unwrap();
                    });
                    ready_rx.await.unwrap();
                    let (app, observation, release) = fixture(Outcome::Success);
                    let first_id = uuid::Uuid::new_v4().to_string();
                    let first_app = app.clone();
                    let first = tokio::spawn(async move {
                        if first_expiry {
                            run_expiry(first_app, first_id).await
                        } else {
                            run(first_app, first_id).await
                        }
                    });
                    wait(|| app.vaults.watched.load(Ordering::Acquire)).await;
                    let old = app.search.current.lock().unwrap().as_ref().unwrap().clone();
                    app.vaults.watched.store(false, Ordering::Release);
                    let second_app = app.clone();
                    let second = tokio::spawn(async move {
                        let id = uuid::Uuid::new_v4().to_string();
                        if first_expiry {
                            run(second_app, id).await
                        } else {
                            run_expiry(second_app, id).await
                        }
                    });
                    wait(|| app.vaults.watched.load(Ordering::Acquire)).await;
                    assert!(old.1.load(Ordering::Acquire));
                    block_tx.send(()).unwrap();
                    block.await.unwrap();
                    assert_eq!(
                        first.await.unwrap().unwrap_err(),
                        "ADVANCED_SEARCH_CANCELLED"
                    );
                    observation.started.notified().await;
                    release.send(()).unwrap();
                    assert_eq!(
                        second.await.unwrap().unwrap().entry_ids,
                        vec!["synthetic-id"]
                    );
                    assert_eq!(observation.calls.load(Ordering::Acquire), 1);
                    assert!(app.search.current.lock().unwrap().is_none());
                });
            }
        }
    }
}
