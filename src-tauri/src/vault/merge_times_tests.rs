use super::*;
use keepass::db::{GroupId, Times};

fn metadata_times(newer: bool, missing: bool) -> Times {
    let mut times = Times::default();
    times.last_modification = Some(merge_ts(if newer { 50 } else { 40 }));
    times.location_changed = Some(merge_ts(if newer { 70 } else { 80 }));
    if !newer || !missing {
        times.creation = Some(merge_ts(if newer { 2 } else { 1 }));
        times.last_access = Some(merge_ts(if newer { 55 } else { 45 }));
        times.expiry = Some(merge_ts(if newer { 100 } else { 90 }));
        times.expires = Some(newer);
        // Source assignment must not turn this into max(local, source).
        times.usage_count = Some(if newer { 3 } else { 9 });
    }
    times
}

fn metadata_pair(missing: bool) -> (Database, Database, EntryId, GroupId) {
    let (mut base, entry_id) = merge_base_db();
    let group_id = base.root_mut().add_group().id();
    let mut local = base.clone();
    let mut remote = base;
    for (db, newer) in [(&mut local, false), (&mut remote, true)] {
        db.entry_mut(entry_id).unwrap().times = metadata_times(newer, missing);
        let mut group = db.group_mut(group_id).unwrap();
        group.name = "Synthetic metadata group".into();
        group.times = metadata_times(newer, missing);
    }
    (local, remote, entry_id, group_id)
}

fn expected_times(missing: bool) -> Times {
    let mut expected = metadata_times(true, missing);
    expected.location_changed = Some(merge_ts(80));
    expected
}

fn assert_metadata(db: &Database, entry: EntryId, group: GroupId, missing: bool) {
    let expected = expected_times(missing);
    assert_eq!(db.entry(entry).unwrap().times, expected);
    assert_eq!(db.group(group).unwrap().times, expected);
}

#[test]
fn merge_times_newer_metadata_wins_in_both_directions_without_filling_missing_values() {
    for missing in [false, true] {
        let (local, remote, entry, group) = metadata_pair(missing);
        for (a, b) in [(&local, &remote), (&remote, &local)] {
            let before_a = a.clone();
            let before_b = b.clone();
            let merged = merge_databases(a, b).unwrap();
            assert_metadata(&merged, entry, group, missing);
            assert_eq!(a, &before_a);
            assert_eq!(b, &before_b);
            for peer in [a, b] {
                assert_metadata(
                    &merge_databases(&merged, peer).unwrap(),
                    entry,
                    group,
                    missing,
                );
            }
        }
    }
}

#[test]
fn merge_times_metadata_survives_kdbx_reopen_and_repeated_sync() {
    let dir = TempDir::new().unwrap();
    for missing in [false, true] {
        let (local, remote, entry, group) = metadata_pair(missing);
        for (index, (a, b)) in [(&local, &remote), (&remote, &local)]
            .into_iter()
            .enumerate()
        {
            let merged = merge_databases(a, b).unwrap();
            let path = dir
                .path()
                .join(format!("synthetic-metadata-{missing}-{index}.kdbx"));
            save_database(
                &merged,
                &path,
                DatabaseKey::new().with_password("synthetic-only"),
            )
            .unwrap();
            let mut session = VaultSession::default();
            session.open(&path, "synthetic-only", None).unwrap();
            let reopened = session.require_db().unwrap();
            assert_metadata(reopened, entry, group, missing);
            for peer in [a, b] {
                assert_metadata(
                    &merge_databases(reopened, peer).unwrap(),
                    entry,
                    group,
                    missing,
                );
            }
        }
    }
}

#[test]
fn merge_times_content_winner_does_not_override_independent_entry_and_group_moves() {
    for move_newer_content in [false, true] {
        let (mut local, mut remote, entry, group) = metadata_pair(false);
        let target = local.root_mut().add_group().id();
        remote.root_mut().add_group_with_id(target).unwrap().times =
            local.group(target).unwrap().times.clone();
        let mover = if move_newer_content {
            &mut remote
        } else {
            &mut local
        };
        {
            let mut moved = mover.entry_mut(entry).unwrap();
            moved.move_to(target).unwrap();
            moved.times.location_changed = Some(merge_ts(90));
        }
        {
            let mut moved = mover.group_mut(group).unwrap();
            moved.move_to(target).unwrap();
            moved.times.location_changed = Some(merge_ts(90));
        }
        for (a, b) in [(&local, &remote), (&remote, &local)] {
            let merged = merge_databases(a, b).unwrap();
            let mut expected = metadata_times(true, false);
            expected.location_changed = Some(merge_ts(90));
            let current_entry = merged.entry(entry).unwrap();
            let current_group = merged.group(group).unwrap();
            assert_eq!(current_entry.times, expected);
            assert_eq!(current_group.times, expected);
            assert_eq!(current_entry.parent().id(), target);
            assert_eq!(current_group.parent().unwrap().id(), target);
            for peer in [a, b] {
                let repeated = merge_databases(&merged, peer).unwrap();
                assert_eq!(repeated.entry(entry).unwrap().times, expected);
                assert_eq!(repeated.group(group).unwrap().times, expected);
                assert_eq!(repeated.entry(entry).unwrap().parent().id(), target);
                assert_eq!(
                    repeated.group(group).unwrap().parent().unwrap().id(),
                    target
                );
            }
        }
    }
}

#[test]
fn merge_times_source_only_metadata_is_copied_but_newer_deletion_stays_authoritative() {
    let (local, remote, entry, group) = metadata_pair(false);
    let mut absent = local.clone();
    absent.entry_mut(entry).unwrap().remove();
    absent.group_mut(group).unwrap().remove();
    let created = merge_databases(&absent, &remote).unwrap();
    assert_eq!(
        created.entry(entry).unwrap().times,
        metadata_times(true, false)
    );
    assert_eq!(
        created.group(group).unwrap().times,
        metadata_times(true, false)
    );
    absent
        .deleted_objects
        .insert(entry.uuid(), Some(merge_ts(100)));
    absent
        .deleted_objects
        .insert(group.uuid(), Some(merge_ts(100)));
    for (a, b) in [(&absent, &remote), (&remote, &absent)] {
        let merged = merge_databases(a, b).unwrap();
        assert!(merged.entry(entry).is_none());
        assert!(merged.group(group).is_none());
        for peer in [a, b] {
            let repeated = merge_databases(&merged, peer).unwrap();
            assert!(repeated.entry(entry).is_none());
            assert!(repeated.group(group).is_none());
        }
    }
}
