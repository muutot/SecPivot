use super::*;

fn create<'a>(
    dir: &'a std::path::Path,
    name: &'a str,
) -> impl FnOnce(&mut VaultSession) -> Result<VaultState, String> + 'a {
    move |session| {
        session.create(
            &dir.join(name),
            "synthetic-master",
            "Aes",
            "Aes256",
            "None",
            None,
        )
    }
}

#[test]
fn complete_workspace_origins_sort_active_and_parked_without_switching_identity() {
    let dir = tempfile::tempdir().unwrap();
    let registry = VaultSessions::default();
    let mut active = VaultSession::default();
    assert!(registry.workspace_lock_origins(&active).unwrap().is_empty());
    let first = registry
        .open(&mut active, create(dir.path(), "first.kdbx"))
        .unwrap();
    let second = registry
        .open(&mut active, create(dir.path(), "second.kdbx"))
        .unwrap();
    let original = registry.workspace_lock_origins(&active).unwrap();
    assert_eq!(original.len(), 2);
    assert_eq!(
        original
            .iter()
            .map(|(id, _)| id.as_str())
            .collect::<Vec<_>>(),
        vec![first.session_id.as_str(), second.session_id.as_str()]
    );
    assert_ne!(original[0].1, original[1].1);
    registry
        .switch_active(&mut active, &first.session_id)
        .unwrap();
    assert_eq!(registry.workspace_lock_origins(&active).unwrap(), original);
    assert_eq!(
        registry.active_id().as_deref(),
        Some(first.session_id.as_str())
    );
    active.mark_dirty();
    assert_eq!(registry.workspace_lock_origins(&active).unwrap(), original);
}

#[test]
fn closed_and_reopened_same_path_never_revive_a_captured_workspace_identity() {
    let dir = tempfile::tempdir().unwrap();
    let registry = VaultSessions::default();
    let mut active = VaultSession::default();
    let first = registry
        .open(&mut active, create(dir.path(), "same.kdbx"))
        .unwrap();
    let original = registry.workspace_lock_origins(&active).unwrap();
    registry
        .close(&mut active, Some(&first.session_id))
        .unwrap();
    assert!(registry.workspace_lock_origins(&active).unwrap().is_empty());
    let reopened = registry
        .open(&mut active, |session| {
            session.open(&dir.path().join("same.kdbx"), "synthetic-master", None)
        })
        .unwrap();
    let current = registry.workspace_lock_origins(&active).unwrap();
    assert_eq!(current.len(), 1);
    assert_eq!(current[0].0, reopened.session_id);
    assert_ne!(current[0], original[0]);
    assert_ne!(current[0].1, original[0].1);
}

#[test]
fn close_admission_retains_exact_identity_until_all_sessions_are_wiped() {
    let dir = tempfile::tempdir().unwrap();
    let registry = VaultSessions::default();
    let mut active = VaultSession::default();
    registry
        .open(&mut active, create(dir.path(), "first.kdbx"))
        .unwrap();
    registry
        .open(&mut active, create(dir.path(), "second.kdbx"))
        .unwrap();
    let original = registry.workspace_lock_origins(&active).unwrap();
    registry
        .closing
        .store(true, std::sync::atomic::Ordering::Release);
    assert_eq!(registry.workspace_lock_origins(&active).unwrap(), original);
    registry.close_all(&mut active, false).unwrap();
    assert!(registry.workspace_lock_origins(&active).unwrap().is_empty());
}
