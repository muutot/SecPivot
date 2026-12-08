use super::*;
use keepass::db::{EntryId, Times, Value};
use std::cell::Cell;

#[test]
fn tag_repair_changes_only_refused_lists_preserves_nontag_history_and_actual_save_reopen() {
    let (directory, mut session) = fixture();
    let id = add(&mut session, "Synthetic tagged", "synthetic-protected");
    let empty = add(&mut session, "Synthetic empty", "");
    let valid = add(&mut session, "Synthetic valid", "");
    let child;
    {
        let db = session.require_db_mut().unwrap();
        child = db.root_mut().add_group().id();
        db.root_mut().tags = vec![" root;tag ".into()];
        db.group_mut(child).unwrap().tags = vec!["x\ty".into(), "duplicate".into()];
        let mut entry = db.entry_mut(id).unwrap();
        entry.add_attachment("synthetic.bin", Value::protected(vec![0, 1, 255]));
        let mut old = (*entry.as_ref()).clone();
        old.tags = vec!["historic;tag".into()];
        old.history = None;
        entry.history = Some(keepass::db::History::from_entries(vec![old]));
        entry.tags = vec!["one,two".into(), "Case".into(), "Case".into()];
        db.entry_mut(empty).unwrap().tags = vec!["".into()];
        db.entry_mut(valid).unwrap().tags = vec!["".into(), "x".into(), "".into()];
    }
    let mut expected = session.require_db().unwrap().clone();
    expected.root_mut().tags = vec!["root.tag".into()];
    // Official NormalizeTags: deduplicated and naturally sorted.
    expected.group_mut(child).unwrap().tags = vec!["duplicate".into(), "x.y".into()];
    {
        let mut entry = expected.entry_mut(id).unwrap();
        entry.tags = vec!["Case".into(), "one.two".into()];
        entry
            .history
            .as_mut()
            .unwrap()
            .try_visit_tags_mut(|tags| {
                *tags = vec!["historic.tag".into()];
                Ok::<(), ()>(())
            })
            .unwrap();
    }
    expected.entry_mut(empty).unwrap().tags.clear();
    expected.entry_mut(valid).unwrap().tags = vec!["x".into()];
    let revision = session.revision;
    let result = maintenance(&mut session, DatabaseMaintenanceKind::RepairTags);
    assert_eq!((result.deleted, result.changed), (0, 6));
    assert_eq!(session.revision, revision + 1);
    assert!(
        crate::vault::equal_without_journal(session.require_db().unwrap(), &expected),
        "all nontag database state and existing history remain exact"
    );
    assert!(session.dirty);
    session.save().unwrap();
    session.close();
    session
        .open(
            &directory.path().join("synthetic-options.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    let db = session.require_db().unwrap();
    assert_eq!(db.root().tags, ["root.tag"]);
    // Saved and reopened tags follow the official natural order without duplicates.
    assert_eq!(db.group(child).unwrap().tags, ["duplicate", "x.y"]);
    assert_eq!(db.entry(id).unwrap().tags, ["Case", "one.two"]);
    assert_eq!(
        db.entry(id)
            .unwrap()
            .history
            .as_ref()
            .unwrap()
            .get_entries()[0]
            .tags,
        ["historic.tag"]
    );
    assert_eq!(
        db.entry(id)
            .unwrap()
            .attachment_by_name("synthetic.bin")
            .unwrap()
            .get(),
        &vec![0, 1, 255]
    );
    // Official NormalizeTags drops empty items.
    assert_eq!(db.entry(valid).unwrap().tags, ["x"]);
    assert!(db.entry(empty).unwrap().tags.is_empty());
}

#[test]
fn tag_repair_noop_and_refusal_preserve_revision_dirty_history_and_storage_bytes() {
    let (_directory, mut session) = fixture();
    let id = add(&mut session, "Synthetic", "");
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .tags = vec!["valid".into(), "z".into()];
    let before = session.require_db().unwrap().clone();
    let state = (session.revision, session.dirty);
    let path = session.path.clone().unwrap();
    let disk = std::fs::read(&path).unwrap();
    let result = maintenance(&mut session, DatabaseMaintenanceKind::RepairTags);
    assert_eq!((result.deleted, result.changed), (0, 0));
    assert_eq!((session.revision, session.dirty), state);
    assert!(session.require_db().unwrap() == &before);
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .tags = vec![" invalid;tag".into()];
    let before = session.require_db().unwrap().clone();
    let offer = session
        .database_maintenance_offer(session.revision)
        .unwrap();
    let token = uuid::Uuid::parse_str(&offer.token).unwrap();
    assert!(session
        .maintain_database(
            DatabaseMaintenanceKind::RepairTags,
            session.revision + 1,
            token
        )
        .is_err());
    assert!(session
        .maintain_database(
            DatabaseMaintenanceKind::RepairTags,
            session.revision,
            uuid::Uuid::new_v4()
        )
        .is_err());
    let saved_path = session.path.take();
    assert!(session
        .maintain_database(DatabaseMaintenanceKind::RepairTags, session.revision, token)
        .is_err());
    session.path = saved_path;
    assert!(session.require_db().unwrap() == &before);
    assert_eq!((session.revision, session.dirty), state);
    assert_eq!(std::fs::read(path).unwrap(), disk);
    while !session.is_read_only() {
        session.note_save_failure();
    }
    assert!(session
        .maintain_database(DatabaseMaintenanceKind::RepairTags, session.revision, token)
        .is_err());
    assert!(session.require_db().unwrap() == &before);
}

fn fixture() -> (tempfile::TempDir, VaultSession) {
    let directory = tempfile::tempdir().unwrap();
    let mut session = VaultSession::default();
    session
        .create(
            &directory.path().join("synthetic-options.kdbx"),
            "synthetic-master",
            "Aes",
            "Aes256",
            "None",
            None,
        )
        .unwrap();
    (directory, session)
}
fn add(session: &mut VaultSession, title: &str, password: &str) -> EntryId {
    let db = session.require_db_mut().unwrap();
    let id = db.root_mut().add_entry().id();
    let mut entry = db.entry_mut(id).unwrap();
    entry.set_unprotected(FIELD_TITLE, title);
    entry.set_protected(FIELD_PASSWORD, password);
    id
}
fn query(
    session: &VaultSession,
    text: &str,
    passwords: bool,
    deref: bool,
    expired: bool,
) -> QuickFindResult {
    session
        .quick_find(
            text,
            QuickFindOptions {
                search_in_passwords: passwords,
                deref_data: deref,
                exclude_expired: expired,
            },
            session.revision,
            &|| false,
        )
        .unwrap()
}
fn maintenance(
    session: &mut VaultSession,
    kind: DatabaseMaintenanceKind,
) -> DatabaseMaintenanceResult {
    let offer = session
        .database_maintenance_offer(session.revision)
        .unwrap();
    session
        .maintain_database(
            kind,
            offer.revision,
            uuid::Uuid::parse_str(&offer.token).unwrap(),
        )
        .unwrap()
}

#[test]
fn quick_find_password_and_supported_reference_options_return_only_ids_without_mutation() {
    let (_directory, mut session) = fixture();
    let source = add(&mut session, "Synthetic source", "NeedleExpandedValue");
    let reference = add(&mut session, "Synthetic reference", "DifferentPassword");
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(reference)
        .unwrap()
        .set_unprotected(
            FIELD_NOTES,
            format!("{{REF:P@I:{}}}", source.uuid().simple()),
        );
    let baseline = session.require_db().unwrap().clone();
    let revision = session.revision;
    for (passwords, deref, expected) in [
        (false, false, vec![]),
        (true, false, vec![source]),
        (false, true, vec![reference]),
        (true, true, vec![source, reference]),
    ] {
        let result = query(&session, "NeedleExpandedValue", passwords, deref, false);
        let mut actual = result.entry_ids.clone();
        actual.sort();
        let mut expected: Vec<_> = expected.iter().map(|id| id.uuid().to_string()).collect();
        expected.sort();
        assert_eq!(actual, expected);
        let encoded = serde_json::to_string(&result).unwrap();
        assert!(!encoded.contains("NeedleExpandedValue") && !encoded.contains("DifferentPassword"));
        assert!(session.require_db().unwrap() == &baseline);
        assert_eq!(session.revision, revision);
    }
}

#[test]
fn quick_find_respects_search_disabled_groups_recycle_bin_and_expiration() {
    let (_directory, mut session) = fixture();
    let live = add(&mut session, "Synthetic match", "");
    let expired = add(&mut session, "Synthetic match", "");
    let hidden = add(&mut session, "Synthetic match", "");
    let recycled = add(&mut session, "Synthetic match", "");
    let db = session.require_db_mut().unwrap();
    let disabled = db.root_mut().add_group().id();
    db.group_mut(disabled).unwrap().enable_searching = Some(false);
    db.entry_mut(hidden).unwrap().move_to(disabled).unwrap();
    let bin = db.root_mut().add_group().id();
    db.meta.recyclebin_enabled = Some(true);
    db.meta.recyclebin_uuid = Some(bin.uuid());
    db.entry_mut(recycled).unwrap().move_to(bin).unwrap();
    let mut entry = db.entry_mut(expired).unwrap();
    entry.times.expires = Some(true);
    entry.times.expiry = Some(Times::epoch());
    for (exclude, expected) in [(false, vec![live, expired]), (true, vec![live])] {
        let mut actual = query(&session, "Synthetic match", false, false, exclude).entry_ids;
        actual.sort();
        let mut expected: Vec<_> = expected.iter().map(|id| id.uuid().to_string()).collect();
        expected.sort();
        assert_eq!(actual, expected);
    }
}

#[test]
fn quick_find_terms_regex_and_cancelled_or_invalid_requests_never_modify_the_database() {
    let (_directory, mut session) = fixture();
    let matching = add(&mut session, "One exact phrase", "");
    add(&mut session, "Other excluded phrase", "");
    for text in ["\"exact phrase\"", "phrase -excluded", "//one.*phrase//"] {
        assert_eq!(
            query(&session, text, false, false, false).entry_ids,
            vec![matching.uuid().to_string()]
        );
    }
    let baseline = session.require_db().unwrap().clone();
    let options = QuickFindOptions {
        search_in_passwords: false,
        deref_data: false,
        exclude_expired: false,
    };
    assert!(session
        .quick_find("query", options, session.revision + 1, &|| false)
        .is_err());
    for text in [
        "//[broken//".to_owned(),
        "x".repeat(4097),
        "bad\0query".to_owned(),
    ] {
        assert!(session
            .quick_find(&text, options, session.revision, &|| false)
            .is_err());
    }
    let checks = Cell::new(0);
    let cancelled = session.quick_find("phrase", options, session.revision, &|| {
        checks.set(checks.get() + 1);
        checks.get() > 2
    });
    assert_eq!(cancelled.err().as_deref(), Some("QUICK_FIND_CANCELLED"));
    assert!(session.require_db().unwrap() == &baseline);
}

#[test]
fn maintenance_duplicate_detection_distinguishes_custom_fields_and_binary_bytes() {
    let (_directory, mut session) = fixture();
    let first = add(&mut session, "Synthetic duplicate", "synthetic-secret");
    let duplicate = add(&mut session, "Synthetic duplicate", "synthetic-secret");
    let custom = add(&mut session, "Synthetic duplicate", "synthetic-secret");
    let binary = add(&mut session, "Synthetic duplicate", "synthetic-secret");
    for id in [first, duplicate, custom, binary] {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.set_protected("Synthetic custom", "same");
        entry.add_attachment("synthetic.bin", Value::protected(vec![1, 2, 3]));
    }
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(custom)
        .unwrap()
        .set_protected("Synthetic custom", "different");
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(binary).unwrap();
        entry.remove_attachment_by_name("synthetic.bin");
        entry.add_attachment("synthetic.bin", Value::protected(vec![1, 2, 4]));
    }
    let result = maintenance(&mut session, DatabaseMaintenanceKind::DuplicateEntries);
    assert_eq!(result.deleted, 1);
    let db = session.require_db().unwrap();
    assert!(db.entry(custom).is_some() && db.entry(binary).is_some());
    assert_eq!(
        usize::from(db.entry(first).is_some()) + usize::from(db.entry(duplicate).is_some()),
        1
    );
    assert!(!serde_json::to_string(&result)
        .unwrap()
        .contains("synthetic-secret"));
}

#[test]
fn maintenance_duplicate_representative_prefers_live_then_latest_and_later_equal_dates() {
    for case in ["newer", "equal", "unknown", "recycled"] {
        let (directory, mut session) = fixture();
        let first = add(&mut session, "Synthetic duplicate", "");
        let second = add(&mut session, "Synthetic duplicate", "");
        {
            let db = session.require_db_mut().unwrap();
            db.entry_mut(first).unwrap().times.last_modification = Some(Times::epoch());
            db.entry_mut(second).unwrap().times.last_modification = Some(if case == "unknown" {
                chrono::NaiveDate::from_ymd_opt(2999, 12, 28)
                    .unwrap()
                    .and_hms_opt(23, 59, 59)
                    .unwrap()
            } else if case == "newer" || case == "recycled" {
                Times::epoch() + chrono::Duration::seconds(10)
            } else {
                Times::epoch()
            });
            if case == "recycled" {
                let bin = db.root_mut().add_group().id();
                db.meta.recyclebin_enabled = Some(true);
                db.meta.recyclebin_uuid = Some(bin.uuid());
                db.entry_mut(second).unwrap().move_to(bin).unwrap();
            }
        }
        let result = maintenance(&mut session, DatabaseMaintenanceKind::DuplicateEntries);
        assert_eq!(result.deleted, 1);
        let (winner, loser) = if case == "unknown" || case == "recycled" {
            (first, second)
        } else {
            (second, first)
        };
        let db = session.require_db().unwrap();
        assert!(db.entry(winner).is_some() && db.entry(loser).is_none());
        assert!(db.deleted_objects.contains_key(&loser.uuid()));
        session.save().unwrap();
        session.close();
        session
            .open(
                &directory.path().join("synthetic-options.kdbx"),
                "synthetic-master",
                None,
            )
            .unwrap();
        let db = session.require_db().unwrap();
        assert!(db.entry(winner).is_some() && db.entry(loser).is_none());
        assert!(db.deleted_objects.contains_key(&loser.uuid()));
    }
}

#[test]
fn maintenance_empty_groups_removes_empty_ancestry_but_keeps_root_and_occupied_groups() {
    let (directory, mut session) = fixture();
    let db = session.require_db_mut().unwrap();
    let root = db.root().id();
    let empty = db.root_mut().add_group().id();
    let child = db.group_mut(empty).unwrap().add_group().id();
    let occupied = db.root_mut().add_group().id();
    db.group_mut(occupied).unwrap().add_entry();
    let result = maintenance(&mut session, DatabaseMaintenanceKind::EmptyGroups);
    assert_eq!(result.deleted, 2);
    let db = session.require_db().unwrap();
    assert!(db.group(root).is_some() && db.group(occupied).is_some());
    for id in [empty, child] {
        assert!(db.group(id).is_none());
        assert!(db.deleted_objects.contains_key(&id.uuid()));
    }
    session.save().unwrap();
    session.close();
    session
        .open(
            &directory.path().join("synthetic-options.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    let db = session.require_db().unwrap();
    assert!(db.group(root).is_some() && db.group(occupied).is_some());
    assert!(db.group(empty).is_none() && db.group(child).is_none());
}

#[test]
fn maintenance_preserves_icons_used_by_current_and_historical_entry_versions() {
    let (_directory, mut session) = fixture();
    let id = add(&mut session, "Synthetic icons", "");
    let db = session.require_db_mut().unwrap();
    let old = db
        .entry_mut(id)
        .unwrap()
        .set_icon_custom_new(vec![1, 2, 3])
        .id();
    db.entry_mut(id).unwrap().edit_tracking(|tracked| {
        tracked.as_mut().set_icon_custom_new(vec![4, 5, 6]);
    });
    let current = db.entry(id).unwrap().custom_icon().unwrap().id();
    let unused = db.root_mut().set_icon_custom_new(vec![7, 8, 9]).id();
    db.root_mut().set_icon_none();
    assert!(db.custom_icon(unused).is_some());
    let result = maintenance(&mut session, DatabaseMaintenanceKind::UnusedIcons);
    assert_eq!(result.deleted, 1);
    let db = session.require_db().unwrap();
    assert!(db.custom_icon(old).is_some() && db.custom_icon(current).is_some());
    assert!(db.custom_icon(unused).is_none());
}

#[test]
fn maintenance_stale_tokens_readonly_and_failed_snapshot_are_atomic() {
    for kind in [
        DatabaseMaintenanceKind::DuplicateEntries,
        DatabaseMaintenanceKind::EmptyGroups,
        DatabaseMaintenanceKind::UnusedIcons,
    ] {
        let (_directory, mut session) = fixture();
        add(&mut session, "Synthetic duplicate", "");
        add(&mut session, "Synthetic duplicate", "");
        session.require_db_mut().unwrap().root_mut().add_group();
        {
            let db = session.require_db_mut().unwrap();
            db.root_mut().set_icon_custom_new(vec![1, 2, 3]);
            db.root_mut().set_icon_none();
        }
        let baseline = session.require_db().unwrap().clone();
        let revision = session.revision;
        let offer = session.database_maintenance_offer(revision).unwrap();
        let token = uuid::Uuid::parse_str(&offer.token).unwrap();
        assert!(session
            .maintain_database(kind, revision + 1, token)
            .is_err());
        assert!(session
            .maintain_database(kind, revision, uuid::Uuid::new_v4())
            .is_err());
        let path = session.path.take();
        assert!(session.maintain_database(kind, revision, token).is_err());
        session.path = path;
        assert!(session.require_db().unwrap() == &baseline);
        assert_eq!(session.revision, revision);
        while !session.is_read_only() {
            session.note_save_failure();
        }
        assert!(session.maintain_database(kind, revision, token).is_err());
        assert!(session.require_db().unwrap() == &baseline);
        assert_eq!(session.revision, revision);
    }
    assert!(VaultSession::default()
        .database_maintenance_offer(0)
        .is_err());
}

#[test]
fn empty_group_maintenance_may_remove_the_recycle_bin_and_deletion_rebuilds_it() {
    let (_directory, mut session) = fixture();
    let bin = {
        let db = session.require_db_mut().unwrap();
        let bin = db.root_mut().add_group().id();
        db.group_mut(bin).unwrap().name = "Recycle Bin".into();
        db.meta.recyclebin_enabled = Some(true);
        db.meta.recyclebin_uuid = Some(bin.uuid());
        bin.uuid().to_string()
    };
    session.mark_dirty();
    let result = maintenance(&mut session, DatabaseMaintenanceKind::EmptyGroups);
    assert_eq!((result.deleted, result.changed), (1, 0));
    // The tracked removal also clears the meta reference (the official dialog
    // leaves it dangling), so no stale bin pointer survives the maintenance.
    {
        let db = session.require_db().unwrap();
        assert!(db
            .group(keepass::db::GroupId::from_uuid(
                uuid::Uuid::parse_str(&bin).unwrap()
            ))
            .is_none());
        assert!(db.meta.recyclebin_uuid.is_none());
    }
    // A later deletion recreates the bin because recycling stays enabled.
    let id = add(&mut session, "Synthetic", "");
    session.delete_entry(&id.uuid().to_string()).unwrap();
    let db = session.require_db().unwrap();
    let new_bin = keepass::db::GroupId::from_uuid(db.meta.recyclebin_uuid.unwrap());
    assert_ne!(new_bin.to_string(), bin, "the bin is recreated on demand");
    assert!(db.group(new_bin).is_some());
    assert!(db.iter_all_entries().any(|entry| entry.id() == id
        && crate::vault::helpers::group_contains(db, new_bin, entry.parent().id(),)));
}

#[test]
fn old_history_may_empty_a_history_entirely_like_the_official_dialog() {
    let (_directory, mut session) = fixture();
    let id = add(&mut session, "Synthetic", "");
    let old = chrono::DateTime::from_timestamp(1_600_000_000, 0)
        .unwrap()
        .naive_utc();
    {
        let db = session.require_db_mut().unwrap();
        let mut entry = db.entry_mut(id).unwrap();
        let current = entry.clone();
        let versions: Vec<_> = (0..3)
            .map(|index| {
                let mut version = current.clone();
                version.history = None;
                version.times.last_modification = Some(old + chrono::Duration::days(index));
                version
            })
            .collect();
        entry.history = Some(keepass::db::History::from_entries(versions));
    }
    let current = session.require_db().unwrap().entry(id).unwrap().clone();
    let revision = session.revision;
    let offer = session
        .database_maintenance_offer(session.revision)
        .unwrap();
    let result = session
        .maintain_database_with_history_days(
            DatabaseMaintenanceKind::OldHistory,
            offer.revision,
            uuid::Uuid::parse_str(&offer.token).unwrap(),
            Some(1),
        )
        .unwrap();
    assert_eq!((result.deleted, result.changed), (3, 0));
    let db = session.require_db().unwrap();
    let entry = db.entry(id).unwrap();
    assert!(
        entry
            .history
            .as_ref()
            .is_none_or(|history| history.get_entries().is_empty()),
        "the official dialog keeps no minimum version"
    );
    assert_eq!(entry.fields, current.fields);
    assert_eq!(entry.times, current.times);
    assert!(session.revision > revision);
}
