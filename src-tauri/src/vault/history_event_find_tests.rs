use super::autotype_matching_tests::fixture;
use super::history_event_find::{event_time, time_key};
use super::*;
use keepass::db::{CustomDataItem, CustomDataValue, History, Value};
use std::cell::Cell;

fn time(seconds: i64) -> chrono::NaiveDateTime {
    chrono::DateTime::from_timestamp(1_700_000_000 + seconds, 0)
        .unwrap()
        .naive_utc()
}
fn events(session: &VaultSession) -> serde_json::Value {
    serde_json::to_value(
        session
            .find_history_events(session.revision, &|| false)
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn history_events_sort_unordered_versions_compare_adjacent_and_retain_duplicate_times() {
    let (_dir, mut session, id) = fixture();
    let db = session.require_db_mut().unwrap();
    let current = db.entry(id).unwrap();
    let mut oldest = (*current).clone();
    oldest.history = None;
    oldest.times.last_modification = Some(time(1));
    oldest
        .fields
        .insert(FIELD_PASSWORD.into(), Value::protected("synthetic-old"));
    let mut middle = oldest.clone();
    middle.times.last_modification = Some(time(2));
    middle
        .fields
        .insert(FIELD_PASSWORD.into(), Value::protected("synthetic-middle"));
    let mut same_time = middle.clone();
    same_time
        .fields
        .insert(FIELD_TITLE.into(), Value::unprotected("historical-title"));
    let mut entry = db.entry_mut(id).unwrap();
    entry.history = Some(History::from_entries(vec![middle, oldest, same_time]));
    entry.times.last_modification = Some(time(3));
    let before = db.clone();
    let value = events(&session);
    let rows = value["events"].as_array().unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!(
        rows.iter()
            .map(|v| v["ordinal"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        vec![3, 2, 1, 0]
    );
    assert!(rows.iter().all(|v| v["entryId"] == id.uuid().to_string()));
    assert_eq!(rows[1]["time"], rows[2]["time"]);
    assert!(rows[3]["created"].as_bool().unwrap());
    assert!(rows[3]["changes"].as_array().unwrap().is_empty());
    assert_eq!(rows[1]["changes"][0]["kind"], "title");
    assert_eq!(rows[2]["changes"][0]["kind"], "password");
    assert!(!value.to_string().contains("synthetic-old"));
    assert!(!value.to_string().contains("synthetic-middle"));
    assert!(!value.to_string().contains("historical-title"));
    assert_eq!(session.require_db().unwrap(), &before);
}

#[test]
fn history_events_include_creation_root_disabled_groups_bin_and_more_than_five_hundred() {
    let (_dir, mut session, id) = fixture();
    let db = session.require_db_mut().unwrap();
    db.entry_mut(id).unwrap().times.last_modification = Some(time(0));
    let root = db.root().id();
    let disabled = db.root_mut().add_group().id();
    db.group_mut(disabled).unwrap().enable_searching = Some(false);
    let bin = db.root_mut().add_group().id();
    db.meta.recyclebin_uuid = Some(bin.uuid());
    let mut expected = vec![id.uuid().to_string()];
    for index in 0..502 {
        let parent = if index == 0 {
            disabled
        } else if index == 1 {
            bin
        } else {
            root
        };
        let entry_id = db.group_mut(parent).unwrap().add_entry().id();
        let mut entry = db.entry_mut(entry_id).unwrap();
        expected.push(entry.id().uuid().to_string());
        entry.times.last_modification = Some(time(0));
    }
    let value = events(&session);
    let rows = value["events"].as_array().unwrap();
    assert_eq!(rows.len(), 503);
    let actual: std::collections::HashSet<_> = rows
        .iter()
        .map(|v| v["entryId"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(actual, expected.into_iter().collect());
    assert!(rows
        .iter()
        .all(|v| v["created"] == true && v["changes"].as_array().unwrap().is_empty()));
}

#[test]
fn history_events_compare_all_custom_names_protection_and_plugin_dates_without_values() {
    let (_dir, mut session, id) = fixture();
    let db = session.require_db_mut().unwrap();
    let mut old = (*db.entry(id).unwrap()).clone();
    old.history = None;
    old.times.last_modification = Some(time(1));
    old.fields
        .insert("otp".into(), Value::unprotected("synthetic-otp"));
    old.fields.insert("empty".into(), Value::unprotected(""));
    old.custom_data.insert(
        "plugin".into(),
        CustomDataItem {
            value: Some(CustomDataValue::String("synthetic-plugin".into())),
            last_modification_time: Some(time(5)),
        },
    );
    let mut entry = db.entry_mut(id).unwrap();
    entry.fields = old.fields.clone();
    entry
        .fields
        .insert("otp".into(), Value::protected("synthetic-otp"));
    entry.fields.remove("empty");
    entry.custom_data = old.custom_data.clone();
    entry
        .custom_data
        .get_mut("plugin")
        .unwrap()
        .last_modification_time = Some(time(6));
    entry.times.last_modification = Some(time(2));
    entry.history = Some(History::from_entries(vec![old]));
    let value = events(&session);
    let changes = &value["events"][0]["changes"];
    assert!(changes
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["kind"] == "customField" && v["name"] == "otp" && v["change"] == "modified"));
    assert!(changes
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["name"] == "empty" && v["change"] == "removed"));
    assert!(changes
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["kind"] == "customData" && v["name"] == "plugin"));
    assert!(!value.to_string().contains("synthetic-otp"));
    assert!(!value.to_string().contains("synthetic-plugin"));
}

#[test]
fn history_events_standard_empty_protection_and_access_bookkeeping_are_not_named_changes() {
    let (_dir, mut session, id) = fixture();
    let db = session.require_db_mut().unwrap();
    let mut old = (*db.entry(id).unwrap()).clone();
    old.history = None;
    old.times.last_modification = Some(time(1));
    old.fields.remove(FIELD_NOTES);
    let mut entry = db.entry_mut(id).unwrap();
    entry.fields = old.fields.clone();
    entry
        .fields
        .insert(FIELD_NOTES.into(), Value::protected(""));
    entry.fields.insert(
        FIELD_PASSWORD.into(),
        Value::unprotected("synthetic-secret"),
    );
    entry.times = old.times.clone();
    entry.times.last_access = Some(time(99));
    entry.times.usage_count = Some(999);
    entry.times.location_changed = Some(time(100));
    entry.history = Some(History::from_entries(vec![old]));
    assert!(events(&session)["events"][0]["changes"]
        .as_array()
        .unwrap()
        .is_empty());
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .times
        .last_modification = Some(time(2));
    assert_eq!(
        events(&session)["events"][0]["changes"][0]["kind"],
        "organization"
    );
}

#[test]
fn history_events_stale_missing_date_and_cancellation_refuse_without_partial_results_or_changes() {
    let (_dir, mut session, id) = fixture();
    let before = session.require_db().unwrap().clone();
    assert!(session
        .find_history_events(session.revision + 1, &|| false)
        .is_err());
    let calls = Cell::new(0);
    let cancelled = || {
        calls.set(calls.get() + 1);
        calls.get() >= 3
    };
    assert!(session
        .find_history_events(session.revision, &cancelled)
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .times
        .last_modification = None;
    assert_eq!(
        session
            .find_history_events(session.revision, &|| false)
            .err()
            .unwrap(),
        "HISTORY_EVENT_FIND_DATE_UNAVAILABLE"
    );
}

#[test]
fn history_events_unknown_sentinels_sort_past_and_subsecond_times_remain_distinct() {
    let parse = |v| chrono::NaiveDateTime::parse_from_str(v, "%Y-%m-%dT%H:%M:%S%.f").unwrap();
    let unknown = parse("2999-12-28T12:59:59");
    assert!(time_key(unknown) < time_key(time(1)));
    assert_eq!(time_key(unknown), time_key(parse("2999-12-29T23:59:59")));
    assert!(time_key(parse("2999-12-27T12:59:59")) > time_key(time(1)));
    let a = parse("2026-01-01T00:00:00.123456789");
    let b = parse("2026-01-01T00:00:00.123456790");
    assert!(time_key(a) < time_key(b));
    assert_ne!(event_time(a).unwrap(), event_time(b).unwrap());
}

#[test]
fn history_events_complete_query_survives_encrypted_save_reopen_without_mutation() {
    let (dir, mut session, id) = fixture();
    let db = session.require_db_mut().unwrap();
    let mut old = (*db.entry(id).unwrap()).clone();
    old.history = None;
    old.times.last_modification = Some(time(1));
    let mut entry = db.entry_mut(id).unwrap();
    entry.times.last_modification = Some(time(2));
    entry.history = Some(History::from_entries(vec![old]));
    session.save().unwrap();
    let expected = events(&session)["events"].clone();
    let mut reopened = VaultSession::default();
    reopened
        .open(
            &dir.path().join("synthetic-match.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    assert_eq!(events(&reopened)["events"], expected);
    assert!(!reopened.dirty);
}
