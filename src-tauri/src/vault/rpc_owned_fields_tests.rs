use keepass::db::Value;

// Full RPC host prepare/persist/complete paths with disposable synthetic vaults.
fn rpc_owned_login(fields: &[(&str, &str)]) -> RpcLoginWrite {
    let mut login = rpc_login_write("Synthetic RPC", "synthetic-user", "synthetic-password", &["https://synthetic.example"]);
    login.form_field_list.truncate(2);
    for (name, value) in fields {
        login.form_field_list.push(crate::rpc::RpcFieldWrite {
            name: (*name).into(),
            display_name: (*name).into(),
            field_type: "FFTtext".into(),
            value: (*value).into(),
            ..Default::default()
        });
    }
    login
}

fn rpc_owned_reopen(session: &mut VaultSession, path: &std::path::Path) {
    session.close();
    session.open(path, "master-password", None).unwrap();
}

#[test]
fn rpc_owned_fields_omission_cleans_only_created_fields_in_one_saved_history_version() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let created = session.add_login(&rpc_owned_login(&[("RPC one", "synthetic-one"), ("RPC two", "synthetic-two")]), "").unwrap();
    let id = parse_entry_id(&created.uuid).unwrap();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        assert!(entry.fields[FIELD_RPC_OWNED_FIELDS].is_protected());
        entry.set("User field", Value::unprotected("synthetic-user-value"));
        entry.set("TimeOtp-Secret-Base32", Value::protected("MZXW6==="));
        entry.set("TimeOtp-Period", Value::unprotected("30"));
        entry.set("SecPivot.ForeignMetadata", Value::protected("synthetic-metadata"));
    }
    session.mark_dirty();
    session.save().unwrap();
    session.update_login(&rpc_owned_login(&[]), &created.uuid, 4).unwrap();
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert!(entry.get("RPC one").is_none());
    assert!(entry.get("RPC two").is_none());
    assert!(entry.get(FIELD_RPC_OWNED_FIELDS).is_none());
    assert_eq!(entry.get("User field"), Some("synthetic-user-value"));
    assert_eq!(entry.get("TimeOtp-Secret-Base32"), Some("MZXW6==="));
    assert_eq!(entry.get("TimeOtp-Period"), Some("30"));
    assert_eq!(entry.get("SecPivot.ForeignMetadata"), Some("synthetic-metadata"));
    assert_eq!(entry.history.as_ref().unwrap().get_entries().len(), 1);
    assert_eq!(entry.historical(0).unwrap().get("RPC one"), Some("synthetic-one"));
    let snapshot = session.state().unwrap().unwrap();
    assert!(!snapshot.dirty);
    assert!(!snapshot.root.entries[0].custom_fields.iter().any(|f| f.name == FIELD_RPC_OWNED_FIELDS));
    rpc_owned_reopen(&mut session, &path);
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert!(entry.get("RPC one").is_none());
    assert_eq!(entry.get("User field"), Some("synthetic-user-value"));
    assert_eq!(entry.historical(0).unwrap().get("RPC two"), Some("synthetic-two"));
}

#[test]
fn rpc_owned_fields_existing_and_user_modified_values_are_never_adopted_or_deleted() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let created = session.add_login(&rpc_owned_login(&[("Owned value", "synthetic-original"), ("Owned protection", "synthetic-protected"), ("Owned unchanged", "synthetic-remove")]), "").unwrap();
    let id = parse_entry_id(&created.uuid).unwrap();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set("Owned value", Value::unprotected("synthetic-user-change"));
        entry.set("Owned protection", Value::protected("synthetic-protected"));
        entry.set("Existing user", Value::unprotected("synthetic-before-rpc"));
    }
    session.mark_dirty();
    // Explicit incoming replacement is retained, but it does not claim the old user field.
    session.update_login(&rpc_owned_login(&[("Existing user", "synthetic-rpc-replacement")]), &created.uuid, 4).unwrap();
    session.update_login(&rpc_owned_login(&[]), &created.uuid, 4).unwrap();
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert_eq!(entry.get("Owned value"), Some("synthetic-user-change"));
    assert_eq!(entry.get("Owned protection"), Some("synthetic-protected"));
    assert!(entry.fields["Owned protection"].is_protected());
    assert!(entry.get("Owned unchanged").is_none());
    assert_eq!(entry.get("Existing user"), Some("synthetic-rpc-replacement"));
    assert!(entry.get(FIELD_RPC_OWNED_FIELDS).is_none());
}

#[test]
fn rpc_owned_fields_foreign_metadata_and_unmarked_legacy_fields_survive_and_cannot_be_overwritten() {
    for marker in [None, Some("synthetic foreign metadata"), Some("{\"version\":2,\"fields\":[]}")] {
        let dir = TempDir::new().unwrap();
        let (mut session, path) = create_session(&dir);
        let created = session.add_login(&rpc_owned_login(&[("Legacy field", "synthetic-legacy")]), "").unwrap();
        let id = parse_entry_id(&created.uuid).unwrap();
        {
            let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
            if let Some(marker) = marker {
                entry.set(FIELD_RPC_OWNED_FIELDS, Value::protected(marker));
            } else {
                entry.fields.remove(FIELD_RPC_OWNED_FIELDS);
            }
        }
        session.mark_dirty();
        session.save().unwrap();
        session.update_login(&rpc_owned_login(&[]), &created.uuid, 4).unwrap();
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.get("Legacy field"), Some("synthetic-legacy"));
        assert_eq!(entry.get(FIELD_RPC_OWNED_FIELDS), marker);
        let original = session.require_db().unwrap().clone();
        let bytes = std::fs::read(&path).unwrap();
        let revision = session.revision;
        assert!(session.update_login(&rpc_owned_login(&[(FIELD_RPC_OWNED_FIELDS, "synthetic-forged")]), &created.uuid, 4).is_err());
        assert_eq!(session.require_db().unwrap(), &original);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert_eq!(session.revision, revision);
    }
}

#[test]
fn rpc_owned_fields_concurrent_completion_preserves_new_user_value_and_history() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let created = session.add_login(&rpc_owned_login(&[("Owned edited", "synthetic-before"), ("Owned omitted", "synthetic-remove")]), "").unwrap();
    let job = session.prepare_rpc_write(crate::rpc::RpcWriteRequest::Update {
        login: rpc_owned_login(&[]), old_uuid: created.uuid.clone(), url_merge_mode: 4,
    }).unwrap();
    let persisted = persist_rpc_write(job).unwrap();
    session.update_custom_field(&created.uuid, "Owned edited", "synthetic-concurrent-user", false).unwrap();
    session.complete_rpc_write(persisted).unwrap();
    let id = parse_entry_id(&created.uuid).unwrap();
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert_eq!(entry.get("Owned edited"), Some("synthetic-concurrent-user"));
    assert!(entry.get("Owned omitted").is_none());
    assert!(entry.history.as_ref().unwrap().get_entries().iter().any(|old| old.get("Owned edited") == Some("synthetic-concurrent-user")));
    assert!(session.dirty);
    let mut disk = VaultSession::default();
    disk.open(&path, "master-password", None).unwrap();
    assert!(disk.require_db().unwrap().entry(id).unwrap().get("Owned edited").is_none());
    disk.close();
    session.save().unwrap();
    rpc_owned_reopen(&mut session, &path);
    assert_eq!(session.require_db().unwrap().entry(id).unwrap().get("Owned edited"), Some("synthetic-concurrent-user"));
}

#[test]
fn rpc_owned_fields_prepare_and_failed_persistence_do_not_cleanup_live_data_or_marker() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let created = session.add_login(&rpc_owned_login(&[("Owned field", "synthetic-retain")]), "").unwrap();
    session.state().unwrap();
    let original = session.require_db().unwrap().clone();
    let revision = session.revision;
    let dirty = session.dirty;
    let job = session.prepare_rpc_write(crate::rpc::RpcWriteRequest::Update {
        login: rpc_owned_login(&[]), old_uuid: created.uuid, url_merge_mode: 4,
    }).unwrap();
    assert_eq!(session.require_db().unwrap(), &original);
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(persist_rpc_write(job).is_err());
    assert_eq!(session.require_db().unwrap(), &original);
    assert_eq!(session.revision, revision);
    assert_eq!(session.dirty, dirty);
}

#[test]
fn rpc_owned_fields_linked_aliases_and_sources_survive_omission() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let created = session.add_login(&rpc_owned_login(&[("Linked source", "synthetic-source"), ("Plain owned", "synthetic-remove")]), "").unwrap();
    let id = parse_entry_id(&created.uuid).unwrap();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set("User alias", Value::protected("synthetic-source"));
        super::linked_fields::set(&mut entry, Some(&LinkedFieldSet {
            version: 1,
            links: vec![LinkedField {
                name: "User alias".into(),
                target: LinkedFieldTarget::Field { name: "Linked source".into() },
            }],
        }));
    }
    session.mark_dirty();
    session.update_login(&rpc_owned_login(&[]), &created.uuid, 4).unwrap();
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert_eq!(entry.get("Linked source"), Some("synthetic-source"));
    assert_eq!(entry.get("User alias"), Some("synthetic-source"));
    assert!(entry.fields["User alias"].is_protected());
    assert!(entry.get("Plain owned").is_none());
    assert!(entry.get(FIELD_RPC_OWNED_FIELDS).is_none());
    assert_eq!(super::linked_fields::read(&entry).unwrap().unwrap().links.len(), 1);
    // Updating a linked source refreshes its alias and still does not claim the user's dependency.
    session.update_login(&rpc_owned_login(&[("Linked source", "synthetic-new-source")]), &created.uuid, 4).unwrap();
    session.update_login(&rpc_owned_login(&[]), &created.uuid, 4).unwrap();
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert_eq!(entry.get("Linked source"), Some("synthetic-new-source"));
    assert_eq!(entry.get("User alias"), Some("synthetic-new-source"));
    assert!(entry.get(FIELD_RPC_OWNED_FIELDS).is_none());
}

#[test]
fn rpc_owned_fields_reserved_otp_and_duplicate_names_keep_existing_write_semantics() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let created = session.add_login(&rpc_owned_login(&[
        ("Duplicate", "synthetic-first"), ("Duplicate", "synthetic-last"),
        ("TimeOtp-Secret-Base32", "MZXW6==="), ("TimeOtp-Period", "30"),
        ("HmacOtp-Counter", "7"), ("SecPivot.Foreign", "synthetic-metadata"),
        (FIELD_KPRPC_CONFIG, "{}"),
    ]), "").unwrap();
    let id = parse_entry_id(&created.uuid).unwrap();
    assert_eq!(session.require_db().unwrap().entry(id).unwrap().get("Duplicate"), Some("synthetic-last"));
    session.update_login(&rpc_owned_login(&[]), &created.uuid, 4).unwrap();
    rpc_owned_reopen(&mut session, &path);
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert!(entry.get("Duplicate").is_none());
    assert_eq!(entry.get("TimeOtp-Secret-Base32"), Some("MZXW6==="));
    assert_eq!(entry.get("TimeOtp-Period"), Some("30"));
    assert_eq!(entry.get("HmacOtp-Counter"), Some("7"));
    assert_eq!(entry.get("SecPivot.Foreign"), Some("synthetic-metadata"));
    assert_eq!(entry.get(FIELD_KPRPC_CONFIG), Some("{}"));
}

#[test]
fn rpc_owned_fields_invalid_protection_shape_and_size_never_grant_cleanup() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = create_session(&dir);
    let created = session.add_login(&rpc_owned_login(&[("Legacy field", "synthetic-retain")]), "").unwrap();
    let id = parse_entry_id(&created.uuid).unwrap();
    let valid = session.require_db().unwrap().entry(id).unwrap().get(FIELD_RPC_OWNED_FIELDS).unwrap().to_owned();
    let hash = crate::crypto::sha256_bytes(b"synthetic-retain");
    let row = serde_json::json!({"name":"Legacy field", "hash":hash, "protected":false});
    let invalid = [
        (valid, false),
        (serde_json::json!({"version":1,"fields":[row.clone()],"unknown":true}).to_string(), true),
        (serde_json::json!({"version":1,"fields":[row.clone(),row.clone()]}).to_string(), true),
        (serde_json::json!({"version":1,"fields":[{"name":"Password","hash":hash,"protected":true}]}).to_string(), true),
        (serde_json::json!({"version":1,"fields":vec![row;1025]}).to_string(), true),
        ("x".repeat(262_145), true),
    ];
    for (marker, protected) in invalid {
        {
            let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
            entry.set(FIELD_RPC_OWNED_FIELDS, if protected { Value::protected(marker.clone()) } else { Value::unprotected(marker.clone()) });
        }
        session.mark_dirty();
        session.update_login(&rpc_owned_login(&[]), &created.uuid, 4).unwrap();
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.get("Legacy field"), Some("synthetic-retain"));
        assert_eq!(entry.get(FIELD_RPC_OWNED_FIELDS), Some(marker.as_str()));
        assert_eq!(entry.fields[FIELD_RPC_OWNED_FIELDS].is_protected(), protected);
    }
}

#[test]
fn rpc_owned_fields_excess_claims_fall_back_to_retention_without_rejecting_writes() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let names: Vec<_> = (0..1025).map(|index| format!("Synthetic extra {index}")).collect();
    let fields: Vec<_> = names.iter().map(|name| (name.as_str(), "synthetic-value")).collect();
    let created = session.add_login(&rpc_owned_login(&fields), "").unwrap();
    let id = parse_entry_id(&created.uuid).unwrap();
    assert!(session.require_db().unwrap().entry(id).unwrap().get(FIELD_RPC_OWNED_FIELDS).is_none());
    session.update_login(&rpc_owned_login(&[]), &created.uuid, 4).unwrap();
    rpc_owned_reopen(&mut session, &path);
    let entry = session.require_db().unwrap().entry(id).unwrap();
    for name in names {
        assert_eq!(entry.get(&name), Some("synthetic-value"));
    }
    // Individually eligible names can still exceed the complete encoded-record budget.
    let long_names: Vec<_> = (0..64).map(|index| format!("{}-{index}", "n".repeat(4090))).collect();
    let fields: Vec<_> = long_names.iter().map(|name| (name.as_str(), "synthetic-long-name-value")).collect();
    let created = session.add_login(&rpc_owned_login(&fields), "").unwrap();
    let id = parse_entry_id(&created.uuid).unwrap();
    assert!(session.require_db().unwrap().entry(id).unwrap().get(FIELD_RPC_OWNED_FIELDS).is_none());
    session.update_login(&rpc_owned_login(&[]), &created.uuid, 4).unwrap();
    let entry = session.require_db().unwrap().entry(id).unwrap();
    for name in long_names {
        assert_eq!(entry.get(&name), Some("synthetic-long-name-value"));
    }
}

#[test]
fn rpc_owned_fields_user_edit_value_and_protection_aba_never_restore_ownership() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let created = session.add_login(&rpc_owned_login(&[
        ("Value ABA", "synthetic-original"), ("Protection ABA", "synthetic-protection"),
        ("Unchanged owned", "synthetic-remove"),
    ]), "").unwrap();
    session.update_custom_field(&created.uuid, "Value ABA", "synthetic-user-change", false).unwrap();
    session.update_custom_field(&created.uuid, "Value ABA", "synthetic-original", false).unwrap();
    session.update_custom_field(&created.uuid, "Protection ABA", "synthetic-protection", true).unwrap();
    session.update_custom_field(&created.uuid, "Protection ABA", "synthetic-protection", false).unwrap();
    session.update_login(&rpc_owned_login(&[]), &created.uuid, 4).unwrap();
    rpc_owned_reopen(&mut session, &path);
    let entry = session.require_db().unwrap().entry(parse_entry_id(&created.uuid).unwrap()).unwrap();
    assert_eq!(entry.get("Value ABA"), Some("synthetic-original"));
    assert_eq!(entry.get("Protection ABA"), Some("synthetic-protection"));
    assert!(!entry.fields["Protection ABA"].is_protected());
    assert!(entry.get("Unchanged owned").is_none());
    assert!(entry.get(FIELD_RPC_OWNED_FIELDS).is_none());
}

#[test]
fn rpc_owned_fields_full_editor_preserves_noop_and_retires_only_changed_field_claims() {
    let dir = TempDir::new().unwrap();
    let (mut session, path) = create_session(&dir);
    let created = session.add_login(&rpc_owned_login(&[
        ("Editor changed", "synthetic-original"), ("Editor unchanged", "synthetic-remove"),
    ]), "").unwrap();
    let id = parse_entry_id(&created.uuid).unwrap();
    let input: EntryInput = serde_json::from_value(serde_json::json!({
        "groupUuid":"root", "title":"Synthetic RPC", "username":"synthetic-user",
        "password":"synthetic-password", "url":"https://synthetic.example", "notes":"", "tags":"",
        "customFields":[
            {"name":"Editor changed","value":"synthetic-original","protected":false},
            {"name":"Editor unchanged","value":"synthetic-remove","protected":false}
        ]
    })).unwrap();
    let mut request = EntrySaveRequest {
        target: super::entry_save::EntrySaveTarget::Edit { uuid: created.uuid.clone() },
        input, auto_type: None, flags: None, website_rules: None, linked_fields: None,
    };
    let marker = session.require_db().unwrap().entry(id).unwrap().get(FIELD_RPC_OWNED_FIELDS).unwrap().to_owned();
    // Normalize standard editor fields once; unchanged custom values keep their claims.
    session.save_entry(&request).unwrap();
    assert_eq!(session.require_db().unwrap().entry(id).unwrap().get(FIELD_RPC_OWNED_FIELDS), Some(marker.as_str()));
    let before = session.require_db().unwrap().clone();
    let revision = session.revision;
    session.save_entry(&request).unwrap();
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(session.revision, revision);
    request.input.custom_fields[0].value = "synthetic-editor-change".into();
    session.save_entry(&request).unwrap();
    assert_eq!(session.revision, revision + 1);
    request.input.custom_fields[0].value = "synthetic-original".into();
    session.save_entry(&request).unwrap();
    assert_eq!(session.revision, revision + 2);
    session.update_login(&rpc_owned_login(&[]), &created.uuid, 4).unwrap();
    rpc_owned_reopen(&mut session, &path);
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert_eq!(entry.get("Editor changed"), Some("synthetic-original"));
    assert!(entry.get("Editor unchanged").is_none());
    assert!(entry.get(FIELD_RPC_OWNED_FIELDS).is_none());
}
