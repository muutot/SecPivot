//! Real synthetic KDBX/session acceptance for the assembled group batch.
use super::*;
use keepass::db::GroupId;
use uuid::Uuid;

fn current_group(session: &VaultSession, id: EntryId) -> GroupId {
    session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .parent()
        .id()
}

#[test]
fn group_duplicate_eight_preferences_copy_complete_values_history_resources_and_reopen() {
    for mask in 0..8 {
        let (dir, mut session, id) = fixture();
        let source = current_group(&session, id);
        let nested = session
            .require_db_mut()
            .unwrap()
            .group_mut(source)
            .unwrap()
            .add_group()
            .id();
        let nested_entry = session
            .require_db_mut()
            .unwrap()
            .group_mut(nested)
            .unwrap()
            .add_entry()
            .id();
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(nested_entry)
            .unwrap()
            .set_protected(FIELD_PASSWORD, "synthetic-nested");
        {
            let mut group = session.require_db_mut().unwrap().group_mut(source).unwrap();
            group.name = "Synthetic group".into();
            group.notes = Some("Complete group metadata".into());
            group.tags = vec!["one".into(), "two".into()];
            group.enable_searching = Some(false);
            group.enable_autotype = Some(false);
            group.default_autotype_sequence = Some("{PASSWORD}".into());
            group.times.creation = Some(Times::epoch());
            group.times.last_access = Some(Times::epoch());
            group.times.location_changed = Some(Times::epoch());
            group.is_expanded = false;
        }
        session.mark_dirty();
        session.save().unwrap();
        let original = session.require_db().unwrap().clone();
        let old_entry = modeled(&session, id);
        let old_nested = modeled(&session, nested_entry);
        let revision = session.revision;
        let options = EntryDuplicationSettings {
            extend_title: mask & 1 != 0,
            create_field_references: mask & 2 != 0,
            copy_history: mask & 4 != 0,
        };
        let suffix = if mask % 2 == 0 { "Copy" } else { "副本" };
        let result = session
            .duplicate_group(
                &source.to_string(),
                &options,
                suffix,
                revision,
                session.history_lifetime,
            )
            .unwrap();
        assert_eq!(result.entry_count, 2);
        assert_eq!(result.state.revision, revision + 1);
        let copy_group = GroupId::from_uuid(Uuid::parse_str(&result.uuid).unwrap());
        assert_ne!(copy_group, source);
        let db = session.require_db().unwrap();
        assert_eq!(*db.group(source).unwrap(), *original.group(source).unwrap());
        assert_eq!(*db.entry(id).unwrap(), *original.entry(id).unwrap());
        assert_eq!(
            *db.entry(nested_entry).unwrap(),
            *original.entry(nested_entry).unwrap()
        );
        let siblings = db.root().group_ids().collect::<Vec<_>>();
        let at = siblings.iter().position(|g| *g == source).unwrap();
        assert_eq!(siblings[at + 1], copy_group);
        let copy = db.group(copy_group).unwrap();
        let old = original.group(source).unwrap();
        assert_eq!(copy.name, old.name);
        assert_eq!(copy.notes, old.notes);
        assert_eq!(copy.tags, old.tags);
        assert_eq!(copy.enable_searching, old.enable_searching);
        assert_eq!(copy.enable_autotype, old.enable_autotype);
        assert_eq!(
            copy.default_autotype_sequence,
            old.default_autotype_sequence
        );
        assert_eq!(copy.custom_data, old.custom_data);
        assert_eq!(copy.is_expanded, old.is_expanded);
        assert_eq!(copy.times.location_changed, old.times.location_changed);
        assert_eq!(copy.times.last_modification, old.times.last_modification);
        assert_ne!(copy.times.creation, old.times.creation);
        let copied_id = copy.entry_ids().next().unwrap();
        let copied_nested = copy.group_ids().next().unwrap();
        let copied_nested_id = db.group(copied_nested).unwrap().entry_ids().next().unwrap();
        assert_ne!(copied_id, id);
        assert_ne!(copied_nested, nested);
        assert_ne!(copied_nested_id, nested_entry);
        for (old_id, new_id, old_value, parent) in [
            (id, copied_id, old_entry, copy_group),
            (nested_entry, copied_nested_id, old_nested, copied_nested),
        ] {
            let copied = modeled(&session, new_id);
            let mut expected = old_value.clone();
            expected["id"] = copied["id"].clone();
            expected["parent"] = json!(parent.to_string());
            for key in ["creation", "last_access"] {
                expected["times"][key] = copied["times"][key].clone();
            }
            if options.extend_title {
                expected["fields"][FIELD_TITLE] = copied["fields"][FIELD_TITLE].clone();
            }
            if options.create_field_references {
                for field in [FIELD_USERNAME, FIELD_PASSWORD] {
                    expected["fields"][field] = copied["fields"][field].clone();
                }
            }
            if options.copy_history {
                if let Some(history) = expected["history"]["entries"].as_array_mut() {
                    for h in history {
                        h["id"] = copied["id"].clone();
                        h["parent"] = copied["parent"].clone();
                    }
                }
            } else {
                expected["history"] = json!({"entries":[]});
            }
            assert_eq!(copied, expected, "mask={mask}");
            if options.extend_title {
                assert_eq!(
                    copied["fields"][FIELD_TITLE]["value"],
                    json!(format!(
                        "{} - {suffix}",
                        old_value["fields"][FIELD_TITLE]["value"]
                            .as_str()
                            .unwrap_or_default()
                    ))
                );
            }
            if options.create_field_references {
                assert_eq!(
                    copied["fields"][FIELD_PASSWORD]["value"],
                    json!(format!(
                        "{{REF:P@I:{}}}",
                        old_id.uuid().simple().to_string().to_uppercase()
                    ))
                );
            }
        }
        let accepted = modeled(&session, copied_id);
        session
            .require_db_mut()
            .unwrap()
            .group_mut(source)
            .unwrap()
            .remove();
        assert_eq!(
            modeled(&session, copied_id),
            accepted,
            "source deletion released copied resource"
        );
        session.mark_dirty();
        session.save().unwrap();
        session.close();
        session
            .open(
                &dir.path().join("synthetic-duplicate.kdbx"),
                "synthetic-master",
                None,
            )
            .unwrap();
        assert_eq!(modeled(&session, copied_id), accepted);
        session.close();
    }
}

#[test]
fn group_duplicate_empty_bin_readonly_stale_and_candidate_rollback_are_atomic() {
    let (_dir, mut session, id) = fixture();
    let source = current_group(&session, id);
    let empty = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_group()
        .id();
    let revision = session.revision;
    let token = session.history_lifetime;
    let result = session
        .duplicate_group(
            &empty.to_string(),
            &EntryDuplicationSettings::default(),
            "Copy",
            revision,
            token,
        )
        .unwrap();
    assert_eq!(result.entry_count, 0);
    for (uuid, rev, lifetime) in [
        (ROOT_GROUP_UUID.to_owned(), session.revision, token),
        (source.to_string(), session.revision + 1, token),
        (source.to_string(), session.revision, Uuid::new_v4()),
        ("missing".into(), session.revision, token),
    ] {
        let before = session.require_db().unwrap().clone();
        let revision = session.revision;
        assert!(session
            .duplicate_group(
                &uuid,
                &EntryDuplicationSettings::default(),
                "Copy",
                rev,
                lifetime
            )
            .is_err());
        assert_eq!(*session.require_db().unwrap(), before);
        assert_eq!(session.revision, revision);
    }
    session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(source.uuid());
    assert!(session
        .duplicate_group(
            &source.to_string(),
            &EntryDuplicationSettings::default(),
            "Copy",
            session.revision,
            token
        )
        .is_err());
    session.require_db_mut().unwrap().meta.recyclebin_uuid = None;
    let before = session.require_db().unwrap().clone();
    let revision = session.revision;
    let dirty = session.dirty;
    let path = session.path.take();
    assert!(session
        .duplicate_group(
            &source.to_string(),
            &EntryDuplicationSettings::default(),
            "Copy",
            revision,
            token
        )
        .is_err());
    assert_eq!(*session.require_db().unwrap(), before);
    assert_eq!(session.revision, revision);
    assert_eq!(session.dirty, dirty);
    session.path = path;
    assert!(session
        .duplicate_group(
            &source.to_string(),
            &EntryDuplicationSettings::default(),
            "Copy",
            revision,
            token
        )
        .is_ok());
    session.save_failures = 3;
    assert!(session
        .duplicate_group(
            &empty.to_string(),
            &EntryDuplicationSettings::default(),
            "Copy",
            session.revision,
            token
        )
        .is_err());
    session.close();
}

#[test]
fn group_sort_direct_recursive_root_bin_slots_ties_and_kdbx_preserve_complete_entries() {
    let (dir, mut session, id) = fixture();
    let source = current_group(&session, id);
    let db = session.require_db_mut().unwrap();
    let mut children = Vec::new();
    for name in ["X10", "X2", "Tie", "Tie", ""] {
        let mut parent = db.group_mut(source).unwrap();
        let mut group = parent.add_group();
        group.name = name.into();
        children.push(group.id());
    }
    let bin = children[2];
    db.meta.recyclebin_uuid = Some(bin.uuid());
    let grand_a = db.group_mut(children[0]).unwrap().add_group().id();
    let grand_b = db.group_mut(children[0]).unwrap().add_group().id();
    db.group_mut(grand_a).unwrap().name = "Z10".into();
    db.group_mut(grand_b).unwrap().name = "Z2".into();
    let entry = modeled(&session, id);
    let token = session.history_lifetime;
    let rev = session.revision;
    let result = session
        .sort_groups(&source.to_string(), GroupSort::Children, rev, token)
        .unwrap();
    assert_eq!(result.changed, 1);
    assert_eq!(result.state.revision, rev + 1);
    let order = session
        .require_db()
        .unwrap()
        .group(source)
        .unwrap()
        .group_ids()
        .collect::<Vec<_>>();
    assert_eq!(order[2], bin);
    assert_eq!(order[0], children[4]);
    assert!(
        order.iter().position(|g| *g == children[1]).unwrap()
            < order.iter().position(|g| *g == children[0]).unwrap()
    );
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .group(children[0])
            .unwrap()
            .group_ids()
            .collect::<Vec<_>>(),
        vec![grand_a, grand_b]
    );
    let result = session
        .sort_groups(
            &source.to_string(),
            GroupSort::Recursive,
            session.revision,
            token,
        )
        .unwrap();
    assert_eq!(result.changed, 1);
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .group(children[0])
            .unwrap()
            .group_ids()
            .collect::<Vec<_>>(),
        vec![grand_b, grand_a]
    );
    assert_eq!(modeled(&session, id), entry);
    let db = session.require_db().unwrap().clone();
    let rev = session.revision;
    let dirty = session.dirty;
    assert_eq!(
        session
            .sort_groups(&source.to_string(), GroupSort::Recursive, rev, token)
            .unwrap()
            .changed,
        0
    );
    assert_eq!(*session.require_db().unwrap(), db);
    assert_eq!(session.revision, rev);
    assert_eq!(session.dirty, dirty);
    assert!(session
        .sort_groups(&bin.to_string(), GroupSort::Recursive, rev, token)
        .is_err());
    session.save().unwrap();
    session.close();
    session
        .open(
            &dir.path().join("synthetic-duplicate.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    assert_eq!(modeled(&session, id), entry);
    session.close();
}

#[test]
fn group_sort_bad_names_readonly_and_snapshot_refusal_publish_nothing() {
    let (_dir, mut session, id) = fixture();
    let source = current_group(&session, id);
    let a = session
        .require_db_mut()
        .unwrap()
        .group_mut(source)
        .unwrap()
        .add_group()
        .id();
    let b = session
        .require_db_mut()
        .unwrap()
        .group_mut(source)
        .unwrap()
        .add_group()
        .id();
    for name in ["nul\0name".to_owned(), "x".repeat(4097)] {
        session.require_db_mut().unwrap().group_mut(a).unwrap().name = name;
        let db = session.require_db().unwrap().clone();
        let rev = session.revision;
        assert!(session
            .sort_groups(
                &source.to_string(),
                GroupSort::Children,
                rev,
                session.history_lifetime
            )
            .is_err());
        assert_eq!(*session.require_db().unwrap(), db);
        assert_eq!(session.revision, rev);
    }
    session.require_db_mut().unwrap().group_mut(a).unwrap().name = "Z10".into();
    session.require_db_mut().unwrap().group_mut(b).unwrap().name = "Z2".into();
    let before = session.require_db().unwrap().clone();
    let rev = session.revision;
    let path = session.path.take();
    assert!(session
        .sort_groups(
            &source.to_string(),
            GroupSort::Children,
            rev,
            session.history_lifetime
        )
        .is_err());
    assert_eq!(*session.require_db().unwrap(), before);
    assert_eq!(session.revision, rev);
    session.path = path;
    session.save_failures = 3;
    assert!(session
        .sort_groups(
            &source.to_string(),
            GroupSort::Children,
            rev,
            session.history_lifetime
        )
        .is_err());
    session.close();
}

#[test]
fn group_expansion_readonly_exact_delta_root_leaf_bin_and_save_reopen_are_non_dirty() {
    let (dir, mut session, id) = fixture();
    let source = current_group(&session, id);
    let child = session
        .require_db_mut()
        .unwrap()
        .group_mut(source)
        .unwrap()
        .add_group()
        .id();
    let bin = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_group()
        .id();
    session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(bin.uuid());
    session
        .require_db_mut()
        .unwrap()
        .group_mut(source)
        .unwrap()
        .is_expanded = true;
    session
        .require_db_mut()
        .unwrap()
        .group_mut(child)
        .unwrap()
        .is_expanded = true;
    session
        .require_db_mut()
        .unwrap()
        .group_mut(bin)
        .unwrap()
        .is_expanded = true;
    session.mark_dirty();
    session.save().unwrap();
    session.save_failures = 3;
    let original = session.require_db().unwrap().clone();
    let entry = modeled(&session, id);
    let rev = session.revision;
    let modified = session.modified_at.clone();
    let offer = session.group_expansion_offer(rev).unwrap();
    assert_eq!(offer.token, session.history_lifetime.to_string());
    let result = session
        .set_group_subtree_expanded(&source.to_string(), false, rev, session.history_lifetime)
        .unwrap();
    assert_eq!(result.changed, 2);
    let delta = serde_json::to_value(result.delta).unwrap();
    assert_eq!(
        delta["groups"],
        json!({source.to_string():false, child.to_string():false})
    );
    assert_eq!(delta["revision"], json!(rev + 1));
    assert_eq!(delta["dirty"], json!(false));
    assert_eq!(delta["readOnly"], json!(true));
    let mut expected = original.clone();
    expected.group_mut(source).unwrap().is_expanded = false;
    expected.group_mut(child).unwrap().is_expanded = false;
    assert_eq!(*session.require_db().unwrap(), expected);
    assert_eq!(session.modified_at, modified);
    assert!(!session.dirty);
    assert_eq!(modeled(&session, id), entry);
    let rev = session.revision;
    assert_eq!(
        session
            .set_group_subtree_expanded(&source.to_string(), false, rev, session.history_lifetime)
            .unwrap()
            .changed,
        0
    );
    assert_eq!(session.revision, rev);
    assert_eq!(
        session
            .set_group_subtree_expanded(&child.to_string(), true, rev, session.history_lifetime)
            .unwrap()
            .changed,
        0
    );
    let result = session
        .set_group_subtree_expanded(ROOT_GROUP_UUID, false, rev, session.history_lifetime)
        .unwrap();
    let delta = serde_json::to_value(result.delta).unwrap();
    assert!(delta["groups"].get(bin.to_string()).is_none());
    assert!(
        session
            .require_db()
            .unwrap()
            .group(bin)
            .unwrap()
            .is_expanded
    );
    assert_eq!(modeled(&session, id), entry);
    session.save_failures = 0;
    session.save().unwrap();
    session.close();
    session
        .open(
            &dir.path().join("synthetic-duplicate.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    assert!(
        !session
            .require_db()
            .unwrap()
            .group(source)
            .unwrap()
            .is_expanded
    );
    assert!(
        !session
            .require_db()
            .unwrap()
            .group(child)
            .unwrap()
            .is_expanded
    );
    session.close();
}

#[test]
fn group_expansion_stale_lifetime_revision_overflow_and_visible_bin_are_guarded() {
    let (_dir, mut session, id) = fixture();
    let source = current_group(&session, id);
    let child = session
        .require_db_mut()
        .unwrap()
        .group_mut(source)
        .unwrap()
        .add_group()
        .id();
    session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(source.uuid());
    let result = session
        .set_group_subtree_expanded(
            &source.to_string(),
            false,
            session.revision,
            session.history_lifetime,
        )
        .unwrap();
    assert!(serde_json::to_value(result.delta).unwrap()["groups"]
        .get(child.to_string())
        .is_some());
    let db = session.require_db().unwrap().clone();
    let rev = session.revision;
    assert!(session
        .set_group_subtree_expanded(&source.to_string(), true, rev + 1, session.history_lifetime)
        .is_err());
    assert!(session
        .set_group_subtree_expanded(&source.to_string(), true, rev, Uuid::new_v4())
        .is_err());
    session.revision = u64::MAX;
    assert!(session
        .set_group_subtree_expanded(
            &source.to_string(),
            true,
            u64::MAX,
            session.history_lifetime
        )
        .is_err());
    assert_eq!(*session.require_db().unwrap(), db);
    session.close();
}

#[test]
fn group_previous_parent_two_way_root_mapping_metadata_resources_and_kdbx_reopen() {
    let (dir, mut session, id) = fixture();
    let source = current_group(&session, id);
    let target = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_group()
        .id();
    let child = session
        .require_db_mut()
        .unwrap()
        .group_mut(source)
        .unwrap()
        .add_group()
        .id();
    let entry = modeled(&session, id);
    let root = session.require_db().unwrap().root().id();
    session
        .move_group(&source.to_string(), &target.to_string(), None)
        .unwrap();
    let state = serde_json::to_value(session.snapshot().unwrap()).unwrap();
    let rendered = state["root"]["children"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["uuid"] == target.to_string())
        .unwrap();
    assert_eq!(
        rendered["children"][0]["previousParentUuid"],
        json!(ROOT_GROUP_UUID)
    );
    for expected_parent in [root, target, root] {
        let old_parent = session
            .require_db()
            .unwrap()
            .group(source)
            .unwrap()
            .parent()
            .unwrap()
            .id();
        let old_child = (*session.require_db().unwrap().group(child).unwrap()).clone();
        let rev = session.revision;
        let result = session
            .move_group_previous_parent(&source.to_string(), rev, session.history_lifetime)
            .unwrap();
        assert_eq!(result.changed, 1);
        assert_eq!(result.state.revision, rev + 1);
        let group = session.require_db().unwrap().group(source).unwrap();
        assert_eq!(group.parent().unwrap().id(), expected_parent);
        assert_eq!(group.previous_parent().unwrap().id(), old_parent);
        assert_eq!(
            *session.require_db().unwrap().group(child).unwrap(),
            old_child
        );
        assert_eq!(modeled(&session, id), entry);
    }
    session.save().unwrap();
    session.close();
    session
        .open(
            &dir.path().join("synthetic-duplicate.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .group(source)
            .unwrap()
            .parent()
            .unwrap()
            .id(),
        root
    );
    assert_eq!(modeled(&session, id), entry);
    session.close();
}

#[test]
fn group_previous_parent_missing_root_stale_bin_readonly_and_snapshot_rollback_refuse_atomically() {
    let (_dir, mut session, id) = fixture();
    let source = current_group(&session, id);
    for uuid in [
        ROOT_GROUP_UUID.to_owned(),
        source.to_string(),
        "missing".into(),
    ] {
        let before = session.require_db().unwrap().clone();
        assert!(session
            .move_group_previous_parent(&uuid, session.revision, session.history_lifetime)
            .is_err());
        assert_eq!(*session.require_db().unwrap(), before);
    }
    let target = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_group()
        .id();
    session
        .move_group(&source.to_string(), &target.to_string(), None)
        .unwrap();
    let before = session.require_db().unwrap().clone();
    let rev = session.revision;
    let modified = session.modified_at.clone();
    let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
    let path = session.path.take();
    assert!(session
        .move_group_previous_parent(&source.to_string(), rev, session.history_lifetime)
        .is_err());
    assert_eq!(*session.require_db().unwrap(), before);
    assert_eq!(session.revision, rev);
    assert_eq!(session.modified_at, modified);
    assert_eq!(
        serde_json::to_value(&session.cached_snapshot).unwrap(),
        cache
    );
    session.path = path;
    assert!(session
        .move_group_previous_parent(&source.to_string(), rev + 1, session.history_lifetime)
        .is_err());
    assert!(session
        .move_group_previous_parent(&source.to_string(), rev, Uuid::new_v4())
        .is_err());
    session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(target.uuid());
    assert!(session
        .move_group_previous_parent(&source.to_string(), rev, session.history_lifetime)
        .is_err());
    session.require_db_mut().unwrap().meta.recyclebin_uuid = None;
    session.save_failures = 3;
    assert!(session
        .move_group_previous_parent(&source.to_string(), rev, session.history_lifetime)
        .is_err());
    session.close();
}
