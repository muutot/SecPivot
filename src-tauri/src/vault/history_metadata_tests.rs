use super::*;
use keepass::db::{History, Times, Value};
use serde_json::{json, Value as Json};

fn fixture(missing: bool) -> (Database, EntryId) {
    let (mut db, id) = merge_base_db();
    let mut old = (*db.entry(id).unwrap()).clone();
    old.history = None;
    old.fields.insert(
        "Password".into(),
        Value::protected("synthetic-hidden-history"),
    );
    old.times = Times::default();
    if !missing {
        old.times.creation = Some(merge_ts(1));
        old.times.last_modification = Some(merge_ts(2));
        old.times.last_access = Some(merge_ts(3));
        old.times.expiry = Some(merge_ts(4));
        old.times.expires = Some(false);
        old.times.usage_count = Some(0);
        old.times.location_changed = Some(merge_ts(5));
    }
    let mut entry = db.entry_mut(id).unwrap();
    entry.history = Some(History::from_entries(vec![old]));
    entry.times.creation = Some(merge_ts(11));
    entry.times.last_modification = Some(merge_ts(12));
    entry.times.last_access = Some(merge_ts(13));
    entry.times.expiry = Some(merge_ts(14));
    entry.times.expires = Some(true);
    entry.times.usage_count = Some(usize::MAX);
    entry.times.location_changed = Some(merge_ts(15));
    (db, id)
}

fn expected(base: i64, enabled: bool, count: &str) -> Json {
    json!({
        "created": super::super::serialize::format_iso(merge_ts(base + 1)),
        "modified": super::super::serialize::format_iso(merge_ts(base + 2)),
        "accessed": super::super::serialize::format_iso(merge_ts(base + 3)),
        "expiry": super::super::serialize::format_iso(merge_ts(base + 4)),
        "expiresEnabled": enabled,
        "usageCount": count,
        "locationChanged": super::super::serialize::format_iso(merge_ts(base + 5))
    })
}

#[test]
fn history_metadata_projects_complete_optional_times_and_exact_counts_without_secrets() {
    for missing in [false, true] {
        let (db, id) = fixture(missing);
        let session = VaultSession {
            db: Some(db),
            ..Default::default()
        };
        let versions = session.get_entry_history(&id.uuid().to_string()).unwrap();
        let value = serde_json::to_value(&versions[0]).unwrap();
        assert!(
            value.get("times").is_some(),
            "raw historical times must be serialized"
        );
        if missing {
            for key in [
                "created",
                "modified",
                "accessed",
                "expiry",
                "expiresEnabled",
                "usageCount",
                "locationChanged",
            ] {
                assert!(
                    value["times"].get(key).is_some(),
                    "missing values must be explicit nulls"
                );
                assert!(value["times"][key].is_null());
            }
        } else {
            assert_eq!(value["times"], expected(0, false, "0"));
        }
        assert_eq!(
            value["currentTimes"],
            expected(10, true, &usize::MAX.to_string())
        );
        assert!(value["expires"].is_null());
        assert!(!serde_json::to_string(&value)
            .unwrap()
            .contains("synthetic-hidden-history"));
    }
}

#[test]
fn history_metadata_diff_explains_creation_and_inactive_expiry_but_excludes_bookkeeping() {
    for variant in 0..5 {
        let (mut db, id) = fixture(false);
        let current_times = db.entry(id).unwrap().times.clone();
        let mut old = db
            .entry(id)
            .unwrap()
            .history
            .as_ref()
            .unwrap()
            .get_entries()[0]
            .clone();
        old.fields = db.entry(id).unwrap().fields.clone();
        old.times = current_times;
        let mut entry = db.entry_mut(id).unwrap();
        entry.times.expires = Some(false);
        old.times.expires = Some(false);
        match variant {
            0 => old.times.creation = None,
            1 => old.times.expiry = Some(merge_ts(40)),
            2 => old.times.expires = None,
            3 => old.times.expires = Some(true),
            _ => {
                old.times.last_access = None;
                old.times.last_modification = Some(merge_ts(40));
                old.times.usage_count = None;
                old.times.location_changed = None;
            }
        }
        entry.history = Some(History::from_entries(vec![old]));
        let session = VaultSession {
            db: Some(db),
            ..Default::default()
        };
        let value =
            serde_json::to_value(session.get_entry_history(&id.uuid().to_string()).unwrap())
                .unwrap();
        assert_eq!(value[0]["diff"]["created"], variant == 0);
        assert_eq!(value[0]["diff"]["expires"], (1..=3).contains(&variant));
        let timeline = serde_json::to_value(session.change_timeline().unwrap()).unwrap();
        assert_eq!(timeline[0]["diff"]["created"], value[0]["diff"]["created"]);
        assert_eq!(timeline[0]["diff"]["expires"], value[0]["diff"]["expires"]);
    }
}

#[test]
fn history_metadata_times_survive_native_kdbx_reopen() {
    let dir = TempDir::new().unwrap();
    for missing in [false, true] {
        let (db, id) = fixture(missing);
        let path = dir
            .path()
            .join(format!("synthetic-history-metadata-{missing}.kdbx"));
        save_database(
            &db,
            &path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        let mut session = VaultSession::default();
        session.open(&path, "synthetic-only", None).unwrap();
        let value =
            serde_json::to_value(session.get_entry_history(&id.uuid().to_string()).unwrap())
                .unwrap();
        assert_eq!(
            value[0]["currentTimes"],
            expected(10, true, &usize::MAX.to_string())
        );
        if missing {
            assert!(value[0]["times"].is_object());
            assert!(value[0]["times"]
                .as_object()
                .unwrap()
                .values()
                .all(Json::is_null));
        } else {
            assert_eq!(value[0]["times"], expected(0, false, "0"));
        }
    }
}

#[test]
fn history_metadata_read_keeps_session_and_selection_unchanged() {
    let (db, id) = fixture(false);
    let session = VaultSession {
        db: Some(db),
        ..Default::default()
    };
    let before = session.require_db().unwrap().clone();
    let flags = (session.dirty, session.revision, session.status_revision);
    let first = session.get_entry_history(&id.uuid().to_string()).unwrap();
    let second = session.get_entry_history(&id.uuid().to_string()).unwrap();
    assert_eq!(first[0].selection_token, second[0].selection_token);
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.status_revision),
        flags
    );
}

fn foreground_pair(
    old_color: Option<&str>,
    current_color: Option<&str>,
) -> (VaultSession, EntryId) {
    let (mut db, id) = merge_base_db();
    let mut old = (*db.entry(id).unwrap()).clone();
    old.history = None;
    old.foreground_color = old_color.map(|value| value.parse().unwrap());
    old.times.last_modification = Some(merge_ts(20));
    old.fields
        .insert("Secret".into(), Value::protected("synthetic-color-secret"));
    let mut entry = db.entry_mut(id).unwrap();
    entry.foreground_color = current_color.map(|value| value.parse().unwrap());
    entry.times.last_modification = Some(merge_ts(20));
    entry.history = Some(History::from_entries(vec![old]));
    (
        VaultSession {
            db: Some(db),
            ..Default::default()
        },
        id,
    )
}

#[test]
fn history_foreground_projects_native_pair_and_distinguishes_unset_black_and_background() {
    for (old, current) in [
        (None, None),
        (None, Some("#000000")),
        (Some("#000000"), None),
        (Some("#123456"), Some("#123456")),
        (Some("#123456"), Some("#654321")),
    ] {
        let (mut session, id) = foreground_pair(old, current);
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .background_color = Some("#FF0000".parse().unwrap());
        let versions = session.get_entry_history(&id.uuid().to_string()).unwrap();
        let payload = serde_json::to_value(&versions[0]).unwrap();
        assert!(
            payload.get("foregroundColor").is_some(),
            "unset historical color must be explicit"
        );
        assert!(
            payload.get("currentForegroundColor").is_some(),
            "current color must come from the same native read"
        );
        assert_eq!(payload["foregroundColor"], json!(old));
        assert_eq!(payload["currentForegroundColor"], json!(current));
        assert_eq!(payload["currentColor"], json!("#FF0000"));
        assert_eq!(payload["diff"]["foregroundColor"], json!(old != current));
        assert_eq!(payload["diff"]["color"], json!(true));
        assert!(!payload.to_string().contains("synthetic-color-secret"));
    }
}

#[test]
fn history_foreground_timeline_compares_consecutive_versions_at_equal_timestamps() {
    let (mut session, id) = foreground_pair(Some("#445566"), Some("#445566"));
    let mut older = (*session.require_db().unwrap().entry(id).unwrap()).clone();
    older.history = None;
    older.foreground_color = Some("#112233".parse().unwrap());
    let mut rows = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .history
        .as_ref()
        .unwrap()
        .get_entries()
        .to_vec();
    rows.push(older);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .history = Some(History::from_entries(rows));
    let versions =
        serde_json::to_value(session.get_entry_history(&id.uuid().to_string()).unwrap()).unwrap();
    assert_eq!(versions[0]["diff"]["foregroundColor"], json!(false));
    assert_eq!(versions[1]["diff"]["foregroundColor"], json!(true));
    assert_eq!(versions[1]["currentForegroundColor"], json!("#445566"));
    let timeline = serde_json::to_value(session.change_timeline().unwrap()).unwrap();
    assert_eq!(timeline.as_array().unwrap().len(), 2);
    assert_eq!(timeline[0]["diff"]["foregroundColor"], json!(false));
    assert_eq!(timeline[1]["diff"]["foregroundColor"], json!(true));
    assert!(!timeline.to_string().contains("synthetic-color-secret"));
}

#[test]
fn history_foreground_survives_kdbx_reopen_restore_undo_and_read_is_nonmutating() {
    let dir = TempDir::new().unwrap();
    let (mut session, id) = foreground_pair(Some("#123456"), Some("#654321"));
    let path = dir.path().join("synthetic-foreground-history.kdbx");
    save_database(
        session.require_db().unwrap(),
        &path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    session.open(&path, "synthetic-only", None).unwrap();
    let before = session.require_db().unwrap().clone();
    let flags = (session.dirty, session.revision, session.status_revision);
    let first = session
        .get_entry_history(&id.uuid().to_string())
        .unwrap()
        .remove(0);
    let payload = serde_json::to_value(&first).unwrap();
    assert_eq!(payload["foregroundColor"], json!("#123456"));
    assert_eq!(payload["currentForegroundColor"], json!("#654321"));
    assert_eq!(payload["diff"]["foregroundColor"], json!(true));
    assert_eq!(
        session.get_entry_history(&id.uuid().to_string()).unwrap()[0].selection_token,
        first.selection_token
    );
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.status_revision),
        flags
    );
    session
        .restore_entry_version(&id.uuid().to_string(), first.index, &first.selection_token)
        .unwrap();
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .foreground_color
            .as_ref()
            .unwrap()
            .to_string(),
        "#123456"
    );
    let undo = session
        .get_entry_history(&id.uuid().to_string())
        .unwrap()
        .remove(0);
    session
        .restore_entry_version(&id.uuid().to_string(), undo.index, &undo.selection_token)
        .unwrap();
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .foreground_color
            .as_ref()
            .unwrap()
            .to_string(),
        "#654321"
    );
}

#[test]
fn restoring_history_moves_retained_unknown_xml_with_each_version() {
    let xml = r#"<KeePassFile>
        <Meta><Generator>Synthetic</Generator></Meta>
        <Root>
            <Group>
                <UUID>AAAAAAAAAAAAAAAAAAAAAA==</UUID>
                <Name>Synthetic root</Name>
                <Entry>
                    <UUID>AQEBAQEBAQEBAQEBAQEBAQ==</UUID>
                    <String><Key>Title</Key><Value>current</Value></String>
                    <History>
                        <Entry>
                            <UUID>AgICAgICAgICAgICAgICAg==</UUID>
                            <String><Key>Title</Key><Value>historical</Value></String>
                            <FutureHistorical/>
                        </Entry>
                    </History>
                    <FutureCurrent/>
                </Entry>
            </Group>
        </Root>
    </KeePassFile>"#;
    let db = Database::from_unencrypted_inner_xml(xml.as_bytes(), &[]).unwrap();
    let id = EntryId::from_uuid(uuid::Uuid::from_bytes([1; 16]));
    let mut session = VaultSession {
        db: Some(db),
        path: Some("synthetic-history.kdbx".to_owned()),
        ..Default::default()
    };
    let historical = session
        .get_entry_history(&id.uuid().to_string())
        .unwrap()
        .remove(0);
    session
        .restore_entry_version(
            &id.uuid().to_string(),
            historical.index,
            &historical.selection_token,
        )
        .unwrap();

    let plain =
        String::from_utf8(session.require_db().unwrap().export_plain_xml().unwrap()).unwrap();
    let history_start = plain.find("<History>").unwrap();
    let history_end = plain.find("</History>").unwrap();
    let displaced_current = plain.find("<FutureCurrent/>").unwrap();
    let restored_current = plain.rfind("<FutureHistorical/>").unwrap();
    assert_eq!(plain.matches("<History>").count(), 1);
    assert_eq!(plain.matches("</History>").count(), 1);
    assert_eq!(plain.matches("<FutureCurrent/>").count(), 1);
    assert_eq!(plain.matches("<FutureHistorical/>").count(), 2);
    assert!(history_start < displaced_current && displaced_current < history_end);
    assert!(restored_current > history_end);
    let history = &plain[history_start..history_end];
    assert_eq!(history.matches("<Entry>").count(), 2);
    assert_eq!(history.matches("<FutureCurrent/>").count(), 1);
    assert_eq!(history.matches("<FutureHistorical/>").count(), 1);
    let current = &plain[history_end..];
    assert_eq!(current.matches("<FutureCurrent/>").count(), 0);
    assert_eq!(current.matches("<FutureHistorical/>").count(), 1);
}

include!("history_icon_projection_tests.rs");
