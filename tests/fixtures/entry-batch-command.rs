// Entire current entry-tag and quick-edit command modules execute with the same
// real gate and Tokio. Session publication/value mutation remain explicit stubs.
async fn run_entry(
    app: tauri::AppHandle,
    kind: &str,
    revision: u64,
    token: String,
    ids: Vec<String>,
) -> Result<vault::EntryQuickEditResult, String> {
    use tauri::Manager;
    let session_id = "synthetic-session".to_owned();
    match kind {
        "tags" => {
            commands::entry_tags::mutate_entry_tags(
                app.clone(),
                app.state(),
                app.state(),
                session_id,
                ids,
                vec!["literal Tag".into()],
                vault::EntryTagOperation::Add,
                revision,
                token,
            )
            .await
        }
        "expiry" => {
            commands::entry_quick_edit::set_entries_expiry(
                app.clone(),
                app.state(),
                app.state(),
                session_id,
                ids,
                vault::EntryExpiryAction::Never,
                revision,
                token,
            )
            .await
        }
        "color" => {
            commands::entry_quick_edit::set_entries_color(
                app.clone(),
                app.state(),
                app.state(),
                session_id,
                ids,
                Some("#Ab12Cd".into()),
                revision,
                token,
            )
            .await
        }
        "icon" => {
            commands::entry_quick_edit::set_entries_icon(
                app.clone(),
                app.state(),
                app.state(),
                session_id,
                ids,
                vault::EntryIconSelection::BuiltIn { index: 68 },
                revision,
                token,
            )
            .await
        }
        _ => panic!("unknown synthetic kind"),
    }
}
async fn run_entry_valid(
    app: tauri::AppHandle,
    kind: &'static str,
) -> Result<vault::EntryQuickEditResult, String> {
    run_entry(
        app,
        kind,
        7,
        uuid::Uuid::nil().to_string(),
        vec![uuid::Uuid::nil().to_string()],
    )
    .await
}
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn entry_commands_keep_worker_and_persistence_permits_after_caller_abort() {
    for kind in ["tags", "expiry", "color", "icon"] {
        let (app, observation, release) = fixture(Outcome::Success);
        let caller = tokio::spawn(run_entry_valid(app.clone(), kind));
        tokio::time::timeout(Duration::from_secs(2), observation.started.notified())
            .await
            .unwrap();
        assert!(app.vaults.busy());
        caller.abort();
        assert!(caller.await.unwrap_err().is_cancelled());
        assert!(app.vaults.busy());
        assert_eq!(observation.publications.load(Ordering::SeqCst), 0);
        release.send(()).unwrap();
        until_idle(&app).await;
        assert_eq!(observation.publications.load(Ordering::SeqCst), 1);
        assert!(observation.requests.lock().unwrap()[0].starts_with(kind));
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn entry_commands_refusal_and_panic_release_owned_permits_without_publication() {
    for kind in ["tags", "expiry", "color", "icon"] {
        for outcome in [Outcome::Refused, Outcome::Panic] {
            let (app, observation, release) = fixture(outcome);
            let caller = tokio::spawn(run_entry_valid(app.clone(), kind));
            tokio::time::timeout(Duration::from_secs(2), observation.started.notified())
                .await
                .unwrap();
            release.send(()).unwrap();
            assert!(caller.await.unwrap().is_err());
            until_idle(&app).await;
            assert_eq!(observation.publications.load(Ordering::SeqCst), 0);
        }
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn entry_commands_invalid_token_revision_and_overflow_refuse_before_admission() {
    for kind in ["tags", "expiry", "color", "icon"] {
        for (revision, token, ids) in [
            (8, uuid::Uuid::nil().to_string(), vec![]),
            (7, "bad-token".into(), vec![]),
            (7, uuid::Uuid::from_u128(1).to_string(), vec![]),
            (
                7,
                uuid::Uuid::nil().to_string(),
                vec![uuid::Uuid::nil().to_string(); 10_001],
            ),
        ] {
            let (app, observation, _) = fixture(Outcome::Success);
            assert!(run_entry(app.clone(), kind, revision, token, ids)
                .await
                .is_err());
            assert!(!app.vaults.busy());
            assert!(observation.requests.lock().unwrap().is_empty());
            assert_eq!(observation.publications.load(Ordering::SeqCst), 0);
        }
    }
}
#[test]
fn entry_commands_recheck_origin_when_a_queued_worker_starts() {
    for kind in ["tags", "expiry", "color", "icon"] {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .max_blocking_threads(1)
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let (held, release_held) = mpsc::channel();
            tauri::async_runtime::queue_next(release_held);
            let (app, observation, _release) = fixture(Outcome::Success);
            let caller = tokio::spawn(run_entry_valid(app.clone(), kind));
            tokio::time::timeout(Duration::from_secs(2), async {
                while !app.vaults.busy() {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            })
            .await
            .unwrap();
            // A queued worker has not locked the synthetic session yet.
            assert!(run_entry_valid(app.clone(), kind).await.is_err());
            observation.revision.store(8, Ordering::SeqCst);
            held.send(()).unwrap();
            assert!(caller.await.unwrap().is_err());
            until_idle(&app).await;
            assert!(observation.requests.lock().unwrap().is_empty());
            assert_eq!(observation.checks.load(Ordering::SeqCst), 3);
            assert_eq!(observation.publications.load(Ordering::SeqCst), 0);
        });
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn old_history_command_forwards_days_and_rejects_inappropriate_or_excess_days() {
    use tauri::Manager;
    for days in [0, 3650] {
        let (app, observation, release) = fixture(Outcome::Success);
        let owned = app.clone();
        let caller = tokio::spawn(async move {
            commands::maintenance::maintain_database(
                owned.clone(),
                owned.state(),
                owned.state(),
                "synthetic-session".into(),
                vault::DatabaseMaintenanceKind::OldHistory,
                7,
                uuid::Uuid::nil().to_string(),
                Some(days),
            )
            .await
        });
        tokio::time::timeout(Duration::from_secs(2), observation.started.notified())
            .await
            .unwrap();
        release.send(()).unwrap();
        assert_eq!(caller.await.unwrap().unwrap().changed, 5);
        until_idle(&app).await;
        assert_eq!(
            observation.requests.lock().unwrap()[0],
            format!("maintenance:OldHistory:Some({days})")
        );
    }
    for (kind, days) in [
        (vault::DatabaseMaintenanceKind::OldHistory, 3651),
        (vault::DatabaseMaintenanceKind::RepairTags, 1),
    ] {
        let (app, observation, _) = fixture(Outcome::Success);
        assert!(commands::maintenance::maintain_database(
            app.clone(),
            app.state(),
            app.state(),
            "synthetic-session".into(),
            kind,
            7,
            uuid::Uuid::nil().to_string(),
            Some(days)
        )
        .await
        .is_err());
        assert_eq!(observation.checks.load(Ordering::SeqCst), 0);
        assert!(!app.vaults.busy());
    }
}
