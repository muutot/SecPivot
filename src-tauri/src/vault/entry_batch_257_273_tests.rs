//! Real encrypted KDBX/session acceptance for entry batch 257–273.
use super::*;
use keepass::db::GroupId;
use uuid::Uuid;

fn parent(session: &VaultSession, id: EntryId) -> GroupId {
    session.require_db().unwrap().entry(id).unwrap().parent_id()
}
fn add_entry(session: &mut VaultSession, group: GroupId) -> EntryId {
    let id = session
        .require_db_mut()
        .unwrap()
        .group_mut(group)
        .unwrap()
        .add_entry()
        .id();
    let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
    entry.set_unprotected(FIELD_TITLE, "Equal synthetic title");
    entry.times.creation = Some(Times::epoch());
    entry.times.last_access = Some(Times::epoch());
    entry.times.last_modification = Some(Times::epoch());
    entry.times.location_changed = Some(Times::epoch());
    id
}
fn order(session: &VaultSession, group: GroupId) -> Vec<EntryId> {
    session
        .require_db()
        .unwrap()
        .group(group)
        .unwrap()
        .entry_ids()
        .collect()
}
fn assert_content_preserved(before: &serde_json::Value, after: &serde_json::Value, movement: bool) {
    let mut expected = before.clone();
    expected["times"]["location_changed"] = after["times"]["location_changed"].clone();
    if movement {
        expected["parent"] = after["parent"].clone();
        expected["previousParent"] = after["previousParent"].clone();
    }
    assert_eq!(*after, expected);
}

fn expected_after_reopen(mut expected: serde_json::Value, owner: GroupId) -> serde_json::Value {
    let owner = json!(owner.uuid().to_string());
    assert_eq!(expected["parent"], owner);
    fn bind_history_owner(expected: &mut serde_json::Value, owner: &serde_json::Value) {
        if expected["history"].is_null() {
            return;
        }
        for historical in expected["history"]["entries"].as_array_mut().unwrap() {
            // XML stores no parent field; loading binds every history path to
            // its live owner's known destination without changing other data.
            historical["parent"] = owner.clone();
            bind_history_owner(historical, owner);
        }
    }
    bind_history_owner(&mut expected, &owner);
    expected
}

#[test]
fn entry_saved_order_four_movements_match_fixed_vectors_preserve_all_values_and_kdbx() {
    use crate::vault::EntryReorder;
    for (movement, indices) in [
        (EntryReorder::Top, vec![1, 3, 0, 2, 4]),
        (EntryReorder::Up, vec![1, 0, 3, 2, 4]),
        (EntryReorder::Down, vec![0, 2, 1, 4, 3]),
        (EntryReorder::Bottom, vec![0, 2, 4, 1, 3]),
    ] {
        let (dir, mut session, id) = fixture();
        let group = parent(&session, id);
        let mut ids = vec![id];
        for _ in 0..4 {
            ids.push(add_entry(&mut session, group));
        }
        session.mark_dirty();
        session.save().unwrap();
        let before = ids
            .iter()
            .map(|id| modeled(&session, *id))
            .collect::<Vec<_>>();
        let groups = session
            .require_db()
            .unwrap()
            .root()
            .group_ids()
            .map(|g| {
                (
                    g,
                    (*session.require_db().unwrap().group(g).unwrap()).clone(),
                )
            })
            .collect::<Vec<_>>();
        let revision = session.revision;
        let selected = vec![ids[3].to_string(), ids[1].to_string(), ids[3].to_string()];
        let result = session
            .reorder_entries(&selected, movement, revision, session.history_lifetime)
            .unwrap();
        assert_eq!(result.changed, 2);
        assert_eq!(result.state.revision, revision + 1);
        assert!(result.state.dirty);
        assert_eq!(
            order(&session, group),
            indices.iter().map(|i| ids[*i]).collect::<Vec<_>>()
        );
        let mut common = None;
        for (i, id) in ids.iter().enumerate() {
            let after = modeled(&session, *id);
            if i == 1 || i == 3 {
                assert_content_preserved(&before[i], &after, false);
                let now = session
                    .require_db()
                    .unwrap()
                    .entry(*id)
                    .unwrap()
                    .times
                    .location_changed;
                assert!(now > Some(Times::epoch()));
                if let Some(common) = common {
                    assert_eq!(now, common);
                } else {
                    common = Some(now);
                }
            } else {
                assert_eq!(after, before[i]);
            }
        }
        for (g, original) in groups {
            if g != group {
                assert_eq!(*session.require_db().unwrap().group(g).unwrap(), original);
            }
        }
        let accepted = ids
            .iter()
            .map(|id| modeled(&session, *id))
            .collect::<Vec<_>>();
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
            order(&session, group),
            indices.iter().map(|i| ids[*i]).collect::<Vec<_>>()
        );
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(modeled(&session, *id), accepted[i]);
        }
        session.close();
    }
}
#[test]
fn entry_order_whole_selection_boundary_noops_and_root_keep_clean_revision_times() {
    use crate::vault::EntryReorder;
    let (_dir, mut session, id) = fixture();
    let root = session.require_db().unwrap().root().id();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .move_to(root)
        .unwrap();
    let second = add_entry(&mut session, root);
    let third = add_entry(&mut session, root);
    session.mark_dirty();
    session.save().unwrap();
    for (movement, selected) in [
        (EntryReorder::Up, vec![id.to_string(), third.to_string()]),
        (EntryReorder::Down, vec![id.to_string(), third.to_string()]),
        (EntryReorder::Top, vec![id.to_string()]),
        (EntryReorder::Bottom, vec![third.to_string()]),
        (
            EntryReorder::Top,
            vec![third.to_string(), second.to_string(), id.to_string()],
        ),
    ] {
        let db = session.require_db().unwrap().clone();
        let revision = session.revision;
        let dirty = session.dirty;
        let result = session
            .reorder_entries(&selected, movement, revision, session.history_lifetime)
            .unwrap();
        assert_eq!(result.changed, 0);
        assert_eq!(*session.require_db().unwrap(), db);
        assert_eq!(session.revision, revision);
        assert_eq!(session.dirty, dirty);
    }
    let result = session
        .reorder_entries(
            &[second.to_string()],
            EntryReorder::Top,
            session.revision,
            session.history_lifetime,
        )
        .unwrap();
    assert_eq!(result.changed, 1);
    assert_eq!(order(&session, root), vec![second, id, third]);
    session.close();
}
#[test]
fn entry_order_real_kdbx_default_nil_bin_is_unassigned_without_metadata_rewrite() {
    use crate::vault::EntryReorder;
    let (dir, mut session, id) = fixture();
    let group = parent(&session, id);
    let second = add_entry(&mut session, group);
    session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(Uuid::nil());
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
    assert_eq!(
        session.require_db().unwrap().meta.recyclebin_uuid,
        Some(Uuid::nil())
    );
    let result = session
        .reorder_entries(
            &[second.to_string()],
            EntryReorder::Top,
            session.revision,
            session.history_lifetime,
        )
        .unwrap();
    assert_eq!(result.changed, 1);
    assert_eq!(order(&session, group), vec![second, id]);
    assert_eq!(
        session.require_db().unwrap().meta.recyclebin_uuid,
        Some(Uuid::nil())
    );
    session.close();
}
#[test]
fn entry_move_mixed_sources_same_parent_duplicates_root_exact_append_and_reopen() {
    let (dir, mut session, id) = fixture();
    let source = parent(&session, id);
    let root = session.require_db().unwrap().root().id();
    let target = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_group()
        .id();
    let same = add_entry(&mut session, target);
    let second = add_entry(&mut session, source);
    let root_entry = add_entry(&mut session, root);
    let source_before = modeled(&session, id);
    let second_before = modeled(&session, second);
    let same_before = modeled(&session, same);
    let root_before = modeled(&session, root_entry);
    let revision = session.revision;
    let result = session
        .move_entries_to_group(
            &[
                same.to_string(),
                second.to_string(),
                id.to_string(),
                second.to_string(),
                root_entry.to_string(),
            ],
            &target.to_string(),
            revision,
            session.history_lifetime,
        )
        .unwrap();
    assert_eq!(result.changed, 3);
    assert_eq!(result.state.revision, revision + 1);
    assert_eq!(order(&session, target), vec![same, second, id, root_entry]);
    assert!(order(&session, source).is_empty());
    assert!(order(&session, root).is_empty());
    assert_eq!(modeled(&session, same), same_before);
    let now = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .times
        .location_changed;
    for (entry_id, before, outgoing) in [
        (id, source_before, source),
        (second, second_before, source),
        (root_entry, root_before, root),
    ] {
        let after = modeled(&session, entry_id);
        assert_content_preserved(&before, &after, true);
        let entry = session.require_db().unwrap().entry(entry_id).unwrap();
        assert_eq!(entry.parent_id(), target);
        assert_eq!(entry.previous_parent().unwrap().id(), outgoing);
        assert_eq!(entry.times.location_changed, now);
    }
    let accepted = [same, second, id, root_entry]
        .into_iter()
        .map(|id| expected_after_reopen(modeled(&session, id), target))
        .collect::<Vec<_>>();
    session.save().unwrap();
    session.close();
    session
        .open(
            &dir.path().join("synthetic-duplicate.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    assert_eq!(order(&session, target), vec![same, second, id, root_entry]);
    for (i, entry_id) in [same, second, id, root_entry].iter().enumerate() {
        assert_eq!(modeled(&session, *entry_id), accepted[i]);
    }
    let result = session
        .move_entries_to_group(
            &[id.to_string()],
            ROOT_GROUP_UUID,
            session.revision,
            session.history_lifetime,
        )
        .unwrap();
    assert_eq!(result.changed, 1);
    assert_eq!(parent(&session, id), root);
    session.close();
}
#[test]
fn entry_move_complete_noop_preserves_revision_dirty_provenance_and_complete_database() {
    let (_dir, mut session, id) = fixture();
    let group = parent(&session, id);
    let original = session.require_db().unwrap().clone();
    let revision = session.revision;
    let dirty = session.dirty;
    let result = session
        .move_entries_to_group(
            &[id.to_string(), id.to_string()],
            &group.to_string(),
            revision,
            session.history_lifetime,
        )
        .unwrap();
    assert_eq!(result.changed, 0);
    assert_eq!(session.revision, revision);
    assert_eq!(session.dirty, dirty);
    assert_eq!(*session.require_db().unwrap(), original);
    session.close();
}
#[test]
fn entry_previous_parent_mixed_destinations_toggle_provenance_and_save_reopen() {
    let (dir, mut session, id) = fixture();
    let source = parent(&session, id);
    let previous = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .previous_parent()
        .unwrap()
        .id();
    let root = session.require_db().unwrap().root().id();
    let root_entry = add_entry(&mut session, root);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(root_entry)
        .unwrap()
        .move_to(source)
        .unwrap();
    let other = add_entry(&mut session, source);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(other)
        .unwrap()
        .move_to(previous)
        .unwrap();
    let before = [id, root_entry, other]
        .into_iter()
        .map(|id| modeled(&session, id))
        .collect::<Vec<_>>();
    let revision = session.revision;
    let result = session
        .move_entries_previous_parent(
            &[
                other.to_string(),
                root_entry.to_string(),
                id.to_string(),
                other.to_string(),
            ],
            revision,
            session.history_lifetime,
        )
        .unwrap();
    assert_eq!(result.changed, 3);
    assert_eq!(result.state.revision, revision + 1);
    for (i, (entry_id, expected_parent, expected_previous)) in [
        (id, previous, source),
        (root_entry, root, source),
        (other, source, previous),
    ]
    .into_iter()
    .enumerate()
    {
        let entry = session.require_db().unwrap().entry(entry_id).unwrap();
        assert_eq!(entry.parent_id(), expected_parent);
        assert_eq!(entry.previous_parent().unwrap().id(), expected_previous);
        assert_content_preserved(&before[i], &modeled(&session, entry_id), true);
    }
    let rendered = serde_json::to_value(session.snapshot().unwrap()).unwrap();
    let root_dto = rendered["root"]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["uuid"] == root_entry.to_string())
        .unwrap();
    assert_eq!(root_dto["previousParentUuid"], json!(source.to_string()));
    session
        .move_entries_previous_parent(
            &[root_entry.to_string()],
            session.revision,
            session.history_lifetime,
        )
        .unwrap();
    let dto = serde_json::to_value(session.snapshot().unwrap()).unwrap();
    let source_dto = dto["root"]["children"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["uuid"] == source.to_string())
        .unwrap();
    assert_eq!(
        source_dto["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["uuid"] == root_entry.to_string())
            .unwrap()["previousParentUuid"],
        json!(ROOT_GROUP_UUID)
    );
    let accepted = [(id, previous), (root_entry, source), (other, source)]
        .into_iter()
        .map(|(id, owner)| expected_after_reopen(modeled(&session, id), owner))
        .collect::<Vec<_>>();
    session.save().unwrap();
    session.close();
    session
        .open(
            &dir.path().join("synthetic-duplicate.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    for (i, id) in [id, root_entry, other].iter().enumerate() {
        assert_eq!(modeled(&session, *id), accepted[i]);
    }
    session.close();
}
#[test]
fn entry_native_selection_stale_readonly_invalid_and_bin_refusals_are_atomic() {
    use crate::vault::EntryReorder;
    for action in ["reorder", "previous", "move"] {
        let (_dir, mut session, id) = fixture();
        let source = parent(&session, id);
        let target = session
            .require_db_mut()
            .unwrap()
            .root_mut()
            .add_group()
            .id();
        let other = add_entry(&mut session, target);
        for kind in [
            "empty",
            "invalid",
            "missing",
            "tooMany",
            "stale",
            "lifetime",
            "readonly",
            "sourceBin",
            "rootBin",
            "missingBin",
        ] {
            if action == "previous" && kind == "missingBin" {
                continue;
            }
            session.save_failures = 0;
            session.require_db_mut().unwrap().meta.recyclebin_uuid = None;
            let mut ids = vec![id.to_string()];
            let mut revision = session.revision;
            let mut lifetime = session.history_lifetime;
            if kind == "empty" {
                ids.clear();
            }
            if kind == "invalid" {
                ids.push("not-an-id".into());
            }
            if kind == "missing" {
                ids.push(Uuid::new_v4().to_string());
            }
            if kind == "tooMany" {
                ids = vec![id.to_string(); 10_001];
            }
            if kind == "stale" {
                revision += 1;
            }
            if kind == "lifetime" {
                lifetime = Uuid::new_v4();
            }
            if kind == "readonly" {
                session.save_failures = 3;
            }
            if kind == "sourceBin" {
                session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(source.uuid());
            }
            if kind == "rootBin" {
                let root = session.require_db().unwrap().root().id();
                session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(root.uuid());
            }
            if kind == "missingBin" {
                session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(Uuid::new_v4());
            }
            let original = session.require_db().unwrap().clone();
            let old_revision = session.revision;
            let dirty = session.dirty;
            let refused = match action {
                "reorder" => session
                    .reorder_entries(&ids, EntryReorder::Bottom, revision, lifetime)
                    .is_err(),
                "previous" => session
                    .move_entries_previous_parent(&ids, revision, lifetime)
                    .is_err(),
                _ => session
                    .move_entries_to_group(&ids, &target.to_string(), revision, lifetime)
                    .is_err(),
            };
            assert!(refused, "{action}/{kind}");
            assert_eq!(*session.require_db().unwrap(), original);
            assert_eq!(session.revision, old_revision);
            assert_eq!(session.dirty, dirty);
        }
        session.save_failures = 0;
        session.require_db_mut().unwrap().meta.recyclebin_uuid = None;
        if action == "reorder" {
            assert!(session
                .reorder_entries(
                    &[id.to_string(), other.to_string()],
                    EntryReorder::Top,
                    session.revision,
                    session.history_lifetime
                )
                .is_err());
        }
        session.close();
    }
}
#[test]
fn entry_move_absent_nil_and_actual_bin_targets_are_validated_without_rewriting_metadata() {
    for bin in [None, Some(Uuid::nil())] {
        let (_dir, mut session, id) = fixture();
        let target = session
            .require_db_mut()
            .unwrap()
            .root_mut()
            .add_group()
            .id();
        session.require_db_mut().unwrap().meta.recyclebin_uuid = bin;
        assert_eq!(
            session
                .move_entries_to_group(
                    &[id.to_string()],
                    &target.to_string(),
                    session.revision,
                    session.history_lifetime
                )
                .unwrap()
                .changed,
            1
        );
        assert_eq!(session.require_db().unwrap().meta.recyclebin_uuid, bin);
        session.close();
    }
    let (_dir, mut session, id) = fixture();
    let target = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_group()
        .id();
    let nested = session
        .require_db_mut()
        .unwrap()
        .group_mut(target)
        .unwrap()
        .add_group()
        .id();
    session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(target.uuid());
    for destination in [target, nested] {
        let before = session.require_db().unwrap().clone();
        assert!(session
            .move_entries_to_group(
                &[id.to_string()],
                &destination.to_string(),
                session.revision,
                session.history_lifetime
            )
            .is_err());
        assert_eq!(*session.require_db().unwrap(), before);
    }
    session.close();
}
#[test]
fn entry_previous_missing_current_and_recycled_destinations_refuse_entire_selection() {
    let (_dir, mut session, id) = fixture();
    let source = parent(&session, id);
    let other = add_entry(&mut session, source);
    let before = session.require_db().unwrap().clone();
    assert!(session
        .move_entries_previous_parent(
            &[id.to_string(), other.to_string()],
            session.revision,
            session.history_lifetime
        )
        .is_err());
    assert_eq!(*session.require_db().unwrap(), before);
    let previous = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .previous_parent()
        .unwrap()
        .id();
    session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(previous.uuid());
    let before = session.require_db().unwrap().clone();
    assert!(session
        .move_entries_previous_parent(
            &[id.to_string()],
            session.revision,
            session.history_lifetime
        )
        .is_err());
    assert_eq!(*session.require_db().unwrap(), before);
    session.close();
}
