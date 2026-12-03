// Real disposable KDBX sessions; no user vault, provider, clipboard or input.
fn sequence_catalog(session: &VaultSession, target: &str) -> Result<serde_json::Value, String> {
    serde_json::to_value(session.auto_type_sequence_suggestions(target, session.revision,
        session.custom_icon_catalog_origin(session.revision)?)?).map_err(|e| e.to_string())
}

#[test]
fn native_sequences_collect_current_whole_database_configuration_and_exact_dedup() {
    let (_dir, mut session, entry, destination) = fixture();
    {
        let db = session.require_db_mut().unwrap();
        db.root_mut().default_autotype_sequence = Some("  root  ".into());
        let id = helpers::resolve_group_id(db, &destination).unwrap();
        db.group_mut(id).unwrap().default_autotype_sequence = Some("child".into());
        let mut e = db.entry_mut(entry).unwrap();
        e.autotype.as_mut().unwrap().default_sequence = Some("A".into());
        e.autotype.as_mut().unwrap().associations = vec![
            AutoTypeAssociation { window: "window value excluded".into(), sequence: "A".into() },
            AutoTypeAssociation { window: "other".into(), sequence: "a".into() },
            AutoTypeAssociation { window: "other".into(), sequence: " \t ".into() },
        ];
        e.set(FIELD_NOTES, Value::unprotected("not-a-sequence"));
    }
    session.mark_dirty();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    let value = sequence_catalog(&session, &destination).unwrap();
    let sequences = value["sequences"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect::<std::collections::HashSet<_>>();
    assert_eq!(sequences, std::collections::HashSet::from(["{USERNAME}{TAB}{PASSWORD}{ENTER}", "{PASSWORD}", "  root  ", "child", "A", "a", " \t "]));
    assert_eq!(value["groupUuid"], destination);
    assert_eq!(value["groupSequence"], "child");
    assert_eq!(sequence_catalog(&session, "root").unwrap()["groupSequence"], "  root  ");
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), previous);
}

#[test]
fn native_sequences_nearest_nonempty_ancestor_and_readonly_source_are_nonmutating() {
    let (_dir, mut session, _entry, destination) = fixture();
    let leaf = {
        let db = session.require_db_mut().unwrap();
        db.root_mut().default_autotype_sequence = Some(" \t ".into());
        let parent = helpers::resolve_group_id(db, &destination).unwrap();
        let mut g = db.group_mut(parent).unwrap();
        g.default_autotype_sequence = Some(String::new());
        g.add_group().id().to_string()
    };
    session.save_failures = u32::MAX;
    let before = session.require_db().unwrap().clone();
    let value = sequence_catalog(&session, &leaf).unwrap();
    assert_eq!(value["groupSequence"], " \t ");
    assert_eq!(session.require_db().unwrap(), &before);
}

#[test]
fn native_sequences_refuse_stale_revision_lifetime_missing_and_overlarge_raw_values() {
    let (_dir, mut session, entry, _destination) = fixture();
    let revision = session.revision;
    let origin = session.custom_icon_catalog_origin(revision).unwrap();
    assert!(session.auto_type_sequence_suggestions("root", revision + 1, origin).is_err());
    assert!(session.auto_type_sequence_suggestions("root", revision, uuid::Uuid::new_v4()).is_err());
    assert!(sequence_catalog(&session, &uuid::Uuid::new_v4().to_string()).is_err());
    assert!(sequence_catalog(&session, &"x".repeat(37)).is_err());
    for raw in ["x".repeat(65537), "a\0b".into()] {
        session.require_db_mut().unwrap().entry_mut(entry).unwrap().autotype.as_mut().unwrap().default_sequence = Some(raw);
        assert!(sequence_catalog(&session, "root").is_err());
    }
}

#[test]
fn native_inherited_tags_keep_tagged_ancestors_only_in_root_to_parent_order() {
    let (_dir, mut session, _entry, destination) = fixture();
    let (middle, leaf) = {
        let db = session.require_db_mut().unwrap();
        db.root_mut().name = "duplicate".into();
        db.root_mut().tags = vec!["".into(), "  ".into(), "a;b".into(), "dup".into(), "dup".into()];
        let parent = helpers::resolve_group_id(db, &destination).unwrap();
        let middle = db.group_mut(parent).unwrap().add_group().id();
        {
            let mut g = db.group_mut(middle).unwrap();
            g.name = "duplicate".into(); g.tags = vec!["last\nraw".into()];
        }
        let leaf = db.group_mut(middle).unwrap().add_group().id();
        db.group_mut(leaf).unwrap().tags = vec!["own-excluded".into()];
        db.root_mut().add_group().tags = vec!["sibling-excluded".into()];
        (middle, leaf)
    };
    session.save_failures = u32::MAX;
    let before = session.require_db().unwrap().clone();
    let value = group_property_read(&session, &leaf.to_string());
    let inherited = value["group"]["inheritedTags"].as_array().unwrap();
    assert_eq!(inherited.len(), 2);
    assert_eq!(inherited[0]["uuid"], session.require_db().unwrap().root().id().to_string());
    assert_eq!(inherited[0]["tags"], json!(["", "  ", "a;b", "dup", "dup"]));
    assert_eq!(inherited[1]["uuid"], middle.to_string());
    assert_eq!(inherited[1]["tags"], json!(["last\nraw"]));
    assert_eq!(group_property_read(&session, "root")["group"]["inheritedTags"], json!([]));
    assert_eq!(session.require_db().unwrap(), &before);
}

#[test]
fn native_inherited_tag_count_and_aggregate_are_whole_offer_refusals() {
    let (_dir, mut session, _entry, destination) = fixture();
    let revision = session.revision;
    let origin = session.custom_icon_catalog_origin(revision).unwrap();
    session.require_db_mut().unwrap().root_mut().tags = vec![String::new(); 4096];
    assert!(session.group_properties_offer(&destination, revision, origin).is_ok());
    session.require_db_mut().unwrap().root_mut().tags.push(String::new());
    assert!(session.group_properties_offer(&destination, revision, origin).is_err());
    let mut tags = vec!["x".repeat(4096); 256];
    tags[0].truncate(4096 - 36);
    session.require_db_mut().unwrap().root_mut().name.clear();
    session.require_db_mut().unwrap().root_mut().tags = tags;
    assert!(session.group_properties_offer(&destination, revision, origin).is_ok());
    session.require_db_mut().unwrap().root_mut().tags[0].push('x');
    assert!(session.group_properties_offer(&destination, revision, origin).is_err());
}
