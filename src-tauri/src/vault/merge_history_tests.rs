use super::*;
use keepass::db::{Entry, History, Times};

fn history_versions(db: &Database, id: EntryId) -> Vec<Entry> {
    db.entry(id)
        .unwrap()
        .history
        .as_ref()
        .unwrap()
        .get_entries()
        .to_vec()
}

fn missing_time_pair(different_histories: bool) -> (Database, Database, EntryId) {
    let (base, id) = merge_base_db();
    let mut local = base.clone();
    let mut source = base;
    let mut missing = (*local.entry(id).unwrap()).clone();
    missing.history = None;
    missing.times.last_modification = None;
    missing.set_unprotected("Title", "Synthetic undated version");
    let mut epoch = missing.clone();
    epoch.times.last_modification = Some(Times::epoch());
    // A genuinely epoch-dated version is distinct from an undated one even
    // when every content field is identical. No time may be fabricated.
    for (db, current_time) in [(&mut local, merge_ts(40)), (&mut source, merge_ts(50))] {
        let mut entry = db.entry_mut(id).unwrap();
        entry.set_unprotected("Title", "Synthetic converged");
        entry.times.last_modification = Some(current_time);
        entry.history = Some(History::from_entries(vec![missing.clone(), epoch.clone()]));
    }
    if different_histories {
        let mut extra = missing;
        extra.set_protected("Password", "synthetic-source-history");
        source.entry_mut(id).unwrap().history = Some(History::from_entries(vec![epoch, extra]));
    }
    (local, source, id)
}

fn assert_missing_times(different_histories: bool) {
    let (local, source, id) = missing_time_pair(different_histories);
    let expected_count = if different_histories { 3 } else { 2 };
    for (a, b) in [(&local, &source), (&source, &local)] {
        let original_a = a.clone();
        let original_b = b.clone();
        let merged = merge_databases(a, b).unwrap();
        let versions = history_versions(&merged, id);
        assert_eq!(versions.len(), expected_count);
        assert_eq!(
            versions
                .iter()
                .filter(|e| e.times.last_modification.is_none())
                .count(),
            expected_count - 1,
            "undated histories must retain missing modification dates"
        );
        assert_eq!(
            versions
                .iter()
                .filter(|e| e.times.last_modification == Some(Times::epoch()))
                .count(),
            1,
            "only the actual epoch-dated version may have an epoch date"
        );
        assert_eq!(a, &original_a);
        assert_eq!(b, &original_b);
        for peer in [a, b] {
            let repeated = merge_databases(&merged, peer).unwrap();
            assert_eq!(history_versions(&repeated, id), versions);
        }
    }
}

#[test]
fn merge_history_identical_undated_versions_are_not_retimestamped() {
    assert_missing_times(false);
}

#[test]
fn merge_history_different_undated_versions_do_not_grow_on_resync() {
    assert_missing_times(true);
}

fn creation_versions(db: &Database, id: EntryId) -> Vec<Option<NaiveDateTime>> {
    history_versions(db, id)
        .into_iter()
        .map(|entry| entry.times.creation)
        .collect()
}

#[test]
fn merge_history_creation_only_variants_survive_reopen_and_resync() {
    let dir = TempDir::new().unwrap();
    for equal_current in [false, true] {
        let (base, id) = merge_base_db();
        let mut snapshot = (*base.entry(id).unwrap()).clone();
        snapshot.history = None;
        snapshot.times.last_modification = Some(merge_ts(20));
        let mut undated = snapshot.clone();
        undated.times.creation = None;
        let mut local = base.clone();
        let mut source = base;
        local.entry_mut(id).unwrap().times.last_modification = Some(merge_ts(40));
        source.entry_mut(id).unwrap().times.last_modification =
            Some(merge_ts(if equal_current { 40 } else { 50 }));
        local.entry_mut(id).unwrap().history = Some(History::from_entries(vec![snapshot]));
        source.entry_mut(id).unwrap().history = Some(History::from_entries(vec![undated]));
        for (index, (a, b)) in [(&local, &source), (&source, &local)]
            .into_iter()
            .enumerate()
        {
            let merged = merge_databases(a, b).unwrap();
            let inspect = |db: &Database| {
                let mut versions = creation_versions(db, id);
                versions.sort();
                assert_eq!(versions, vec![None, Some(merge_ts(0))]);
            };
            inspect(&merged);
            let path = dir
                .path()
                .join(format!("synthetic-creation-{equal_current}-{index}.kdbx"));
            save_database(
                &merged,
                &path,
                DatabaseKey::new().with_password("synthetic-only"),
            )
            .unwrap();
            let mut reopened = VaultSession::default();
            reopened.open(&path, "synthetic-only", None).unwrap();
            inspect(reopened.require_db().unwrap());
            for peer in [a, b] {
                inspect(&merge_databases(reopened.require_db().unwrap(), peer).unwrap());
            }
        }
    }
}

#[test]
fn merge_history_creation_only_losing_current_versions_are_retained() {
    let (mut local, id) = merge_base_db();
    let mut source = local.clone();
    local.entry_mut(id).unwrap().times.last_modification = Some(merge_ts(40));
    source.entry_mut(id).unwrap().times.last_modification = Some(merge_ts(50));
    source.entry_mut(id).unwrap().times.creation = Some(merge_ts(2));
    for (a, b) in [(&local, &source), (&source, &local)] {
        let before_a = a.clone();
        let before_b = b.clone();
        let merged = merge_databases(a, b).unwrap();
        assert_eq!(merged.entry(id).unwrap().times.creation, Some(merge_ts(2)));
        assert_eq!(creation_versions(&merged, id), vec![Some(merge_ts(0))]);
        for peer in [a, b] {
            assert_eq!(
                creation_versions(&merge_databases(&merged, peer).unwrap(), id),
                vec![Some(merge_ts(0))]
            );
        }
        assert_eq!(a, &before_a);
        assert_eq!(b, &before_b);
    }
}

#[test]
fn merge_history_creation_equal_current_conflicts_refuse_without_mutation() {
    for creation in [None, Some(merge_ts(2))] {
        let (local, id) = merge_base_db();
        let mut source = local.clone();
        source.entry_mut(id).unwrap().times.creation = creation;
        for (a, b) in [(&local, &source), (&source, &local)] {
            let before_a = a.clone();
            let before_b = b.clone();
            assert!(merge_databases(a, b).unwrap_err().contains("同一时间戳"));
            assert_eq!(a, &before_a);
            assert_eq!(b, &before_b);
        }
    }
}

#[test]
fn merge_history_creation_identity_ignores_access_usage_and_move_bookkeeping() {
    let (mut local, id) = merge_base_db();
    let mut source = local.clone();
    let mut snapshot = (*local.entry(id).unwrap()).clone();
    snapshot.history = None;
    snapshot.times.last_modification = Some(merge_ts(5));
    let mut accessed = snapshot.clone();
    accessed.times.last_access = Some(merge_ts(20));
    accessed.times.usage_count = Some(9);
    accessed.times.location_changed = Some(merge_ts(30));
    local.entry_mut(id).unwrap().history = Some(History::from_entries(vec![snapshot]));
    source.entry_mut(id).unwrap().history = Some(History::from_entries(vec![accessed]));
    for (a, b) in [(&local, &source), (&source, &local)] {
        let merged = merge_databases(a, b).unwrap();
        assert_eq!(history_versions(&merged, id).len(), 1);
        for peer in [a, b] {
            assert_eq!(
                history_versions(&merge_databases(&merged, peer).unwrap(), id).len(),
                1
            );
        }
    }
}

#[test]
fn restore_history_creation_metadata_restores_snapshot_and_records_fresh_access() {
    let dir = TempDir::new().unwrap();
    for (index, (creation, usage)) in [
        (Some(merge_ts(1)), Some(3usize)),
        (None, None),
        (Some(merge_ts(1)), Some(usize::MAX)),
    ]
    .into_iter()
    .enumerate()
    {
        let (mut db, id) = merge_base_db();
        let mut snapshot = (*db.entry(id).unwrap()).clone();
        snapshot.history = None;
        snapshot.times.creation = creation;
        snapshot.times.last_modification = Some(merge_ts(5));
        snapshot.times.last_access = Some(merge_ts(6));
        snapshot.times.usage_count = usage;
        snapshot.times.location_changed = Some(merge_ts(7));
        {
            let mut entry = db.entry_mut(id).unwrap();
            entry.times.creation = Some(merge_ts(2));
            entry.times.last_modification = Some(merge_ts(40));
            entry.times.last_access = Some(merge_ts(45));
            entry.times.usage_count = Some(9);
            entry.times.location_changed = Some(merge_ts(80));
            entry.history = Some(History::from_entries(vec![snapshot]));
        }
        let before = (*db.entry(id).unwrap()).clone();
        let path = dir
            .path()
            .join(format!("synthetic-restore-creation-{index}.kdbx"));
        save_database(
            &db,
            &path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut session = VaultSession::default();
        session.open(&path, "synthetic-only", None).unwrap();
        let start = Times::now();
        session.restore_history_fixture(&id.to_string(), 0).unwrap();
        let end = Times::now();
        let inspect = |db: &Database| {
            let entry = db.entry(id).unwrap();
            assert_eq!(entry.times.creation, creation);
            assert_eq!(
                entry.times.usage_count,
                usage.map(|count| count.saturating_add(1))
            );
            assert_eq!(entry.times.last_access, entry.times.last_modification);
            let modified = entry.times.last_modification.unwrap();
            assert!(modified >= start && modified <= end);
            assert_eq!(entry.times.location_changed, Some(merge_ts(80)));
            assert_eq!(entry.parent().id(), db.root().id());
            let undo = entry
                .history
                .as_ref()
                .unwrap()
                .get_entries()
                .iter()
                .find(|version| version.times.last_modification == before.times.last_modification)
                .unwrap();
            assert_eq!(undo.times, before.times);
        };
        inspect(session.require_db().unwrap());
        session.save().unwrap();
        session.close();
        session.open(&path, "synthetic-only", None).unwrap();
        inspect(session.require_db().unwrap());
        let restored_times = session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .times
            .clone();
        let undo_index = history_versions(session.require_db().unwrap(), id)
            .iter()
            .position(|version| version.times.last_modification == before.times.last_modification)
            .unwrap();
        session
            .restore_history_fixture(&id.to_string(), undo_index)
            .unwrap();
        let inspect_undo = |db: &Database| {
            let entry = db.entry(id).unwrap();
            assert_eq!(entry.times.creation, before.times.creation);
            assert_eq!(entry.times.usage_count, Some(10));
            assert_eq!(entry.times.last_access, entry.times.last_modification);
            assert_eq!(entry.times.location_changed, before.times.location_changed);
            assert!(entry
                .history
                .as_ref()
                .unwrap()
                .get_entries()
                .iter()
                .any(|version| version.times == restored_times));
        };
        inspect_undo(session.require_db().unwrap());
        session.save().unwrap();
        session.close();
        session.open(&path, "synthetic-only", None).unwrap();
        inspect_undo(session.require_db().unwrap());
    }
}

#[test]
fn merge_history_missing_dates_survive_kdbx_save_reopen_and_restore() {
    let dir = TempDir::new().unwrap();
    let (local, source, id) = missing_time_pair(true);
    let merged = merge_databases(&local, &source).unwrap();
    let path = dir.path().join("synthetic-undated-history.kdbx");
    save_database(
        &merged,
        &path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    let mut session = VaultSession::default();
    session.open(&path, "synthetic-only", None).unwrap();
    let versions = history_versions(session.require_db().unwrap(), id);
    assert_eq!(
        versions
            .iter()
            .filter(|e| e.times.last_modification.is_none())
            .count(),
        2
    );
    for peer in [&local, &source] {
        let repeated = merge_databases(session.require_db().unwrap(), peer).unwrap();
        assert_eq!(history_versions(&repeated, id), versions);
    }
    let index = versions
        .iter()
        .position(|e| e.get("Password") == Some("synthetic-source-history"))
        .unwrap();
    session
        .restore_history_fixture(&id.to_string(), index)
        .unwrap();
    assert_eq!(
        session.get_entry_password(&id.to_string()).unwrap(),
        "synthetic-source-history"
    );
}

#[test]
fn merge_history_same_time_protection_policy_tags_and_quality_remain_distinct() {
    use keepass::db::Value;
    let dir = TempDir::new().unwrap();
    let (base, id) = merge_base_db();
    let mut snapshot = (*base.entry(id).unwrap()).clone();
    snapshot.history = None;
    snapshot.times.last_modification = Some(merge_ts(20));
    snapshot.set_protected("Synthetic token", "synthetic-history-value");
    let mut variants = vec![snapshot.clone(); 6];
    variants[1].set_unprotected("Synthetic token", "synthetic-history-value");
    variants[2].tags = vec!["synthetic-history-tag".into()];
    variants[3].quality_check = false;
    variants[4].fields.insert(
        FIELD_WEBSITE_RULES.into(),
        Value::protected(
            r#"{"version":1,"rules":[{"url":"https://synthetic.example","mode":"host"}]}"#,
        ),
    );
    variants[5].fields.insert(
        FIELD_WEBSITE_RULES.into(),
        Value::protected(
            r#"{"version":1,"rules":[{"url":"https://synthetic.example","mode":"exact"}]}"#,
        ),
    );
    for equal_current in [false, true] {
        let mut local = base.clone();
        let mut remote = base.clone();
        for (db, time, indices) in [
            (&mut local, merge_ts(40), vec![0, 1, 2]),
            (
                &mut remote,
                merge_ts(if equal_current { 40 } else { 50 }),
                vec![0, 3, 4, 5],
            ),
        ] {
            let mut entry = db.entry_mut(id).unwrap();
            entry.times.last_modification = Some(time);
            entry.history = Some(History::from_entries(
                indices.into_iter().map(|i| variants[i].clone()).collect(),
            ));
        }
        for (a, b) in [(&local, &remote), (&remote, &local)] {
            let merged = merge_databases(a, b).unwrap();
            let versions = history_versions(&merged, id);
            assert_eq!(versions.len(), variants.len());
            for variant in &variants {
                assert!(versions.contains(variant));
            }
            let path = dir.path().join("synthetic-history-content.kdbx");
            save_database(
                &merged,
                &path,
                DatabaseKey::new().with_password("synthetic-only"),
            )
            .unwrap();
            let mut session = VaultSession::default();
            session.open(&path, "synthetic-only", None).unwrap();
            assert_eq!(
                history_versions(session.require_db().unwrap(), id),
                versions
            );
            for peer in [a, b] {
                let repeated = merge_databases(session.require_db().unwrap(), peer).unwrap();
                assert_eq!(history_versions(&repeated, id), versions);
            }
        }
    }
}
