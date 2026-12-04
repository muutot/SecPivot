//! Full synthetic editor transactions, including independent movement semantics.
use super::*;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use keepass::db::{
    AutoType, AutoTypeAssociation, CustomDataItem, CustomDataValue, DataTransferObfuscation,
    EntryId, GroupId, Times, Value,
};
use serde_json::json;

include!("entry_batch_options_tests.rs");
include!("custom_icon_batch_tests.rs");
include!("entry_input_custom_icon_tests.rs");
include!("entry_input_icon_fallback_tests.rs");
include!("group_property_batch_tests.rs");
include!("group_autotype_batch_tests.rs");

fn old_time() -> chrono::NaiveDateTime {
    chrono::NaiveDate::from_ymd_opt(2020, 1, 2)
        .unwrap()
        .and_hms_opt(3, 4, 5)
        .unwrap()
}
fn fixture() -> (tempfile::TempDir, VaultSession, EntryId, String) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-full-editor.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    let input:EntryInput=serde_json::from_value(json!({
        "groupUuid":"root","title":"Synthetic","username":"synthetic-user","password":"synthetic-password",
        "url":"https://synthetic.example","notes":"synthetic-note","tags":"one, two","color":"#112233",
        "customFields":[{"name":"Source","value":"synthetic-secret","protected":true}]
    })).unwrap();
    let state = session.add_entry(&input).unwrap();
    let id = helpers::parse_entry_id(&state.root.entries[0].uuid).unwrap();
    let state = session
        .add_group(
            &serde_json::from_value(json!({"parentUuid":"root","name":"Synthetic destination"}))
                .unwrap(),
        )
        .unwrap();
    let destination = state.root.children[0].uuid.clone();
    {
        let mut e = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        e.add_attachment("target.bin", Value::protected(vec![1, 2, 3]));
        e.add_attachment("empty.bin", Value::unprotected(Vec::<u8>::new()));
        e.autotype = Some(AutoType {
            enabled: true,
            default_sequence: Some("{USERNAME}".into()),
            data_transfer_obfuscation: DataTransferObfuscation::UseClipboard,
            associations: vec![AutoTypeAssociation {
                window: "Synthetic original *".into(),
                sequence: "{PASSWORD}{ENTER}".into(),
            }],
        });
        e.override_url = Some("cmd://synthetic/{PASSWORD}".into());
        e.foreground_color = Some("#AABBCC".parse().unwrap());
        e.custom_data.insert(
            "synthetic.binary".into(),
            CustomDataItem {
                value: Some(CustomDataValue::Binary(vec![4, 5])),
                last_modification_time: Some(old_time()),
            },
        );
        e.times.last_modification = Some(old_time());
        e.times.location_changed = Some(old_time());
    }
    session.mark_dirty();
    reopen(&dir, &mut session);
    (dir, session, id, destination)
}
fn reopen(dir: &tempfile::TempDir, session: &mut VaultSession) {
    session.save().unwrap();
    session.close();
    session
        .open(
            &dir.path().join("synthetic-full-editor.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
}
fn input_from(session: &VaultSession, id: EntryId) -> EntryInput {
    let db = session.require_db().unwrap();
    let e = db.entry(id).unwrap();
    EntryInput {
        group_uuid: if e.parent().id() == db.root().id() {
            ROOT_GROUP_UUID.into()
        } else {
            e.parent().id().to_string()
        },
        title: e.get(FIELD_TITLE).unwrap_or_default().into(),
        username: e.get(FIELD_USERNAME).unwrap_or_default().into(),
        password: e.get(FIELD_PASSWORD).unwrap_or_default().into(),
        url: e.get(FIELD_URL).unwrap_or_default().into(),
        notes: e.get(FIELD_NOTES).unwrap_or_default().into(),
        totp: e.get(FIELD_OTP).map(str::to_owned),
        expires: if e.times.expires == Some(true) {
            e.times.expiry.map(serialize::format_iso)
        } else {
            None
        },
        custom_icon: None,
        custom_icon_fallback: None,
        icon: None,
        color: e.background_color.as_ref().map(ToString::to_string),
        tags: Some(e.tags.join(", ")),
        custom_fields: e
            .fields
            .iter()
            .filter(|(name, _)| !RESERVED_FIELDS.contains(&name.as_str()))
            .map(|(name, value)| CustomField {
                name: name.clone(),
                value: value.get().clone(),
                protected: value.is_protected(),
            })
            .collect(),
        attachments: e
            .attachments_named()
            .map(|(name, _)| AttachmentInput {
                name: name.into(),
                data: None,
            })
            .collect(),
    }
}
fn request(id: EntryId, input: EntryInput) -> EntrySaveRequest {
    EntrySaveRequest {
        target: entry_save::EntrySaveTarget::Edit {
            uuid: id.to_string(),
        },
        input,
        auto_type: None,
        flags: None,
        website_rules: None,
        linked_fields: None,
    }
}
fn run(
    session: &mut VaultSession,
    id: EntryId,
    modern: bool,
    request: &EntrySaveRequest,
) -> Result<VaultState, String> {
    if modern {
        let result = session.save_entry(request)?;
        assert_eq!(result.uuid, id.to_string());
        Ok(result.state)
    } else {
        session.update_entry(&id.to_string(), &request.input)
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
#[derive(PartialEq)]
struct LogicalEntry {
    fields: std::collections::BTreeMap<String, (bool, String)>,
    binaries: std::collections::BTreeMap<String, (bool, Vec<u8>)>,
    auto_type: Option<AutoType>,
    tags: Vec<String>,
    custom_data: std::collections::HashMap<String, CustomDataItem>,
    icon: Option<keepass::db::Icon>,
    foreground: Option<keepass::db::Color>,
    background: Option<keepass::db::Color>,
    override_url: Option<String>,
    quality: bool,
    created: Option<chrono::NaiveDateTime>,
    expiry: Option<chrono::NaiveDateTime>,
    expires: Option<bool>,
}
fn logical(session: &VaultSession, id: EntryId) -> LogicalEntry {
    let e = session.require_db().unwrap().entry(id).unwrap();
    logical_ref(&e)
}
fn logical_ref(e: &keepass::db::EntryRef<'_>) -> LogicalEntry {
    let fields: std::collections::BTreeMap<_, _> = e
        .fields
        .iter()
        .map(|(n, v)| (n.clone(), (v.is_protected(), v.get().clone())))
        .collect();
    let binaries: std::collections::BTreeMap<_, _> = e
        .attachments_named()
        .map(|(n, v)| (n.to_owned(), (v.data.is_protected(), v.data.get().clone())))
        .collect();
    LogicalEntry {
        fields,
        binaries,
        auto_type: e.autotype.clone(),
        tags: e.tags.clone(),
        custom_data: e.custom_data.clone(),
        icon: e.icon().cloned(),
        foreground: e.foreground_color.clone(),
        background: e.background_color.clone(),
        override_url: e.override_url.clone(),
        quality: e.quality_check,
        created: e.times.creation,
        expiry: e.times.expiry,
        expires: e.times.expires,
    }
}

#[test]
fn tag_editor_omission_clear_and_delimiters_preserve_history_and_reopen() {
    for modern in [false, true] {
        let (dir, mut session, id, _) = fixture();
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .tags = vec!["two words".into(), "Case".into(), "Case".into()];
        session.mark_dirty();
        reopen(&dir, &mut session);
        let before = session.require_db().unwrap().clone();
        let previous = state(&session);
        let mut input = input_from(&session, id);
        input.tags = None;
        run(&mut session, id, modern, &request(id, input)).unwrap();
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), previous);
        for (raw, expected) in [
            ("", vec![]),
            (
                " two words ;Case,Case\t中， last ",
                vec!["two words", "Case", "Case", "中", "last"],
            ),
        ] {
            let old_tags = session
                .require_db()
                .unwrap()
                .entry(id)
                .unwrap()
                .tags
                .clone();
            let mut non_tag = logical(&session, id);
            non_tag.tags = expected.iter().map(|s| (*s).to_owned()).collect();
            let mut input = input_from(&session, id);
            input.tags = Some(raw.into());
            run(&mut session, id, modern, &request(id, input)).unwrap();
            assert!(logical(&session, id) == non_tag);
            assert_eq!(
                session
                    .require_db()
                    .unwrap()
                    .entry(id)
                    .unwrap()
                    .historical(0)
                    .unwrap()
                    .tags,
                old_tags
            );
            reopen(&dir, &mut session);
            assert_eq!(
                session.require_db().unwrap().entry(id).unwrap().tags,
                expected
            );
            assert_eq!(
                session
                    .require_db()
                    .unwrap()
                    .entry(id)
                    .unwrap()
                    .attachment_by_name("target.bin")
                    .unwrap()
                    .get()
                    .as_slice(),
                &[1, 2, 3]
            );
        }
    }
}

#[test]
fn tag_native_add_batch_import_and_partial_edit_use_the_same_delimiters() {
    let (dir, mut session, source, _) = fixture();
    let mut input = input_from(&session, source);
    input.title = "Synthetic tag creation".into();
    input.tags = Some(" two words ;Case,Case\t中， last ".into());
    let expected = vec!["two words", "Case", "Case", "中", "last"];
    session.add_entry(&input).unwrap();
    session
        .add_entries(&[input.clone(), input.clone()])
        .unwrap();
    let imported = ImportEntryInput {
        input,
        quality_check: Some(false),
        favorite: Some(true),
    };
    session.import_entries(&[imported]).unwrap();
    let ids: Vec<_> = session
        .require_db()
        .unwrap()
        .root()
        .entries()
        .map(|entry| entry.id())
        .filter(|id| *id != source)
        .collect();
    assert_eq!(ids.len(), 4);
    for id in &ids {
        assert_eq!(
            session.require_db().unwrap().entry(*id).unwrap().tags,
            expected
        );
    }
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    let uuids: Vec<_> = ids.iter().map(ToString::to_string).collect();
    session
        .update_entries(&uuids, &serde_json::from_value(json!({})).unwrap())
        .unwrap();
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), previous);
    session
        .update_entries(&uuids, &serde_json::from_value(json!({"tags":""})).unwrap())
        .unwrap();
    for id in &ids {
        let db = session.require_db().unwrap();
        let entry = db.entry(*id).unwrap();
        assert!(entry.tags.is_empty());
        assert_eq!(entry.historical(0).unwrap().tags, expected);
    }
    session
        .update_group_meta(
            ROOT_GROUP_UUID,
            None,
            Some(" two words ;Case,Case\t中， last ".into()),
            None,
        )
        .unwrap();
    assert_eq!(session.require_db().unwrap().root().tags, expected);
    session
        .update_group_meta(ROOT_GROUP_UUID, None, None, None)
        .unwrap();
    assert_eq!(session.require_db().unwrap().root().tags, expected);
    reopen(&dir, &mut session);
    assert_eq!(session.require_db().unwrap().root().tags, expected);
    for id in &ids {
        assert!(session
            .require_db()
            .unwrap()
            .entry(*id)
            .unwrap()
            .tags
            .is_empty());
    }
    session
        .update_group_meta(ROOT_GROUP_UUID, None, Some("".into()), None)
        .unwrap();
    reopen(&dir, &mut session);
    assert!(session.require_db().unwrap().root().tags.is_empty());
}

#[test]
fn tag_entry_candidate_snapshot_failure_restores_full_database_and_session() {
    for modern in [false, true] {
        let (_dir, mut session, id, _) = fixture();
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let previous = state(&session);
        let mut input = input_from(&session, id);
        input.tags = Some("changed;tags\tnew".into());
        let path = session.path.take();
        assert!(run(&mut session, id, modern, &request(id, input)).is_err());
        session.path = path;
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), previous);
    }
}

#[test]
fn full_editor_history_normalized_noops_keep_clean_dirty_cache_times_and_selections() {
    let mut results = Vec::new();
    for modern in [false, true] {
        for dirty in [false, true] {
            let (dir, mut session, id, _) = fixture();
            session
                .update_custom_field(&id.to_string(), "Source", "synthetic-new", true)
                .unwrap();
            session
                .update_custom_field(&id.to_string(), "Source", "synthetic-secret", true)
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
            let mut input = input_from(&session, id);
            input.tags = Some(" one , two ".into());
            input
                .attachments
                .iter_mut()
                .find(|a| a.name == "target.bin")
                .unwrap()
                .data = Some(" AQID \r\n".into());
            let request = request(id, input);
            for _ in 0..2 {
                let result = run(&mut session, id, modern, &request).unwrap();
                results.push((
                    modern,
                    dirty,
                    result.dirty == dirty,
                    state(&session) == previous,
                    session.require_db().unwrap() == &original,
                    session
                        .get_history_entry_properties(
                            &id.to_string(),
                            selected.index,
                            &selected.selection_token,
                        )
                        .is_ok(),
                ));
            }
        }
    }
    assert!(
        results.iter().all(|r| r.2 && r.3 && r.4 && r.5),
        "inert full editor results (modern,dirty,clean,publication,native,selection): {results:?}"
    );
}

#[test]
fn full_editor_history_content_change_records_complete_prior_values_and_restores_undo() {
    for modern in [false, true] {
        let (dir, mut session, id, _) = fixture();
        let original = session.require_db().unwrap().clone();
        let before = logical(&session, id);
        let mut input = input_from(&session, id);
        input.title = "Synthetic changed".into();
        input.username = "synthetic-new-user".into();
        input.password = "synthetic-new-password".into();
        input.url = "https://new.synthetic.example".into();
        input.notes = "synthetic-new-note".into();
        input.expires = Some("2030-01-02T03:04:05Z".into());
        input.icon = Some(Some(7));
        input.color = Some("#445566".into());
        input.tags = Some("three".into());
        input
            .custom_fields
            .iter_mut()
            .find(|f| f.name == "Source")
            .unwrap()
            .value = "synthetic-new-secret".into();
        input
            .attachments
            .iter_mut()
            .find(|a| a.name == "target.bin")
            .unwrap()
            .data = Some(BASE64.encode([9, 8, 7]));
        let mut request = request(id, input);
        if modern {
            request.auto_type=Some(serde_json::from_value(json!({"enabled":false,"defaultSequence":" {PASSWORD} ","associations":[{"window":" Synthetic changed * ","sequence":"{ENTER}"}]})).unwrap());
            request.flags=Some(serde_json::from_value(json!({"overrideUrl":"https://new.synthetic.example","qualityCheck":false,"foregroundColor":"#778899"})).unwrap());
        }
        let revision = session.revision;
        let result = run(&mut session, id, modern, &request).unwrap();
        assert_eq!(result.revision, revision + 1);
        assert!(result.dirty);
        let e = session.require_db().unwrap().entry(id).unwrap();
        let old = e.historical(0).unwrap();
        assert_eq!(e.history.as_ref().unwrap().get_entries().len(), 1);
        assert!(old.content_eq(&original.entry(id).unwrap()));
        assert_eq!(old.times, original.entry(id).unwrap().times);
        assert!(e.custom_data == original.entry(id).unwrap().custom_data);
        assert_eq!(
            e.autotype.as_ref().unwrap().data_transfer_obfuscation,
            DataTransferObfuscation::UseClipboard
        );
        assert_eq!(e.autotype.as_ref().unwrap().enabled, !modern);
        assert_eq!(e.fields[FIELD_PASSWORD].get(), "synthetic-new-password");
        assert!(!serde_json::to_string(&result)
            .unwrap()
            .contains("synthetic-new-password"));
        let after = logical(&session, id);
        reopen(&dir, &mut session);
        assert!(logical(&session, id) == after);
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        session
            .restore_entry_version(&id.to_string(), selected.index, &selected.selection_token)
            .unwrap();
        assert!(logical(&session, id) == before);
        let undo = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        session
            .restore_entry_version(&id.to_string(), undo.index, &undo.selection_token)
            .unwrap();
        assert!(logical(&session, id) == after);
    }
}

#[test]
fn full_editor_history_pure_moves_keep_history_and_content_times_combined_moves_back_up_origin() {
    for modern in [false, true] {
        for content in [false, true] {
            let (dir, mut session, id, destination) = fixture();
            if !content {
                let mut e = session.require_db_mut().unwrap().entry_mut(id).unwrap();
                e.history = None;
                e.times.last_access = None;
                e.times.usage_count = None;
            }
            let before = session.require_db().unwrap().clone();
            let previous = logical(&session, id);
            let mut input = input_from(&session, id);
            input.group_uuid = destination.clone();
            if content {
                input.title = "Synthetic moved content".into();
            }
            let request = request(id, input);
            let revision = session.revision;
            let result = run(&mut session, id, modern, &request).unwrap();
            assert_eq!(result.revision, revision + 1);
            assert!(result.dirty);
            let e = session.require_db().unwrap().entry(id).unwrap();
            assert_eq!(e.parent().id().to_string(), destination);
            assert_ne!(
                e.times.location_changed,
                before.entry(id).unwrap().times.location_changed
            );
            assert_eq!(
                e.previous_parent().unwrap().id(),
                before.entry(id).unwrap().parent().id()
            );
            if content {
                let old = e.historical(0).unwrap();
                assert!(old.content_eq(&before.entry(id).unwrap()));
                assert_eq!(
                    old.times,
                    before.entry(id).unwrap().times,
                    "combined move backed up post-move timestamps"
                );
                assert_eq!(old.parent().id(), before.entry(id).unwrap().parent().id());
            } else {
                assert!(e.history.is_none(), "pure move added or normalized history");
                assert_eq!(
                    e.times.last_modification,
                    before.entry(id).unwrap().times.last_modification
                );
                assert_eq!(
                    e.times.last_access,
                    before.entry(id).unwrap().times.last_access
                );
                assert_eq!(e.times.usage_count, None);
                assert!(logical(&session, id) == previous);
                assert_eq!(
                    session.require_db().unwrap().num_attachments(),
                    before.num_attachments()
                );
            }
            let revision = session.revision;
            run(&mut session, id, modern, &request).unwrap();
            assert_eq!(session.revision, revision);
            reopen(&dir, &mut session);
            assert_eq!(
                session
                    .require_db()
                    .unwrap()
                    .entry(id)
                    .unwrap()
                    .parent()
                    .id()
                    .to_string(),
                destination
            );
            assert_eq!(
                session.get_entry_history(&id.to_string()).unwrap().len(),
                usize::from(content)
            );
            if content {
                let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
                let location = session
                    .require_db()
                    .unwrap()
                    .entry(id)
                    .unwrap()
                    .times
                    .location_changed;
                session
                    .restore_entry_version(
                        &id.to_string(),
                        selected.index,
                        &selected.selection_token,
                    )
                    .unwrap();
                let restored = session.require_db().unwrap().entry(id).unwrap();
                assert_eq!(restored.parent().id().to_string(), destination);
                assert_eq!(restored.times.location_changed, location);
                assert!(logical(&session, id) == previous);
            }
        }
    }
}

#[test]
fn full_editor_history_raw_expiry_protection_and_editor_only_properties_count_once() {
    for (modern, mode) in [
        (false, "expiry"),
        (true, "expiry"),
        (false, "protection"),
        (true, "protection"),
        (false, "binary"),
        (true, "binary"),
        (true, "autotype"),
        (true, "override"),
        (true, "foreground"),
        (true, "quality"),
        (true, "rules"),
        (true, "links"),
    ] {
        let (_dir, mut session, id, _) = fixture();
        if mode == "expiry" {
            let mut e = session.require_db_mut().unwrap().entry_mut(id).unwrap();
            e.times.expiry = Some(old_time());
            e.times.expires = None;
        }
        if mode == "protection" {
            session
                .require_db_mut()
                .unwrap()
                .entry_mut(id)
                .unwrap()
                .set(FIELD_USERNAME, Value::protected("synthetic-user"));
        }
        let before = session.require_db().unwrap().clone();
        let mut input = input_from(&session, id);
        if mode == "binary" {
            input
                .attachments
                .iter_mut()
                .find(|a| a.name == "empty.bin")
                .unwrap()
                .data = Some(String::new());
        }
        if mode == "links" {
            input.custom_fields.push(CustomField {
                name: "Alias".into(),
                value: "synthetic-secret".into(),
                protected: true,
            });
        }
        let mut request = request(id, input);
        match mode {
            "autotype"=>request.auto_type=Some(serde_json::from_value(json!({"enabled":false,"defaultSequence":"{PASSWORD}","associations":[]})).unwrap()),
            "override"=>request.flags=Some(serde_json::from_value(json!({"overrideUrl":"https://changed.synthetic.example"})).unwrap()),
            "foreground"=>request.flags=Some(serde_json::from_value(json!({"foregroundColor":"#445566"})).unwrap()),
            "quality"=>request.flags=Some(serde_json::from_value(json!({"qualityCheck":false})).unwrap()),
            "rules"=>{request.flags=Some(serde_json::from_value(json!({"overrideUrl":""})).unwrap());request.website_rules=Some(serde_json::from_value(json!({"mode":"set","rules":{"version":1,"rules":[{"url":"https://synthetic.example","mode":"exact"}]}})).unwrap());},
            "links"=>request.linked_fields=Some(serde_json::from_value(json!({"mode":"set","fields":{"version":1,"links":[{"name":"Alias","target":{"kind":"field","name":"Source"}}]}})).unwrap()),
            _=>{}
        }
        let revision = session.revision;
        run(&mut session, id, modern, &request).unwrap();
        assert_eq!(
            session.revision,
            revision + 1,
            "effective property omitted: {mode}"
        );
        let e = session.require_db().unwrap().entry(id).unwrap();
        assert!(e
            .historical(0)
            .unwrap()
            .content_eq(&before.entry(id).unwrap()));
        assert_eq!(
            e.historical(0).unwrap().times,
            before.entry(id).unwrap().times
        );
        let revision = session.revision;
        run(&mut session, id, modern, &request).unwrap();
        assert_eq!(
            session.revision, revision,
            "repeated property created another version: {mode}"
        );
    }
}

#[test]
fn full_editor_history_failed_create_edit_move_publications_keep_pending_reload_retryable() {
    let mut results = Vec::new();
    for route in ["legacy-edit", "modern-edit", "modern-create"] {
        let (dir, mut session, id, destination) = fixture();
        let mut external = VaultSession::default();
        external
            .open(
                &dir.path().join("synthetic-full-editor.kdbx"),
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
            file_reload::reload_file(session.prepare_file_reload(&ticket, changed).unwrap())
                .unwrap();
        let token = session
            .stage_file_reload(ticket, loaded)
            .unwrap()
            .token
            .unwrap();
        session.snapshot().unwrap();
        let original = session.require_db().unwrap().clone();
        let previous = state(&session);
        let mut input = input_from(&session, id);
        input.group_uuid = destination;
        input.title = "Synthetic refused".into();
        input
            .attachments
            .iter_mut()
            .find(|a| a.name == "target.bin")
            .unwrap()
            .data = Some(BASE64.encode([9, 8, 7]));
        let mut request = request(id, input);
        if route == "modern-create" {
            request.target = entry_save::EntrySaveTarget::Create {};
        }
        let path = session.path.take();
        let refused = if route == "legacy-edit" {
            session
                .update_entry(&id.to_string(), &request.input)
                .is_err()
        } else {
            session.save_entry(&request).is_err()
        };
        session.path = path;
        let unchanged = session.require_db().unwrap() == &original;
        let publication = state(&session) == previous;
        let offer = session.pending_file_reload.is_some();
        let retry = if offer {
            session
                .apply_file_reload(&token)
                .map(|r| r.state.unwrap().database_name.as_deref() == Some("Synthetic external"))
                .unwrap_or(false)
        } else {
            false
        };
        results.push((route, refused, unchanged, publication, offer, retry));
    }
    assert!(
        results.iter().all(|r| r.1 && r.2 && r.3 && r.4 && r.5),
        "full transaction refusal (route,error,native,publication,reload,retry): {results:?}"
    );
}

#[test]
fn full_editor_history_validation_closed_targets_and_save_degradation_preserve_policy() {
    for modern in [false, true] {
        let (_dir, mut session, id, _) = fixture();
        session.snapshot().unwrap();
        let original = session.require_db().unwrap().clone();
        let previous = state(&session);
        let mut input = input_from(&session, id);
        input.title = "Synthetic refused".into();
        input.group_uuid = "missing".into();
        assert!(run(&mut session, id, modern, &request(id, input)).is_err());
        let mut input = input_from(&session, id);
        input.title = "Synthetic refused".into();
        input.attachments.push(AttachmentInput {
            name: "bad.bin".into(),
            data: Some("!!!".into()),
        });
        assert!(run(&mut session, id, modern, &request(id, input)).is_err());
        let input = input_from(&session, id);
        let missing = EntryId::from_uuid(uuid::Uuid::nil());
        assert!(run(&mut session, missing, modern, &request(missing, input)).is_err());
        assert!(session.require_db().unwrap() == &original);
        assert_eq!(state(&session), previous);
        session.save_failures = 3;
        let mut input = input_from(&session, id);
        input.title = "Synthetic memory edit".into();
        let request = request(id, input);
        let result = run(&mut session, id, modern, &request).unwrap();
        assert!(result.dirty && result.read_only);
        assert!(session.save().is_err());
        session.close();
        assert!(run(&mut session, id, modern, &request).is_err());
        assert!(session.state().unwrap().is_none());
    }
}

#[test]
fn full_editor_history_count_byte_retention_reopen_and_binary_ownership_remain_complete() {
    for modern in [false, true] {
        for (count, bytes, expected) in
            [(0, -1, 0), (1, -1, 1), (10, 0, 0), (10, 1, 0), (-1, -1, 3)]
        {
            let (dir, mut session, id, _) = fixture();
            session.require_db_mut().unwrap().meta.history_max_items = Some(count);
            session.require_db_mut().unwrap().meta.history_max_size = Some(bytes);
            for version in 6..9 {
                let mut input = input_from(&session, id);
                input.title = format!("Synthetic-{version}");
                input
                    .attachments
                    .iter_mut()
                    .find(|a| a.name == "target.bin")
                    .unwrap()
                    .data = Some(BASE64.encode([version, version]));
                let request = request(id, input);
                run(&mut session, id, modern, &request).unwrap();
                let revision = session.revision;
                run(&mut session, id, modern, &request).unwrap();
                assert_eq!(session.revision, revision);
            }
            assert_eq!(
                session.get_entry_history(&id.to_string()).unwrap().len(),
                expected
            );
            assert_eq!(
                session.require_db().unwrap().num_attachments(),
                2 + expected
            );
            reopen(&dir, &mut session);
            assert_eq!(
                session.get_entry_history(&id.to_string()).unwrap().len(),
                expected
            );
            assert_eq!(
                session.require_db().unwrap().num_attachments(),
                2 + expected
            );
            assert_eq!(
                session
                    .attachment_data(&id.to_string(), "target.bin")
                    .unwrap(),
                [8, 8]
            );
            assert!(
                session.require_db().unwrap().entry(id).unwrap().fields["Source"].is_protected()
            );
        }
    }
}

#[test]
fn entry_movement_history_same_group_preserves_clean_dirty_history_and_selection() {
    let mut results = Vec::new();
    for dirty in [false, true] {
        for has_history in [false, true] {
            let (dir, mut session, id, _) = fixture();
            if has_history {
                session
                    .update_custom_field(&id.to_string(), "Source", "synthetic-new", true)
                    .unwrap();
                reopen(&dir, &mut session);
            } else {
                session
                    .require_db_mut()
                    .unwrap()
                    .entry_mut(id)
                    .unwrap()
                    .history = None;
            }
            if dirty {
                session.mark_dirty();
            }
            session.snapshot().unwrap();
            let selected =
                has_history.then(|| session.get_entry_history(&id.to_string()).unwrap()[0].clone());
            let original = session.require_db().unwrap().clone();
            let previous = state(&session);
            for _ in 0..2 {
                let reply = session.move_entry(&id.to_string(), "root").unwrap();
                let valid = selected
                    .as_ref()
                    .map(|s| {
                        session
                            .get_history_entry_properties(
                                &id.to_string(),
                                s.index,
                                &s.selection_token,
                            )
                            .is_ok()
                    })
                    .unwrap_or(true);
                results.push((
                    dirty,
                    has_history,
                    reply.dirty == dirty,
                    session.require_db().unwrap() == &original,
                    state(&session) == previous,
                    valid,
                ));
            }
        }
    }
    assert!(
        results.iter().all(|r| r.2 && r.3 && r.4 && r.5),
        "same-group move (dirty,history,dirty-preserved,native,publication,selection): {results:?}"
    );
}

#[test]
fn entry_movement_history_real_moves_preserve_complete_content_history_and_binary_ids() {
    for has_history in [false, true] {
        let (dir, mut session, id, destination) = fixture();
        if has_history {
            session
                .update_custom_field(&id.to_string(), "Source", "synthetic-new", true)
                .unwrap();
            reopen(&dir, &mut session);
        } else {
            session
                .require_db_mut()
                .unwrap()
                .entry_mut(id)
                .unwrap()
                .history = None;
        }
        let before = session.require_db().unwrap().clone();
        let original = before.entry(id).unwrap();
        let content = logical(&session, id);
        for target in [&destination, &ROOT_GROUP_UUID.to_owned()] {
            let revision = session.revision;
            let parent = session
                .require_db()
                .unwrap()
                .entry(id)
                .unwrap()
                .parent()
                .id();
            let reply = session.move_entry(&id.to_string(), target).unwrap();
            assert!(reply.dirty);
            assert_eq!(reply.revision, revision + 1);
            let entry = session.require_db().unwrap().entry(id).unwrap();
            assert_eq!(entry.previous_parent().unwrap().id(), parent);
            assert_eq!(
                entry.parent().id(),
                helpers::resolve_group_id(session.require_db().unwrap(), target).unwrap()
            );
            assert_eq!(entry.history, original.history);
            let ids = |e: &keepass::db::EntryRef<'_>| {
                e.attachments_named()
                    .map(|(name, attachment)| (name.to_owned(), attachment.id()))
                    .collect::<std::collections::BTreeMap<_, _>>()
            };
            assert_eq!(ids(&entry), ids(&original));
            assert_eq!(
                session.require_db().unwrap().num_attachments(),
                before.num_attachments()
            );
            let mut expected = original.times.clone();
            expected.location_changed = entry.times.location_changed;
            assert_eq!(entry.times, expected);
            assert_ne!(
                entry.times.location_changed,
                original.times.location_changed
            );
            assert!(logical(&session, id) == content);
        }
        reopen(&dir, &mut session);
        assert!(logical(&session, id) == content);
        assert_eq!(
            session.get_entry_history(&id.to_string()).unwrap().len(),
            usize::from(has_history)
        );
    }
}

#[test]
fn entry_movement_history_invalid_closed_targets_and_save_degradation_preserve_policy() {
    let (_dir, mut session, id, destination) = fixture();
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    for (entry, target) in [
        ("invalid", destination.as_str()),
        ("00000000-0000-0000-0000-000000000000", destination.as_str()),
        (id.to_string().as_str(), "missing"),
    ] {
        assert!(session.move_entry(entry, target).is_err());
        assert!(session.require_db().unwrap() == &before);
        assert_eq!(state(&session), previous);
    }
    session.save_failures = 3;
    let result = session.move_entry(&id.to_string(), &destination).unwrap();
    assert!(result.dirty && result.read_only);
    assert!(session.save().is_err());
    session.close();
    assert!(session.move_entry(&id.to_string(), &destination).is_err());
    assert!(session.state().unwrap().is_none());
}

#[test]
fn entry_movement_history_refused_publication_and_noop_keep_external_reload_retryable() {
    for same_group in [false, true] {
        let (dir, mut session, id, destination) = fixture();
        let mut external = VaultSession::default();
        external
            .open(
                &dir.path().join("synthetic-full-editor.kdbx"),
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
            file_reload::reload_file(session.prepare_file_reload(&ticket, changed).unwrap())
                .unwrap();
        let token = session
            .stage_file_reload(ticket, loaded)
            .unwrap()
            .token
            .unwrap();
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let previous = state(&session);
        if same_group {
            session.move_entry(&id.to_string(), "root").unwrap();
        } else {
            let path = session.path.take();
            let refused = session.move_entry(&id.to_string(), &destination).is_err();
            session.path = path;
            assert!(refused);
        }
        assert!(
            session.require_db().unwrap() == &before,
            "move changed native state on no-op/refusal"
        );
        assert_eq!(state(&session), previous);
        assert!(session.pending_file_reload.is_some());
        let applied = session.apply_file_reload(&token).unwrap().state.unwrap();
        assert_eq!(applied.database_name.as_deref(), Some("Synthetic external"));
    }
}

fn history_mutation_fixture() -> (tempfile::TempDir, VaultSession, EntryId, String) {
    let (dir, mut session, id, destination) = fixture();
    for version in [6, 7] {
        let mut input = input_from(&session, id);
        input.title = format!("Synthetic history-{version}");
        input.password = format!("synthetic-password-{version}");
        input
            .attachments
            .iter_mut()
            .find(|a| a.name == "target.bin")
            .unwrap()
            .data = Some(BASE64.encode([version, version, version]));
        session.save_entry(&request(id, input)).unwrap();
    }
    session.move_entry(&id.to_string(), &destination).unwrap();
    reopen(&dir, &mut session);
    (dir, session, id, destination)
}

#[test]
fn history_mutation_publication_refusal_keeps_native_state_selection_and_reload_retry() {
    let mut results = Vec::new();
    for restore in [false, true] {
        let (dir, mut session, id, _) = history_mutation_fixture();
        let selected = session.get_entry_history(&id.to_string()).unwrap()[1].clone();
        let mut external = VaultSession::default();
        external
            .open(
                &dir.path().join("synthetic-full-editor.kdbx"),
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
            file_reload::reload_file(session.prepare_file_reload(&ticket, changed).unwrap())
                .unwrap();
        let token = session
            .stage_file_reload(ticket, loaded)
            .unwrap()
            .token
            .unwrap();
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let publication = state(&session);
        let path = session.path.take();
        let refused = if restore {
            session
                .restore_entry_version(&id.to_string(), selected.index, &selected.selection_token)
                .is_err()
        } else {
            session
                .delete_entry_history(&id.to_string(), selected.index, &selected.selection_token)
                .is_err()
        };
        session.path = path;
        let native = session.require_db().unwrap() == &before;
        let state_kept = state(&session) == publication;
        let selection = session
            .get_history_entry_properties(
                &id.to_string(),
                selected.index,
                &selected.selection_token,
            )
            .is_ok();
        let pending = session.pending_file_reload.is_some();
        let retry = pending
            && session
                .apply_file_reload(&token)
                .map(|r| r.state.unwrap().database_name.as_deref() == Some("Synthetic external"))
                .unwrap_or(false);
        results.push((
            restore, refused, native, state_kept, selection, pending, retry,
        ));
    }
    assert!(
        results
            .iter()
            .all(|r| r.1 && r.2 && r.3 && r.4 && r.5 && r.6),
        "history refusal (restore,error,native,publication,selection,reload,retry): {results:?}"
    );
}

#[test]
fn history_mutation_restore_preserves_complete_prior_data_location_and_undo_after_reopen() {
    let (dir, mut session, id, destination) = history_mutation_fixture();
    let before = session.require_db().unwrap().clone();
    let current = logical(&session, id);
    let selected = session.get_entry_history(&id.to_string()).unwrap()[1].clone();
    let before_entry = before.entry(id).unwrap();
    let historical = before_entry.historical(selected.index).unwrap();
    let revision = session.revision;
    let reply = session
        .restore_entry_version(&id.to_string(), selected.index, &selected.selection_token)
        .unwrap();
    assert!(reply.dirty);
    assert_eq!(reply.revision, revision + 1);
    assert!(!serde_json::to_string(&reply)
        .unwrap()
        .contains("synthetic-password"));
    let entry = session.require_db().unwrap().entry(id).unwrap();
    assert_eq!(entry.parent().id().to_string(), destination);
    assert_eq!(
        entry.previous_parent().map(|g| g.id()),
        before.entry(id).unwrap().previous_parent().map(|g| g.id())
    );
    assert_eq!(
        entry.times.location_changed,
        before.entry(id).unwrap().times.location_changed
    );
    assert!(logical(&session, id) == logical_ref(&historical));
    assert!(entry
        .historical(0)
        .unwrap()
        .content_eq(&before.entry(id).unwrap()));
    assert_eq!(
        entry.historical(0).unwrap().times,
        before.entry(id).unwrap().times
    );
    assert_eq!(entry.times.creation, historical.times.creation);
    assert_eq!(entry.times.expiry, historical.times.expiry);
    assert_eq!(entry.times.expires, historical.times.expires);
    assert_eq!(
        entry.times.usage_count,
        historical.times.usage_count.map(|n| n.saturating_add(1))
    );
    assert_eq!(entry.times.last_access, entry.times.last_modification);
    assert!(entry.fields["Source"].is_protected());
    assert_eq!(entry.autotype, historical.autotype);
    assert_eq!(entry.custom_data, historical.custom_data);
    assert_eq!(
        session
            .attachment_data(&id.to_string(), "target.bin")
            .unwrap(),
        [1, 2, 3]
    );
    let restored = logical(&session, id);
    reopen(&dir, &mut session);
    assert!(logical(&session, id) == restored);
    let undo = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
    session
        .restore_entry_version(&id.to_string(), undo.index, &undo.selection_token)
        .unwrap();
    assert!(logical(&session, id) == current);
    assert!(session
        .get_history_entry_properties(&id.to_string(), selected.index, &selected.selection_token)
        .is_err());
}

#[test]
fn history_mutation_restore_equal_content_remains_explicit_and_enforces_limits() {
    for (count, bytes, expected) in [(0, -1, 0), (1, -1, 1), (10, 0, 0), (10, 1, 0), (-1, -1, 4)] {
        let (_dir, mut session, id, _) = history_mutation_fixture();
        // Restore the identical content from an explicit synthetic backup.
        {
            let mut e = session.require_db_mut().unwrap().entry_mut(id).unwrap();
            drop(e.track_changes());
        }
        session.mark_dirty();
        session.snapshot().unwrap();
        let current = logical(&session, id);
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        session.require_db_mut().unwrap().meta.history_max_items = Some(count);
        session.require_db_mut().unwrap().meta.history_max_size = Some(bytes);
        let revision = session.revision;
        session
            .restore_entry_version(&id.to_string(), selected.index, &selected.selection_token)
            .unwrap();
        assert_eq!(session.revision, revision + 1);
        assert!(logical(&session, id) == current);
        assert_eq!(
            session.get_entry_history(&id.to_string()).unwrap().len(),
            expected
        );
    }
}

#[test]
fn history_mutation_delete_keeps_current_and_remaining_order_and_reclaims_binary_ownership() {
    for index in [0, 1] {
        let (dir, mut session, id, _) = history_mutation_fixture();
        let before = session.require_db().unwrap().clone();
        let content = logical(&session, id);
        let selected = session.get_entry_history(&id.to_string()).unwrap()[index].clone();
        let other = before
            .entry(id)
            .unwrap()
            .historical(1 - index)
            .unwrap()
            .clone();
        let revision = session.revision;
        let reply = session
            .delete_entry_history(&id.to_string(), selected.index, &selected.selection_token)
            .unwrap();
        assert!(reply.dirty);
        assert_eq!(reply.revision, revision + 1);
        assert!(logical(&session, id) == content);
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.times, before.entry(id).unwrap().times);
        assert_eq!(entry.parent().id(), before.entry(id).unwrap().parent().id());
        assert_eq!(entry.history.as_ref().unwrap().get_entries().len(), 1);
        assert!(entry.historical(0).unwrap().content_eq(&other));
        assert_eq!(session.require_db().unwrap().num_attachments(), 3);
        assert!(session
            .get_history_entry_properties(
                &id.to_string(),
                selected.index,
                &selected.selection_token
            )
            .is_err());
        reopen(&dir, &mut session);
        assert!(logical(&session, id) == content);
        assert_eq!(session.require_db().unwrap().num_attachments(), 3);
        let remaining = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        session
            .delete_entry_history(&id.to_string(), remaining.index, &remaining.selection_token)
            .unwrap();
        assert_eq!(session.require_db().unwrap().num_attachments(), 2);
        assert!(session
            .get_entry_history(&id.to_string())
            .unwrap()
            .is_empty());
    }
}

#[test]
fn history_mutation_validation_and_closed_target_refuse_without_changes() {
    for restore in [false, true] {
        let (_dir, mut session, id, _) = history_mutation_fixture();
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let publication = state(&session);
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        for (entry, index, token) in [
            (id, 0, "stale".to_owned()),
            (id, 99, session.history_selection_token(id, 99)),
            (
                EntryId::from_uuid(uuid::Uuid::nil()),
                0,
                session.history_selection_token(EntryId::from_uuid(uuid::Uuid::nil()), 0),
            ),
        ] {
            let result = if restore {
                session.restore_entry_version(&entry.to_string(), index, &token)
            } else {
                session.delete_entry_history(&entry.to_string(), index, &token)
            };
            assert!(result.is_err());
            assert!(session.require_db().unwrap() == &before);
            assert_eq!(state(&session), publication);
        }
        session.close();
        let result = if restore {
            session.restore_entry_version(
                &id.to_string(),
                selected.index,
                &selected.selection_token,
            )
        } else {
            session.delete_entry_history(&id.to_string(), selected.index, &selected.selection_token)
        };
        assert!(result.is_err());
        assert!(session.state().unwrap().is_none());
    }
}

#[test]
fn history_mutation_save_degradation_keeps_existing_memory_edit_policy() {
    for restore in [false, true] {
        let (_dir, mut session, id, _) = history_mutation_fixture();
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        session.save_failures = 3;
        let reply = if restore {
            session.restore_entry_version(
                &id.to_string(),
                selected.index,
                &selected.selection_token,
            )
        } else {
            session.delete_entry_history(&id.to_string(), selected.index, &selected.selection_token)
        }
        .unwrap();
        assert!(reply.dirty && reply.read_only);
        assert!(session.save().is_err());
    }
}

#[test]
fn history_purge_empty_requests_keep_clean_dirty_and_raw_empty_history() {
    let mut results = Vec::new();
    for dirty in [false, true] {
        for absent in [false, true] {
            let (_dir, mut session, id, _) = fixture();
            session
                .require_db_mut()
                .unwrap()
                .entry_mut(id)
                .unwrap()
                .history = if absent {
                None
            } else {
                Some(keepass::db::History::default())
            };
            if dirty {
                session.mark_dirty();
            }
            session.snapshot().unwrap();
            let before = session.require_db().unwrap().clone();
            let publication = state(&session);
            for _ in 0..2 {
                let reply = session.clear_all_history().unwrap();
                results.push((
                    dirty,
                    absent,
                    reply.cleared == 0,
                    reply.state.dirty == dirty,
                    session.require_db().unwrap() == &before,
                    state(&session) == publication,
                ));
            }
        }
    }
    assert!(
        results.iter().all(|r| r.2 && r.3 && r.4 && r.5),
        "empty purge (dirty,absent,count,dirty-preserved,native,publication): {results:?}"
    );
}

#[test]
fn history_purge_mixed_tree_counts_real_removals_and_preserves_current_records() {
    let (dir, mut session, id, _) = history_mutation_fixture();
    let mut input = input_from(&session, id);
    input.group_uuid = "root".into();
    input.title = "Synthetic recycled".into();
    let reply = session.add_entry(&input).unwrap();
    let other = helpers::parse_entry_id(&reply.root.entries[0].uuid).unwrap();
    let mut patch = input_from(&session, other);
    patch.title = "Synthetic recycled changed".into();
    session.update_entry(&other.to_string(), &patch).unwrap();
    session.delete_entry(&other.to_string()).unwrap();
    let empty = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_entry()
        .id();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(empty)
        .unwrap()
        .history = Some(keepass::db::History::default());
    let absent = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_entry()
        .id();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(absent)
        .unwrap()
        .history = None;
    let before = session.require_db().unwrap().clone();
    let entries = [id, other, empty, absent];
    let contents: Vec<_> = entries.iter().map(|id| logical(&session, *id)).collect();
    let revision = session.revision;
    let reply = session.clear_all_history().unwrap();
    assert_eq!(reply.cleared, 2);
    assert_eq!(reply.state.revision, revision + 1);
    assert!(reply.state.dirty);
    for (position, id) in entries.iter().enumerate() {
        assert!(logical(&session, *id) == contents[position]);
        let current = session.require_db().unwrap().entry(*id).unwrap();
        assert_eq!(current.times, before.entry(*id).unwrap().times);
        assert_eq!(
            current.parent().id(),
            before.entry(*id).unwrap().parent().id()
        );
        assert!(session
            .get_entry_history(&id.to_string())
            .unwrap()
            .is_empty());
    }
    assert_eq!(
        session.require_db().unwrap().entry(empty).unwrap().history,
        before.entry(empty).unwrap().history
    );
    assert_eq!(
        session.require_db().unwrap().entry(absent).unwrap().history,
        before.entry(absent).unwrap().history
    );
    assert_eq!(session.require_db().unwrap().num_attachments(), 2);
    let native = session.require_db().unwrap().clone();
    let publication = state(&session);
    assert_eq!(session.clear_all_history().unwrap().cleared, 0);
    assert!(session.require_db().unwrap() == &native);
    assert_eq!(state(&session), publication);
    reopen(&dir, &mut session);
    for (position, id) in entries[..2].iter().enumerate() {
        assert!(logical(&session, *id) == contents[position]);
        assert!(session
            .get_entry_history(&id.to_string())
            .unwrap()
            .is_empty());
    }
    assert_eq!(session.require_db().unwrap().num_attachments(), 2);
}

#[test]
fn history_purge_refusal_and_inert_requests_keep_selection_and_external_reload_retryable() {
    let mut results = Vec::new();
    for effective in [false, true] {
        let (dir, mut session, id, _) = history_mutation_fixture();
        if !effective {
            session
                .require_db_mut()
                .unwrap()
                .entry_mut(id)
                .unwrap()
                .history = None;
        }
        let mut external = VaultSession::default();
        external
            .open(
                &dir.path().join("synthetic-full-editor.kdbx"),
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
            file_reload::reload_file(session.prepare_file_reload(&ticket, changed).unwrap())
                .unwrap();
        let token = session
            .stage_file_reload(ticket, loaded)
            .unwrap()
            .token
            .unwrap();
        session.snapshot().unwrap();
        let selected =
            effective.then(|| session.get_entry_history(&id.to_string()).unwrap()[0].clone());
        let before = session.require_db().unwrap().clone();
        let publication = state(&session);
        let path = if effective { session.path.take() } else { None };
        let result = session.clear_all_history();
        if effective {
            session.path = path;
        }
        let outcome = if effective {
            result.is_err()
        } else {
            result.map(|r| r.cleared == 0).unwrap_or(false)
        };
        let native = session.require_db().unwrap() == &before;
        let published = state(&session) == publication;
        let selection = selected
            .as_ref()
            .map(|s| {
                session
                    .get_history_entry_properties(&id.to_string(), s.index, &s.selection_token)
                    .is_ok()
            })
            .unwrap_or(true);
        let pending = session.pending_file_reload.is_some();
        let retry = pending
            && session
                .apply_file_reload(&token)
                .map(|r| r.state.unwrap().database_name.as_deref() == Some("Synthetic external"))
                .unwrap_or(false);
        results.push((
            effective, outcome, native, published, selection, pending, retry,
        ));
    }
    assert!(
        results
            .iter()
            .all(|r| r.1 && r.2 && r.3 && r.4 && r.5 && r.6),
        "purge (effective,outcome,native,publication,selection,reload,retry): {results:?}"
    );
}

#[test]
fn history_purge_closed_and_save_degraded_sessions_keep_existing_policy() {
    let (_dir, mut session, id, _) = history_mutation_fixture();
    session.save_failures = 3;
    let reply = session.clear_all_history().unwrap();
    assert!(reply.state.dirty && reply.state.read_only);
    assert_eq!(reply.cleared, 1);
    assert!(session
        .get_entry_history(&id.to_string())
        .unwrap()
        .is_empty());
    assert!(session.save().is_err());
    session.close();
    assert!(session.clear_all_history().is_err());
    assert!(session.state().unwrap().is_none());
}

#[test]
fn entry_delete_duplicate_parsed_ids_recycle_once_without_losing_content_or_history() {
    let (dir, mut session, id, destination) = history_mutation_fixture();
    let before = session.require_db().unwrap().clone();
    let mut expected = logical(&session, id);
    expected.fields.insert(
        FIELD_ORIGINAL_GROUP.into(),
        (
            false,
            helpers::parse_group_id(&destination)
                .unwrap()
                .uuid()
                .to_string(),
        ),
    );
    let revision = session.revision;
    let reply = session
        .delete_entries(&[
            id.to_string(),
            id.to_string().to_uppercase(),
            id.to_string(),
        ])
        .unwrap();
    assert_eq!(reply.revision, revision + 1);
    let db = session.require_db().unwrap();
    assert!(
        db.entry(id).is_some(),
        "duplicate delete permanently removed an active entry"
    );
    let entry = db.entry(id).unwrap();
    assert_eq!(entry.parent().id(), helpers::recycle_bin_id(db).unwrap());
    assert_eq!(
        entry.previous_parent().unwrap().id(),
        before.entry(id).unwrap().parent().id()
    );
    assert_eq!(entry.history, before.entry(id).unwrap().history);
    let mut times = before.entry(id).unwrap().times.clone();
    times.location_changed = entry.times.location_changed;
    assert_ne!(entry.times.last_access, Some(old_time()));
    times.last_access = entry.times.last_access;
    times.usage_count = times.usage_count.map(|count| count.saturating_add(1));
    assert_eq!(entry.times, times);
    assert!(!db.deleted_objects.contains_key(&id.uuid()));
    assert_eq!(db.num_attachments(), before.num_attachments());
    assert!(logical(&session, id) == expected);
    reopen(&dir, &mut session);
    assert!(logical(&session, id) == expected);
    assert_eq!(session.get_entry_history(&id.to_string()).unwrap().len(), 2);
}

#[test]
fn entry_delete_duplicate_permanent_targets_succeed_once_and_keep_one_tombstone() {
    let mut results = Vec::new();
    for disabled in [false, true] {
        let (dir, mut session, id, _) = history_mutation_fixture();
        if disabled {
            session.require_db_mut().unwrap().meta.recyclebin_enabled = Some(false);
        } else {
            session.delete_entry(&id.to_string()).unwrap();
        }
        let revision = session.revision;
        let reply = session.delete_entries(&[id.to_string(), id.to_string().to_uppercase()]);
        let success = reply
            .as_ref()
            .map(|r| r.revision == revision + 1 && r.dirty)
            .unwrap_or(false);
        let db = session.require_db().unwrap();
        results.push((
            disabled,
            success,
            db.entry(id).is_none(),
            db.deleted_objects.contains_key(&id.uuid()),
            db.deleted_objects.len() == 1,
            db.num_attachments() == 0,
        ));
        reopen(&dir, &mut session);
        results.push((
            disabled,
            true,
            session.require_db().unwrap().entry(id).is_none(),
            session
                .require_db()
                .unwrap()
                .deleted_objects
                .contains_key(&id.uuid()),
            session.require_db().unwrap().deleted_objects.len() == 1,
            session.require_db().unwrap().num_attachments() == 0,
        ));
    }
    assert!(
        results.iter().all(|r| r.1 && r.2 && r.3 && r.4 && r.5),
        "permanent duplicates (disabled,success,removed,tombstone,unique,binaries): {results:?}"
    );
}

#[test]
fn entry_delete_empty_batches_keep_clean_dirty_database_and_selections_without_a_bin() {
    let mut results = Vec::new();
    for dirty in [false, true] {
        let (_dir, mut session, id, _) = history_mutation_fixture();
        if dirty {
            session.mark_dirty();
        }
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let publication = state(&session);
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        for _ in 0..2 {
            let reply = session.delete_entries(&[]).unwrap();
            let selection = session
                .get_history_entry_properties(
                    &id.to_string(),
                    selected.index,
                    &selected.selection_token,
                )
                .is_ok();
            results.push((
                dirty,
                reply.dirty == dirty,
                session.require_db().unwrap() == &before,
                state(&session) == publication,
                selection,
                helpers::recycle_bin_id(session.require_db().unwrap()).is_none(),
            ));
        }
    }
    assert!(
        results.iter().all(|r| r.1 && r.2 && r.3 && r.4 && r.5),
        "empty deletion (dirty,dirty-kept,native,publication,selection,no-bin): {results:?}"
    );
}

#[test]
fn entry_delete_invalid_single_and_batch_targets_never_materialize_a_bin_or_mutate() {
    let mut results = Vec::new();
    for batch in [false, true] {
        let (_dir, mut session, id, _) = history_mutation_fixture();
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let publication = state(&session);
        for invalid in ["invalid", "00000000-0000-0000-0000-000000000000"] {
            let refused = if batch {
                session
                    .delete_entries(&[id.to_string(), invalid.into()])
                    .is_err()
            } else {
                session.delete_entry(invalid).is_err()
            };
            results.push((
                batch,
                refused,
                session.require_db().unwrap() == &before,
                state(&session) == publication,
            ));
        }
        session.close();
        let refused = if batch {
            session.delete_entries(&[id.to_string()]).is_err()
        } else {
            session.delete_entry(&id.to_string()).is_err()
        };
        results.push((batch, refused, session.state().unwrap().is_none(), true));
    }
    assert!(
        results.iter().all(|r| r.1 && r.2 && r.3),
        "invalid deletion (batch,refused,native,publication): {results:?}"
    );
}

#[test]
fn entry_delete_failed_publication_keeps_all_targets_binaries_selection_and_reload() {
    let mut results = Vec::new();
    for route in [
        "single-recycle",
        "batch-recycle",
        "single-permanent",
        "batch-mixed",
    ] {
        let (dir, mut session, id, _) = history_mutation_fixture();
        let mut ids = vec![id.to_string()];
        if route.starts_with("batch") {
            let mut input = input_from(&session, id);
            input.group_uuid = "root".into();
            input.title = "Synthetic second".into();
            let reply = session.add_entry(&input).unwrap();
            let other = reply.root.entries[0].uuid.clone();
            if route == "batch-mixed" {
                session.delete_entry(&other).unwrap();
            }
            ids.push(other);
        }
        if route == "single-permanent" {
            session.require_db_mut().unwrap().meta.recyclebin_enabled = Some(false);
        }
        reopen(&dir, &mut session);
        let mut external = VaultSession::default();
        external
            .open(
                &dir.path().join("synthetic-full-editor.kdbx"),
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
            file_reload::reload_file(session.prepare_file_reload(&ticket, changed).unwrap())
                .unwrap();
        let token = session
            .stage_file_reload(ticket, loaded)
            .unwrap()
            .token
            .unwrap();
        session.snapshot().unwrap();
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        let before = session.require_db().unwrap().clone();
        let publication = state(&session);
        let path = session.path.take();
        let refused = if route.starts_with("batch") {
            session.delete_entries(&ids).is_err()
        } else {
            session.delete_entry(&ids[0]).is_err()
        };
        session.path = path;
        let native = session.require_db().unwrap() == &before;
        let published = state(&session) == publication;
        let selection = session
            .get_history_entry_properties(
                &id.to_string(),
                selected.index,
                &selected.selection_token,
            )
            .is_ok();
        let pending = session.pending_file_reload.is_some();
        let retry = pending
            && session
                .apply_file_reload(&token)
                .map(|r| r.state.unwrap().database_name.as_deref() == Some("Synthetic external"))
                .unwrap_or(false);
        results.push((route, refused, native, published, selection, pending, retry));
    }
    assert!(
        results
            .iter()
            .all(|r| r.1 && r.2 && r.3 && r.4 && r.5 && r.6),
        "delete refusal (route,error,native,publication,selection,reload,retry): {results:?}"
    );
}

#[test]
fn entry_delete_mixed_recycled_and_active_targets_use_each_initial_identity_once() {
    let (dir, mut session, id, _) = history_mutation_fixture();
    let mut input = input_from(&session, id);
    input.group_uuid = "root".into();
    input.title = "Synthetic recycled".into();
    let reply = session.add_entry(&input).unwrap();
    let recycled = helpers::parse_entry_id(&reply.root.entries[0].uuid).unwrap();
    session.delete_entry(&recycled.to_string()).unwrap();
    let before = session.require_db().unwrap().clone();
    let revision = session.revision;
    let reply = session
        .delete_entries(&[
            id.to_string(),
            recycled.to_string(),
            id.to_string().to_uppercase(),
        ])
        .unwrap();
    assert_eq!(reply.revision, revision + 1);
    let db = session.require_db().unwrap();
    assert!(db.entry(id).is_some());
    assert!(db.entry(recycled).is_none());
    assert!(!db.deleted_objects.contains_key(&id.uuid()));
    assert!(db.deleted_objects.contains_key(&recycled.uuid()));
    assert_eq!(
        db.entry(id).unwrap().history,
        before.entry(id).unwrap().history
    );
    assert_eq!(db.num_attachments(), 4);
    reopen(&dir, &mut session);
    let db = session.require_db().unwrap();
    assert!(db.entry(id).is_some());
    assert!(db.entry(recycled).is_none());
    assert_eq!(db.num_attachments(), 4);
}

#[test]
fn entry_delete_save_degradation_retains_memory_edit_policy_for_both_routes() {
    for batch in [false, true] {
        let (_dir, mut session, id, _) = history_mutation_fixture();
        session.save_failures = 3;
        let reply = if batch {
            session.delete_entries(&[id.to_string()])
        } else {
            session.delete_entry(&id.to_string())
        }
        .unwrap();
        assert!(reply.dirty && reply.read_only);
        assert!(session.save().is_err());
        session.close();
        assert!(session.state().unwrap().is_none());
    }
}

fn recycle_restore_fixture(
    nested: bool,
    standard_only: bool,
) -> (tempfile::TempDir, VaultSession, EntryId, String) {
    let (dir, mut session, id, destination) = history_mutation_fixture();
    session.delete_entry(&id.to_string()).unwrap();
    if standard_only {
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .fields
            .remove(FIELD_ORIGINAL_GROUP);
    }
    if nested {
        let db = session.require_db_mut().unwrap();
        let bin = helpers::recycle_bin_id(db).unwrap();
        let child = db.group_mut(bin).unwrap().add_group().id();
        let deep = db.group_mut(child).unwrap().add_group().id();
        session
            .move_entry(&id.to_string(), &deep.to_string())
            .unwrap();
    }
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .times
        .location_changed = Some(old_time());
    session.mark_dirty();
    reopen(&dir, &mut session);
    (dir, session, id, destination)
}

#[test]
fn recycle_restore_direct_nested_and_standard_previous_parent_preserve_complete_records() {
    let mut results = Vec::new();
    for (nested, standard) in [(false, false), (true, false), (false, true)] {
        let (dir, mut session, id, destination) = recycle_restore_fixture(nested, standard);
        let before = session.require_db().unwrap().clone();
        let mut expected = logical(&session, id);
        expected.fields.remove(FIELD_ORIGINAL_GROUP);
        let revision = session.revision;
        let result = session.restore_entry(&id.to_string());
        let success = result
            .as_ref()
            .map(|r| r.dirty && r.revision == revision + 1)
            .unwrap_or(false);
        let db = session.require_db().unwrap();
        let entry = db.entry(id).unwrap();
        let target = entry.parent().id().to_string() == destination;
        let previous = entry.previous_parent().map(|g| g.id())
            == Some(before.entry(id).unwrap().parent().id());
        let history = entry.history == before.entry(id).unwrap().history;
        let mut times = before.entry(id).unwrap().times.clone();
        times.location_changed = entry.times.location_changed;
        let metadata = entry.times == times
            && entry.times.location_changed != before.entry(id).unwrap().times.location_changed;
        let content = logical(&session, id) == expected;
        let binaries = db.num_attachments() == before.num_attachments();
        results.push((
            nested, standard, success, target, previous, history, metadata, content, binaries,
        ));
        if success && target {
            reopen(&dir, &mut session);
            assert!(logical(&session, id) == expected);
            assert_eq!(session.get_entry_history(&id.to_string()).unwrap().len(), 2);
            assert_eq!(
                session
                    .require_db()
                    .unwrap()
                    .entry(id)
                    .unwrap()
                    .parent()
                    .id()
                    .to_string(),
                destination
            );
        }
    }
    assert!(results.iter().all(|r|r.2 && r.3 && r.4 && r.5 && r.6 && r.7 && r.8),"restore records (nested,standard,success,target,previous,history,times,content,binaries): {results:?}");
}

#[test]
fn recycle_restore_retained_original_group_precedes_a_different_standard_previous_parent() {
    let (_dir, mut session, id, destination) = recycle_restore_fixture(false, false);
    let bin = helpers::recycle_bin_id(session.require_db().unwrap()).unwrap();
    let alternate = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_group()
        .id();
    session
        .move_entry(&id.to_string(), &alternate.to_string())
        .unwrap();
    session
        .move_entry(&id.to_string(), &bin.to_string())
        .unwrap();
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .previous_parent()
            .unwrap()
            .id(),
        alternate
    );
    session.restore_entry(&id.to_string()).unwrap();
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .parent()
            .id()
            .to_string(),
        destination
    );
}

#[test]
fn recycle_restore_missing_invalid_and_recycled_origins_use_a_valid_parent_or_root() {
    let mut results = Vec::new();
    for mode in [
        "absent",
        "invalid",
        "missing",
        "bin",
        "recycled-group",
        "standard-fallback",
    ] {
        let (_dir, mut session, id, destination) = recycle_restore_fixture(false, false);
        let bin = helpers::recycle_bin_id(session.require_db().unwrap()).unwrap();
        if mode != "standard-fallback" {
            let nested = session
                .require_db_mut()
                .unwrap()
                .group_mut(bin)
                .unwrap()
                .add_group()
                .id();
            session
                .move_entry(&id.to_string(), &nested.to_string())
                .unwrap();
            session
                .move_entry(&id.to_string(), &bin.to_string())
                .unwrap();
        }
        if mode == "recycled-group" {
            session
                .require_db_mut()
                .unwrap()
                .group_mut(helpers::parse_group_id(&destination).unwrap())
                .unwrap()
                .move_to(bin)
                .unwrap();
        }
        {
            let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
            match mode {
                "absent" => {
                    entry.fields.remove(FIELD_ORIGINAL_GROUP);
                }
                "invalid" | "standard-fallback" => {
                    entry.set(FIELD_ORIGINAL_GROUP, Value::unprotected("invalid"))
                }
                "missing" => entry.set(
                    FIELD_ORIGINAL_GROUP,
                    Value::unprotected(uuid::Uuid::nil().to_string()),
                ),
                "bin" => entry.set(FIELD_ORIGINAL_GROUP, Value::unprotected(bin.to_string())),
                _ => {}
            }
        }
        let target = if mode == "standard-fallback" {
            helpers::parse_group_id(&destination).unwrap()
        } else {
            session.require_db().unwrap().root().id()
        };
        let result = session.restore_entry(&id.to_string());
        let db = session.require_db().unwrap();
        let entry = db.entry(id).unwrap();
        results.push((
            mode,
            result.is_ok(),
            entry.parent().id() == target,
            !helpers::group_contains(db, bin, entry.parent().id()),
            entry.get(FIELD_ORIGINAL_GROUP).is_none(),
        ));
    }
    assert!(
        results.iter().all(|r| r.1 && r.2 && r.3 && r.4),
        "restore fallback (mode,success,target,outside-bin,marker-cleared): {results:?}"
    );
}

#[test]
fn recycle_restore_refused_publication_keeps_record_selection_and_pending_reload() {
    let mut results = Vec::new();
    for (nested, standard) in [(false, false), (true, false), (false, true)] {
        let (dir, mut session, id, _) = recycle_restore_fixture(nested, standard);
        let mut external = VaultSession::default();
        external
            .open(
                &dir.path().join("synthetic-full-editor.kdbx"),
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
            file_reload::reload_file(session.prepare_file_reload(&ticket, changed).unwrap())
                .unwrap();
        let token = session
            .stage_file_reload(ticket, loaded)
            .unwrap()
            .token
            .unwrap();
        session.snapshot().unwrap();
        let selected = session.get_entry_history(&id.to_string()).unwrap()[0].clone();
        let before = session.require_db().unwrap().clone();
        let publication = state(&session);
        let path = session.path.take();
        let refused = session.restore_entry(&id.to_string()).is_err();
        session.path = path;
        let native = session.require_db().unwrap() == &before;
        let published = state(&session) == publication;
        let selection = session
            .get_history_entry_properties(
                &id.to_string(),
                selected.index,
                &selected.selection_token,
            )
            .is_ok();
        let pending = session.pending_file_reload.is_some();
        let retry = pending
            && session
                .apply_file_reload(&token)
                .map(|r| r.state.unwrap().database_name.as_deref() == Some("Synthetic external"))
                .unwrap_or(false);
        results.push((
            nested, standard, refused, native, published, selection, pending, retry,
        ));
    }
    assert!(results.iter().all(|r|r.2 && r.3 && r.4 && r.5 && r.6 && r.7),"restore refusal (nested,standard,error,native,publication,selection,reload,retry): {results:?}");
}

#[test]
fn recycle_restore_invalid_targets_and_invalid_bin_configuration_preserve_native_state() {
    let mut results = Vec::new();
    for mode in [
        "active",
        "missing-entry",
        "invalid-id",
        "missing-bin",
        "root-bin",
    ] {
        let (_dir, mut session, id, _) = history_mutation_fixture();
        let mut target = id.to_string();
        match mode {
            "missing-entry" => target = uuid::Uuid::nil().to_string(),
            "invalid-id" => target = "invalid".into(),
            "missing-bin" => {
                session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(uuid::Uuid::nil())
            }
            "root-bin" => {
                session.move_entry(&id.to_string(), "root").unwrap();
                let root = session.require_db().unwrap().root().id().uuid();
                session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(root);
            }
            _ => {
                helpers::ensure_recycle_bin(session.require_db_mut().unwrap(), false).unwrap();
            }
        }
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let publication = state(&session);
        results.push((
            mode,
            session.restore_entry(&target).is_err(),
            session.require_db().unwrap() == &before,
            state(&session) == publication,
        ));
    }
    assert!(
        results.iter().all(|r| r.1 && r.2 && r.3),
        "restore validation (mode,refused,native,publication): {results:?}"
    );
}

#[test]
fn recycle_restore_save_degradation_and_closed_sessions_keep_existing_policy() {
    let (_dir, mut session, id, _) = recycle_restore_fixture(false, false);
    session.save_failures = 3;
    let reply = session.restore_entry(&id.to_string()).unwrap();
    assert!(reply.dirty && reply.read_only);
    assert!(session.save().is_err());
    session.close();
    assert!(session.restore_entry(&id.to_string()).is_err());
    assert!(session.state().unwrap().is_none());
}

fn group_restore_fixture(
    nested: bool,
    previous: bool,
) -> (
    tempfile::TempDir,
    VaultSession,
    GroupId,
    GroupId,
    EntryId,
    GroupId,
    EntryId,
) {
    let (dir, mut session, entry_id, destination) = history_mutation_fixture();
    let db = session.require_db_mut().unwrap();
    let origin = db.root_mut().add_group().id();
    let bin = helpers::ensure_recycle_bin(db, false).unwrap();
    let parent = if nested {
        let child = db.group_mut(bin).unwrap().add_group().id();
        db.group_mut(child).unwrap().add_group().id()
    } else {
        bin
    };
    let group_id = if previous {
        let id = helpers::parse_group_id(&destination).unwrap();
        db.group_mut(id).unwrap().move_to(origin).unwrap();
        db.group_mut(id).unwrap().move_to(parent).unwrap();
        id
    } else {
        let id = db.group_mut(parent).unwrap().add_group().id();
        db.entry_mut(entry_id).unwrap().move_to(id).unwrap();
        id
    };
    {
        let mut group = db.group_mut(group_id).unwrap();
        group.name = "Synthetic recycled group".into();
        group.notes = Some("Synthetic notes".into());
        group.tags = vec!["synthetic-tag".into()];
        group.default_autotype_sequence = Some("{USERNAME}{TAB}{PASSWORD}".into());
        group.enable_autotype = Some(false);
        group.enable_searching = Some(false);
        group.is_expanded = false;
        group.times.location_changed = Some(old_time());
        group.custom_data.insert(
            "Synthetic group data".into(),
            CustomDataItem {
                value: Some(CustomDataValue::Binary(vec![8, 9])),
                last_modification_time: Some(old_time()),
            },
        );
    }
    let child = db.group_mut(group_id).unwrap().add_group().id();
    db.group_mut(child).unwrap().times.location_changed = Some(old_time());
    let child_entry = db.group_mut(child).unwrap().add_entry().id();
    {
        let mut entry = db.entry_mut(child_entry).unwrap();
        entry.set(FIELD_TITLE, Value::unprotected("Synthetic child entry"));
        entry.set(FIELD_PASSWORD, Value::protected("synthetic-child-password"));
        entry.add_attachment("child.bin", Value::protected(vec![8, 7, 6]));
    }
    session.mark_dirty();
    reopen(&dir, &mut session);
    (dir, session, group_id, origin, entry_id, child, child_entry)
}

#[derive(PartialEq)]
struct GroupRestoreContent {
    id: GroupId,
    name: String,
    notes: Option<String>,
    tags: Vec<String>,
    icon: Option<keepass::db::Icon>,
    children: Vec<GroupId>,
    entries: Vec<EntryId>,
    times: Times,
    custom_data: std::collections::HashMap<String, CustomDataItem>,
    expanded: bool,
    auto_type: Option<String>,
    enable_auto_type: Option<bool>,
    enable_searching: Option<bool>,
}

fn group_restore_content(db: &Database, id: GroupId) -> GroupRestoreContent {
    let group = db.group(id).unwrap();
    let mut times = group.times.clone();
    times.location_changed = None;
    GroupRestoreContent {
        id,
        name: group.name.clone(),
        notes: group.notes.clone(),
        tags: group.tags.clone(),
        icon: group.icon().cloned(),
        children: group.groups().map(|g| g.id()).collect(),
        entries: group.entries().map(|e| e.id()).collect(),
        times,
        custom_data: group.custom_data.clone(),
        expanded: group.is_expanded,
        auto_type: group.default_autotype_sequence.clone(),
        enable_auto_type: group.enable_autotype,
        enable_searching: group.enable_searching,
    }
}

#[test]
fn group_restore_direct_and_nested_previous_parent_preserve_complete_subtrees_after_reopen() {
    let mut outcomes = Vec::new();
    for nested in [false, true] {
        let (dir, mut session, id, origin, entry_id, child, child_entry) =
            group_restore_fixture(nested, true);
        let before = session.require_db().unwrap().clone();
        let content = group_restore_content(&before, id);
        let revision = session.revision;
        let result = session.restore_group(&id.to_string());
        let db = session.require_db().unwrap();
        let group = db.group(id).unwrap();
        let success = result
            .as_ref()
            .map(|state| state.dirty && state.revision == revision + 1)
            .unwrap_or(false);
        let target = group.parent().unwrap().id() == origin;
        let previous = group.previous_parent().map(|g| g.id())
            == before.group(id).unwrap().parent().map(|g| g.id());
        let changed =
            group.times.location_changed != before.group(id).unwrap().times.location_changed;
        let complete = group_restore_content(db, id) == content
            && *db.group(child).unwrap() == *before.group(child).unwrap()
            && *db.entry(entry_id).unwrap() == *before.entry(entry_id).unwrap()
            && *db.entry(child_entry).unwrap() == *before.entry(child_entry).unwrap()
            && db.num_attachments() == before.num_attachments();
        outcomes.push((nested, success, target, previous, changed, complete));
        if success && target {
            reopen(&dir, &mut session);
            let db = session.require_db().unwrap();
            assert!(group_restore_content(db, id) == content);
            assert_eq!(db.group(id).unwrap().parent().unwrap().id(), origin);
            assert_eq!(
                session
                    .get_entry_history(&entry_id.to_string())
                    .unwrap()
                    .len(),
                2
            );
            assert!(logical(&session, entry_id) == logical_ref(&before.entry(entry_id).unwrap()));
            assert!(
                logical(&session, child_entry) == logical_ref(&before.entry(child_entry).unwrap())
            );
        }
    }
    assert!(
        outcomes.iter().all(|r| r.1 && r.2 && r.3 && r.4 && r.5),
        "group restore (nested,success,target,previous,location,complete): {outcomes:?}"
    );
}

#[test]
fn group_restore_absent_missing_and_recycled_previous_groups_fall_back_outside_bin() {
    for mode in ["absent", "missing", "recycled"] {
        let (_dir, mut session, id, origin, _, _, _) =
            group_restore_fixture(true, mode != "absent");
        let db = session.require_db_mut().unwrap();
        let bin = helpers::recycle_bin_id(db).unwrap();
        if mode == "missing" {
            db.group_mut(origin).unwrap().remove();
        }
        if mode == "recycled" {
            db.group_mut(origin).unwrap().move_to(bin).unwrap();
        }
        let root = db.root().id();
        session.mark_dirty();
        session.restore_group(&id.to_string()).unwrap();
        let db = session.require_db().unwrap();
        assert_eq!(db.group(id).unwrap().parent().unwrap().id(), root, "{mode}");
        assert!(!helpers::group_contains(db, bin, id));
    }
}

#[test]
fn group_restore_publication_refusal_preserves_subtrees_selection_and_external_reload_retry() {
    let mut outcomes = Vec::new();
    for nested in [false, true] {
        let (dir, mut session, id, _, entry_id, _, _) = group_restore_fixture(nested, true);
        let mut external = VaultSession::default();
        external
            .open(
                &dir.path().join("synthetic-full-editor.kdbx"),
                "synthetic-master",
                None,
            )
            .unwrap();
        external.require_db_mut().unwrap().meta.database_name =
            Some("Synthetic group external".into());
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
        let selected = session.get_entry_history(&entry_id.to_string()).unwrap()[0].clone();
        let before = session.require_db().unwrap().clone();
        let published = state(&session);
        let path = session.path.take();
        let refused = session.restore_group(&id.to_string()).is_err();
        session.path = path;
        let native = session.require_db().unwrap() == &before;
        let publication = state(&session) == published;
        let selection = session
            .get_history_entry_properties(
                &entry_id.to_string(),
                selected.index,
                &selected.selection_token,
            )
            .is_ok();
        let reload = session.pending_file_reload.is_some();
        let retry = reload
            && session
                .apply_file_reload(&token)
                .map(|r| {
                    r.state.unwrap().database_name.as_deref() == Some("Synthetic group external")
                })
                .unwrap_or(false);
        outcomes.push((
            nested,
            refused,
            native,
            publication,
            selection,
            reload,
            retry,
        ));
    }
    assert!(
        outcomes
            .iter()
            .all(|r| r.1 && r.2 && r.3 && r.4 && r.5 && r.6),
        "group refusal (nested,error,native,publication,selection,reload,retry): {outcomes:?}"
    );
}

#[test]
fn group_restore_invalid_roots_bins_and_targets_preserve_native_and_publication_state() {
    let mut outcomes = Vec::new();
    for mode in [
        "active",
        "missing",
        "invalid",
        "bin",
        "root",
        "root-bin",
        "missing-bin",
    ] {
        let (_dir, mut session, id, origin, _, _, _) = group_restore_fixture(false, true);
        let db = session.require_db_mut().unwrap();
        let bin = helpers::recycle_bin_id(db).unwrap();
        let mut target = id.to_string();
        match mode {
            "active" => db.group_mut(id).unwrap().move_to(origin).unwrap(),
            "missing" => target = uuid::Uuid::nil().to_string(),
            "invalid" => target = "invalid".into(),
            "bin" => target = bin.to_string(),
            "root" => target = db.root().id().to_string(),
            "root-bin" => db.meta.recyclebin_uuid = Some(db.root().id().uuid()),
            "missing-bin" => db.meta.recyclebin_uuid = Some(uuid::Uuid::nil()),
            _ => unreachable!(),
        }
        session.mark_dirty();
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let published = state(&session);
        outcomes.push((
            mode,
            session.restore_group(&target).is_err(),
            session.require_db().unwrap() == &before,
            state(&session) == published,
        ));
    }
    assert!(
        outcomes.iter().all(|r| r.1 && r.2 && r.3),
        "group validation (mode,refused,native,publication): {outcomes:?}"
    );
}

#[test]
fn group_restore_save_degradation_and_closed_sessions_keep_existing_policy() {
    let (_dir, mut session, id, _, _, _, _) = group_restore_fixture(false, true);
    session.save_failures = 3;
    let result = session.restore_group(&id.to_string()).unwrap();
    assert!(result.dirty && result.read_only);
    assert!(session.save().is_err());
    session.close();
    assert!(session.restore_group(&id.to_string()).is_err());
    assert!(session.state().unwrap().is_none());
}

fn empty_bin_fixture(nested: bool) -> (tempfile::TempDir, VaultSession, GroupId, EntryId) {
    let (dir, mut session, _, _, _, _, _) = group_restore_fixture(nested, true);
    let db = session.require_db_mut().unwrap();
    let bin = helpers::recycle_bin_id(db).unwrap();
    let survivor = db.root_mut().add_entry().id();
    {
        let mut entry = db.entry_mut(survivor).unwrap();
        entry.set(FIELD_TITLE, Value::unprotected("Synthetic survivor"));
        entry.set(
            FIELD_PASSWORD,
            Value::protected("synthetic-survivor-password"),
        );
        entry.set("Source", Value::protected("synthetic-survivor-source"));
        entry.add_attachment("survivor.bin", Value::protected(vec![9, 8, 7]));
        entry.times.last_modification = Some(old_time());
    }
    let direct = db.group_mut(bin).unwrap().add_entry().id();
    {
        let mut entry = db.entry_mut(direct).unwrap();
        entry.set(
            FIELD_PASSWORD,
            Value::protected("synthetic-direct-password"),
        );
        entry.add_attachment("direct.bin", Value::protected(vec![5, 4, 3]));
    }
    {
        let mut group = db.group_mut(bin).unwrap();
        group.notes = Some("Synthetic bin notes".into());
        group.tags = vec!["synthetic-bin-tag".into()];
        group.is_expanded = false;
        group.times.location_changed = Some(old_time());
    }
    db.deleted_objects
        .insert(uuid::Uuid::from_u128(42), Some(old_time()));
    session.mark_dirty();
    for value in ["synthetic-survivor-history", "synthetic-survivor-final"] {
        session
            .update_custom_field(&survivor.to_string(), "Source", value, true)
            .unwrap();
    }
    reopen(&dir, &mut session);
    (dir, session, bin, survivor)
}

fn empty_bin_objects(db: &Database, bin: GroupId) -> std::collections::HashSet<uuid::Uuid> {
    let mut ids = std::collections::HashSet::new();
    let mut groups = vec![bin];
    while let Some(id) = groups.pop() {
        let group = db.group(id).unwrap();
        for entry in group.entries() {
            ids.insert(entry.id().uuid());
        }
        for child in group.groups() {
            ids.insert(child.id().uuid());
            groups.push(child.id());
        }
    }
    ids
}

#[test]
fn empty_bin_complete_recursive_deletion_preserves_survivors_bin_and_unique_tombstones_after_reopen(
) {
    for nested in [false, true] {
        let (dir, mut session, bin, survivor) = empty_bin_fixture(nested);
        let before = session.require_db().unwrap().clone();
        let targets = empty_bin_objects(&before, bin);
        let mut expected_bin = group_restore_content(&before, bin);
        expected_bin.children.clear();
        expected_bin.entries.clear();
        let expected_survivor = logical(&session, survivor);
        let revision = session.revision;
        let result = session.empty_recycle_bin().unwrap();
        assert!(result.dirty && result.revision == revision + 1);
        let db = session.require_db().unwrap();
        let expected_deleted: std::collections::HashSet<_> = before
            .deleted_objects
            .keys()
            .copied()
            .chain(targets.iter().copied())
            .collect();
        assert!(
            db.deleted_objects
                .keys()
                .copied()
                .collect::<std::collections::HashSet<_>>()
                == expected_deleted
        );
        assert!(targets.iter().all(|id| db
            .deleted_objects
            .get(id)
            .is_some_and(|time| time.is_some())));
        assert!(!db.deleted_objects.contains_key(&bin.uuid()));
        assert_eq!(
            db.deleted_objects.get(&uuid::Uuid::from_u128(42)),
            before.deleted_objects.get(&uuid::Uuid::from_u128(42))
        );
        assert!(*db.entry(survivor).unwrap() == *before.entry(survivor).unwrap());
        assert!(group_restore_content(db, bin) == expected_bin);
        assert!(db.group(bin).unwrap().times == before.group(bin).unwrap().times);
        assert_eq!(db.num_attachments(), 1);
        assert!(empty_bin_objects(db, bin).is_empty());
        reopen(&dir, &mut session);
        assert!(logical(&session, survivor) == expected_survivor);
        assert_eq!(
            session
                .get_entry_history(&survivor.to_string())
                .unwrap()
                .len(),
            2
        );
        let db = session.require_db().unwrap();
        assert!(group_restore_content(db, bin) == expected_bin);
        assert!(
            db.deleted_objects
                .keys()
                .copied()
                .collect::<std::collections::HashSet<_>>()
                == expected_deleted
        );
        let before = db.clone();
        let published = state(&session);
        session.empty_recycle_bin().unwrap();
        assert!(session.require_db().unwrap() == &before);
        assert_eq!(state(&session), published);
    }
}

#[test]
fn empty_bin_clean_and_dirty_noops_preserve_native_state_and_history_selection() {
    for dirty in [false, true] {
        let (_dir, mut session, bin, survivor) = empty_bin_fixture(false);
        session.empty_recycle_bin().unwrap();
        session.save().unwrap();
        if dirty {
            session
                .update_custom_field(&survivor.to_string(), "Source", "synthetic-dirty", true)
                .unwrap();
        }
        session.snapshot().unwrap();
        let selected = session.get_entry_history(&survivor.to_string()).unwrap()[0].clone();
        let before = session.require_db().unwrap().clone();
        let published = state(&session);
        let result = session.empty_recycle_bin().unwrap();
        assert_eq!(result.dirty, dirty);
        assert!(session.require_db().unwrap() == &before);
        assert_eq!(state(&session), published);
        assert!(empty_bin_objects(session.require_db().unwrap(), bin).is_empty());
        assert!(session
            .get_history_entry_properties(
                &survivor.to_string(),
                selected.index,
                &selected.selection_token
            )
            .is_ok());
    }
}

#[test]
fn empty_bin_noop_and_failed_publication_preserve_complete_state_selection_and_reload_retry() {
    let mut outcomes = Vec::new();
    for noop in [false, true] {
        let (dir, mut session, _, survivor) = empty_bin_fixture(true);
        if noop {
            session.empty_recycle_bin().unwrap();
            reopen(&dir, &mut session);
        }
        let mut external = VaultSession::default();
        external
            .open(
                &dir.path().join("synthetic-full-editor.kdbx"),
                "synthetic-master",
                None,
            )
            .unwrap();
        external.require_db_mut().unwrap().meta.database_name =
            Some("Synthetic bin external".into());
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
        let selected = session.get_entry_history(&survivor.to_string()).unwrap()[0].clone();
        let before = session.require_db().unwrap().clone();
        let published = state(&session);
        let path = if noop { None } else { session.path.take() };
        let correct_result = session.empty_recycle_bin().is_ok() == noop;
        if !noop {
            session.path = path;
        }
        let native = session.require_db().unwrap() == &before;
        let publication = state(&session) == published;
        let selection = session
            .get_history_entry_properties(
                &survivor.to_string(),
                selected.index,
                &selected.selection_token,
            )
            .is_ok();
        let reload = session.pending_file_reload.is_some();
        let retry = reload
            && session
                .apply_file_reload(&token)
                .map(|r| {
                    r.state.unwrap().database_name.as_deref() == Some("Synthetic bin external")
                })
                .unwrap_or(false);
        outcomes.push((
            noop,
            correct_result,
            native,
            publication,
            selection,
            reload,
            retry,
        ));
    }
    assert!(
        outcomes
            .iter()
            .all(|r| r.1 && r.2 && r.3 && r.4 && r.5 && r.6),
        "empty bin (noop,result,native,publication,selection,reload,retry): {outcomes:?}"
    );
}

#[test]
fn empty_bin_missing_and_root_bin_configuration_refuse_before_any_mutation() {
    for mode in ["absent", "missing", "root"] {
        let (_dir, mut session, _, _) = empty_bin_fixture(false);
        let db = session.require_db_mut().unwrap();
        db.meta.recyclebin_uuid = match mode {
            "absent" => None,
            "missing" => Some(uuid::Uuid::nil()),
            _ => Some(db.root().id().uuid()),
        };
        session.mark_dirty();
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let published = state(&session);
        assert!(session.empty_recycle_bin().is_err(), "{mode}");
        assert!(session.require_db().unwrap() == &before, "{mode}");
        assert_eq!(state(&session), published, "{mode}");
    }
}

#[test]
fn empty_bin_save_degradation_and_closed_sessions_keep_existing_policy() {
    let (_dir, mut session, _, _) = empty_bin_fixture(false);
    session.save_failures = 3;
    let result = session.empty_recycle_bin().unwrap();
    assert!(result.dirty && result.read_only);
    assert!(session.save().is_err());
    session.close();
    assert!(session.empty_recycle_bin().is_err());
    assert!(session.state().unwrap().is_none());
}

struct GroupDeleteFixture {
    dir: tempfile::TempDir,
    session: VaultSession,
    id: GroupId,
    origin: GroupId,
    entry: EntryId,
    child: GroupId,
    child_entry: EntryId,
    old_bin: GroupId,
    survivor: EntryId,
}

fn group_delete_fixture(route: &str) -> GroupDeleteFixture {
    let nested = route == "recycled-nested";
    let (dir, mut session, id, origin, entry, child, child_entry) =
        group_restore_fixture(nested, true);
    let db = session.require_db_mut().unwrap();
    let old_bin = helpers::recycle_bin_id(db).unwrap();
    if !route.starts_with("recycled") {
        db.group_mut(id).unwrap().move_to(origin).unwrap();
        db.group_mut(id).unwrap().times.location_changed = Some(old_time());
    }
    if matches!(route, "new-bin" | "stale-bin" | "disabled") {
        db.group_mut(old_bin).unwrap().remove();
        db.meta.recyclebin_uuid = if route == "stale-bin" {
            Some(uuid::Uuid::nil())
        } else {
            None
        };
    }
    if route == "disabled" {
        db.meta.recyclebin_enabled = Some(false);
    }
    let survivor = db.root_mut().add_entry().id();
    {
        let mut item = db.entry_mut(survivor).unwrap();
        item.set(FIELD_TITLE, Value::unprotected("Synthetic group survivor"));
        item.set(
            FIELD_PASSWORD,
            Value::protected("synthetic-survivor-password"),
        );
        item.add_attachment("survivor.bin", Value::protected(vec![8, 9, 0]));
    }
    session.mark_dirty();
    reopen(&dir, &mut session);
    GroupDeleteFixture {
        dir,
        session,
        id,
        origin,
        entry,
        child,
        child_entry,
        old_bin,
        survivor,
    }
}

#[test]
fn group_delete_recycling_preserves_complete_subtree_and_previous_parent_through_restore_and_reopen(
) {
    for route in ["existing-bin", "new-bin", "stale-bin"] {
        let mut f = group_delete_fixture(route);
        let before = f.session.require_db().unwrap().clone();
        let mut content = group_restore_content(&before, f.id);
        let revision = f.session.revision;
        let result = f.session.delete_group(&f.id.to_string()).unwrap();
        assert!(result.dirty && result.revision == revision + 1);
        let db = f.session.require_db().unwrap();
        let bin = helpers::recycle_bin_id(db).unwrap();
        assert!(bin != db.root().id());
        let group = db.group(f.id).unwrap();
        assert_ne!(group.times.last_access, Some(old_time()));
        content.times.last_access = group.times.last_access;
        content.times.usage_count = content
            .times
            .usage_count
            .map(|count| count.saturating_add(1));
        assert_eq!(group.parent().unwrap().id(), bin);
        assert_eq!(group.previous_parent().unwrap().id(), f.origin);
        assert!(group.times.location_changed != before.group(f.id).unwrap().times.location_changed);
        assert!(group_restore_content(db, f.id) == content);
        assert!(*db.group(f.child).unwrap() == *before.group(f.child).unwrap());
        assert!(*db.entry(f.entry).unwrap() == *before.entry(f.entry).unwrap());
        assert!(*db.entry(f.child_entry).unwrap() == *before.entry(f.child_entry).unwrap());
        assert!(*db.entry(f.survivor).unwrap() == *before.entry(f.survivor).unwrap());
        assert_eq!(db.num_attachments(), before.num_attachments());
        assert!(db.deleted_objects == before.deleted_objects);
        reopen(&f.dir, &mut f.session);
        assert!(group_restore_content(f.session.require_db().unwrap(), f.id) == content);
        assert_eq!(
            f.session
                .get_entry_history(&f.entry.to_string())
                .unwrap()
                .len(),
            2
        );
        f.session.restore_group(&f.id.to_string()).unwrap();
        assert_eq!(
            f.session
                .require_db()
                .unwrap()
                .group(f.id)
                .unwrap()
                .parent()
                .unwrap()
                .id(),
            f.origin
        );
        reopen(&f.dir, &mut f.session);
        assert!(group_restore_content(f.session.require_db().unwrap(), f.id) == content);
        assert!(logical(&f.session, f.entry) == logical_ref(&before.entry(f.entry).unwrap()));
        assert!(
            logical(&f.session, f.child_entry)
                == logical_ref(&before.entry(f.child_entry).unwrap())
        );
    }
}

#[test]
fn group_delete_recursive_permanent_paths_preserve_survivors_and_record_unique_tombstones() {
    for route in ["recycled-direct", "recycled-nested", "disabled"] {
        let mut f = group_delete_fixture(route);
        let before = f.session.require_db().unwrap().clone();
        let mut targets = empty_bin_objects(&before, f.id);
        targets.insert(f.id.uuid());
        let expected_survivor = logical(&f.session, f.survivor);
        let revision = f.session.revision;
        let result = f.session.delete_group(&f.id.to_string()).unwrap();
        assert!(result.dirty && result.revision == revision + 1);
        let db = f.session.require_db().unwrap();
        assert!(db.group(f.id).is_none() && db.group(f.child).is_none());
        assert!(db.entry(f.entry).is_none() && db.entry(f.child_entry).is_none());
        assert!(*db.entry(f.survivor).unwrap() == *before.entry(f.survivor).unwrap());
        assert_eq!(db.num_attachments(), 1);
        let expected: std::collections::HashSet<_> = before
            .deleted_objects
            .keys()
            .copied()
            .chain(targets.iter().copied())
            .collect();
        assert!(
            db.deleted_objects
                .keys()
                .copied()
                .collect::<std::collections::HashSet<_>>()
                == expected
        );
        assert!(targets.iter().all(|id| db
            .deleted_objects
            .get(id)
            .is_some_and(|time| time.is_some())));
        if route == "disabled" {
            assert!(helpers::recycle_bin_id(db).is_none());
            assert!(db.group(f.old_bin).is_none());
        } else {
            assert!(db.group(f.old_bin).is_some());
        }
        reopen(&f.dir, &mut f.session);
        assert!(logical(&f.session, f.survivor) == expected_survivor);
        assert!(
            f.session
                .require_db()
                .unwrap()
                .deleted_objects
                .keys()
                .copied()
                .collect::<std::collections::HashSet<_>>()
                == expected
        );
    }
}

#[test]
fn group_delete_invalid_targets_root_aliases_and_unsafe_bin_ancestry_preserve_all_state() {
    let mut outcomes = Vec::new();
    for mode in [
        "invalid",
        "missing",
        "virtual-root",
        "root-id",
        "uppercase-root",
        "bin",
        "bin-parent",
        "root-bin",
    ] {
        let mut f = group_delete_fixture(if matches!(mode, "bin" | "bin-parent" | "root-bin") {
            "existing-bin"
        } else {
            "new-bin"
        });
        let db = f.session.require_db_mut().unwrap();
        let target = match mode {
            "invalid" => "invalid".into(),
            "missing" => uuid::Uuid::nil().to_string(),
            "virtual-root" => ROOT_GROUP_UUID.into(),
            "root-id" => db.root().id().to_string(),
            "uppercase-root" => db.root().id().to_string().to_uppercase(),
            "bin" => f.old_bin.to_string(),
            "bin-parent" => {
                db.group_mut(f.old_bin).unwrap().move_to(f.id).unwrap();
                f.id.to_string()
            }
            _ => {
                db.meta.recyclebin_uuid = Some(db.root().id().uuid());
                f.id.to_string()
            }
        };
        f.session.mark_dirty();
        f.session.snapshot().unwrap();
        let before = f.session.require_db().unwrap().clone();
        let published = state(&f.session);
        outcomes.push((
            mode,
            f.session.delete_group(&target).is_err(),
            f.session.require_db().unwrap() == &before,
            state(&f.session) == published,
        ));
    }
    assert!(
        outcomes.iter().all(|r| r.1 && r.2 && r.3),
        "group delete validation (mode,refused,native,publication): {outcomes:?}"
    );
}

#[test]
fn group_delete_refused_publication_preserves_all_routes_selection_and_pending_reload_retry() {
    let mut outcomes = Vec::new();
    for route in [
        "existing-bin",
        "new-bin",
        "stale-bin",
        "recycled-nested",
        "disabled",
    ] {
        let mut f = group_delete_fixture(route);
        let mut external = VaultSession::default();
        external
            .open(
                &f.dir.path().join("synthetic-full-editor.kdbx"),
                "synthetic-master",
                None,
            )
            .unwrap();
        external.require_db_mut().unwrap().meta.database_name =
            Some("Synthetic delete external".into());
        external.mark_dirty();
        external.save().unwrap();
        external.close();
        let ticket = f.session.prepare_file_check().unwrap();
        let changed = file_reload::check_file(&ticket).unwrap().unwrap();
        let loaded =
            file_reload::reload_file(f.session.prepare_file_reload(&ticket, changed).unwrap())
                .unwrap();
        let token = f
            .session
            .stage_file_reload(ticket, loaded)
            .unwrap()
            .token
            .unwrap();
        f.session.snapshot().unwrap();
        let selected = f.session.get_entry_history(&f.entry.to_string()).unwrap()[0].clone();
        let before = f.session.require_db().unwrap().clone();
        let published = state(&f.session);
        let path = f.session.path.take();
        let refused = f.session.delete_group(&f.id.to_string()).is_err();
        f.session.path = path;
        let native = f.session.require_db().unwrap() == &before;
        let publication = state(&f.session) == published;
        let selection = f
            .session
            .get_history_entry_properties(
                &f.entry.to_string(),
                selected.index,
                &selected.selection_token,
            )
            .is_ok();
        let reload = f.session.pending_file_reload.is_some();
        let retry = reload
            && f.session
                .apply_file_reload(&token)
                .map(|r| {
                    r.state.unwrap().database_name.as_deref() == Some("Synthetic delete external")
                })
                .unwrap_or(false);
        outcomes.push((
            route,
            refused,
            native,
            publication,
            selection,
            reload,
            retry,
        ));
    }
    assert!(outcomes.iter().all(|r| r.1 && r.2 && r.3 && r.4 && r.5 && r.6), "group delete refusal (route,error,native,publication,selection,reload,retry): {outcomes:?}");
}

#[test]
fn group_delete_save_degradation_and_closed_sessions_keep_existing_policy() {
    let mut f = group_delete_fixture("existing-bin");
    f.session.save_failures = 3;
    let result = f.session.delete_group(&f.id.to_string()).unwrap();
    assert!(result.dirty && result.read_only);
    assert!(f.session.save().is_err());
    f.session.close();
    assert!(f.session.delete_group(&f.id.to_string()).is_err());
    assert!(f.session.state().unwrap().is_none());
}

#[test]
fn recycle_alignment_new_bins_have_safe_defaults_and_existing_bins_are_unchanged() {
    for stale in [false, true] {
        let (_dir, mut session, _, _) = fixture();
        let db = session.require_db_mut().unwrap();
        if stale {
            db.meta.recyclebin_uuid = Some(uuid::Uuid::nil());
        }
        let bin = helpers::ensure_recycle_bin(db, false).unwrap();
        let group = db.group(bin).unwrap();
        assert_eq!(group.parent().unwrap().id(), db.root().id());
        assert_eq!(group.icon(), Some(&keepass::db::Icon::BuiltIn(43)));
        assert_eq!(group.enable_autotype, Some(false));
        assert_eq!(group.enable_searching, Some(false));
        // Keep an existing client's choices rather than resetting them.
        let mut group = db.group_mut(bin).unwrap();
        group.enable_autotype = Some(true);
        group.enable_searching = None;
        group.is_expanded = false;
        group.set_icon_builtin(9);
        let before = db.clone();
        assert_eq!(helpers::ensure_recycle_bin(db, false).unwrap(), bin);
        assert!(*db == before);
        db.meta.recyclebin_uuid = Some(db.root().id().uuid());
        let before = db.clone();
        assert!(helpers::ensure_recycle_bin(db, false).is_err());
        assert!(*db == before);
    }
}

#[test]
fn recycle_alignment_root_bin_refuses_single_and_batch_deletion_without_data_loss() {
    for route in ["single-root", "batch-nested", "batch-mixed", "degraded"] {
        for dirty in [false, true] {
            let mut f = group_delete_fixture("existing-bin");
            if route == "single-root" {
                f.session.move_entry(&f.entry.to_string(), "root").unwrap();
            } else if route == "batch-mixed" {
                f.session
                    .move_entry(&f.child_entry.to_string(), &f.old_bin.to_string())
                    .unwrap();
            }
            let db = f.session.require_db_mut().unwrap();
            db.meta.recyclebin_uuid = Some(db.root().id().uuid());
            f.session.mark_dirty();
            reopen(&f.dir, &mut f.session);
            if dirty {
                f.session.mark_dirty();
            }
            if route == "degraded" {
                f.session.save_failures = 3;
            }
            f.session.snapshot().unwrap();
            let selected = f.session.get_entry_history(&f.entry.to_string()).unwrap()[0].clone();
            let before = f.session.require_db().unwrap().clone();
            let publication = state(&f.session);
            let result = if route.starts_with("batch") {
                f.session.delete_entries(&[
                    f.entry.to_string(),
                    f.child_entry.to_string(),
                    f.entry.to_string().to_uppercase(),
                ])
            } else {
                f.session.delete_entry(&f.entry.to_string())
            };
            assert!(result.is_err());
            assert!(f.session.require_db().unwrap() == &before);
            assert!(state(&f.session) == publication);
            assert!(f
                .session
                .get_history_entry_properties(
                    &f.entry.to_string(),
                    selected.index,
                    &selected.selection_token,
                )
                .is_ok());
            assert_eq!(
                f.session.save_failures,
                if route == "degraded" { 3 } else { 0 }
            );
        }
    }
}

#[test]
fn recycle_alignment_root_bin_refusal_preserves_pending_reload_and_empty_disabled_policy() {
    let mut f = group_delete_fixture("existing-bin");
    let db = f.session.require_db_mut().unwrap();
    db.meta.recyclebin_uuid = Some(db.root().id().uuid());
    f.session.mark_dirty();
    reopen(&f.dir, &mut f.session);
    let mut external = VaultSession::default();
    external
        .open(
            &f.dir.path().join("synthetic-full-editor.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    external.require_db_mut().unwrap().meta.database_name =
        Some("Synthetic root-bin reload".into());
    external.mark_dirty();
    external.save().unwrap();
    external.close();
    let ticket = f.session.prepare_file_check().unwrap();
    let changed = file_reload::check_file(&ticket).unwrap().unwrap();
    let loaded =
        file_reload::reload_file(f.session.prepare_file_reload(&ticket, changed).unwrap()).unwrap();
    let token = f
        .session
        .stage_file_reload(ticket, loaded)
        .unwrap()
        .token
        .unwrap();
    f.session.snapshot().unwrap();
    let before = f.session.require_db().unwrap().clone();
    let publication = state(&f.session);
    assert!(f
        .session
        .delete_entries(&[f.entry.to_string(), f.child_entry.to_string()])
        .is_err());
    assert!(f.session.require_db().unwrap() == &before);
    assert!(state(&f.session) == publication);
    assert!(f.session.pending_file_reload.is_some());
    f.session.delete_entries(&[]).unwrap();
    assert!(f.session.require_db().unwrap() == &before);
    assert!(state(&f.session) == publication);
    assert!(f.session.pending_file_reload.is_some());
    let reply = f.session.apply_file_reload(&token).unwrap();
    assert_eq!(
        reply.state.unwrap().database_name.as_deref(),
        Some("Synthetic root-bin reload")
    );
    // Explicitly disabled recycling still permits permanent removal.
    f.session.require_db_mut().unwrap().meta.recyclebin_enabled = Some(false);
    f.session.delete_entry(&f.entry.to_string()).unwrap();
    assert!(f.session.require_db().unwrap().entry(f.entry).is_none());
    assert!(f
        .session
        .require_db()
        .unwrap()
        .deleted_objects
        .contains_key(&f.entry.uuid()));
    assert!(f
        .session
        .require_db()
        .unwrap()
        .entry(f.child_entry)
        .is_some());
    reopen(&f.dir, &mut f.session);
    assert!(f.session.require_db().unwrap().entry(f.entry).is_none());
    f.session.close();
    assert!(f.session.delete_entry(&f.child_entry.to_string()).is_err());
}

fn assert_recycled_access(before: &Times, after: &Times, increment: usize) {
    let mut expected = before.clone();
    assert_ne!(after.last_access, before.last_access);
    expected.last_access = after.last_access;
    expected.usage_count = expected
        .usage_count
        .map(|count| count.saturating_add(increment));
    assert_eq!(*after, expected);
}

#[test]
fn recycle_alignment_entry_batch_touches_each_unique_entry_and_only_new_ancestors() {
    for count in [Some(0), None, Some(usize::MAX)] {
        let mut f = group_delete_fixture("existing-bin");
        let db = f.session.require_db_mut().unwrap();
        let root = db.root().id();
        for id in [root, f.old_bin, f.origin, f.id, f.child] {
            let mut group = db.group_mut(id).unwrap();
            group.times.last_access = Some(old_time());
            group.times.usage_count = count;
        }
        for id in [f.entry, f.child_entry] {
            let mut entry = db.entry_mut(id).unwrap();
            entry.times.last_access = Some(old_time());
            entry.times.usage_count = count;
        }
        let before = db.clone();
        f.session
            .delete_entries(&[
                f.entry.to_string(),
                f.child_entry.to_string(),
                f.entry.to_string().to_uppercase(),
            ])
            .unwrap();
        let db = f.session.require_db().unwrap();
        for id in [f.entry, f.child_entry] {
            let entry = db.entry(id).unwrap();
            let old = before.entry(id).unwrap();
            let mut old_times = old.times.clone();
            old_times.location_changed = entry.times.location_changed;
            assert_recycled_access(&old_times, &entry.times, 1);
            assert_eq!(entry.history, old.history);
            assert!(logical_ref(&entry).binaries == logical_ref(&old).binaries);
        }
        for id in [root, f.old_bin] {
            assert_recycled_access(
                &before.group(id).unwrap().times,
                &db.group(id).unwrap().times,
                2,
            );
        }
        for id in [f.origin, f.id, f.child] {
            assert_eq!(db.group(id).unwrap().times, before.group(id).unwrap().times);
        }
        assert!(*db.entry(f.survivor).unwrap() == *before.entry(f.survivor).unwrap());
        let recycled = db.clone();
        reopen(&f.dir, &mut f.session);
        let db = f.session.require_db().unwrap();
        for id in [root, f.old_bin] {
            assert_eq!(
                db.group(id).unwrap().times,
                recycled.group(id).unwrap().times
            );
        }
        for id in [f.entry, f.child_entry] {
            assert_eq!(
                db.entry(id).unwrap().times,
                recycled.entry(id).unwrap().times
            );
        }
        f.session.delete_entry(&f.entry.to_string()).unwrap();
        let db = f.session.require_db().unwrap();
        for id in [root, f.old_bin] {
            assert_eq!(
                db.group(id).unwrap().times,
                recycled.group(id).unwrap().times
            );
        }
    }
}

#[test]
fn recycle_alignment_group_touches_itself_and_new_ancestors_without_touching_descendants() {
    for count in [Some(4), None, Some(usize::MAX)] {
        let mut f = group_delete_fixture("existing-bin");
        let db = f.session.require_db_mut().unwrap();
        let root = db.root().id();
        for id in [root, f.old_bin, f.origin, f.id, f.child] {
            let mut group = db.group_mut(id).unwrap();
            group.times.last_access = Some(old_time());
            group.times.usage_count = count;
        }
        let before = db.clone();
        f.session.delete_group(&f.id.to_string()).unwrap();
        let db = f.session.require_db().unwrap();
        for id in [root, f.old_bin, f.id] {
            let mut old = before.group(id).unwrap().times.clone();
            if id == f.id {
                old.location_changed = db.group(id).unwrap().times.location_changed;
            }
            assert_recycled_access(&old, &db.group(id).unwrap().times, 1);
        }
        assert_eq!(
            db.group(f.origin).unwrap().times,
            before.group(f.origin).unwrap().times
        );
        assert!(*db.group(f.child).unwrap() == *before.group(f.child).unwrap());
        for id in [f.entry, f.child_entry, f.survivor] {
            assert!(*db.entry(id).unwrap() == *before.entry(id).unwrap());
        }
        let recycled = db.clone();
        reopen(&f.dir, &mut f.session);
        let db = f.session.require_db().unwrap();
        for id in [root, f.old_bin, f.id] {
            assert_eq!(
                db.group(id).unwrap().times,
                recycled.group(id).unwrap().times
            );
        }
    }
}

#[test]
fn recycle_alignment_created_bin_disables_inherited_autotype_after_native_reopen() {
    let (dir, mut session, id, _) = history_mutation_fixture();
    assert!(session
        .resolve_autotype_sequence(&id.to_string())
        .unwrap()
        .is_some());
    session.delete_entry(&id.to_string()).unwrap();
    reopen(&dir, &mut session);
    assert!(session
        .resolve_autotype_sequence(&id.to_string())
        .unwrap()
        .is_none());
    assert!(session
        .resolve_autotype_sequence_for_window(&id.to_string(), "Synthetic original page")
        .unwrap()
        .is_none());
    assert!(session
        .prepare_autotype(&id.to_string(), "{PASSWORD}")
        .is_err());
    let db = session.require_db().unwrap();
    let bin = helpers::recycle_bin_id(db).unwrap();
    let group = db.group(bin).unwrap();
    assert_eq!(group.enable_searching, Some(false));
    assert_eq!(group.enable_autotype, Some(false));
    assert_eq!(group.icon(), Some(&keepass::db::Icon::BuiltIn(43)));
    assert!(
        !session
            .state()
            .unwrap()
            .unwrap()
            .root
            .children
            .iter()
            .find(|g| g.uuid == bin.to_string())
            .unwrap()
            .enable_searching
    );
}

#[test]
fn recycle_alignment_autotype_admission_checks_flags_before_sequences_and_window_associations() {
    for (root_flag, parent_flag, child_flag, entry_flag, allowed) in [
        (Some(true), Some(true), Some(true), Some(false), false),
        (Some(true), Some(false), None, Some(true), false),
        (Some(false), None, None, Some(true), false),
        (Some(false), Some(false), Some(true), Some(true), true),
        (Some(false), Some(true), None, Some(true), true),
        (None, None, None, Some(true), true),
        (Some(true), Some(true), Some(false), Some(true), false),
        (Some(false), None, None, None, false),
    ] {
        let mut f = group_delete_fixture("existing-bin");
        let db = f.session.require_db_mut().unwrap();
        let root = db.root().id();
        // The inheritance matrix owns one matching subject. Other fixture
        // entries must not compete with it in the best-match heuristic.
        for id in [f.entry, f.survivor] {
            db.entry_mut(id).unwrap().autotype = Some(AutoType {
                enabled: false,
                ..Default::default()
            });
        }
        for id in [root, f.origin, f.id, f.child] {
            db.group_mut(id).unwrap().enable_searching = Some(true);
            db.group_mut(id).unwrap().enable_autotype = None;
        }
        db.group_mut(root).unwrap().enable_autotype = root_flag;
        db.group_mut(f.id).unwrap().enable_autotype = parent_flag;
        let mut child = db.group_mut(f.child).unwrap();
        child.enable_autotype = child_flag;
        child.default_autotype_sequence = Some("{TITLE}".into());
        let mut entry = db.entry_mut(f.child_entry).unwrap();
        entry.set(
            FIELD_TITLE,
            Value::unprotected("Unique synthetic autotype admission"),
        );
        entry.autotype = entry_flag.map(|enabled| AutoType {
            enabled,
            default_sequence: Some("{USERNAME}".into()),
            data_transfer_obfuscation: DataTransferObfuscation::None,
            associations: vec![AutoTypeAssociation {
                window: "Unique synthetic autotype *".into(),
                sequence: "{PASSWORD}".into(),
            }],
        });
        f.session.mark_dirty();
        reopen(&f.dir, &mut f.session);
        let before = f.session.require_db().unwrap().clone();
        let publication = state(&f.session);
        let uuid = f.child_entry.to_string();
        assert_eq!(
            f.session
                .resolve_autotype_sequence(&uuid)
                .unwrap()
                .is_some(),
            allowed
        );
        assert_eq!(
            f.session
                .resolve_autotype_sequence_for_window(&uuid, "Unique synthetic autotype admission")
                .unwrap()
                .is_some(),
            allowed
        );
        assert_eq!(
            f.session.prepare_autotype(&uuid, "{USERNAME}").is_ok(),
            allowed
        );
        assert_eq!(
            f.session
                .autotype_match("Unique synthetic autotype admission")
                .map(|id| id == uuid)
                .unwrap_or(false),
            allowed,
            "flags={:?}, managed={}, recycled={}, title={}, searching={:?}",
            (root_flag, parent_flag, child_flag, entry_flag),
            f.session
                .require_db()
                .unwrap()
                .entry(f.child_entry)
                .unwrap()
                .fields
                .contains_key(FIELD_WEBSITE_RULES),
            helpers::group_contains(f.session.require_db().unwrap(), f.old_bin, f.child),
            f.session
                .require_db()
                .unwrap()
                .entry(f.child_entry)
                .unwrap()
                .get_title()
                == Some("Unique synthetic autotype admission"),
            f.session
                .require_db()
                .unwrap()
                .group(f.child)
                .unwrap()
                .enable_searching
        );
        assert_eq!(
            f.session
                .autotype_match_candidates("Unique synthetic autotype admission")
                .map(|entries| entries.iter().any(|entry| entry.uuid == uuid))
                .unwrap_or(false),
            allowed
        );
        assert!(f.session.require_db().unwrap() == &before);
        assert!(state(&f.session) == publication);
        f.session.close();
        assert!(f.session.prepare_autotype(&uuid, "{USERNAME}").is_err());
    }
}

#[test]
fn deletion_policy_permanent_entries_validate_deduplicate_and_never_create_a_bin() {
    for route in ["new-bin", "stale-bin", "existing-bin", "recycled-nested"] {
        let mut f = group_delete_fixture(route);
        let before = f.session.require_db().unwrap().clone();
        let publication = state(&f.session);
        f.session
            .delete_entries_with_policy(&[], true, true)
            .unwrap();
        assert!(f.session.require_db().unwrap() == &before);
        assert!(state(&f.session) == publication);
        let ids = vec![
            f.entry.to_string(),
            f.entry.to_string().to_uppercase(),
            f.child_entry.to_string(),
        ];
        let mut invalid = ids.clone();
        invalid.push(uuid::Uuid::nil().to_string());
        assert!(f
            .session
            .delete_entries_with_policy(&invalid, true, true)
            .is_err());
        assert!(f.session.require_db().unwrap() == &before);
        assert!(state(&f.session) == publication);
        f.session
            .delete_entries_with_policy(&ids, true, true)
            .unwrap();
        let db = f.session.require_db().unwrap();
        assert!(db.entry(f.entry).is_none() && db.entry(f.child_entry).is_none());
        assert!(db.meta.recyclebin_uuid == before.meta.recyclebin_uuid);
        assert_eq!(db.num_groups(), before.num_groups());
        assert!(db.deleted_objects.contains_key(&f.entry.uuid()));
        assert!(db.deleted_objects.contains_key(&f.child_entry.uuid()));
        assert!(logical(&f.session, f.survivor) == logical_ref(&before.entry(f.survivor).unwrap()));
        reopen(&f.dir, &mut f.session);
        assert!(f.session.require_db().unwrap().entry(f.entry).is_none());
        assert!(f
            .session
            .require_db()
            .unwrap()
            .entry(f.child_entry)
            .is_none());
    }
}

#[test]
fn deletion_policy_permanent_groups_preserve_survivors_and_clear_removed_meta_after_reopen() {
    for route in ["new-bin", "existing-bin", "bin", "ancestor"] {
        let mut f = group_delete_fixture(if route == "new-bin" {
            "new-bin"
        } else {
            "existing-bin"
        });
        let target = {
            let db = f.session.require_db_mut().unwrap();
            if route == "ancestor" {
                db.group_mut(f.old_bin).unwrap().move_to(f.origin).unwrap();
            }
            let target = match route {
                "bin" => f.old_bin,
                "ancestor" => f.origin,
                _ => f.id,
            };
            db.meta.entry_templates_group = Some(target.uuid());
            db.meta.last_selected_group = Some(target.uuid());
            db.meta.last_top_visible_group = Some(target.uuid());
            target
        };
        let before = f.session.require_db().unwrap().clone();
        let targets = empty_bin_objects(&before, target);
        if matches!(route, "bin" | "ancestor") {
            assert!(f.session.delete_group(&target.to_string()).is_err());
            assert!(f.session.require_db().unwrap() == &before);
        }
        f.session
            .delete_group_with_policy(&target.to_string(), true, true)
            .unwrap();
        let db = f.session.require_db().unwrap();
        assert!(db.group(target).is_none());
        for uuid in targets.into_iter().chain(std::iter::once(target.uuid())) {
            assert!(db.deleted_objects.contains_key(&uuid));
        }
        assert!(db.meta.entry_templates_group.is_none());
        assert!(db.meta.last_selected_group.is_none());
        assert!(db.meta.last_top_visible_group.is_none());
        if matches!(route, "bin" | "ancestor") {
            assert!(db.meta.recyclebin_uuid.is_none());
        } else {
            assert!(db.meta.recyclebin_uuid == before.meta.recyclebin_uuid);
        }
        assert!(logical(&f.session, f.survivor) == logical_ref(&before.entry(f.survivor).unwrap()));
        reopen(&f.dir, &mut f.session);
        let db = f.session.require_db().unwrap();
        assert!(db.group(target).is_none() && db.meta.entry_templates_group.is_none());
        assert!(db.meta.last_selected_group.is_none() && db.meta.last_top_visible_group.is_none());
    }
}

#[test]
fn deletion_policy_permanent_refusal_restores_database_publication_history_and_can_retry() {
    for group in [false, true] {
        let mut f = group_delete_fixture("existing-bin");
        f.session.snapshot().unwrap();
        let selected = f.session.get_entry_history(&f.entry.to_string()).unwrap()[0].clone();
        let before = f.session.require_db().unwrap().clone();
        let published = state(&f.session);
        let path = f.session.path.take();
        let result = if group {
            f.session
                .delete_group_with_policy(&f.id.to_string(), true, true)
        } else {
            f.session.delete_entries_with_policy(
                &[f.entry.to_string(), f.child_entry.to_string()],
                true,
                true,
            )
        };
        f.session.path = path;
        assert!(result.is_err());
        assert!(f.session.require_db().unwrap() == &before);
        assert!(state(&f.session) == published);
        assert!(f
            .session
            .get_history_entry_properties(
                &f.entry.to_string(),
                selected.index,
                &selected.selection_token
            )
            .is_ok());
        if group {
            f.session
                .delete_group_with_policy(&f.id.to_string(), true, true)
                .unwrap();
        } else {
            f.session
                .delete_entries_with_policy(&[f.entry.to_string()], true, true)
                .unwrap();
        }
        assert!(f.session.require_db().unwrap().entry(f.entry).is_none());
        f.session.close();
        assert!(f
            .session
            .delete_group_with_policy(&f.id.to_string(), true, true)
            .is_err());
        assert!(f
            .session
            .delete_entries_with_policy(&[f.entry.to_string()], true, true)
            .is_err());
    }
}

#[test]
fn deletion_policy_collapse_applies_only_to_new_or_replacement_bins_and_survives_reopen() {
    for collapse in [false, true] {
        for group in [false, true] {
            for route in ["new-bin", "stale-bin", "existing-bin"] {
                let mut f = group_delete_fixture(route);
                if route == "existing-bin" {
                    f.session
                        .require_db_mut()
                        .unwrap()
                        .group_mut(f.old_bin)
                        .unwrap()
                        .is_expanded = collapse;
                }
                if group {
                    f.session
                        .delete_group_with_policy(&f.id.to_string(), false, collapse)
                        .unwrap();
                } else {
                    f.session
                        .delete_entries_with_policy(&[f.entry.to_string()], false, collapse)
                        .unwrap();
                }
                let expected = if route == "existing-bin" {
                    collapse
                } else {
                    !collapse
                };
                let bin = helpers::recycle_bin_id(f.session.require_db().unwrap()).unwrap();
                assert_eq!(
                    f.session
                        .require_db()
                        .unwrap()
                        .group(bin)
                        .unwrap()
                        .is_expanded,
                    expected
                );
                reopen(&f.dir, &mut f.session);
                assert_eq!(
                    f.session
                        .require_db()
                        .unwrap()
                        .group(bin)
                        .unwrap()
                        .is_expanded,
                    expected
                );
            }
        }
    }
}

#[test]
fn deletion_policy_explicit_permanent_never_admits_root_or_invalid_group() {
    let mut f = group_delete_fixture("new-bin");
    let root = f.session.require_db().unwrap().root().id();
    for id in [
        "root".to_owned(),
        root.to_string(),
        root.to_string().to_uppercase(),
        uuid::Uuid::nil().to_string(),
    ] {
        let before = f.session.require_db().unwrap().clone();
        let published = state(&f.session);
        assert!(f.session.delete_group_with_policy(&id, true, true).is_err());
        assert!(f.session.require_db().unwrap() == &before);
        assert!(state(&f.session) == published);
    }
}
