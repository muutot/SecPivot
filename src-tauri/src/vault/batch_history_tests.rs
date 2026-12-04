//! Synthetic batch edits: effective history, unique targets and atomic publication.
use super::*;
use keepass::db::{EntryId, Value};
use serde_json::json;

include!("batch_custom_icon_tests.rs");

fn fixture() -> (tempfile::TempDir, VaultSession, Vec<EntryId>) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-batch.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let mut ids = Vec::new();
    for title in ["Synthetic ready", "Synthetic old"] {
        let input: EntryInput = serde_json::from_value(json!({
            "groupUuid":"root", "title":title, "username":"synthetic-user", "password":"synthetic-password",
            "url":"https://synthetic.example", "notes":"synthetic-note", "totp":"JBSWY3DPEHPK3PXP", "tags":"one, two",
            "customFields":[{"name":"Source","value":"synthetic-secret","protected":true}]
        })).unwrap();
        let state = session.add_entry(&input).unwrap();
        let id = helpers::parse_entry_id(&state.root.entries.last().unwrap().uuid).unwrap();
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.add_attachment("synthetic.bin", Value::protected(vec![1, 2, 3]));
        entry.override_url = Some("cmd://synthetic/{PASSWORD}".into());
        entry.foreground_color = Some("#AABBCC".parse().unwrap());
        entry.times.last_modification = Some(
            chrono::NaiveDate::from_ymd_opt(2020, 1, 2)
                .unwrap()
                .and_hms_opt(3, 4, 5)
                .unwrap(),
        );
        ids.push(id);
    }
    session.mark_dirty();
    reopen(&dir, &mut session);
    (dir, session, ids)
}
fn reopen(dir: &tempfile::TempDir, session: &mut VaultSession) {
    session.save().unwrap();
    session.close();
    session
        .open(
            &dir.path().join("synthetic-batch.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
}
fn state(session: &VaultSession) -> (bool, u64, String, serde_json::Value) {
    (
        session.dirty,
        session.revision,
        session.modified_at.clone(),
        serde_json::to_value(&session.cached_snapshot).unwrap(),
    )
}
fn uuids(ids: &[EntryId]) -> Vec<String> {
    ids.iter().map(ToString::to_string).collect()
}
fn title_patch(title: &str) -> EntryPatch {
    EntryPatch {
        title: Some(title.into()),
        ..EntryPatch::default()
    }
}

#[test]
fn batch_history_noops_preserve_clean_dirty_time_cache_and_selection() {
    for dirty in [false, true] {
        let (dir, mut session, ids) = fixture();
        session
            .update_entries(&uuids(&ids), &title_patch("Synthetic ready"))
            .unwrap();
        reopen(&dir, &mut session);
        if dirty {
            session
                .update_entry_flags(&ids[0].to_string(), None, Some(false), None)
                .unwrap();
        }
        session.snapshot().unwrap();
        let original = session.require_db().unwrap().clone();
        let previous = state(&session);
        let selected = session.get_entry_history(&ids[1].to_string()).unwrap()[0].clone();
        for patch in [
            EntryPatch::default(),
            title_patch("Synthetic ready"),
            EntryPatch {
                tags: Some(" one , two ".into()),
                totp: Some(" JBSWY3DPEHPK3PXP ".into()),
                ..EntryPatch::default()
            },
        ] {
            let result = session.update_entries(&uuids(&ids), &patch).unwrap();
            assert_eq!(result.dirty, dirty);
            assert_eq!(state(&session), previous, "inert batch changed publication");
            assert!(
                session.require_db().unwrap() == &original,
                "inert batch changed native time or history"
            );
            assert!(session
                .get_history_entry_properties(
                    &ids[1].to_string(),
                    selected.index,
                    &selected.selection_token
                )
                .is_ok());
        }
    }
}

#[test]
fn batch_history_mixed_unique_targets_back_up_only_changed_entries_once() {
    let (_dir, mut session, ids) = fixture();
    let original = session.require_db().unwrap().clone();
    let revision = session.revision;
    let mut targets = uuids(&ids);
    targets.push(ids[1].to_string().to_uppercase());
    targets.push(ids[0].to_string());
    let result = session
        .update_entries(&targets, &title_patch("Synthetic ready"))
        .unwrap();
    assert_eq!(result.revision, revision + 1);
    assert!(result.dirty);
    let db = session.require_db().unwrap();
    assert!(
        *db.entry(ids[0]).unwrap() == *original.entry(ids[0]).unwrap(),
        "unchanged target gained history or time"
    );
    let changed = db.entry(ids[1]).unwrap();
    assert_eq!(
        changed.history.as_ref().unwrap().get_entries().len(),
        1,
        "duplicate UUID recorded another version"
    );
    assert!(changed
        .historical(0)
        .unwrap()
        .content_eq(&original.entry(ids[1]).unwrap()));
    assert_eq!(
        changed.historical(0).unwrap().times,
        original.entry(ids[1]).unwrap().times
    );
    assert_eq!(changed.get("Source"), Some("synthetic-secret"));
    assert!(changed.fields["Source"].is_protected());
    assert_eq!(
        changed
            .attachments_named()
            .next()
            .unwrap()
            .1
            .data
            .get()
            .as_slice(),
        [1, 2, 3]
    );
    assert_eq!(
        changed.foreground_color,
        original.entry(ids[1]).unwrap().foreground_color
    );
    assert_eq!(
        changed.override_url,
        original.entry(ids[1]).unwrap().override_url
    );
    let revision = session.revision;
    session
        .update_entries(&targets, &title_patch("Synthetic ready"))
        .unwrap();
    assert_eq!(session.revision, revision);
}

#[test]
fn batch_history_expiry_only_and_optional_metadata_changes_are_effective() {
    let (_dir, mut session, ids) = fixture();
    let target = vec![ids[0].to_string()];
    for patch in [
        EntryPatch {
            expires: Some("2030-01-02T03:04:05Z".into()),
            ..EntryPatch::default()
        },
        EntryPatch {
            clear_expires: true,
            ..EntryPatch::default()
        },
        EntryPatch {
            icon: Some(7),
            color: Some("#112233".into()),
            tags: Some("three".into()),
            ..EntryPatch::default()
        },
        EntryPatch {
            clear_icon: true,
            clear_color: true,
            tags: Some("".into()),
            ..EntryPatch::default()
        },
    ] {
        let before = session.require_db().unwrap().clone();
        let revision = session.revision;
        session.update_entries(&target, &patch).unwrap();
        assert_eq!(
            session.revision,
            revision + 1,
            "metadata-only patch was ignored"
        );
        let current = session.require_db().unwrap().entry(ids[0]).unwrap();
        let history = current.historical(0).unwrap();
        assert!(history.content_eq(&before.entry(ids[0]).unwrap()));
        assert_eq!(history.times, before.entry(ids[0]).unwrap().times);
        let revision = session.revision;
        session.update_entries(&target, &patch).unwrap();
        assert_eq!(
            session.revision, revision,
            "normalized metadata repeat created another revision"
        );
    }
    let mut entry = session.require_db_mut().unwrap().entry_mut(ids[0]).unwrap();
    entry.times.expires = None;
    entry.times.expiry = Some(
        chrono::NaiveDate::from_ymd_opt(2020, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap(),
    );
    let revision = session.revision;
    session
        .update_entries(
            &target,
            &EntryPatch {
                clear_expires: true,
                ..EntryPatch::default()
            },
        )
        .unwrap();
    assert_eq!(
        session.revision,
        revision + 1,
        "raw inactive expiry/nullable flag change was ignored"
    );
    let old = session.require_db().unwrap().entry(ids[0]).unwrap();
    assert!(old.historical(0).unwrap().times.expiry.is_some());
    assert_eq!(old.historical(0).unwrap().times.expires, None);
}

#[test]
fn batch_history_protection_changes_and_stale_alias_repairs_count_once() {
    let (dir, mut session, ids) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(ids[0]).unwrap();
        entry.set(FIELD_USERNAME, Value::protected("synthetic-user"));
        entry.set("Alias", Value::protected("synthetic-stale"));
        let bindings:LinkedFieldSet=serde_json::from_value(json!({"version":1,"links":[{"name":"Alias","target":{"kind":"field","name":"UserName"}}]})).unwrap();
        entry.set(
            FIELD_LINKED_FIELDS,
            Value::protected(bindings.as_json().unwrap().as_str()),
        );
    }
    session.mark_dirty();
    reopen(&dir, &mut session);
    let before = session.require_db().unwrap().clone();
    let patch = EntryPatch {
        username: Some("synthetic-user".into()),
        ..EntryPatch::default()
    };
    let revision = session.revision;
    session.update_entries(&uuids(&ids), &patch).unwrap();
    assert_eq!(session.revision, revision + 1);
    let entry = session.require_db().unwrap().entry(ids[0]).unwrap();
    assert!(!entry.fields[FIELD_USERNAME].is_protected());
    assert!(entry.historical(0).unwrap().fields[FIELD_USERNAME].is_protected());
    assert!(entry
        .historical(0)
        .unwrap()
        .content_eq(&before.entry(ids[0]).unwrap()));
    assert_eq!(entry.get("Alias"), Some("synthetic-user"));
    assert!(entry.fields["Alias"].is_protected());
    assert!(session
        .get_entry_history(&ids[1].to_string())
        .unwrap()
        .is_empty());
    let revision = session.revision;
    session.update_entries(&uuids(&ids), &patch).unwrap();
    assert_eq!(session.revision, revision);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(ids[0])
        .unwrap()
        .set("Alias", Value::protected("synthetic-stale"));
    session
        .update_entries(&uuids(&ids), &EntryPatch::default())
        .unwrap();
    assert_eq!(
        session.revision,
        revision + 1,
        "empty patch must still repair an existing stale alias"
    );
}

#[test]
fn batch_history_failed_publication_restores_all_entries_cache_and_reload_offer() {
    let (dir, mut session, ids) = fixture();
    let mut external = VaultSession::default();
    external
        .open(
            &dir.path().join("synthetic-batch.kdbx"),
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
        .update_entries(&uuids(&ids), &title_patch("Synthetic refused"))
        .is_err());
    session.path = path;
    assert!(
        session.require_db().unwrap() == &original,
        "failed batch snapshot left edits or histories applied"
    );
    assert_eq!(state(&session), previous);
    assert!(session.pending_file_reload.is_some());
    session
        .update_entries(&uuids(&ids), &EntryPatch::default())
        .unwrap();
    assert!(
        session.pending_file_reload.is_some(),
        "inert batch discarded reload offer"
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
fn batch_history_retention_reopen_restore_and_undo_keep_full_content() {
    for (count, bytes, expected) in [(0, -1, 0), (1, -1, 1), (10, 0, 0), (-1, -1, 3)] {
        let (dir, mut session, ids) = fixture();
        session.require_db_mut().unwrap().meta.history_max_items = Some(count);
        session.require_db_mut().unwrap().meta.history_max_size = Some(bytes);
        for version in 0..3 {
            session
                .update_entries(&uuids(&ids), &title_patch(&format!("Synthetic-{version}")))
                .unwrap();
        }
        reopen(&dir, &mut session);
        for id in ids {
            let versions = session.get_entry_history(&id.to_string()).unwrap();
            assert_eq!(versions.len(), expected);
            assert_eq!(
                session
                    .require_db()
                    .unwrap()
                    .entry(id)
                    .unwrap()
                    .get(FIELD_TITLE),
                Some("Synthetic-2")
            );
            if expected == 0 {
                continue;
            }
            let selected = &versions[0];
            session
                .restore_entry_version(&id.to_string(), selected.index, &selected.selection_token)
                .unwrap();
            let restored = session.require_db().unwrap().entry(id).unwrap();
            assert_eq!(restored.get(FIELD_TITLE), Some("Synthetic-1"));
            assert_eq!(restored.get("Source"), Some("synthetic-secret"));
            assert!(restored.fields["Source"].is_protected());
            let (name, attachment) = restored.attachments_named().next().unwrap();
            assert_eq!(name, "synthetic.bin");
            assert!(attachment.data.is_protected());
            assert_eq!(attachment.data.get().as_slice(), [1, 2, 3]);
            let undo = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
            session
                .restore_entry_version(&id.to_string(), undo.index, &undo.selection_token)
                .unwrap();
            assert_eq!(
                session
                    .require_db()
                    .unwrap()
                    .entry(id)
                    .unwrap()
                    .get(FIELD_TITLE),
                Some("Synthetic-2")
            );
        }
    }
}

#[test]
fn batch_history_invalid_targets_empty_lists_and_save_degradation_keep_policy() {
    let (_dir, mut session, ids) = fixture();
    session.snapshot().unwrap();
    let original = session.require_db().unwrap().clone();
    let previous = state(&session);
    for bad in ["invalid", "00000000-0000-0000-0000-000000000000"] {
        assert!(session
            .update_entries(
                &[ids[0].to_string(), bad.into()],
                &title_patch("Synthetic refused")
            )
            .is_err());
        assert!(session
            .update_entries(&[ids[0].to_string(), bad.into()], &EntryPatch::default())
            .is_err());
        assert!(session.require_db().unwrap() == &original);
        assert_eq!(state(&session), previous);
    }
    session
        .update_entries(&[], &title_patch("Synthetic empty"))
        .unwrap();
    assert_eq!(state(&session), previous);
    session.save_failures = 3;
    let result = session
        .update_entries(&uuids(&ids), &title_patch("Synthetic memory"))
        .unwrap();
    assert!(result.dirty && result.read_only);
    assert!(session.save().is_err());
    session.close();
    assert!(session
        .update_entries(&uuids(&ids), &EntryPatch::default())
        .is_err());
    assert!(session.state().unwrap().is_none());
}
