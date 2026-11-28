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
