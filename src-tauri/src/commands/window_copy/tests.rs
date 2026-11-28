use super::*;

#[test]
fn clipboard_expiry_cancels_handoff_without_revoking_an_admitted_same_vault_lock() {
    let dir = tempfile::TempDir::new().unwrap();
    let vaults = VaultSessions::default();
    let mut active = VaultSession::default();
    let owner = open(&vaults, &mut active, &dir, "expiry.kdbx");
    let actions = CopyWindowActions::default();
    actions.record(
        super::super::clipboard::CopyWindowOrigin {
            token: "synthetic-expiry".into(),
            session_id: owner,
        },
        20,
        0,
        &vaults,
        &active,
    );
    let mut ticket = actions.0.lock().unwrap().ticket.take().unwrap();
    ticket.permit.deadline = Some(Instant::now());
    actions.clear_generation(20);
    assert!(!ticket.is_current_using(&vaults, &active, |_| true));
    assert!(ticket.origin_is_current(&vaults, &active));
    vaults.close_all(&mut active, false).unwrap();
    assert!(!ticket.origin_is_current(&vaults, &active));
}

fn open(
    vaults: &VaultSessions,
    active: &mut VaultSession,
    dir: &tempfile::TempDir,
    name: &str,
) -> String {
    vaults
        .open(active, |fresh| {
            fresh.create(
                &dir.path().join(name),
                "synthetic-test",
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
fn native_origin_rejects_revision_lifetime_switch_and_generation_changes() {
    let dir = tempfile::TempDir::new().unwrap();
    let vaults = VaultSessions::default();
    let mut active = VaultSession::default();
    let owner = open(&vaults, &mut active, &dir, "a.kdbx");
    let actions = CopyWindowActions::default();
    assert_eq!(
        actions
            .record(
                super::super::clipboard::CopyWindowOrigin {
                    token: "synthetic-ticket".into(),
                    session_id: owner.clone()
                },
                12,
                0,
                &vaults,
                &active
            )
            .as_deref(),
        Some("synthetic-ticket")
    );
    let ticket = actions.0.lock().unwrap().ticket.take().unwrap();
    assert!(ticket.is_current_using(&vaults, &active, |generation| generation == 12));
    assert!(!ticket.is_current_using(&vaults, &active, |_| false));
    active.bump_revision();
    assert!(!ticket.is_current_using(&vaults, &active, |_| true));
    // A fresh ticket still ends on A -> B -> A, independent of the stable ID.
    actions.record(
        super::super::clipboard::CopyWindowOrigin {
            token: "fresh-ticket".into(),
            session_id: owner.clone(),
        },
        13,
        0,
        &vaults,
        &active,
    );
    let ticket = actions.0.lock().unwrap().ticket.take().unwrap();
    open(&vaults, &mut active, &dir, "b.kdbx");
    vaults.switch_active(&mut active, &owner).unwrap();
    assert!(!ticket.is_current_using(&vaults, &active, |_| true));
    vaults.close_all(&mut active, false).unwrap();
}

#[test]
fn invalid_origins_and_replacement_never_reuse_a_pending_permit() {
    let dir = tempfile::TempDir::new().unwrap();
    let vaults = VaultSessions::default();
    let mut active = VaultSession::default();
    let owner = open(&vaults, &mut active, &dir, "a.kdbx");
    let actions = CopyWindowActions::default();
    for (token, session_id) in [
        ("".into(), owner.clone()),
        ("x".repeat(129), owner.clone()),
        ("valid".into(), "missing".into()),
    ] {
        assert!(actions
            .record(
                super::super::clipboard::CopyWindowOrigin { token, session_id },
                1,
                0,
                &vaults,
                &active
            )
            .is_none());
    }
    let origin = |token: &str| super::super::clipboard::CopyWindowOrigin {
        token: token.into(),
        session_id: owner.clone(),
    };
    actions.record(origin("first"), 1, 0, &vaults, &active);
    let first = actions.0.lock().unwrap().ticket.take().unwrap();
    actions.record(origin("second"), 2, 0, &vaults, &active);
    assert!(!first.permit.is_valid());
    assert!(actions.take("first", &vaults, &active).is_none());
    assert_eq!(
        actions.0.lock().unwrap().ticket.as_ref().unwrap().token,
        "second"
    );
    actions.clear();
    assert!(actions.0.lock().unwrap().ticket.is_none());
    vaults.close_all(&mut active, false).unwrap();
}

#[test]
fn cancellation_after_take_and_deadline_invalidate_the_permit() {
    let actions = CopyWindowActions::default();
    let valid = Arc::new(AtomicBool::new(true));
    actions.0.lock().unwrap().validity = Some((7, valid.clone()));
    let permit = CopyWindowPermit {
        generation: 7,
        deadline: None,
        valid,
    };
    assert!(permit.is_valid());
    actions.clear_generation(6);
    assert!(permit.is_valid());
    actions.clear_generation(7);
    assert!(!permit.is_valid());
    let expired = CopyWindowPermit {
        generation: 8,
        deadline: Some(Instant::now()),
        valid: Arc::new(AtomicBool::new(true)),
    };
    assert!(!expired.is_valid());
}

#[test]
fn clearing_a_pending_action_releases_its_cancellation_identity() {
    let actions = CopyWindowActions::default();
    let valid = Arc::new(AtomicBool::new(true));
    actions.0.lock().unwrap().validity = Some((9, valid.clone()));
    assert_eq!(actions.generation(), Some(9));
    actions.clear();
    assert_eq!(actions.generation(), None);
    assert!(!valid.load(Ordering::Acquire));
}
