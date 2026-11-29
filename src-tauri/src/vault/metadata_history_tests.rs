//! Disposable native metadata edits: backup, retention, no-op and rollback.
use super::*;
use keepass::db::{AutoType, AutoTypeAssociation, DataTransferObfuscation, EntryId, Value};
use serde_json::json;

fn old_time() -> chrono::NaiveDateTime {
    chrono::NaiveDate::from_ymd_opt(2020, 1, 2)
        .unwrap()
        .and_hms_opt(3, 4, 5)
        .unwrap()
}

fn original_auto_type() -> AutoType {
    AutoType {
        enabled: true,
        default_sequence: Some("{USERNAME}".into()),
        data_transfer_obfuscation: DataTransferObfuscation::UseClipboard,
        associations: vec![AutoTypeAssociation {
            window: "Synthetic original *".into(),
            sequence: "{TAB}".into(),
        }],
    }
}

fn fixture() -> (tempfile::TempDir, VaultSession, EntryId) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let input:EntryInput=serde_json::from_value(json!({"groupUuid":"root","title":"Synthetic","username":"user","password":"synthetic-password","url":"https://stored.example","notes":"original"})).unwrap();
    let uuid = session.add_entry(&input).unwrap().root.entries[0]
        .uuid
        .clone();
    let id = helpers::parse_entry_id(&uuid).unwrap();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.autotype = Some(original_auto_type());
        entry.override_url = Some("cmd://synthetic-original/{PASSWORD}".into());
        entry.foreground_color = Some("#AABBCC".parse().unwrap());
        entry.set(
            "Synthetic protected",
            Value::protected("synthetic-secret".to_owned()),
        );
        entry.add_attachment("synthetic.bin", Value::protected(vec![1, 2, 3, 4]));
        entry.times.last_modification = Some(old_time());
    }
    session.mark_dirty();
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    (dir, session, id)
}

fn edit(
    session: &mut VaultSession,
    id: EntryId,
    auto_type: bool,
    version: usize,
) -> Result<VaultState, String> {
    if auto_type {
        let input:EntryAutoTypeInput=serde_json::from_value(json!({"enabled":false,"defaultSequence":format!("  synthetic-literal-{version}  "),"associations":[{"window":"  Synthetic changed *  ","sequence":"{PASSWORD}{ENTER}"}]})).unwrap();
        session.update_entry_autotype(&id.to_string(), &input)
    } else {
        session.update_entry_flags(
            &id.to_string(),
            Some(format!(
                "  cmd://synthetic-changed-{version}/{{PASSWORD}}  "
            )),
            Some(false),
            Some(" #112233 ".into()),
        )
    }
}

fn reopen(dir: &tempfile::TempDir, session: &mut VaultSession) {
    session.save().unwrap();
    session.close();
    session
        .open(&dir.path().join("synthetic.kdbx"), "synthetic-master", None)
        .unwrap();
}

fn pair(session: &VaultSession, id: EntryId, version: &HistoryVersion) -> serde_json::Value {
    serde_json::to_value(
        session
            .get_history_entry_properties(&id.to_string(), version.index, &version.selection_token)
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn metadata_history_changed_edits_snapshot_complete_prior_state_and_noops_are_inert() {
    for auto_type in [false, true] {
        let (_dir, mut session, id) = fixture();
        let original = session.require_db().unwrap().clone();
        let revision = session.revision;
        let saved = edit(&mut session, id, auto_type, 0).unwrap();
        assert_eq!(saved.revision, revision + 1);
        assert!(saved.dirty);
        let versions = session.get_entry_history(&id.to_string()).unwrap();
        assert_eq!(
            versions.len(),
            1,
            "changed metadata edit did not back up its old version"
        );
        let version = &versions[0];
        assert_eq!(version.modified.as_deref(), Some("2020-01-02T03:04:05Z"));
        assert_eq!(version.diff.auto_type, auto_type);
        assert_eq!(version.diff.override_url, !auto_type);
        assert_eq!(version.diff.quality_check, !auto_type);
        assert_eq!(version.diff.foreground_color, !auto_type);
        let native = session.require_db().unwrap().entry(id).unwrap();
        let historical = native.historical(0).unwrap();
        assert!(historical.content_eq(&original.entry(id).unwrap()));
        assert_eq!(
            historical
                .attachments_named()
                .next()
                .unwrap()
                .1
                .data
                .get()
                .as_slice(),
            [1, 2, 3, 4]
        );
        assert!(historical.fields["Synthetic protected"].is_protected());
        assert_eq!(
            historical.get("Synthetic protected"),
            Some("synthetic-secret")
        );
        if auto_type {
            assert_eq!(
                native.autotype.as_ref().unwrap().data_transfer_obfuscation,
                DataTransferObfuscation::UseClipboard
            );
        }
        let wire = serde_json::to_string(&versions).unwrap();
        assert!(
            !wire.contains("synthetic-secret")
                && !wire.contains("synthetic-password")
                && !wire.contains("cmd://")
        );
        let before = session.require_db().unwrap().clone();
        let metadata = (session.dirty, session.revision, session.modified_at.clone());
        let repeated = edit(&mut session, id, auto_type, 0).unwrap();
        assert_eq!(repeated.revision, metadata.1);
        assert_eq!(
            (session.dirty, session.revision, session.modified_at.clone()),
            metadata
        );
        assert!(session.require_db().unwrap() == &before);
    }
}

#[test]
fn metadata_history_noops_keep_clean_status_times_cache_and_history_after_reopen() {
    for auto_type in [false, true] {
        let (dir, mut session, id) = fixture();
        edit(&mut session, id, auto_type, 0).unwrap();
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .times
            .last_modification = Some(old_time());
        session.mark_dirty();
        reopen(&dir, &mut session);
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let metadata = (
            session.revision,
            session.modified_at.clone(),
            serde_json::to_value(&session.cached_snapshot).unwrap(),
        );
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        let result = edit(&mut session, id, auto_type, 0).unwrap();
        assert!(!result.dirty);
        assert_eq!(result.revision, metadata.0);
        assert!(session.require_db().unwrap() == &before);
        assert_eq!(
            (
                session.revision,
                session.modified_at.clone(),
                serde_json::to_value(&session.cached_snapshot).unwrap()
            ),
            metadata
        );
        assert!(session
            .get_history_entry_properties(
                &id.to_string(),
                selected.index,
                &selected.selection_token
            )
            .is_ok());
        if !auto_type {
            let untouched = session
                .update_entry_flags(&id.to_string(), None, None, None)
                .unwrap();
            assert_eq!(untouched.revision, result.revision);
            assert!(!untouched.dirty);
        }
    }
}

#[test]
fn metadata_history_properties_survive_save_reopen_restore_and_undo() {
    for auto_type in [false, true] {
        let (dir, mut session, id) = fixture();
        edit(&mut session, id, auto_type, 0).unwrap();
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        let expected = pair(&session, id, &selected);
        reopen(&dir, &mut session);
        assert!(session
            .get_history_entry_properties(
                &id.to_string(),
                selected.index,
                &selected.selection_token
            )
            .is_err());
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        assert_eq!(pair(&session, id, &selected), expected);
        session
            .restore_entry_version(&id.to_string(), selected.index, &selected.selection_token)
            .unwrap();
        let undo = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        let restored = pair(&session, id, &undo);
        assert_eq!(restored["current"], expected["version"]);
        assert_eq!(restored["version"], expected["current"]);
        session
            .restore_entry_version(&id.to_string(), undo.index, &undo.selection_token)
            .unwrap();
        let latest = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        assert_eq!(pair(&session, id, &latest)["current"], expected["current"]);
        assert_eq!(
            session
                .require_db()
                .unwrap()
                .entry(id)
                .unwrap()
                .attachments_named()
                .next()
                .unwrap()
                .1
                .data
                .get()
                .as_slice(),
            [1, 2, 3, 4]
        );
    }
}

#[test]
fn metadata_history_count_and_byte_limits_apply_after_each_backup() {
    for auto_type in [false, true] {
        for (count, bytes, expected) in
            [(0, -1, 0), (1, -1, 1), (10, 0, 0), (10, 1, 0), (-1, -1, 3)]
        {
            let (dir, mut session, id) = fixture();
            {
                let meta = &mut session.require_db_mut().unwrap().meta;
                meta.history_max_items = Some(count);
                meta.history_max_size = Some(bytes);
            }
            for version in 0..3 {
                edit(&mut session, id, auto_type, version).unwrap();
                assert!(session.get_entry_history(&id.to_string()).unwrap().len() <= expected);
            }
            assert_eq!(
                session.get_entry_history(&id.to_string()).unwrap().len(),
                expected
            );
            reopen(&dir, &mut session);
            assert_eq!(
                session.get_entry_history(&id.to_string()).unwrap().len(),
                expected
            );
            let current = session.require_db().unwrap().entry(id).unwrap();
            assert_eq!(
                current
                    .attachments_named()
                    .next()
                    .unwrap()
                    .1
                    .data
                    .get()
                    .as_slice(),
                [1, 2, 3, 4]
            );
            assert_eq!(current.get("Synthetic protected"), Some("synthetic-secret"));
        }
    }
}

#[test]
fn metadata_history_failed_publication_restores_data_revision_cache_and_pending_reload() {
    for auto_type in [false, true] {
        let (dir, mut session, id) = fixture();
        let mut external = VaultSession::default();
        external
            .open(&dir.path().join("synthetic.kdbx"), "synthetic-master", None)
            .unwrap();
        external.require_db_mut().unwrap().meta.database_name = Some("Synthetic external".into());
        external.mark_dirty();
        external.save().unwrap();
        external.close();
        let ticket = session.prepare_file_check().unwrap();
        let changed = file_reload::check_file(&ticket).unwrap().unwrap();
        let loaded =
            file_reload::reload_file(session.prepare_file_reload(&ticket, changed).unwrap())
                .unwrap();
        let token = session
            .stage_file_reload(ticket, loaded)
            .unwrap()
            .token
            .unwrap();
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let state = (
            session.dirty,
            session.revision,
            session.modified_at.clone(),
            serde_json::to_value(&session.cached_snapshot).unwrap(),
        );
        let path = session.path.take();
        assert!(edit(&mut session, id, auto_type, 0).is_err());
        session.path = path;
        assert!(session.require_db().unwrap() == &before);
        assert_eq!(
            (
                session.dirty,
                session.revision,
                session.modified_at.clone(),
                serde_json::to_value(&session.cached_snapshot).unwrap()
            ),
            state
        );
        assert!(session.pending_file_reload.is_some());
        let applied = session.apply_file_reload(&token).unwrap();
        assert_eq!(
            applied.state.unwrap().database_name.as_deref(),
            Some("Synthetic external")
        );
    }
}

#[test]
fn metadata_history_invalid_requests_and_closed_sessions_never_create_backups() {
    let (_dir, mut session, id) = fixture();
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let state = (
        session.dirty,
        session.revision,
        session.modified_at.clone(),
        serde_json::to_value(&session.cached_snapshot).unwrap(),
    );
    let input: EntryAutoTypeInput = serde_json::from_value(json!({"enabled":false})).unwrap();
    for uuid in ["invalid", "00000000-0000-0000-0000-000000000000"] {
        assert!(session.update_entry_autotype(uuid, &input).is_err());
        assert!(session
            .update_entry_flags(
                uuid,
                Some("cmd://synthetic-invalid".into()),
                Some(false),
                Some("#112233".into())
            )
            .is_err());
    }
    assert!(session
        .update_entry_flags(
            &id.to_string(),
            Some("cmd://synthetic-invalid".into()),
            Some(false),
            Some("invalid".into())
        )
        .is_err());
    assert!(session.require_db().unwrap() == &before);
    assert_eq!(
        (
            session.dirty,
            session.revision,
            session.modified_at.clone(),
            serde_json::to_value(&session.cached_snapshot).unwrap()
        ),
        state
    );
    session.close();
    assert!(session
        .update_entry_autotype(&id.to_string(), &input)
        .is_err());
    assert!(session
        .update_entry_flags(&id.to_string(), None, Some(false), None)
        .is_err());
    assert!(session.state().unwrap().is_none());
}

#[test]
fn metadata_history_save_degradation_keeps_existing_in_memory_edit_policy() {
    for auto_type in [false, true] {
        let (_dir, mut session, id) = fixture();
        session.save_failures = 3;
        assert!(session.is_read_only());
        let revision = session.revision;
        let edited = edit(&mut session, id, auto_type, 0).unwrap();
        assert!(edited.read_only && edited.dirty);
        assert_eq!(edited.revision, revision + 1);
        assert_eq!(session.get_entry_history(&id.to_string()).unwrap().len(), 1);
        assert!(session.save().is_err());
    }
}
