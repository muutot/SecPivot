use super::*;

#[test]
fn empty_field_snapshot_hints_are_direct_sorted_nonreserved_and_do_not_disclose_protected_values() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected("Empty protected", "");
        entry.set_unprotected("Empty public", "");
        entry.set_protected("Nonempty protected", "synthetic-private-value");
        entry.set_unprotected("Nonempty public", "synthetic-public-value");
        entry.set_protected(FIELD_PASSWORD, "synthetic-password-value");
        entry.set_unprotected(FIELD_OTP, "");
        entry.set_unprotected("", "");
    }
    let before = session.export_xml_content().unwrap();
    let revision = session.revision;
    let entry = session.require_db().unwrap().entry(id).unwrap();
    let snapshot = serialize::build_entry(&entry, ROOT_GROUP_UUID);
    assert_eq!(
        snapshot.empty_custom_fields,
        ["Empty protected", "Empty public"]
    );
    assert!(snapshot.has_password);
    let wire = serde_json::to_string(&snapshot).unwrap();
    assert!(!wire.contains("synthetic-private-value"));
    assert!(!wire.contains("synthetic-password-value"));
    assert!(wire.contains("synthetic-public-value"));
    assert_eq!(session.revision, revision);
    assert_eq!(session.export_xml_content().unwrap(), before);
}

#[test]
fn linked_or_invalid_custom_field_emptiness_remains_unknown_and_survives_synthetic_save_reopen() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_unprotected("Alias", "");
        entry.set_protected("Direct empty", "");
        let links = LinkedFieldSet {
            version: 1,
            links: vec![LinkedField {
                name: "Alias".into(),
                target: LinkedFieldTarget::Field {
                    name: FIELD_PASSWORD.into(),
                },
            }],
        };
        entry.set_protected(FIELD_LINKED_FIELDS, links.as_json().unwrap().as_str());
    }
    let before = session.export_xml_content().unwrap();
    let snapshot = serialize::build_entry(
        &session.require_db().unwrap().entry(id).unwrap(),
        ROOT_GROUP_UUID,
    );
    assert_eq!(snapshot.empty_custom_fields, ["Direct empty"]);
    assert_eq!(session.export_xml_content().unwrap(), before);
    session.save().unwrap();
    let path = session.path.clone().unwrap();
    session.close();
    session
        .open(std::path::Path::new(&path), "synthetic-master", None)
        .unwrap();
    let snapshot = serialize::build_entry(
        &session.require_db().unwrap().entry(id).unwrap(),
        ROOT_GROUP_UUID,
    );
    assert_eq!(snapshot.empty_custom_fields, ["Direct empty"]);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_LINKED_FIELDS, "malformed");
    let snapshot = serialize::build_entry(
        &session.require_db().unwrap().entry(id).unwrap(),
        ROOT_GROUP_UUID,
    );
    assert!(snapshot.empty_custom_fields.is_empty());
    assert!(snapshot
        .custom_fields
        .iter()
        .all(|field| field.protected && field.value.is_empty()));
}

#[test]
fn string_field_names_are_present_sorted_public_metadata_and_survive_native_save_reopen() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.fields.clear();
        entry.set_unprotected(FIELD_TITLE, "Public title");
        entry.set_unprotected(FIELD_USERNAME, "");
        entry.set_protected(FIELD_PASSWORD, "synthetic-password-value");
        entry.set_unprotected(FIELD_URL, "");
        entry.set_protected("Empty protected", "");
        entry.set_protected("Private custom", "synthetic-private-custom-value");
        entry.set_protected("Linked alias", "synthetic-stored-alias-value");
        entry.set_unprotected("", "empty-name-value");
        for name in [
            FIELD_OTP,
            FIELD_FAVORITE,
            FIELD_ORIGINAL_GROUP,
            FIELD_WEBSITE_RULES,
        ] {
            entry.set_protected(name, "synthetic-internal-value");
        }
        entry.set_protected(
            FIELD_LINKED_FIELDS,
            LinkedFieldSet {
                version: 1,
                links: vec![LinkedField {
                    name: "Linked alias".into(),
                    target: LinkedFieldTarget::Field {
                        name: FIELD_PASSWORD.into(),
                    },
                }],
            }
            .as_json()
            .unwrap()
            .as_str(),
        );
    }
    session.mark_dirty();
    let expected = [
        "Empty protected",
        "Linked alias",
        "Password",
        "Private custom",
        "Title",
        "URL",
        "UserName",
    ];
    let before = session.export_xml_content().unwrap();
    let revision = session.revision;
    let state = session.snapshot_without_icons().unwrap();
    let wire = serde_json::to_value(&state).unwrap();
    assert_eq!(
        state.root.children[0].entries[0].string_field_names,
        expected
    );
    assert_eq!(
        wire["root"]["children"][0]["entries"][0]["stringFieldNames"],
        serde_json::json!(expected)
    );
    let encoded = wire.to_string();
    for value in [
        "synthetic-password-value",
        "synthetic-private-custom-value",
        "synthetic-stored-alias-value",
        "synthetic-internal-value",
        "empty-name-value",
    ] {
        assert!(!encoded.contains(value));
    }
    assert_eq!(session.export_xml_content().unwrap(), before);
    assert_eq!(session.revision, revision);
    let delta = session.toggle_favorite_delta(&id.to_string()).unwrap();
    let delta_wire = serde_json::to_value(delta).unwrap();
    assert_eq!(delta_wire["kind"], "favorite");
    assert!(delta_wire.get("stringFieldNames").is_none());
    assert_eq!(
        session.snapshot_without_icons().unwrap().root.children[0].entries[0].string_field_names,
        expected
    );
    session.save().unwrap();
    let path = session.path.clone().unwrap();
    session.close();
    session
        .open(std::path::Path::new(&path), "synthetic-master", None)
        .unwrap();
    assert_eq!(
        session.snapshot_without_icons().unwrap().root.children[0].entries[0].string_field_names,
        expected
    );
    assert!(!session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .fields
        .contains_key(FIELD_NOTES));
}

#[test]
fn string_field_names_serialize_authoritative_empty_arrays_without_inventing_standard_keys() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.fields.clear();
        entry.set_unprotected("", "");
        entry.set_unprotected(FIELD_FAVORITE, "");
    }
    session.mark_dirty();
    let snapshot = session.snapshot_without_icons().unwrap();
    let public = &snapshot.root.children[0].entries[0];
    assert!(public.string_field_names.is_empty());
    let wire = serde_json::to_value(public).unwrap();
    assert_eq!(wire["stringFieldNames"], serde_json::json!([]));
    assert!(wire.get("password").is_none());
    session.save().unwrap();
    let path = session.path.clone().unwrap();
    session.close();
    session
        .open(std::path::Path::new(&path), "synthetic-master", None)
        .unwrap();
    assert!(
        session.snapshot_without_icons().unwrap().root.children[0].entries[0]
            .string_field_names
            .is_empty()
    );
}

#[test]
fn native_tag_metadata_clones_literal_entry_parent_and_root_arrays_without_mutating_values() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    let root_tags = vec![
        " Root tag ".to_owned(),
        "a,b;c".to_owned(),
        "".to_owned(),
        "Root tag".to_owned(),
    ];
    let parent_tags = vec!["Parent tag".to_owned(), "Parent tag".to_owned()];
    let own_tags = vec![
        "two words".to_owned(),
        "Entry,tag;value".to_owned(),
        "".to_owned(),
    ];
    {
        let db = session.require_db_mut().unwrap();
        db.root_mut().tags = root_tags.clone();
        let parent = db.root().groups().next().unwrap().id();
        db.group_mut(parent).unwrap().tags = parent_tags.clone();
        db.entry_mut(id).unwrap().tags = own_tags.clone();
    }
    session.mark_dirty();
    let before = session.require_db().unwrap().clone();
    assert!(
        session.export_xml_content().is_err(),
        "literal tags refuse lossy XML export"
    );
    let revision = session.revision;
    let state = session.snapshot_without_icons().unwrap();
    assert_eq!(state.root.tag_names, root_tags);
    assert_eq!(state.root.children[0].tag_names, parent_tags);
    assert_eq!(state.root.children[0].entries[0].tag_names, own_tags);
    let wire = serde_json::to_value(&state).unwrap();
    assert_eq!(wire["root"]["tagNames"], serde_json::json!(root_tags));
    assert_eq!(
        wire["root"]["children"][0]["entries"][0]["tagNames"],
        serde_json::json!(own_tags)
    );
    assert!(session.export_xml_content().is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(session.revision, revision);
}

#[test]
fn representable_native_tags_and_authoritative_empty_arrays_survive_actual_kdbx_reopen() {
    let (_dir, mut session, id) = autotype_matching_tests::fixture();
    {
        let db = session.require_db_mut().unwrap();
        db.root_mut().tags = vec!["Root tag".into(), "Case".into(), "case".into()];
        let parent = db.root().groups().next().unwrap().id();
        db.group_mut(parent).unwrap().tags.clear();
        db.entry_mut(id).unwrap().tags = vec!["two words".into(), "Entry-tag".into()];
    }
    session.mark_dirty();
    let before = session.snapshot_without_icons().unwrap();
    assert_eq!(
        serde_json::to_value(&before).unwrap()["root"]["children"][0]["tagNames"],
        serde_json::json!([])
    );
    session.save().unwrap();
    let path = session.path.clone().unwrap();
    session.close();
    session
        .open(std::path::Path::new(&path), "synthetic-master", None)
        .unwrap();
    let after = session.snapshot_without_icons().unwrap();
    assert_eq!(after.root.tag_names, before.root.tag_names);
    assert!(after.root.children[0].tag_names.is_empty());
    assert_eq!(
        after.root.children[0].entries[0].tag_names,
        before.root.children[0].entries[0].tag_names
    );
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .tags
        .clear();
    session.mark_dirty();
    let empty = session.snapshot_without_icons().unwrap();
    assert_eq!(
        serde_json::to_value(&empty).unwrap()["root"]["children"][0]["entries"][0]["tagNames"],
        serde_json::json!([])
    );
}
