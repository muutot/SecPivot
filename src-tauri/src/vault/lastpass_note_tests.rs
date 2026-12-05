use super::{ImportEntryInput, VaultSession};

fn wire() -> Vec<ImportEntryInput> {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/lastpass-secure-note-wire.json"
    ))
    .unwrap();
    serde_json::from_value(fixture["inputs"].clone()).unwrap()
}

#[test]
fn lastpass_note_shared_wire_stays_protected_through_native_import_and_kdbx_reopen() {
    let _domain_guard = super::domain_worker_test_guard();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-lastpass-note.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let expected = wire();
    let revision = session.state().unwrap().unwrap().revision;
    let unchanged_file = std::fs::read(&path).unwrap();
    let state = session.import_entries(&wire()).unwrap();
    assert_eq!(state.revision, revision + 1);
    assert!(state.dirty);
    assert_eq!(state.root.entries.len(), 1);
    assert_eq!(std::fs::read(&path).unwrap(), unchanged_file);
    let id = state.root.entries[0].uuid.clone();
    let check = |session: &VaultSession, snapshot: &super::VaultState| {
        assert!(snapshot.root.entries[0].favorite);
        assert!(snapshot.root.entries[0].url.is_empty());
        assert!(snapshot.root.entries[0].notes.is_empty());
        let serialized = serde_json::to_string(&snapshot).unwrap();
        assert!(!serialized.contains("synthetic-account"));
        assert!(!serialized.contains("synthetic-note-password"));
        assert_eq!(
            session.get_entry_password(&id).unwrap(),
            expected[0].input.password
        );
        let entry = session
            .require_db()
            .unwrap()
            .entry(super::helpers::parse_entry_id(&id).unwrap())
            .unwrap();
        for field in &expected[0].input.custom_fields {
            assert_eq!(entry.fields[&field.name].get(), field.value.as_str());
            assert!(entry.fields[&field.name].is_protected());
        }
    };
    check(&session, &state);
    session.save().unwrap();
    session.close();
    let reopened = session.open(&path, "synthetic-master", None).unwrap();
    check(&session, &reopened);
}

#[test]
fn lastpass_note_shared_wire_rejects_invalid_batch_target_without_partial_import() {
    let _domain_guard = super::domain_worker_test_guard();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-lastpass-note-atomic.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let before = serde_json::to_string(&session.state().unwrap().unwrap()).unwrap();
    let file = std::fs::read(&path).unwrap();
    let mut inputs = wire();
    let mut invalid = wire().pop().unwrap();
    invalid.input.group_uuid = "invalid-target".into();
    inputs.push(invalid);
    let error = session.import_entries(&inputs).err().unwrap();
    assert!(!error.contains("synthetic-note-password"));
    assert!(!error.contains("synthetic-account"));
    assert_eq!(
        serde_json::to_string(&session.state().unwrap().unwrap()).unwrap(),
        before
    );
    assert_eq!(std::fs::read(&path).unwrap(), file);
    assert_eq!(
        session.import_entries(&wire()).unwrap().root.entries.len(),
        1
    );
}

#[test]
fn lastpass_unselected_source_columns_shared_wire_survives_protected_kdbx_roundtrip() {
    let _domain_guard = super::domain_worker_test_guard();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-lastpass-source-columns.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/lastpass-source-columns-wire.json"
    ))
    .unwrap();
    let inputs: Vec<ImportEntryInput> = serde_json::from_value(fixture["inputs"].clone()).unwrap();
    let state = session.import_entries(&inputs).unwrap();
    let id = state.root.entries[0].uuid.clone();
    let check = |session: &VaultSession, snapshot: &super::VaultState| {
        let serialized = serde_json::to_string(snapshot).unwrap();
        for marker in [
            "synthetic-primary-password",
            "synthetic-first-secret",
            "synthetic-unlabeled-secret",
        ] {
            assert!(!serialized.contains(marker));
        }
        assert_eq!(snapshot.root.entries[0].notes, "note");
        assert_eq!(snapshot.root.entries[0].username, "user");
        assert!(snapshot.root.entries[0].favorite);
        assert_eq!(
            session.get_entry_password(&id).unwrap(),
            inputs[0].input.password
        );
        let entry = session
            .require_db()
            .unwrap()
            .entry(super::helpers::parse_entry_id(&id).unwrap())
            .unwrap();
        for field in &inputs[0].input.custom_fields {
            assert_eq!(entry.fields[&field.name].get(), field.value.as_str());
            assert!(entry.fields[&field.name].is_protected());
        }
    };
    check(&session, &state);
    session.save().unwrap();
    session.close();
    let reopened = session.open(&path, "synthetic-master", None).unwrap();
    check(&session, &reopened);
}

#[test]
fn lastpass_explicit_entity_choice_retains_raw_protected_source_and_decoded_kdbx_values() {
    let _domain_guard = super::domain_worker_test_guard();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-lastpass-legacy-entities.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/lastpass-xml-entities-wire.json"
    ))
    .unwrap();
    let inputs: Vec<ImportEntryInput> = serde_json::from_value(fixture["inputs"].clone()).unwrap();
    let state = session.import_entries(&inputs).unwrap();
    let id = state.root.entries[0].uuid.clone();
    let check = |session: &VaultSession, snapshot: &super::VaultState| {
        let entry = &snapshot.root.entries[0];
        assert_eq!(entry.title, inputs[0].input.title);
        assert_eq!(entry.username, inputs[0].input.username);
        assert_eq!(entry.url, inputs[0].input.url);
        assert_eq!(entry.notes, inputs[0].input.notes);
        assert!(entry.favorite);
        let serialized = serde_json::to_string(snapshot).unwrap();
        assert!(!serialized.contains("synthetic&amp;lt;password&gt;"));
        assert!(!serialized.contains("synthetic&lt;password>"));
        assert_eq!(
            session.get_entry_password(&id).unwrap(),
            inputs[0].input.password
        );
        let native = session
            .require_db()
            .unwrap()
            .entry(super::helpers::parse_entry_id(&id).unwrap())
            .unwrap();
        let source = &inputs[0].input.custom_fields[0];
        assert_eq!(native.fields[&source.name].get(), source.value.as_str());
        assert!(native.fields[&source.name].is_protected());
    };
    check(&session, &state);
    session.save().unwrap();
    session.close();
    let reopened = session.open(&path, "synthetic-master", None).unwrap();
    check(&session, &reopened);
}
