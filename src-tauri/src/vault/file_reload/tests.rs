use super::*;
use crate::vault::{GroupInput, RemoteMode, VaultSessions, ROOT_GROUP_UUID};
use std::path::Path;
use tempfile::TempDir;

fn fixture() -> (TempDir, PathBuf, VaultSession) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("synthetic.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-key", "Aes", "Aes256", "None", None)
        .unwrap();
    (dir, path, session)
}
fn add(session: &mut VaultSession, name: &str) {
    session
        .add_group(&GroupInput {
            parent_uuid: Some(ROOT_GROUP_UUID.into()),
            icon: None,
            name: name.into(),
        })
        .unwrap();
}
fn external(path: &Path, name: &str) {
    let mut other = VaultSession::default();
    other.open(path, "synthetic-key", None).unwrap();
    add(&mut other, name);
    other.save().unwrap();
    other.close();
}
fn offer(session: &mut VaultSession) -> FileReloadResult {
    let ticket = session.prepare_file_check().unwrap();
    let changed = check_file(&ticket).unwrap().unwrap();
    let job = session.prepare_file_reload(&ticket, changed).unwrap();
    session
        .stage_file_reload(ticket, reload_file(job).unwrap())
        .unwrap()
}

#[test]
fn unchanged_files_skip_reload_and_open_save_and_save_as_track_exact_bytes() {
    let (dir, path, mut session) = fixture();
    assert!(check_file(&session.prepare_file_check().unwrap())
        .unwrap()
        .is_none());
    add(&mut session, "saved");
    session.save().unwrap();
    assert_eq!(
        session.local_base_hash,
        Some(crate::crypto::sha256_bytes(&std::fs::read(&path).unwrap()))
    );
    assert!(check_file(&session.prepare_file_check().unwrap())
        .unwrap()
        .is_none());
    let target = dir.path().join("saved-as.kdbx");
    session.save_as(&target).unwrap();
    assert!(check_file(&session.prepare_file_check().unwrap())
        .unwrap()
        .is_none());
    session.close();
    assert!(session.local_base_hash.is_none());
    session.open(&target, "synthetic-key", None).unwrap();
    assert!(check_file(&session.prepare_file_check().unwrap())
        .unwrap()
        .is_none());
    session.close();
}

#[test]
fn clean_reload_is_staged_then_adopted_once_without_writing_or_changing_credentials() {
    let (_dir, path, mut session) = fixture();
    external(&path, "external");
    let bytes = std::fs::read(&path).unwrap();
    let old_lifetime = session.history_lifetime;
    let ready = offer(&mut session);
    assert_eq!(ready.status, ReloadStatus::Ready);
    assert!(ready.state.is_none());
    assert!(session.state().unwrap().unwrap().root.children.is_empty());
    let token = ready.token.unwrap();
    let result = session.apply_file_reload(&token).unwrap();
    assert_eq!(result.status, ReloadStatus::Reloaded);
    assert!(!result.state.unwrap().dirty);
    assert_eq!(
        session.state().unwrap().unwrap().root.children[0].name,
        "external"
    );
    assert_ne!(session.history_lifetime, old_lifetime);
    assert_eq!(session.password.as_deref(), Some("synthetic-key"));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert!(session.apply_file_reload(&token).is_err());
    session.close();
}

#[test]
fn dirty_reload_merges_both_versions_in_memory_and_keeps_unsaved_status() {
    let (_dir, path, mut session) = fixture();
    add(&mut session, "unsaved local");
    external(&path, "external");
    let bytes = std::fs::read(&path).unwrap();
    let token = offer(&mut session).token.unwrap();
    let result = session.apply_file_reload(&token).unwrap();
    assert_eq!(result.status, ReloadStatus::Merged);
    let state = result.state.unwrap();
    assert!(state.dirty);
    assert_eq!(state.root.children.len(), 2);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert!(check_file(&session.prepare_file_check().unwrap())
        .unwrap()
        .is_none());
    session.save().unwrap();
    session.close();
    assert_eq!(
        session
            .open(&path, "synthetic-key", None)
            .unwrap()
            .root
            .children
            .len(),
        2
    );
    session.close();
}

#[test]
fn equal_timestamp_conflicts_keep_unsaved_content_and_never_publish_a_candidate() {
    let (_dir, path, mut session) = fixture();
    add(&mut session, "original");
    session.save().unwrap();
    let id = session.state().unwrap().unwrap().root.children[0]
        .uuid
        .clone();
    let mut other = VaultSession::default();
    other.open(&path, "synthetic-key", None).unwrap();
    session.rename_group(&id, "local change").unwrap();
    other.rename_group(&id, "external change").unwrap();
    let at = chrono::DateTime::from_timestamp(1_700_000_000, 0)
        .unwrap()
        .naive_utc();
    let group = crate::vault::helpers::parse_group_id(&id).unwrap();
    session
        .db
        .as_mut()
        .unwrap()
        .group_mut(group)
        .unwrap()
        .times
        .last_modification = Some(at);
    other
        .db
        .as_mut()
        .unwrap()
        .group_mut(group)
        .unwrap()
        .times
        .last_modification = Some(at);
    other.save().unwrap();
    other.close();
    let ticket = session.prepare_file_check().unwrap();
    let changed = check_file(&ticket).unwrap().unwrap();
    let result = reload_file(session.prepare_file_reload(&ticket, changed).unwrap());
    assert_eq!(result.err().unwrap(), CONFLICT);
    assert!(session.pending_file_reload.is_none());
    assert!(session.dirty);
    assert_eq!(
        session.state().unwrap().unwrap().root.children[0].name,
        "local change"
    );
    session.close();
}

#[test]
fn damaged_or_new_key_files_never_replace_the_live_database_or_degrade_saving() {
    let (_dir, path, mut session) = fixture();
    add(&mut session, "unsaved");
    let revision = session.revision;
    for new_key in [false, true] {
        if new_key {
            let mut replacement = VaultSession::default();
            replacement
                .create(
                    &path,
                    "different-synthetic-key",
                    "Aes",
                    "Aes256",
                    "None",
                    None,
                )
                .unwrap();
            replacement.close();
        } else {
            std::fs::write(&path, b"damaged synthetic file").unwrap();
        }
        let ticket = session.prepare_file_check().unwrap();
        let changed = check_file(&ticket).unwrap().unwrap();
        let prepared = session.prepare_file_reload(&ticket, changed);
        if new_key {
            assert_eq!(reload_file(prepared.unwrap()).err().unwrap(), INVALID);
        } else {
            assert_eq!(
                prepared.err().unwrap(),
                crate::vault::open_file::VERSION_INVALID
            );
        }
        assert_eq!(session.revision, revision);
        assert_eq!(session.state().unwrap().unwrap().root.children.len(), 1);
        assert_eq!(session.save_failures, 0);
    }
    session.close();
}

#[test]
fn edits_replacement_expiry_and_wrong_tokens_refuse_candidates() {
    let (_dir, path, mut session) = fixture();
    external(&path, "external");
    let ticket = session.prepare_file_check().unwrap();
    let changed = check_file(&ticket).unwrap().unwrap();
    let result = reload_file(session.prepare_file_reload(&ticket, changed).unwrap()).unwrap();
    add(&mut session, "concurrent edit");
    assert!(session.stage_file_reload(ticket, result).is_err());
    let token = offer(&mut session).token.unwrap();
    assert!(session.apply_file_reload("wrong-token").is_err());
    assert!(session.pending_file_reload.is_some());
    session.pending_file_reload.as_mut().unwrap().created -= std::time::Duration::from_secs(11);
    assert!(session.apply_file_reload(&token).is_err());
    let token = offer(&mut session).token.unwrap();
    add(&mut session, "later edit");
    assert!(session.pending_file_reload.is_none());
    assert!(session.apply_file_reload(&token).is_err());
    let token = offer(&mut session).token.unwrap();
    session.close();
    assert!(session.pending_file_reload.is_none());
    session.open(&path, "synthetic-key", None).unwrap();
    assert!(session.apply_file_reload(&token).is_err());
    session.close();
}

#[test]
fn offline_remote_checks_merge_without_uploading_or_writing_the_mirror() {
    let (dir, path, mut session) = fixture();
    let storage = crate::remote::MemoryStorage::default();
    storage.seed("synthetic.kdbx", std::fs::read(&path).unwrap());
    session.close();
    session
        .open_remote(
            Arc::new(storage.clone()),
            "synthetic.kdbx",
            "synthetic-key",
            None,
            RemoteMode::SaveLocal,
            &dir.path().join("mirror"),
            2,
            "{name}.{timestamp}.{ext}.bak",
        )
        .unwrap();
    add(&mut session, "local");
    external(&path, "remote");
    let changed = std::fs::read(&path).unwrap();
    storage.seed("synthetic.kdbx", changed.clone());
    let token = offer(&mut session).token.unwrap();
    let result = session.apply_file_reload(&token);
    let result = result.unwrap();
    assert_eq!(result.status, ReloadStatus::Merged);
    assert_eq!(result.state.unwrap().root.children.len(), 2);
    assert_eq!(storage.get("synthetic.kdbx").unwrap(), changed);
    session.close();
}

#[test]
fn persistence_gate_skips_busy_operations_and_releases_the_lease() {
    let registry = VaultSessions::default();
    let permit = registry.try_acquire_persistence().unwrap();
    assert!(registry.try_acquire_persistence().is_none());
    drop(permit);
    assert!(registry.try_acquire_persistence().is_some());
}

#[tokio::test]
async fn abandoned_running_checks_keep_the_single_worker_budget_until_work_finishes() {
    let permit = try_worker().unwrap();
    let started = Arc::new(tokio::sync::Notify::new());
    let notice = started.clone();
    let (release, wait) = std::sync::mpsc::channel();
    let task = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        notice.notify_one();
        wait.recv().unwrap();
    });
    tokio::time::timeout(std::time::Duration::from_secs(2), started.notified())
        .await
        .unwrap();
    task.abort();
    drop(task);
    assert!(try_worker().is_none());
    release.send(()).unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(2), async {
        loop {
            if let Some(permit) = try_worker() {
                drop(permit);
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
}
#[test]
fn group_mover_snapshot_refusal_restores_the_real_staged_reload_candidate() {
    for effective in [false, true] {
        let (_dir, path, mut session) = fixture();
        add(&mut session, "first");
        add(&mut session, "second");
        session.save().unwrap();
        external(&path, "external candidate");
        let token = offer(&mut session).token.unwrap();
        session.snapshot().unwrap();
        let original = session.require_db().unwrap().clone();
        let revision = session.revision;
        let dirty = session.dirty;
        let modified = session.modified_at.clone();
        let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
        let ids = original
            .root()
            .groups()
            .map(|g| g.id().to_string())
            .collect::<Vec<_>>();
        // Inject a missing path after a real encrypted external candidate was staged.
        // This makes the actual snapshot method refuse; no production body is stubbed.
        let saved_path = session.path.take();
        let source = if effective { &ids[1] } else { &ids[0] };
        let before = if effective { &ids[0] } else { &ids[1] };
        assert!(session
            .move_group(source, ROOT_GROUP_UUID, Some(before))
            .is_err());
        assert_eq!(*session.require_db().unwrap(), original);
        assert_eq!(session.revision, revision);
        assert_eq!(session.dirty, dirty);
        assert_eq!(session.modified_at, modified);
        assert_eq!(
            serde_json::to_value(&session.cached_snapshot).unwrap(),
            cache
        );
        assert!(
            session.pending_file_reload.is_some(),
            "effective={effective}: refused mover lost the staged external candidate"
        );
        session.path = saved_path;
        let result = session.apply_file_reload(&token).unwrap();
        assert_eq!(result.status, ReloadStatus::Reloaded);
        assert!(result
            .state
            .unwrap()
            .root
            .children
            .iter()
            .any(|g| g.name == "external candidate"));
        session.close();
    }
}

#[test]
fn assembled_group_previous_duplicate_sort_refusals_restore_real_reload_tokens() {
    for action in ["previous", "duplicate", "sort"] {
        let (_dir, path, mut session) = fixture();
        add(&mut session, "Z10");
        add(&mut session, "Z2");
        let ids = session
            .require_db()
            .unwrap()
            .root()
            .group_ids()
            .collect::<Vec<_>>();
        if action == "previous" {
            session
                .move_group(&ids[0].to_string(), &ids[1].to_string(), None)
                .unwrap();
        }
        session.save().unwrap();
        external(&path, "external candidate");
        let token = offer(&mut session).token.unwrap();
        session.snapshot().unwrap();
        let original = session.require_db().unwrap().clone();
        let revision = session.revision;
        let dirty = session.dirty;
        let modified = session.modified_at.clone();
        let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
        let saved_path = session.path.take();
        let refused = match action {
            "previous" => session
                .move_group_previous_parent(&ids[0].to_string(), revision, session.history_lifetime)
                .is_err(),
            "duplicate" => session
                .duplicate_group(
                    &ids[0].to_string(),
                    &crate::config::EntryDuplicationSettings::default(),
                    "Copy",
                    revision,
                    session.history_lifetime,
                )
                .is_err(),
            _ => session
                .sort_groups(
                    ROOT_GROUP_UUID,
                    crate::vault::GroupSort::Children,
                    revision,
                    session.history_lifetime,
                )
                .is_err(),
        };
        assert!(refused, "{action}");
        assert_eq!(*session.require_db().unwrap(), original);
        assert_eq!(session.revision, revision);
        assert_eq!(session.dirty, dirty);
        assert_eq!(session.modified_at, modified);
        assert_eq!(
            serde_json::to_value(&session.cached_snapshot).unwrap(),
            cache
        );
        assert!(session.pending_file_reload.is_some(), "{action}");
        session.path = saved_path;
        let result = session.apply_file_reload(&token).unwrap();
        assert_eq!(result.status, ReloadStatus::Reloaded);
        assert!(result
            .state
            .unwrap()
            .root
            .children
            .iter()
            .any(|g| g.name == "external candidate"));
        session.close();
    }
}

#[test]
fn entry_batch_candidate_snapshot_refusals_restore_real_external_reload_tokens() {
    for action in ["previous", "reorder", "move"] {
        let (_dir, path, mut session) = fixture();
        add(&mut session, "first");
        add(&mut session, "second");
        let groups = session
            .require_db()
            .unwrap()
            .root()
            .group_ids()
            .collect::<Vec<_>>();
        let first = session
            .require_db_mut()
            .unwrap()
            .root_mut()
            .add_entry()
            .id();
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(first)
            .unwrap()
            .move_to(groups[0])
            .unwrap();
        let second = session
            .require_db_mut()
            .unwrap()
            .group_mut(groups[0])
            .unwrap()
            .add_entry()
            .id();
        session.save().unwrap();
        external(&path, "external entry candidate");
        let token = offer(&mut session).token.unwrap();
        session.snapshot().unwrap();
        let original = session.require_db().unwrap().clone();
        let revision = session.revision;
        let dirty = session.dirty;
        let modified = session.modified_at.clone();
        let cache = serde_json::to_value(&session.cached_snapshot).unwrap();
        let saved_path = session.path.take();
        let result = match action {
            "previous" => session.move_entries_previous_parent(
                &[first.to_string()],
                revision,
                session.history_lifetime,
            ),
            "reorder" => session.reorder_entries(
                &[second.to_string()],
                crate::vault::EntryReorder::Top,
                revision,
                session.history_lifetime,
            ),
            _ => session.move_entries_to_group(
                &[first.to_string()],
                &groups[1].to_string(),
                revision,
                session.history_lifetime,
            ),
        };
        assert!(result.is_err(), "{action}");
        assert_eq!(*session.require_db().unwrap(), original);
        assert_eq!(session.revision, revision);
        assert_eq!(session.dirty, dirty);
        assert_eq!(session.modified_at, modified);
        assert_eq!(
            serde_json::to_value(&session.cached_snapshot).unwrap(),
            cache
        );
        assert!(
            session.pending_file_reload.is_some(),
            "{action}: refused candidate lost real external reload"
        );
        session.path = saved_path;
        let applied = session.apply_file_reload(&token).unwrap();
        assert_eq!(applied.status, ReloadStatus::Reloaded);
        assert!(applied
            .state
            .unwrap()
            .root
            .children
            .iter()
            .any(|g| g.name == "external entry candidate"));
        session.close();
    }
}
