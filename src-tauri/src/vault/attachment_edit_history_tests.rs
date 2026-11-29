//! Synthetic standalone attachment edits, without provider or clipboard access.
use super::*;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use keepass::db::{EntryId, Value};
use serde_json::json;

fn fixture() -> (tempfile::TempDir, VaultSession, EntryId) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-attachment.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let input: EntryInput = serde_json::from_value(json!({
        "groupUuid":"root", "title":"Synthetic", "username":"synthetic-user", "password":"synthetic-password",
        "url":"https://synthetic.example", "notes":"synthetic-note", "tags":"one, two",
        "customFields":[{"name":"Source","value":"synthetic-secret","protected":true}]
    })).unwrap();
    let uuid = session.add_entry(&input).unwrap().root.entries[0]
        .uuid
        .clone();
    let id = helpers::parse_entry_id(&uuid).unwrap();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.add_attachment("target.bin", Value::protected(vec![1, 2, 3]));
        entry.add_attachment("stable.bin", Value::protected(vec![4, 5]));
        entry.add_attachment("empty.bin", Value::unprotected(Vec::<u8>::new()));
        entry.override_url = Some("cmd://synthetic/{PASSWORD}".into());
        entry.foreground_color = Some("#AABBCC".parse().unwrap());
        entry.times.last_modification = Some(
            chrono::NaiveDate::from_ymd_opt(2020, 1, 2)
                .unwrap()
                .and_hms_opt(3, 4, 5)
                .unwrap(),
        );
    }
    session.mark_dirty();
    reopen(&dir, &mut session);
    (dir, session, id)
}
fn reopen(dir: &tempfile::TempDir, session: &mut VaultSession) {
    session.save().unwrap();
    session.close();
    session
        .open(
            &dir.path().join("synthetic-attachment.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
}
fn input(name: &str, bytes: &[u8]) -> AttachmentInput {
    AttachmentInput {
        name: name.into(),
        data: Some(BASE64.encode(bytes)),
    }
}
fn state(session: &VaultSession) -> (bool, u64, String, serde_json::Value) {
    (
        session.dirty,
        session.revision,
        session.modified_at.clone(),
        serde_json::to_value(&session.cached_snapshot).unwrap(),
    )
}
fn binary_map(
    session: &VaultSession,
    id: EntryId,
) -> std::collections::BTreeMap<String, (bool, Vec<u8>)> {
    session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .attachments_named()
        .map(|(name, a)| (name.into(), (a.data.is_protected(), a.data.get().clone())))
        .collect()
}

#[test]
fn attachment_edit_history_same_bytes_and_final_duplicate_values_preserve_publication() {
    for dirty in [false, true] {
        let (dir, mut session, id) = fixture();
        session
            .add_attachments(&id.to_string(), &[input("new-empty.bin", &[])])
            .unwrap();
        reopen(&dir, &mut session);
        if dirty {
            session
                .update_entry_flags(&id.to_string(), None, Some(false), None)
                .unwrap();
        }
        session.snapshot().unwrap();
        let original = session.require_db().unwrap().clone();
        let previous = state(&session);
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        for payloads in [
            vec![input("target.bin", &[1, 2, 3])],
            vec![input("new-empty.bin", &[])],
            vec![
                input("target.bin", &[9, 8, 7]),
                input("target.bin", &[1, 2, 3]),
            ],
            vec![AttachmentInput {
                name: "target.bin".into(),
                data: Some(" AQID \r\n".into()),
            }],
        ] {
            let result = session.add_attachments(&id.to_string(), &payloads).unwrap();
            assert_eq!(result.dirty, dirty);
            assert_eq!(
                state(&session),
                previous,
                "same final binary map changed publication"
            );
            assert!(
                session.require_db().unwrap() == &original,
                "same bytes changed history, attachment identities or times"
            );
            assert_eq!(
                session.require_db().unwrap().num_attachments(),
                original.num_attachments()
            );
            assert!(session
                .get_history_entry_properties(
                    &id.to_string(),
                    selected.index,
                    &selected.selection_token
                )
                .is_ok());
        }
    }
}

#[test]
fn attachment_edit_history_effective_bytes_names_empty_protection_preserve_complete_backup_and_undo(
) {
    for (name, bytes) in [
        ("target.bin", &[9, 8, 7][..]),
        ("new.bin", &[6][..]),
        ("new-empty.bin", &[][..]),
        ("empty.bin", &[][..]),
        (" padded.bin ", &[1, 2, 3][..]),
    ] {
        let (dir, mut session, id) = fixture();
        let original = session.require_db().unwrap().clone();
        let before = binary_map(&session, id);
        let revision = session.revision;
        let result = session
            .add_attachments(&id.to_string(), &[input(name, bytes)])
            .unwrap();
        assert_eq!(result.revision, revision + 1);
        assert!(result.dirty);
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.history.as_ref().unwrap().get_entries().len(), 1);
        let old = entry.historical(0).unwrap();
        assert!(old.content_eq(&original.entry(id).unwrap()));
        assert_eq!(old.times, original.entry(id).unwrap().times);
        assert_eq!(entry.fields, original.entry(id).unwrap().fields);
        assert!(entry.fields["Source"].is_protected());
        assert_eq!(entry.override_url, original.entry(id).unwrap().override_url);
        assert_eq!(
            entry.foreground_color,
            original.entry(id).unwrap().foreground_color
        );
        assert_eq!(
            entry
                .attachment_by_name("stable.bin")
                .unwrap()
                .data
                .get()
                .as_slice(),
            [4, 5]
        );
        assert_eq!(
            entry
                .attachment_by_name(name)
                .unwrap()
                .data
                .get()
                .as_slice(),
            bytes
        );
        assert!(entry.attachment_by_name(name).unwrap().data.is_protected());
        let diff = session.get_entry_history(&id.to_string()).unwrap()[0]
            .diff
            .attachments
            .clone();
        assert_eq!(diff.len(), 1);
        assert_eq!(diff[0].name, name);
        assert_eq!(
            diff[0].change,
            if before.contains_key(name) {
                "modified"
            } else {
                "added"
            }
        );
        let after = binary_map(&session, id);
        reopen(&dir, &mut session);
        assert!(binary_map(&session, id) == after);
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        session
            .restore_entry_version(&id.to_string(), selected.index, &selected.selection_token)
            .unwrap();
        assert!(
            binary_map(&session, id) == before,
            "restore must compare name/data/protection, not reconstructed attachment IDs"
        );
        let undo = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        session
            .restore_entry_version(&id.to_string(), undo.index, &undo.selection_token)
            .unwrap();
        assert!(binary_map(&session, id) == after);
    }
}

#[test]
fn attachment_edit_history_snapshot_refusal_restores_binary_ownership_and_pending_reload() {
    let (dir, mut session, id) = fixture();
    let mut external = VaultSession::default();
    external
        .open(
            &dir.path().join("synthetic-attachment.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    external.require_db_mut().unwrap().meta.database_name = Some("Synthetic external".into());
    external.mark_dirty();
    external.save().unwrap();
    external.close();
    let ticket = session.prepare_file_check().unwrap();
    let changed = file_reload::check_file(&ticket).unwrap().unwrap();
    let loaded =
        file_reload::reload_file(session.prepare_file_reload(&ticket, changed).unwrap()).unwrap();
    let token = session
        .stage_file_reload(ticket, loaded)
        .unwrap()
        .token
        .unwrap();
    session.snapshot().unwrap();
    let original = session.require_db().unwrap().clone();
    let previous = state(&session);
    let path = session.path.take();
    assert!(session
        .add_attachments(
            &id.to_string(),
            &[input("target.bin", &[9, 8, 7]), input("new.bin", &[6])]
        )
        .is_err());
    session.path = path;
    assert!(
        session.require_db().unwrap() == &original,
        "refused attachment snapshot left bytes, history or reverse references changed"
    );
    assert_eq!(state(&session), previous);
    assert!(session.pending_file_reload.is_some());
    session
        .add_attachments(&id.to_string(), &[input("target.bin", &[1, 2, 3])])
        .unwrap();
    assert!(
        session.pending_file_reload.is_some(),
        "inert attachment write discarded reload candidate"
    );
    assert_eq!(
        session
            .apply_file_reload(&token)
            .unwrap()
            .state
            .unwrap()
            .database_name
            .as_deref(),
        Some("Synthetic external")
    );
}

#[test]
fn attachment_edit_history_retention_reclaims_only_unreferenced_versions() {
    for (count, bytes, expected) in [(0, -1, 0), (1, -1, 1), (10, 0, 0), (-1, -1, 3)] {
        let (dir, mut session, id) = fixture();
        session.require_db_mut().unwrap().meta.history_max_items = Some(count);
        session.require_db_mut().unwrap().meta.history_max_size = Some(bytes);
        for version in 6..9 {
            session
                .add_attachments(
                    &id.to_string(),
                    &[
                        input("target.bin", &[version]),
                        input("target.bin", &[version, version]),
                    ],
                )
                .unwrap();
        }
        assert_eq!(
            session.get_entry_history(&id.to_string()).unwrap().len(),
            expected
        );
        assert_eq!(
            session.require_db().unwrap().num_attachments(),
            3 + expected,
            "leases or duplicate intermediate bytes escaped retention"
        );
        let revision = session.revision;
        session
            .add_attachments(&id.to_string(), &[input("target.bin", &[8, 8])])
            .unwrap();
        assert_eq!(session.revision, revision);
        reopen(&dir, &mut session);
        assert_eq!(
            session.get_entry_history(&id.to_string()).unwrap().len(),
            expected
        );
        assert_eq!(
            session.require_db().unwrap().num_attachments(),
            3 + expected
        );
        assert_eq!(
            session
                .attachment_data(&id.to_string(), "target.bin")
                .unwrap(),
            [8, 8]
        );
        assert_eq!(
            session
                .attachment_data(&id.to_string(), "stable.bin")
                .unwrap(),
            [4, 5]
        );
        session.clear_all_history().unwrap();
        assert_eq!(session.require_db().unwrap().num_attachments(), 3);
        reopen(&dir, &mut session);
        assert_eq!(session.require_db().unwrap().num_attachments(), 3);
    }
}

#[test]
fn attachment_edit_history_decode_invalid_targets_skipped_payloads_and_save_degradation_keep_policy(
) {
    let (_dir, mut session, id) = fixture();
    session.snapshot().unwrap();
    let original = session.require_db().unwrap().clone();
    let previous = state(&session);
    let invalid = AttachmentInput {
        name: "bad.bin".into(),
        data: Some("!!!".into()),
    };
    assert!(session
        .add_attachments(&id.to_string(), &[input("target.bin", &[9]), invalid])
        .is_err());
    for uuid in ["invalid", "00000000-0000-0000-0000-000000000000"] {
        assert!(session
            .add_attachments(uuid, &[input("target.bin", &[9])])
            .is_err());
    }
    for payloads in [
        vec![],
        vec![AttachmentInput {
            name: "target.bin".into(),
            data: None,
        }],
        vec![AttachmentInput {
            name: "   ".into(),
            data: Some("!!!".into()),
        }],
    ] {
        session.add_attachments("invalid", &payloads).unwrap();
    }
    assert!(session.require_db().unwrap() == &original);
    assert_eq!(state(&session), previous);
    session.save_failures = 3;
    let result = session
        .add_attachments(&id.to_string(), &[input("target.bin", &[9])])
        .unwrap();
    assert!(result.dirty && result.read_only);
    assert!(session.save().is_err());
    session.close();
    assert!(session
        .add_attachments(&id.to_string(), &[input("target.bin", &[1])])
        .is_err());
    assert!(session.state().unwrap().is_none());
}
