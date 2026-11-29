//! Standalone field edits use synthetic data and disposable encrypted files.
use super::*;
use keepass::db::{EntryId, Value};
use serde_json::json;

fn fixture() -> (tempfile::TempDir, VaultSession, EntryId) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-field.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let state = session.add_entry(&serde_json::from_value(json!({
        "groupUuid":"root", "title":"Synthetic", "username":"", "password":"synthetic-password",
        "url":"", "notes":"", "customFields":[{"name":"Source","value":"synthetic-old","protected":true}]
    })).unwrap()).unwrap();
    let id = helpers::parse_entry_id(&state.root.entries[0].uuid).unwrap();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .add_attachment("synthetic.bin", Value::protected(vec![1, 2, 3]));
    session.mark_dirty();
    reopen(&dir, &mut session);
    (dir, session, id)
}
fn reopen(dir: &tempfile::TempDir, session: &mut VaultSession) {
    session.save().unwrap();
    session.close();
    session
        .open(
            &dir.path().join("synthetic-field.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
}
fn add_link(session: &mut VaultSession, id: EntryId, stale: bool) {
    let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
    entry.set(
        "Alias",
        Value::protected(if stale {
            "synthetic-stale"
        } else {
            "synthetic-old"
        }),
    );
    let bindings: LinkedFieldSet = serde_json::from_value(
        json!({"version":1,"links":[{"name":"Alias","target":{"kind":"field","name":"Source"}}]}),
    )
    .unwrap();
    entry.set(
        FIELD_LINKED_FIELDS,
        Value::protected(bindings.as_json().unwrap().as_str()),
    );
    session.mark_dirty();
}
fn state(session: &VaultSession) -> (bool, u64, String, serde_json::Value) {
    (
        session.dirty,
        session.revision,
        session.modified_at.clone(),
        serde_json::to_value(&session.cached_snapshot).unwrap(),
    )
}

#[test]
fn custom_field_history_noops_preserve_clean_dirty_time_cache_and_selection() {
    for dirty in [false, true] {
        let (dir, mut session, id) = fixture();
        session
            .update_custom_field(&id.to_string(), "Source", "synthetic-new", true)
            .unwrap();
        reopen(&dir, &mut session);
        if dirty {
            session
                .update_entry_flags(&id.to_string(), None, Some(false), None)
                .unwrap();
        }
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let previous = state(&session);
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        let result = session
            .update_custom_field(&id.to_string(), " Source ", "synthetic-new", true)
            .unwrap();
        assert_eq!(result.dirty, dirty);
        assert_eq!(
            state(&session),
            previous,
            "same field write changed publication state"
        );
        assert!(
            session.require_db().unwrap() == &before,
            "same field write changed native history or time"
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

#[test]
fn custom_field_history_changed_value_protection_and_empty_creation_back_up_complete_state() {
    for (name, value, protected) in [
        ("Source", "synthetic-new", true),
        ("Source", "synthetic-old", false),
        ("Empty", "", true),
    ] {
        let (dir, mut session, id) = fixture();
        let before = session.require_db().unwrap().clone();
        let revision = session.revision;
        let result = session
            .update_custom_field(&id.to_string(), name, value, protected)
            .unwrap();
        assert_eq!(result.revision, revision + 1);
        assert!(result.dirty);
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.history.as_ref().unwrap().get_entries().len(), 1);
        assert!(entry
            .historical(0)
            .unwrap()
            .content_eq(&before.entry(id).unwrap()));
        assert_eq!(entry.get(name), Some(value));
        assert_eq!(entry.fields[name].is_protected(), protected);
        assert!(entry.historical(0).unwrap().fields["Source"].is_protected());
        assert_eq!(
            entry
                .attachments_named()
                .next()
                .unwrap()
                .1
                .data
                .get()
                .as_slice(),
            [1, 2, 3]
        );
        if protected {
            assert!(!serde_json::to_string(&result)
                .unwrap()
                .contains("synthetic-new"));
        }
        reopen(&dir, &mut session);
        assert_eq!(
            session.require_db().unwrap().entry(id).unwrap().get(name),
            Some(value)
        );
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        session
            .restore_entry_version(&id.to_string(), selected.index, &selected.selection_token)
            .unwrap();
        // KDBX reopen reconstructs attachment IDs; compare retained content,
        // protection and name rather than treating those IDs as user data.
        let restored = session.require_db().unwrap().entry(id).unwrap();
        assert!(restored.fields == before.entry(id).unwrap().fields);
        let (attachment_name, attachment) = restored.attachments_named().next().unwrap();
        assert_eq!(attachment_name, "synthetic.bin");
        assert!(attachment.data.is_protected());
        assert_eq!(attachment.data.get().as_slice(), [1, 2, 3]);
        let undo = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        session
            .restore_entry_version(&id.to_string(), undo.index, &undo.selection_token)
            .unwrap();
        assert_eq!(
            session.require_db().unwrap().entry(id).unwrap().get(name),
            Some(value)
        );
        assert_eq!(
            session.require_db().unwrap().entry(id).unwrap().fields[name].is_protected(),
            protected
        );
    }
}

#[test]
fn custom_field_history_link_refresh_and_same_value_detachment_are_effective_changes() {
    for (name, value, stale) in [
        ("Source", "synthetic-new", false),
        ("Source", "synthetic-old", true),
        ("Alias", "synthetic-old", false),
    ] {
        let (dir, mut session, id) = fixture();
        add_link(&mut session, id, stale);
        reopen(&dir, &mut session);
        let original = session.require_db().unwrap().clone();
        let revision = session.revision;
        session
            .update_custom_field(&id.to_string(), name, value, true)
            .unwrap();
        assert_eq!(session.revision, revision + 1);
        let current = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(current.history.as_ref().unwrap().get_entries().len(), 1);
        assert!(current
            .historical(0)
            .unwrap()
            .content_eq(&original.entry(id).unwrap()));
        if name == "Source" {
            assert_eq!(current.get("Alias"), Some(value));
            assert!(current.fields.contains_key(FIELD_LINKED_FIELDS));
        } else {
            assert!(!current.fields.contains_key(FIELD_LINKED_FIELDS));
        }
        let revision = session.revision;
        session
            .update_custom_field(&id.to_string(), name, value, true)
            .unwrap();
        assert_eq!(
            session.revision, revision,
            "already normalized field write created another version"
        );
        reopen(&dir, &mut session);
        assert_eq!(
            session
                .require_db()
                .unwrap()
                .entry(id)
                .unwrap()
                .get("Alias"),
            Some(value)
        );
    }
}

#[test]
fn custom_field_history_foreign_profile_normalization_is_one_effective_change() {
    let (dir, mut session, id) = fixture();
    add_link(&mut session, id, false);
    let canonical = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .get(FIELD_LINKED_FIELDS)
        .unwrap()
        .to_owned();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set(
            FIELD_LINKED_FIELDS,
            Value::protected(format!(" {canonical} ")),
        );
    session.mark_dirty();
    reopen(&dir, &mut session);
    let before = session.require_db().unwrap().clone();
    let revision = session.revision;
    session
        .update_custom_field(&id.to_string(), "Source", "synthetic-old", true)
        .unwrap();
    assert_eq!(session.revision, revision + 1);
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert_eq!(entry.get(FIELD_LINKED_FIELDS), Some(canonical.as_str()));
    assert!(entry
        .historical(0)
        .unwrap()
        .content_eq(&before.entry(id).unwrap()));
    assert_eq!(entry.history.as_ref().unwrap().get_entries().len(), 1);
    let revision = session.revision;
    session
        .update_custom_field(&id.to_string(), "Source", "synthetic-old", true)
        .unwrap();
    assert_eq!(session.revision, revision);
    assert_eq!(session.get_entry_history(&id.to_string()).unwrap().len(), 1);
}

#[test]
fn custom_field_history_publication_failure_restores_full_state_and_pending_reload_offer() {
    let (dir, mut session, id) = fixture();
    add_link(&mut session, id, false);
    reopen(&dir, &mut session);
    let mut external = VaultSession::default();
    external
        .open(
            &dir.path().join("synthetic-field.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    external.require_db_mut().unwrap().meta.database_name = Some("Synthetic external".to_owned());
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
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    for (name, value) in [("Source", "synthetic-new"), ("Alias", "synthetic-old")] {
        let path = session.path.take();
        assert!(session
            .update_custom_field(&id.to_string(), name, value, true)
            .is_err());
        session.path = path;
        assert!(
            session.require_db().unwrap() == &before,
            "refused field snapshot left native edits applied"
        );
        assert_eq!(state(&session), previous);
        assert!(session.pending_file_reload.is_some());
    }
    session
        .update_custom_field(&id.to_string(), "Source", "synthetic-old", true)
        .unwrap();
    assert!(
        session.pending_file_reload.is_some(),
        "no-op discarded valid reload offer"
    );
    let result = session.apply_file_reload(&token).unwrap();
    assert_eq!(
        result.state.unwrap().database_name.as_deref(),
        Some("Synthetic external")
    );
}

#[test]
fn custom_field_history_limits_apply_to_one_backup_and_current_fields_survive() {
    for (count, bytes, expected) in [(0, -1, 0), (1, -1, 1), (10, 0, 0), (-1, -1, 3)] {
        let (dir, mut session, id) = fixture();
        {
            let meta = &mut session.require_db_mut().unwrap().meta;
            meta.history_max_items = Some(count);
            meta.history_max_size = Some(bytes);
        }
        for version in 0..3 {
            session
                .update_custom_field(
                    &id.to_string(),
                    "Source",
                    &format!("synthetic-{version}"),
                    true,
                )
                .unwrap();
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
        assert_eq!(
            session
                .require_db()
                .unwrap()
                .entry(id)
                .unwrap()
                .get("Source"),
            Some("synthetic-2")
        );
    }
}

#[test]
fn custom_field_history_invalid_inputs_closed_targets_and_save_degradation_keep_policy() {
    let (_dir, mut session, id) = fixture();
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    for name in ["", "  ", "Password", FIELD_LINKED_FIELDS] {
        assert!(session
            .update_custom_field(&id.to_string(), name, "synthetic-rejected", false)
            .is_err());
    }
    for uuid in ["invalid", "00000000-0000-0000-0000-000000000000"] {
        assert!(session
            .update_custom_field(uuid, "Source", "synthetic-rejected", false)
            .is_err());
    }
    assert!(session.require_db().unwrap() == &before);
    assert_eq!(state(&session), previous);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set(FIELD_LINKED_FIELDS, Value::protected("{}"));
    let malformed = session.require_db().unwrap().clone();
    assert!(session
        .update_custom_field(&id.to_string(), "Source", "synthetic-rejected", true)
        .is_err());
    assert!(session.require_db().unwrap() == &malformed);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .fields
        .remove(FIELD_LINKED_FIELDS);
    session.save_failures = 3;
    let edited = session
        .update_custom_field(&id.to_string(), "Source", "synthetic-memory", true)
        .unwrap();
    assert!(edited.dirty && edited.read_only);
    assert!(session.save().is_err());
    session.close();
    assert!(session
        .update_custom_field(&id.to_string(), "Source", "synthetic-closed", true)
        .is_err());
    assert!(session.state().unwrap().is_none());
}
