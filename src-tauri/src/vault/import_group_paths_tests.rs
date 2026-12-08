use super::*;
use crate::vault::{CustomField, EntryInput, ROOT_GROUP_UUID};

fn session() -> (tempfile::TempDir, VaultSession, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("group-path-import.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    (dir, session, path)
}

fn row(base: &str, parts: &[&str], title: &str) -> GroupPathImportInput {
    GroupPathImportInput {
        group_parts: parts.iter().map(|name| (*name).to_owned()).collect(),
        entry: ImportEntryInput {
            input: EntryInput {
                group_uuid: base.into(),
                title: title.into(),
                username: " user ".into(),
                password: " synthetic-import-password ".into(),
                url: "https://example.test".into(),
                notes: "note\r\nnext".into(),
                totp: None,
                expires: None,
                icon: None,
                custom_icon: None,
                custom_icon_fallback: None,
                color: None,
                tags: None,
                custom_fields: vec![CustomField {
                    name: "Source Row".into(),
                    value: "synthetic-protected-source".into(),
                    protected: true,
                }],
                attachments: vec![],
            },
            quality_check: Some(false),
            favorite: Some(true),
        },
    }
}

#[test]
fn exact_paths_reuse_first_child_and_publish_all_entries_once_with_kdbx_roundtrip() {
    let _domain_guard = crate::vault::domain_worker_test_guard();
    let (_dir, mut session, path) = session();
    let (base, first) = {
        let mut root = session.db.as_mut().unwrap().root_mut();
        let mut chosen = root.add_group();
        chosen.name = "Chosen".into();
        let base = chosen.id().uuid().to_string();
        let first = {
            let mut child = chosen.add_group();
            child.name = " Padded ".into();
            child.id().uuid().to_string()
        };
        chosen.add_group().name = " Padded ".into();
        (base, first)
    };
    session.mark_dirty();
    session.save().unwrap();
    let encrypted = std::fs::read(&path).unwrap();
    let metadata = session.require_db().unwrap().meta.clone();
    let revision = session.revision;
    let token = session.history_lifetime;
    let state = session
        .import_entries_with_group_paths(
            &[
                row(&base, &[" Padded ", "Child/Name"], "one"),
                row(&base, &["", " Padded ", "Child/Name", ""], "two"),
                row(&base, &["   "], "spaces"),
                row(&base, &[], "base"),
            ],
            revision,
            token,
        )
        .unwrap();
    assert_eq!(state.revision, revision + 1);
    assert!(state.dirty && state.root.entries.is_empty());
    let chosen = &state.root.children[0];
    assert_eq!(chosen.entries.len(), 1);
    assert_eq!(chosen.entries[0].title, "base");
    assert_eq!(chosen.children.len(), 3);
    assert_eq!(chosen.children[0].uuid, first);
    assert_eq!(chosen.children[0].children[0].name, "Child/Name");
    assert_eq!(
        chosen.children[0].children[0]
            .entries
            .iter()
            .map(|e| e.title.as_str())
            .collect::<Vec<_>>(),
        ["one", "two"]
    );
    assert!(chosen.children[1].children.is_empty());
    assert_eq!(chosen.children[2].name, "   ");
    let masked = serde_json::to_string(&state).unwrap();
    assert!(
        !masked.contains("synthetic-import-password")
            && !masked.contains("synthetic-protected-source")
    );
    assert!(crate::vault::meta_equal_without_journal(
        &session.require_db().unwrap().meta,
        &metadata
    ));
    assert_eq!(std::fs::read(&path).unwrap(), encrypted);
    let entry_id = Uuid::parse_str(&chosen.children[0].children[0].entries[0].uuid).unwrap();
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    let entry = session
        .require_db()
        .unwrap()
        .iter_all_entries()
        .find(|e| e.id().uuid() == entry_id)
        .unwrap();
    assert_eq!(
        entry.fields[crate::vault::FIELD_PASSWORD].get(),
        " synthetic-import-password "
    );
    assert_eq!(
        entry.fields["Source Row"].get(),
        "synthetic-protected-source"
    );
    assert!(entry.fields["Source Row"].is_protected());
    assert!(!entry.quality_check);
    assert_eq!(
        entry.fields[crate::vault::FIELD_FAVORITE].get(),
        crate::vault::FIELD_FAVORITE_TRUE
    );
    assert_eq!(entry.parent().name, "Child/Name");
    assert_eq!(entry.parent().parent().unwrap().name, " Padded ");
}

#[test]
fn a_bad_last_row_or_missing_base_leaves_no_new_groups_or_entries() {
    let (_dir, mut session, _path) = session();
    let before = session.require_db().unwrap().clone();
    let status = (session.dirty, session.revision, session.modified_at.clone());
    let mut invalid = row(ROOT_GROUP_UUID, &["WouldCreate", "Later"], "bad");
    invalid
        .entry
        .input
        .attachments
        .push(crate::vault::AttachmentInput {
            name: "bad".into(),
            data: Some("invalid-base64!".into()),
        });
    let token = session.history_lifetime;
    assert!(session
        .import_entries_with_group_paths(
            &[row(ROOT_GROUP_UUID, &["WouldCreate"], "first"), invalid],
            status.1,
            token
        )
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.modified_at.clone()),
        status
    );
    assert!(session
        .import_entries_with_group_paths(
            &[row(
                "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
                &["WouldCreate"],
                "bad"
            )],
            status.1,
            token
        )
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
}

#[test]
fn publication_failure_restores_complete_database_and_cached_status() {
    let (_dir, mut session, _path) = session();
    let before = session.require_db().unwrap().clone();
    let status = (session.dirty, session.revision, session.modified_at.clone());
    let cache = session
        .cached_snapshot
        .as_ref()
        .map(|(revision, state)| (*revision, serde_json::to_value(state).unwrap()));
    let token = session.history_lifetime;
    session.path = None;
    assert!(session
        .import_entries_with_group_paths(
            &[row(ROOT_GROUP_UUID, &["Candidate", "Nested"], "one")],
            status.1,
            token
        )
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.modified_at.clone()),
        status
    );
    assert_eq!(
        session
            .cached_snapshot
            .as_ref()
            .map(|(revision, state)| (*revision, serde_json::to_value(state).unwrap())),
        cache
    );
}

#[test]
fn source_revision_lifetime_and_readonly_refusals_precede_group_creation() {
    let (_dir, mut session, _path) = session();
    let before = session.require_db().unwrap().clone();
    let revision = session.revision;
    let token = session.history_lifetime;
    for (revision, token) in [(revision + 1, token), (revision, Uuid::new_v4())] {
        assert!(session
            .import_entries_with_group_paths(
                &[row(ROOT_GROUP_UUID, &["New"], "one")],
                revision,
                token
            )
            .is_err());
        assert_eq!(session.require_db().unwrap(), &before);
    }
    session.save_failures = u32::MAX;
    assert!(session
        .import_entries_with_group_paths(&[row(ROOT_GROUP_UUID, &["New"], "one")], revision, token)
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
}

#[test]
fn path_and_content_limits_refuse_complete_inputs_without_echoing_values() {
    let good = vec!["".to_owned(), " ".to_owned(), " A/B ".to_owned()];
    assert!(validate_group_paths(&[&good]).is_ok());
    for parts in [
        vec!["x".into(); 65],
        vec!["x".repeat(4097)],
        vec!["synthetic-secret\n".into()],
    ] {
        let error = validate_group_paths(&[&parts]).unwrap_err();
        assert!(!error.contains("synthetic-secret"));
    }
    assert!(validate_group_paths(&vec![&good[..]; 8193]).is_err());
    let mut excessive = row(ROOT_GROUP_UUID, &[], "one");
    excessive.entry.input.custom_fields = (0..4097)
        .map(|n| CustomField {
            name: n.to_string(),
            value: "synthetic".into(),
            protected: true,
        })
        .collect();
    assert!(validate_group_import_inputs(&[excessive]).is_err());
    let mut excessive = row(ROOT_GROUP_UUID, &[], "one");
    excessive.entry.input.password = "x".repeat(8 * 1024 * 1024 + 1);
    assert!(validate_group_import_inputs(&[excessive]).is_err());
}

#[test]
fn empty_grouped_import_keeps_database_status_unchanged() {
    let (_dir, mut session, _path) = session();
    let before = session.require_db().unwrap().clone();
    let revision = session.revision;
    let token = session.history_lifetime;
    let state = session
        .import_entries_with_group_paths(&[], revision, token)
        .unwrap();
    assert_eq!(state.revision, revision);
    assert_eq!(session.require_db().unwrap(), &before);
}
