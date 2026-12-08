use super::autotype_matching_tests::fixture;
use super::database_journal::{read_records, DatabaseChangeAction, DatabaseChangeObject};
use super::*;
use crate::vault::{EntryInput, GroupInput};

fn log(session: &VaultSession) -> serde_json::Value {
    serde_json::to_value(session.database_change_log(session.revision).unwrap()).unwrap()
}

fn records(session: &VaultSession) -> Vec<(DatabaseChangeObject, String, DatabaseChangeAction)> {
    read_records(session.require_db().unwrap())
        .unwrap()
        .into_iter()
        .map(|record| (record.object_type, record.name, record.action))
        .collect()
}

fn entry_input(group: &str, title: &str, password: &str) -> EntryInput {
    serde_json::from_value(serde_json::json!({
        "groupUuid": group, "title": title, "username": "synthetic-user",
        "password": password, "url": "https://journal.example", "notes": ""
    }))
    .unwrap()
}

#[test]
fn journal_time_format_is_fixed_width_and_orders_chronologically() {
    let stamp = |nanos: u32| {
        super::database_journal::format_time(
            chrono::DateTime::from_timestamp(1_700_000_000, nanos)
                .unwrap()
                .naive_utc(),
        )
        .unwrap()
    };
    let a = stamp(5);
    let b = stamp(123_456_789);
    let c = stamp(500_000_000);
    assert_eq!(a.len(), b.len(), "{a} vs {b}");
    assert_eq!(b.len(), c.len(), "{b} vs {c}");
    assert!(a < b && b < c, "{a} {b} {c}");
}

#[test]
fn journal_records_names_only_for_in_place_and_candidate_mutations() {
    let (_dir, mut session, id) = fixture();
    session.save().unwrap();
    let base = records(&session).len();
    session
        .update_entry(
            &id.uuid().to_string(),
            &entry_input("root", "Renamed synthetic", "a-different-synthetic-secret"),
        )
        .unwrap();
    session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.into()),
            name: "Journaled group".into(),
            icon: None,
        })
        .unwrap();
    session.delete_entries(&[id.uuid().to_string()]).unwrap();
    // Newest batch first: delete (bin group + entry), created group, edit.
    // The saved fixture baseline sits at the tail.
    let all = records(&session);
    let all = &all[..all.len() - base];
    assert_eq!(all.len(), 9);
    let deleted = all
        .iter()
        .position(|(kind, name, _)| {
            *kind == DatabaseChangeObject::Entry && name == "Renamed synthetic"
        })
        .unwrap();
    let created_group = all
        .iter()
        .position(|(kind, name, _)| {
            *kind == DatabaseChangeObject::Group && name == "Journaled group"
        })
        .unwrap_or_else(|| panic!("all={all:?}"));
    // The rewrite also moved the entry to the root group.
    let modified = all
        .iter()
        .position(|(kind, name, action)| {
            *kind == DatabaseChangeObject::Entry
                && name == "Renamed synthetic"
                && *action == DatabaseChangeAction::Moved
        })
        .unwrap();
    assert!(deleted < created_group && created_group < modified);
    assert_eq!(all[deleted].2, DatabaseChangeAction::Deleted);
    assert_eq!(all[created_group].2, DatabaseChangeAction::Created);
    let value = log(&session);
    let text = value.to_string();
    assert!(!text.contains("a-different-synthetic-secret"));
    assert!(!text.contains("synthetic-secret"));
    assert!(!text.contains("synthetic-user"));
    assert!(text.contains("password"));
    // Three mutations are exactly three batches; one batch holds every object it touched.
    let batches: std::collections::BTreeSet<String> = value["records"]
        .as_array()
        .unwrap()
        .iter()
        .map(|record| record["batchId"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(batches.len(), 4);
    assert!(session.dirty);
}

#[test]
fn journal_survives_encrypted_save_reopen_and_keeps_delete_records() {
    let (dir, mut session, id) = fixture();
    session.save().unwrap();
    let base = records(&session).len();
    session.delete_entry(&id.uuid().to_string()).unwrap();
    session.save().unwrap();
    let before = log(&session);
    session.save().unwrap();
    assert!(!session.dirty);
    let mut reopened = VaultSession::default();
    reopened
        .open(
            &dir.path().join("synthetic-match.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    let after = log(&reopened);
    assert_eq!(
        after["records"],
        before["records"],
        "before={:?} after={:?}",
        records(&session),
        records(&reopened)
    );
    let after_records = records(&reopened);
    assert_eq!(after_records.len(), base + 5);
    assert_eq!(after_records[0].0, DatabaseChangeObject::Entry);
    assert_eq!(after_records[0].1, "Synthetic-login");
    assert_eq!(after_records[0].2, DatabaseChangeAction::Deleted);
    assert!(after_records[..after_records.len() - base]
        .iter()
        .any(|(kind, name, action)| {
            *kind == DatabaseChangeObject::Group
                && name == "回收站"
                && *action == DatabaseChangeAction::Created
        }));
    let stored = reopened
        .require_db()
        .unwrap()
        .meta
        .custom_data
        .keys()
        .filter(|key| key.starts_with("SecPivot.ChangeJournal.v1."))
        .count();
    assert_eq!(stored, 2, "fixture batch + delete batch");
    assert!(!reopened.dirty);
}

#[test]
fn journal_failure_blocks_save_without_losing_the_edit() {
    let (_dir, mut session, id) = fixture();
    session.save().unwrap();
    {
        let db = session.require_db_mut().unwrap();
        db.meta.custom_data.insert(
            "SecPivot.ChangeJournal.v1.corrupt".into(),
            keepass::db::CustomDataItem {
                value: Some(keepass::db::CustomDataValue::String("{not json".into())),
                last_modification_time: None,
            },
        );
    }
    session.toggle_favorite(&id.uuid().to_string()).unwrap();
    assert!(session.dirty);
    let error = session.save().unwrap_err();
    assert!(error.contains("DATABASE_CHANGE_LOG"));
    assert!(session.dirty);
    let reopened = VaultSession::default();
    assert!(reopened.database_change_log(0).is_err());
    assert!(session.database_change_log(session.revision).is_err());
}

#[test]
fn journal_is_isolated_per_database_session() {
    let (dir, mut first, _id) = fixture();
    first.save().unwrap();
    first
        .add_entry(&entry_input(
            "root",
            "First database entry",
            "synthetic-one",
        ))
        .unwrap();
    let second_path = dir.path().join("second.kdbx");
    first.save_as(&second_path).unwrap();
    let mut second = VaultSession::default();
    second
        .create(
            &dir.path().join("third.kdbx"),
            "synthetic-master",
            "Aes",
            "Aes256",
            "None",
            None,
        )
        .unwrap();
    let second_base = records(&second).len();
    second
        .add_entry(&entry_input(
            "root",
            "Second database entry",
            "synthetic-two",
        ))
        .unwrap();
    let second_records = records(&second);
    assert_eq!(second_records.len(), second_base + 2);
    assert_eq!(second_records[0].1, "Second database entry");
    assert_eq!(second_records[0].2, DatabaseChangeAction::Created);
    let mut first_reopened = VaultSession::default();
    first_reopened
        .open(&second_path, "synthetic-master", None)
        .unwrap();
    let first_records = records(&first_reopened);
    assert!(first_records
        .iter()
        .all(|(_, name, _)| name != "Second database entry"));
    assert!(first_records
        .iter()
        .any(|(_, name, _)| name == "First database entry"));
}

#[test]
fn journal_merge_keeps_batches_from_both_devices_and_reads_them_in_time_order() {
    use crate::vault::merge::merge_databases;
    let mut base = Database::new();
    let id = base.root_mut().add_entry().id();
    base.entry_mut(id)
        .unwrap()
        .set_unprotected(FIELD_TITLE, "Base");
    let pin = |db: &mut Database, label: &str, seconds: i64| {
        db.entry_mut(id)
            .unwrap()
            .set_unprotected(FIELD_TITLE, label);
        db.entry_mut(id).unwrap().times.last_modification = Some(
            chrono::DateTime::from_timestamp(1_700_000_000 + seconds, 0)
                .unwrap()
                .naive_utc(),
        );
    };
    // One real batch per side through the production append path.
    let mut local = base.clone();
    pin(&mut local, "Local edit", 30);
    let mut local_next = local.clone();
    pin(&mut local_next, "Local edit", 30);
    super::database_journal::append_changes(&base, &mut local_next).unwrap();
    let mut remote = base.clone();
    pin(&mut remote, "Remote edit", 20);
    let mut remote_next = remote.clone();
    super::database_journal::append_changes(&base, &mut remote_next).unwrap();
    assert_eq!(read_records(&local_next).unwrap().len(), 1);
    assert_eq!(read_records(&remote_next).unwrap().len(), 1);
    let merged = merge_databases(&local_next, &remote_next).unwrap();
    let records = read_records(&merged).unwrap();
    let names: Vec<_> = records.iter().map(|record| record.name.as_str()).collect();
    assert_eq!(names.len(), 2);
    assert!(names.contains(&"Local edit") && names.contains(&"Remote edit"));
    // Newest first, and the two devices never share a batch time.
    assert!(records[0].time > records[1].time);
    assert_ne!(records[0].batch_id, records[1].batch_id);
    // Re-merging either peer is idempotent for the journal.
    assert_eq!(
        read_records(&merge_databases(&merged, &remote_next).unwrap())
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        read_records(&merge_databases(&merged, &local_next).unwrap())
            .unwrap()
            .len(),
        2
    );
    // Non-journal meta custom data is untouched by this union.
    assert!(merged
        .meta
        .custom_data
        .keys()
        .all(|key| key.starts_with(super::database_journal::PREFIX)));
}
