//! Synthetic group relocation/order tests; never access a user vault.
use super::*;
use keepass::db::{GroupId, Times, Value};
use tempfile::TempDir;

fn setup() -> (TempDir, PathBuf, VaultSession, GroupId, GroupId, GroupId) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("synthetic-group-move.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-test-only", "Aes", "Aes256", "None", None)
        .unwrap();
    let db = session.require_db_mut().unwrap();
    let a = db.root_mut().add_group().id();
    let b = db.root_mut().add_group().id();
    let child = db.group_mut(a).unwrap().add_group().id();
    db.group_mut(a).unwrap().notes = Some("Synthetic note".into());
    db.group_mut(a).unwrap().enable_searching = Some(false);
    db.group_mut(child).unwrap().name = "Synthetic child".into();
    session.mark_dirty();
    session.save().unwrap();
    (dir, path, session, a, b, child)
}

#[test]
fn group_move_reorders_and_persists_without_rewriting_sibling_provenance() {
    let (_dir, path, mut session, a, b, child) = setup();
    let original = session.require_db().unwrap().clone();
    let state = session
        .move_group(&b.to_string(), ROOT_GROUP_UUID, Some(&a.to_string()))
        .unwrap();
    assert!(state.dirty);
    assert_eq!(
        state
            .root
            .children
            .iter()
            .map(|g| g.uuid.clone())
            .collect::<Vec<_>>(),
        vec![b.to_string(), a.to_string()]
    );
    let db = session.require_db().unwrap();
    assert_eq!(*db.group(a).unwrap(), *original.group(a).unwrap());
    assert_eq!(*db.group(child).unwrap(), *original.group(child).unwrap());
    assert_eq!(
        db.group(b).unwrap().previous_parent().map(|g| g.id()),
        original.group(b).unwrap().previous_parent().map(|g| g.id())
    );
    assert!(db.group(b).unwrap().times.location_changed.is_some());
    session.save().unwrap();
    session.close();
    let state = session.open(&path, "synthetic-test-only", None).unwrap();
    assert_eq!(
        state
            .root
            .children
            .iter()
            .map(|g| g.uuid.clone())
            .collect::<Vec<_>>(),
        vec![b.to_string(), a.to_string()]
    );
    session.close();
}

#[test]
fn group_move_reparents_whole_subtree_and_returns_to_root_after_reopen() {
    let (_dir, path, mut session, a, b, child) = setup();
    let db = session.require_db_mut().unwrap();
    let entry = db.group_mut(child).unwrap().add_entry().id();
    {
        let mut e = db.entry_mut(entry).unwrap();
        e.fields
            .insert("Title".into(), Value::Unprotected("Synthetic entry".into()));
        e.fields.insert(
            "Password".into(),
            Value::Protected(Box::new("synthetic-value".to_owned()).into()),
        );
        e.add_attachment(
            "synthetic.txt",
            Value::protected(b"synthetic attachment".to_vec()),
        );
        e.track_changes().fields.insert(
            "Notes".into(),
            Value::Unprotected("Synthetic change".into()),
        );
    }
    let original = session.require_db().unwrap().clone();
    session
        .move_group(&a.to_string(), &b.to_string(), None)
        .unwrap();
    let db = session.require_db().unwrap();
    assert_eq!(db.group(a).unwrap().parent().unwrap().id(), b);
    assert_eq!(
        db.group(a).unwrap().previous_parent().unwrap().id(),
        db.root().id()
    );
    assert_eq!(*db.group(child).unwrap(), *original.group(child).unwrap());
    assert_eq!(*db.entry(entry).unwrap(), *original.entry(entry).unwrap());
    assert_eq!(db.group(b).unwrap().times, original.group(b).unwrap().times);
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-test-only", None).unwrap();
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .group(a)
            .unwrap()
            .parent()
            .unwrap()
            .id(),
        b
    );
    session
        .move_group(&a.to_string(), ROOT_GROUP_UUID, Some(&b.to_string()))
        .unwrap();
    session.save().unwrap();
    session.close();
    let state = session.open(&path, "synthetic-test-only", None).unwrap();
    assert_eq!(state.root.children[0].uuid, a.to_string());
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(entry)
            .unwrap()
            .history
            .as_ref()
            .unwrap()
            .get_entries()
            .len(),
        1
    );
    session.close();
}

#[test]
fn group_move_rejects_cycles_missing_targets_bin_and_read_only_atomically() {
    let (_dir, _path, mut session, a, b, child) = setup();
    let original = session.require_db().unwrap().clone();
    let state = serde_json::to_value(session.snapshot().unwrap()).unwrap();
    for (source, target, before) in [
        (a.to_string(), child.to_string(), None),
        (a.to_string(), a.to_string(), None),
        (ROOT_GROUP_UUID.into(), b.to_string(), None),
        (a.to_string(), "missing".into(), None),
        (a.to_string(), b.to_string(), Some(child.to_string())),
        (a.to_string(), ROOT_GROUP_UUID.into(), Some(a.to_string())),
    ] {
        assert!(session
            .move_group(&source, &target, before.as_deref())
            .is_err());
        assert_eq!(*session.require_db().unwrap(), original);
        assert_eq!(
            serde_json::to_value(session.snapshot().unwrap()).unwrap(),
            state
        );
    }
    session.require_db_mut().unwrap().meta.recyclebin_uuid = Some(b.uuid());
    assert!(session
        .move_group(&a.to_string(), &b.to_string(), None)
        .is_err());
    assert!(session
        .move_group(&b.to_string(), ROOT_GROUP_UUID, None)
        .is_err());
    while !session.is_read_only() {
        session.note_save_failure();
    }
    assert!(session
        .move_group(&a.to_string(), ROOT_GROUP_UUID, None)
        .is_err());
    session.close();
    assert!(session
        .move_group(&a.to_string(), ROOT_GROUP_UUID, None)
        .is_err());
}

#[test]
fn group_move_equivalent_order_is_clean_and_preserves_location_time() {
    let (_dir, _path, mut session, a, b, _child) = setup();
    let original = session.require_db().unwrap().clone();
    let revision = session.revision;
    let state = session
        .move_group(&a.to_string(), ROOT_GROUP_UUID, Some(&b.to_string()))
        .unwrap();
    assert!(!state.dirty);
    assert_eq!(state.revision, revision);
    assert_eq!(*session.require_db().unwrap(), original);
    // A real same-parent order change must not fabricate previous-parent provenance.
    session
        .require_db_mut()
        .unwrap()
        .group_mut(a)
        .unwrap()
        .times
        .location_changed = Some(Times::now());
    session
        .move_group(&a.to_string(), ROOT_GROUP_UUID, None)
        .unwrap();
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .group(a)
            .unwrap()
            .previous_parent()
            .map(|g| g.id()),
        original.group(a).unwrap().previous_parent().map(|g| g.id())
    );
    session.close();
}
mod sibling_reorder_acceptance {
    use super::*;
    use crate::vault::GroupReorder;
    use uuid::Uuid;

    #[test]
    fn group_reorder_four_directions_keep_complete_candidates_and_reopen_kdbx() {
        for nested in [false, true] {
            let (_dir, path, mut session, a, b, child) = setup();
            let parent = if nested {
                a
            } else {
                session.require_db().unwrap().root().id()
            };
            let db = session.require_db_mut().unwrap();
            let c = db.group_mut(parent).unwrap().add_group().id();
            let d = db.group_mut(parent).unwrap().add_group().id();
            let entry = db.group_mut(child).unwrap().add_entry().id();
            {
                let mut e = db.entry_mut(entry).unwrap();
                e.set_protected(FIELD_PASSWORD, "synthetic-reorder-value");
                e.add_attachment(
                    "fixture.txt",
                    Value::protected(b"synthetic reorder attachment".to_vec()),
                );
                e.track_changes()
                    .set_unprotected(FIELD_NOTES, "Synthetic history");
            }
            session.mark_dirty();
            session.save().unwrap();
            for movement in [
                GroupReorder::Top,
                GroupReorder::Up,
                GroupReorder::Down,
                GroupReorder::Bottom,
            ] {
                let original = session.require_db().unwrap().clone();
                let mut order = original
                    .group(parent)
                    .unwrap()
                    .groups()
                    .map(|g| g.id())
                    .collect::<Vec<_>>();
                let position = order.len() / 2;
                let moved = order[position];
                let destination = match movement {
                    GroupReorder::Top => 0,
                    GroupReorder::Up => position - 1,
                    GroupReorder::Down => (position + 1).min(order.len() - 1),
                    GroupReorder::Bottom => order.len() - 1,
                };
                order.remove(position);
                order.insert(destination, moved);
                let revision = session.revision;
                let result = session
                    .reorder_group(
                        &moved.to_string(),
                        movement,
                        revision,
                        session.history_lifetime,
                    )
                    .unwrap();
                assert_eq!(result.changed, usize::from(destination != position));
                assert_eq!(
                    result.state.revision,
                    revision + u64::from(destination != position)
                );
                let db = session.require_db().unwrap();
                assert_eq!(
                    db.group(parent)
                        .unwrap()
                        .groups()
                        .map(|g| g.id())
                        .collect::<Vec<_>>(),
                    order
                );
                assert_eq!(*db.entry(entry).unwrap(), *original.entry(entry).unwrap());
                for id in [a, b, child, c, d] {
                    if id != moved && id != parent {
                        assert_eq!(*db.group(id).unwrap(), *original.group(id).unwrap());
                    }
                }
                assert_eq!(
                    db.group(moved).unwrap().previous_parent().map(|g| g.id()),
                    original
                        .group(moved)
                        .unwrap()
                        .previous_parent()
                        .map(|g| g.id())
                );
            }
            let order = session
                .require_db()
                .unwrap()
                .group(parent)
                .unwrap()
                .groups()
                .map(|g| g.id())
                .collect::<Vec<_>>();
            session.save().unwrap();
            session.close();
            session.open(&path, "synthetic-test-only", None).unwrap();
            let db = session.require_db().unwrap();
            assert_eq!(
                db.group(parent)
                    .unwrap()
                    .groups()
                    .map(|g| g.id())
                    .collect::<Vec<_>>(),
                order
            );
            assert_eq!(db.entry(entry).unwrap().attachments().count(), 1);
            assert_eq!(
                db.entry(entry)
                    .unwrap()
                    .history
                    .as_ref()
                    .unwrap()
                    .get_entries()
                    .len(),
                1
            );
            session.close();
        }
    }

    #[test]
    fn group_reorder_boundaries_and_single_child_keep_all_bytes_clean() {
        let (_dir, _path, mut session, a, b, child) = setup();
        for (id, movement) in [
            (a, GroupReorder::Top),
            (a, GroupReorder::Up),
            (b, GroupReorder::Down),
            (b, GroupReorder::Bottom),
            (child, GroupReorder::Top),
            (child, GroupReorder::Up),
            (child, GroupReorder::Down),
            (child, GroupReorder::Bottom),
        ] {
            let db = session.require_db().unwrap().clone();
            let revision = session.revision;
            let dirty = session.dirty;
            let result = session
                .reorder_group(
                    &id.to_string(),
                    movement,
                    revision,
                    session.history_lifetime,
                )
                .unwrap();
            assert_eq!(result.changed, 0);
            assert_eq!(session.revision, revision);
            assert_eq!(session.dirty, dirty);
            assert_eq!(*session.require_db().unwrap(), db);
        }
    }

    #[test]
    fn group_reorder_interleaved_bin_and_refusals_are_atomic() {
        let (_dir, _path, mut session, a, bin, child) = setup();
        let db = session.require_db_mut().unwrap();
        db.meta.recyclebin_uuid = Some(bin.uuid());
        let c = db.root_mut().add_group().id();
        let deleted = db.group_mut(bin).unwrap().add_group().id();
        let before = session.require_db().unwrap().clone();
        let revision = session.revision;
        let lifetime = session.history_lifetime;
        for (id, rev, token) in [
            (ROOT_GROUP_UUID.to_string(), revision, lifetime),
            (bin.to_string(), revision, lifetime),
            (deleted.to_string(), revision, lifetime),
            ("missing".into(), revision, lifetime),
            (a.to_string(), revision + 1, lifetime),
            (a.to_string(), revision, Uuid::new_v4()),
        ] {
            assert!(session
                .reorder_group(&id, GroupReorder::Top, rev, token)
                .is_err());
            assert_eq!(*session.require_db().unwrap(), before);
            assert_eq!(session.revision, revision);
        }
        let result = session
            .reorder_group(&c.to_string(), GroupReorder::Top, revision, lifetime)
            .unwrap();
        assert_eq!(result.changed, 1);
        assert_eq!(
            *session.require_db().unwrap().group(bin).unwrap(),
            *before.group(bin).unwrap()
        );
        assert_eq!(
            *session.require_db().unwrap().group(child).unwrap(),
            *before.group(child).unwrap()
        );
        assert_eq!(
            result.state.root.children.last().unwrap().uuid,
            bin.to_string()
        );
        let before = session.require_db().unwrap().clone();
        let revision = session.revision;
        session.save_failures = 3;
        assert!(session.is_read_only());
        assert!(session
            .reorder_group(&a.to_string(), GroupReorder::Top, revision, lifetime)
            .is_err());
        assert_eq!(*session.require_db().unwrap(), before);
        session.close();
        assert!(session
            .reorder_group(&a.to_string(), GroupReorder::Up, revision, lifetime)
            .is_err());
    }

    #[test]
    fn group_reorder_deserialization_accepts_only_four_exact_modes() {
        for mode in ["top", "up", "down", "bottom"] {
            assert!(serde_json::from_value::<GroupReorder>(serde_json::json!(mode)).is_ok());
        }
        for mode in ["Top", "delete", "", "reorder-top"] {
            assert!(serde_json::from_value::<GroupReorder>(serde_json::json!(mode)).is_err());
        }
        for value in [
            serde_json::Value::Null,
            serde_json::json!(1),
            serde_json::json!({}),
        ] {
            assert!(serde_json::from_value::<GroupReorder>(value).is_err());
        }
    }
}
