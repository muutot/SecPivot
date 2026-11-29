use super::*;

fn open_synthetic(
    registry: &VaultSessions,
    active: &mut VaultSession,
    directory: &tempfile::TempDir,
    name: &str,
) -> String {
    registry
        .open(active, |fresh| {
            fresh.create(
                &directory.path().join(name),
                "synthetic-origin-master",
                "Aes",
                "Aes256",
                "None",
                None,
            )
        })
        .unwrap()
        .session_id
}

#[test]
fn autotype_origin_tracks_active_and_parked_source_without_switching() {
    let directory = tempfile::tempdir().unwrap();
    let registry = VaultSessions::default();
    let mut active = VaultSession::default();
    let first = open_synthetic(&registry, &mut active, &directory, "first.kdbx");
    let first_origin = active.autotype_origin();
    let second = open_synthetic(&registry, &mut active, &directory, "second.kdbx");
    let second_origin = active.autotype_origin();
    assert!(registry.autotype_origin_current(&active, first_origin));
    assert!(registry.autotype_origin_current(&active, second_origin));
    assert_eq!(registry.active_id().as_deref(), Some(second.as_str()));
    registry.switch_active(&mut active, &first).unwrap();
    assert!(registry.autotype_origin_current(&active, first_origin));
    assert!(registry.autotype_origin_current(&active, second_origin));
    registry.close(&mut active, Some(&second)).unwrap();
    assert!(registry.autotype_origin_current(&active, first_origin));
    assert!(!registry.autotype_origin_current(&active, second_origin));
}

#[test]
fn autotype_origin_rejects_revision_change_and_closed_source_after_preparation() {
    let directory = tempfile::tempdir().unwrap();
    let registry = VaultSessions::default();
    let mut active = VaultSession::default();
    open_synthetic(&registry, &mut active, &directory, "prepared.kdbx");
    let id = active
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_entry()
        .id()
        .to_string();
    let (_, context) = active
        .prepare_manual_autotype(&id, Some("{PASSWORD}"))
        .unwrap();
    let prepared_origin = active.autotype_origin();
    assert!(registry.autotype_origin_current(&active, prepared_origin));
    active.toggle_favorite_delta(&id).unwrap();
    assert!(!registry.autotype_origin_current(&active, prepared_origin));
    let changed_origin = active.autotype_origin();
    assert!(registry.autotype_origin_current(&active, changed_origin));
    registry.close(&mut active, None).unwrap();
    assert!(!registry.autotype_origin_current(&active, changed_origin));
    assert!(!registry.autotype_origin_current(&active, prepared_origin));
    drop(context);
}

#[test]
fn same_path_reopen_never_inherits_the_prior_autotype_origin() {
    let directory = tempfile::tempdir().unwrap();
    let registry = VaultSessions::default();
    let mut active = VaultSession::default();
    open_synthetic(&registry, &mut active, &directory, "reopened.kdbx");
    active.save().unwrap();
    let old_origin = active.autotype_origin();
    registry.close(&mut active, None).unwrap();
    registry
        .open(&mut active, |fresh| {
            fresh.open(
                &directory.path().join("reopened.kdbx"),
                "synthetic-origin-master",
                None,
            )
        })
        .unwrap();
    let new_origin = active.autotype_origin();
    assert_ne!(new_origin.0, old_origin.0);
    assert!(!registry.autotype_origin_current(&active, old_origin));
    assert!(registry.autotype_origin_current(&active, new_origin));
}

#[test]
fn close_admission_refuses_active_and_parked_origins() {
    let directory = tempfile::tempdir().unwrap();
    let registry = VaultSessions::default();
    let mut active = VaultSession::default();
    open_synthetic(&registry, &mut active, &directory, "first.kdbx");
    let first_origin = active.autotype_origin();
    open_synthetic(&registry, &mut active, &directory, "second.kdbx");
    let second_origin = active.autotype_origin();
    registry
        .closing
        .store(true, std::sync::atomic::Ordering::Release);
    assert!(!registry.autotype_origin_current(&active, first_origin));
    assert!(!registry.autotype_origin_current(&active, second_origin));
}

#[test]
fn close_all_revokes_every_origin_and_fresh_open_keeps_them_revoked() {
    let directory = tempfile::tempdir().unwrap();
    let registry = VaultSessions::default();
    let mut active = VaultSession::default();
    open_synthetic(&registry, &mut active, &directory, "first.kdbx");
    let first_origin = active.autotype_origin();
    open_synthetic(&registry, &mut active, &directory, "second.kdbx");
    let second_origin = active.autotype_origin();
    registry.close_all(&mut active, false).unwrap();
    for origin in [first_origin, second_origin] {
        assert!(!registry.autotype_origin_current(&active, origin));
    }
    open_synthetic(&registry, &mut active, &directory, "fresh.kdbx");
    assert!(registry.autotype_origin_current(&active, active.autotype_origin()));
    for origin in [first_origin, second_origin] {
        assert!(!registry.autotype_origin_current(&active, origin));
    }
}
