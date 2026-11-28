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

fn group_times_base() -> (Database, GroupId) {
    let mut db = Database::new();
    let id = {
        let mut root = db.root_mut();
        let mut group = root.add_group();
        group.name = "Synthetic group metadata".into();
        group.id()
    };
    let mut times = Times::default();
    times.creation = Some(merge_ts(0));
    times.last_modification = Some(merge_ts(40));
    times.last_access = Some(merge_ts(0));
    times.expires = Some(false);
    times.usage_count = Some(0);
    times.location_changed = Some(merge_ts(0));
    db.root_mut().times = times.clone();
    db.group_mut(id).unwrap().times = times;
    (db, id)
}

fn assert_group_times_conflict(a: &Database, b: &Database) {
    let before_a = a.clone();
    let before_b = b.clone();
    let error = merge_databases(a, b).expect_err("group metadata conflict must refuse");
    assert!(error.contains("分组") && error.contains("同一时间戳"));
    assert_eq!(a, &before_a);
    assert_eq!(b, &before_b);
}

#[test]
fn group_times_same_timestamp_creation_and_expiration_conflicts_are_not_ignored() {
    for root in [false, true] {
        for variant in 0..5 {
            let (base, child) = group_times_base();
            let id = if root { base.root().id() } else { child };
            let mut source = base.clone();
            {
                let mut group = source.group_mut(id).unwrap();
                match variant {
                    0 => group.times.creation = Some(merge_ts(2)),
                    1 => group.times.creation = None,
                    2 => group.times.expiry = Some(merge_ts(60)),
                    3 => group.times.expires = Some(true),
                    _ => group.times.expires = None,
                }
            }
            for (a, b) in [(&base, &source), (&source, &base)] {
                assert_group_times_conflict(a, b);
            }
        }
    }
}

#[test]
fn group_times_expiration_conflicts_still_refuse_after_kdbx_reopen() {
    let dir = TempDir::new().unwrap();
    let (base, id) = group_times_base();
    let mut source = base.clone();
    source.group_mut(id).unwrap().times.expires = Some(true);
    source.group_mut(id).unwrap().times.expiry = Some(merge_ts(60));
    let mut sessions = [VaultSession::default(), VaultSession::default()];
    for (index, db) in [&base, &source].into_iter().enumerate() {
        let path = dir
            .path()
            .join(format!("synthetic-group-conflict-{index}.kdbx"));
        save_database(
            db,
            &path,
            DatabaseKey::new().with_password("synthetic-only"),
        )
        .unwrap();
        sessions[index].open(&path, "synthetic-only", None).unwrap();
    }
    for (a, b) in [(0, 1), (1, 0)] {
        assert_group_times_conflict(
            sessions[a].require_db().unwrap(),
            sessions[b].require_db().unwrap(),
        );
    }
}

#[test]
fn group_times_access_usage_and_independent_moves_do_not_conflict() {
    for different_parent in [false, true] {
        let (mut base, id) = group_times_base();
        let target = base.root_mut().add_group().id();
        let mut source = base.clone();
        {
            let mut group = source.group_mut(id).unwrap();
            if different_parent {
                group.move_to(target).unwrap();
            }
            group.times.last_access = Some(merge_ts(50));
            group.times.usage_count = Some(9);
            group.times.location_changed = Some(merge_ts(90));
        }
        let expected_parent = if different_parent {
            target
        } else {
            base.root().id()
        };
        for (a, b) in [(&base, &source), (&source, &base)] {
            let merged = merge_databases(a, b).unwrap();
            for db in [
                &merged,
                &merge_databases(&merged, a).unwrap(),
                &merge_databases(&merged, b).unwrap(),
            ] {
                let group = db.group(id).unwrap();
                assert_eq!(group.parent().unwrap().id(), expected_parent);
                assert_eq!(group.times.location_changed, Some(merge_ts(90)));
                assert_eq!(group.times.creation, Some(merge_ts(0)));
                assert_eq!(group.times.expiry, None);
                assert_eq!(group.times.expires, Some(false));
            }
        }
    }
}

#[test]
fn group_times_recycle_bin_metadata_stays_excluded_from_conflict_detection() {
    let (mut local, id) = group_times_base();
    let bin = add_bin(&mut local);
    local.group_mut(id).unwrap().move_to(bin).unwrap();
    local.group_mut(id).unwrap().times.location_changed = Some(merge_ts(50));
    let mut source = local.clone();
    source.group_mut(id).unwrap().times.creation = Some(merge_ts(2));
    source.group_mut(id).unwrap().times.expires = Some(true);
    source.group_mut(id).unwrap().times.expiry = Some(merge_ts(60));
    for (a, b) in [(&local, &source), (&source, &local)] {
        let merged = merge_databases(a, b).unwrap();
        assert_eq!(merged.group(id).unwrap().times, a.group(id).unwrap().times);
        assert_eq!(merged.group(id).unwrap().parent().unwrap().id(), bin);
    }
}

#[test]
fn group_times_remote_conflict_preserves_uploaded_bytes_mirror_and_dirty_session() {
    let dir = TempDir::new().unwrap();
    let (base, id) = group_times_base();
    let path = dir.path().join("seed.kdbx");
    save_database(
        &base,
        &path,
        DatabaseKey::new().with_password("synthetic-only"),
    )
    .unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let storage = crate::remote::MemoryStorage::default();
    storage.put("vaults/seed.kdbx", &bytes).unwrap();
    let local_dir = dir.path().join("mirror");
    let mut session = VaultSession::default();
    session
        .open_remote(
            Arc::new(storage.clone()),
            "vaults/seed.kdbx",
            "synthetic-only",
            None,
            RemoteMode::SaveLocal,
            &local_dir,
            3,
            DEFAULT_BACKUP_TEMPLATE,
        )
        .unwrap();
    {
        let mut group = session.require_db_mut().unwrap().group_mut(id).unwrap();
        group.times.expires = Some(true);
        group.times.expiry = Some(merge_ts(60));
    }
    session.mark_dirty();
    let before = session.require_db().unwrap().clone();
    let flags = (
        session.dirty,
        session.revision,
        session.status_revision,
        session.save_failures,
    );
    let hash = session.remote.as_ref().unwrap().base_hash;
    let mirror = local_dir.join("seed.kdbx");
    let mirror_bytes = std::fs::read(&mirror).unwrap();
    let error = persist_remote_merge(session.prepare_remote_merge().unwrap())
        .err()
        .expect("group metadata conflict must stop before persistence");
    assert!(error.message.contains("分组") && error.message.contains("同一时间戳"));
    assert!(!error.persist_failure);
    assert_eq!(storage.get("vaults/seed.kdbx").unwrap(), bytes);
    assert_eq!(std::fs::read(&mirror).unwrap(), mirror_bytes);
    assert_eq!(std::fs::read_dir(&local_dir).unwrap().count(), 1);
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (
            session.dirty,
            session.revision,
            session.status_revision,
            session.save_failures
        ),
        flags
    );
    assert_eq!(session.remote.as_ref().unwrap().base_hash, hash);
}
