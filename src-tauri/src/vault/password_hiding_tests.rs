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
