use super::*;
use keepass::db::Value;
use serde_json::json;

fn pair(old: Value<Vec<u8>>, current: Value<Vec<u8>>) -> (VaultSession, EntryId) {
    let (mut db, id) = merge_base_db();
    {
        let mut entry = db.entry_mut(id).unwrap();
        entry.add_attachment("synthetic.bin", old);
        entry.times.last_modification = Some(merge_ts(20));
    }
    {
        let mut entry = db.entry_mut(id).unwrap();
        let mut tracked = entry.track_changes();
        let mut current_entry = tracked.as_mut();
        current_entry.remove_attachment_by_name("synthetic.bin");
        current_entry.add_attachment("synthetic.bin", current);
    }
    db.entry_mut(id).unwrap().times.last_modification = Some(merge_ts(30));
    (
        VaultSession {
            db: Some(db),
            ..Default::default()
        },
        id,
    )
}

fn changes(session: &VaultSession, id: EntryId) -> serde_json::Value {
    let versions = session.get_entry_history(&id.uuid().to_string()).unwrap();
    assert_eq!(versions.len(), 1);
    let payload = serde_json::to_value(&versions[0]).unwrap();
    assert!(!payload.to_string().contains("old-data"));
    assert!(!payload.to_string().contains("new-data"));
    let timeline = session.change_timeline().unwrap();
    assert_eq!(timeline.len(), 1);
    let timeline = serde_json::to_value(&timeline[0]).unwrap();
    assert_eq!(
        timeline["diff"]["attachments"],
        payload["diff"]["attachments"]
    );
    payload["diff"]["attachments"].clone()
}

#[test]
fn history_attachment_diff_detects_equal_size_bytes_and_protection_without_serializing_them() {
    for (old, current) in [
        (
            Value::protected(b"old-data".to_vec()),
            Value::protected(b"new-data".to_vec()),
        ),
        (
            Value::protected(b"old-data".to_vec()),
            Value::unprotected(b"old-data".to_vec()),
        ),
        (Value::protected(Vec::new()), Value::unprotected(Vec::new())),
        (Value::protected(Vec::new()), Value::protected(vec![1])),
    ] {
        let (session, id) = pair(old, current);
        assert_eq!(
            changes(&session, id),
            json!([{"name":"synthetic.bin","change":"modified"}])
        );
    }
}

#[test]
fn history_attachment_diff_ignores_internal_ids_and_reports_sorted_name_union() {
    let (session, id) = pair(
        Value::protected(b"old-data".to_vec()),
        Value::protected(b"old-data".to_vec()),
    );
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert_ne!(
        entry.attachment_by_name("synthetic.bin").unwrap().id(),
        entry
            .historical(0)
            .unwrap()
            .attachment_by_name("synthetic.bin")
            .unwrap()
            .id()
    );
    assert_eq!(changes(&session, id), json!([]));
    let (mut session, id) = pair(Value::protected(Vec::new()), Value::protected(vec![1]));
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db.entry_mut(id).unwrap();
        entry.remove_attachment_by_name("synthetic.bin");
        entry.add_attachment("a-renamed.bin", Value::protected(Vec::new()));
        entry.add_attachment("z-added.bin", Value::protected(Vec::new()));
    }
    assert_eq!(
        changes(&session, id),
        json!([
            {"name":"a-renamed.bin","change":"added"},
            {"name":"synthetic.bin","change":"removed"},
            {"name":"z-added.bin","change":"added"}
        ])
    );
}

#[test]
fn history_attachment_diff_survives_kdbx_reopen_restore_and_undo() {
    let dir = TempDir::new().unwrap();
    let (mut session, id) = pair(
        Value::protected(b"old-data".to_vec()),
        Value::protected(b"new-data".to_vec()),
    );
    let path = dir.path().join("synthetic-history-attachments.kdbx");
    save_database(
        session.require_db().unwrap(),
        &path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    session.open(&path, "synthetic-only", None).unwrap();
    let expected = json!([{"name":"synthetic.bin","change":"modified"}]);
    assert_eq!(changes(&session, id), expected);
    let selected = session
        .get_entry_history(&id.uuid().to_string())
        .unwrap()
        .remove(0);
    session
        .restore_entry_version(
            &id.uuid().to_string(),
            selected.index,
            &selected.selection_token,
        )
        .unwrap();
    {
        let entry = session.require_db().unwrap().entry(id).unwrap();
        let restored = entry.attachment_by_name("synthetic.bin").unwrap();
        assert_eq!(restored.data.get().as_slice(), b"old-data");
    }
    let undo = session
        .get_entry_history(&id.uuid().to_string())
        .unwrap()
        .remove(0);
    session
        .restore_entry_version(&id.uuid().to_string(), undo.index, &undo.selection_token)
        .unwrap();
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert_eq!(
        entry
            .attachment_by_name("synthetic.bin")
            .unwrap()
            .data
            .get()
            .as_slice(),
        b"new-data"
    );
    let versions = session.get_entry_history(&id.uuid().to_string()).unwrap();
    let old_index = versions
        .iter()
        .position(|version| {
            entry
                .historical(version.index)
                .unwrap()
                .attachment_by_name("synthetic.bin")
                .unwrap()
                .data
                .get()
                .as_slice()
                == b"old-data"
        })
        .unwrap();
    assert_eq!(
        serde_json::to_value(&versions[old_index].diff.attachments).unwrap(),
        expected
    );
}

#[test]
fn history_attachment_diff_read_preserves_session_tokens_and_skips_dangling_refs() {
    let (mut session, id) = pair(
        Value::protected(b"old-data".to_vec()),
        Value::protected(b"new-data".to_vec()),
    );
    let before = session.require_db().unwrap().clone();
    let flags = (session.dirty, session.revision, session.status_revision);
    let first = session.get_entry_history(&id.uuid().to_string()).unwrap();
    assert!(!changes(&session, id).as_array().unwrap().is_empty());
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.status_revision),
        flags
    );
    assert_eq!(
        session.get_entry_history(&id.uuid().to_string()).unwrap()[0].selection_token,
        first[0].selection_token
    );
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db.entry_mut(id).unwrap();
        let before = (*entry).clone();
        entry.remove_attachment_by_name("synthetic.bin");
        *entry = before;
    }
    assert_eq!(
        changes(&session, id),
        json!([{"name":"synthetic.bin","change":"removed"}])
    );
}
