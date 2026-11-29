use super::entry_menu::{menu_label, EntryMenuGroup, MAX_MENU_NODES};
use super::*;
use keepass::db::{AutoType, EntryId};

fn fixture(name: &str) -> (tempfile::TempDir, VaultSession) {
    let dir = tempfile::tempdir().unwrap();
    let mut session = VaultSession::default();
    session
        .create(
            &dir.path().join(name),
            "synthetic-menu-master",
            "Aes",
            "Aes256",
            "None",
            None,
        )
        .unwrap();
    (dir, session)
}

fn entries(group: &EntryMenuGroup) -> Vec<(&str, &str, bool)> {
    group
        .entries
        .iter()
        .map(|entry| {
            (
                entry.uuid.as_str(),
                entry.label.as_str(),
                entry.auto_type_enabled,
            )
        })
        .chain(group.groups.iter().flat_map(entries))
        .collect()
}

fn project(
    session: &VaultSession,
    owner: &str,
) -> Result<super::entry_menu::EntryMenuDatabase, String> {
    let mut remaining = MAX_MENU_NODES;
    session.entry_menu_database(owner, &mut remaining)
}

#[test]
fn entry_menu_projects_root_nested_and_recycled_entries_without_secret_values() {
    let (_dir, mut session) = fixture("synthetic-menu.kdbx");
    let root_entry;
    let nested_entry;
    let recycled_entry;
    {
        let db = session.require_db_mut().unwrap();
        root_entry = db.root_mut().add_entry().id();
        let group = db.root_mut().add_group().id();
        db.group_mut(group).unwrap().name = "Nested\n& group".into();
        let child = db.group_mut(group).unwrap().add_group().id();
        nested_entry = db.group_mut(child).unwrap().add_entry().id();
        let recycled = db.root_mut().add_group().id();
        db.group_mut(recycled).unwrap().enable_autotype = Some(false);
        db.meta.recyclebin_uuid = Some(recycled.uuid());
        recycled_entry = db.group_mut(recycled).unwrap().add_entry().id();
        for (id, title, username) in [
            (root_entry, "Root\n& title", "root-user"),
            (nested_entry, "Nested", ""),
            (recycled_entry, "", "recycled-user"),
        ] {
            let mut entry = db.entry_mut(id).unwrap();
            entry.set_unprotected(FIELD_TITLE, title);
            entry.set_unprotected(FIELD_USERNAME, username);
            entry.set_protected(FIELD_PASSWORD, "synthetic-menu-private");
            entry.set_protected("Synthetic custom", "synthetic-custom-private");
        }
    }
    let database = project(&session, "owner-a").unwrap();
    assert_eq!(database.session_id, "owner-a");
    assert_eq!(database.label, "synthetic-menu.kdbx");
    assert_eq!(database.root.groups[0].label, "Nested & group");
    let projected = entries(&database.root);
    assert!(projected.contains(&(
        root_entry.to_string().as_str(),
        "Root & title: root-user",
        true
    )));
    assert!(projected.contains(&(nested_entry.to_string().as_str(), "Nested", true)));
    assert!(projected.contains(&(recycled_entry.to_string().as_str(), "recycled-user", false)));
    assert_eq!(projected.len(), 3);
    assert!(projected
        .iter()
        .all(|(_, label, _)| !label.contains("private")));
    assert_eq!(
        session.get_entry_password(&root_entry.to_string()).unwrap(),
        "synthetic-menu-private"
    );
}

#[test]
fn entry_menu_enabled_flags_follow_nearest_explicit_group_and_entry_veto() {
    let (_dir, mut session) = fixture("synthetic-flags.kdbx");
    let child;
    let inherited;
    let vetoed;
    {
        let db = session.require_db_mut().unwrap();
        db.root_mut().enable_autotype = Some(false);
        child = db.root_mut().add_group().id();
        let nested = db.group_mut(child).unwrap().add_group().id();
        inherited = db.group_mut(nested).unwrap().add_entry().id();
        vetoed = db.group_mut(nested).unwrap().add_entry().id();
        db.entry_mut(vetoed).unwrap().autotype = Some(AutoType {
            enabled: false,
            ..Default::default()
        });
    }
    for enabled in [None, Some(true), Some(false)] {
        session
            .require_db_mut()
            .unwrap()
            .group_mut(child)
            .unwrap()
            .enable_autotype = enabled;
        let database = project(&session, "owner").unwrap();
        let rows = entries(&database.root);
        assert_eq!(
            rows.iter()
                .find(|(id, _, _)| *id == inherited.to_string())
                .unwrap()
                .2,
            enabled == Some(true)
        );
        assert!(
            !rows
                .iter()
                .find(|(id, _, _)| *id == vetoed.to_string())
                .unwrap()
                .2
        );
    }
}

#[test]
fn entry_menu_depth_limit_counts_root_as_level_one_and_refuses_level_sixty_five() {
    let (_dir, mut session) = fixture("synthetic-depth.kdbx");
    let deepest = {
        let db = session.require_db_mut().unwrap();
        let mut parent = db.root().id();
        for _ in 1..64 {
            parent = db.group_mut(parent).unwrap().add_group().id();
        }
        parent
    };
    let mut remaining = MAX_MENU_NODES;
    assert!(session.entry_menu_database("owner", &mut remaining).is_ok());
    assert_eq!(remaining, MAX_MENU_NODES - 64);
    session
        .require_db_mut()
        .unwrap()
        .group_mut(deepest)
        .unwrap()
        .add_group();
    assert_eq!(
        project(&session, "owner").err().unwrap(),
        "ENTRY_MENU_TOO_LARGE"
    );
}

#[test]
fn entry_menu_node_budget_accepts_exact_limit_and_refuses_an_additional_entry() {
    let (_dir, mut session) = fixture("synthetic-nodes.kdbx");
    {
        let db = session.require_db_mut().unwrap();
        for _ in 1..MAX_MENU_NODES {
            db.root_mut().add_entry();
        }
    }
    let mut remaining = MAX_MENU_NODES;
    let database = session
        .entry_menu_database("owner", &mut remaining)
        .unwrap();
    assert_eq!(remaining, 0);
    assert_eq!(database.root.entries.len(), MAX_MENU_NODES - 1);
    session.require_db_mut().unwrap().root_mut().add_entry();
    assert_eq!(
        project(&session, "owner").err().unwrap(),
        "ENTRY_MENU_TOO_LARGE"
    );
}

#[test]
fn entry_menu_labels_bound_unicode_characters_and_remove_controls_without_mnemonic_loss() {
    assert_eq!(menu_label("A\nB\rC\tD\0&"), "A B C D &");
    assert_eq!(menu_label(&"🔑".repeat(201)), "🔑".repeat(200));
    assert_eq!(menu_label(""), "");
}

#[test]
fn entry_menu_origin_checks_reject_revision_changes_closed_and_same_path_reopened_sessions() {
    let (dir, mut session) = fixture("synthetic-lifetime.kdbx");
    let id = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_entry()
        .id();
    let origin = project(&session, "owner").unwrap().origin;
    assert!(session.entry_menu_origin_matches(origin));
    assert!(session.entry_menu_entry_exists(&id.to_string()));
    assert!(!session.entry_menu_entry_exists("invalid"));
    assert!(!session.entry_menu_entry_exists(&EntryId::from_uuid(uuid::Uuid::new_v4()).to_string()));
    session.toggle_favorite_delta(&id.to_string()).unwrap();
    assert!(!session.entry_menu_origin_matches(origin));
    let changed = project(&session, "owner").unwrap().origin;
    session.save().unwrap();
    session.close();
    assert!(!session.entry_menu_origin_matches(changed));
    assert!(!session.entry_menu_entry_exists(&id.to_string()));
    session
        .open(
            &dir.path().join("synthetic-lifetime.kdbx"),
            "synthetic-menu-master",
            None,
        )
        .unwrap();
    assert!(session.entry_menu_entry_exists(&id.to_string()));
    assert!(!session.entry_menu_origin_matches(changed));
}

#[test]
fn entry_menu_registry_projects_every_open_owner_without_switching_and_rejects_closing() {
    let dir = tempfile::tempdir().unwrap();
    let registry = VaultSessions::default();
    let mut active = VaultSession::default();
    let mut owners = Vec::new();
    for name in ["synthetic-a.kdbx", "synthetic-b.kdbx", "synthetic-c.kdbx"] {
        let path = dir.path().join(name);
        let opened = registry
            .open(&mut active, |fresh| {
                fresh.create(
                    &path,
                    "synthetic-menu-master",
                    "Aes",
                    "Aes256",
                    "None",
                    None,
                )
            })
            .unwrap();
        active.require_db_mut().unwrap().root_mut().add_entry();
        owners.push(opened.session_id);
    }
    let before = registry.active_id();
    let projected = registry.entry_menu_databases(&active).unwrap();
    assert_eq!(
        projected
            .iter()
            .map(|database| database.session_id.clone())
            .collect::<Vec<_>>(),
        vec![owners[2].clone(), owners[0].clone(), owners[1].clone()]
    );
    assert!(projected
        .iter()
        .all(|database| database.root.entries.len() == 1));
    assert_eq!(registry.active_id(), before);
    for database in &projected {
        assert!(registry.entry_menu_origin_current(&active, &database.session_id, database.origin));
    }
    registry
        .closing
        .store(true, std::sync::atomic::Ordering::Release);
    assert!(!registry.entry_menu_action_allowed());
    assert_eq!(
        registry.entry_menu_databases(&active).err().unwrap(),
        "VAULT_CLOSE_BUSY:"
    );
    registry
        .closing
        .store(false, std::sync::atomic::Ordering::Release);
    registry.close(&mut active, Some(&owners[0])).unwrap();
    let old = projected
        .iter()
        .find(|database| database.session_id == owners[0])
        .unwrap();
    assert!(!registry.entry_menu_origin_current(&active, &old.session_id, old.origin));
    assert_eq!(registry.entry_menu_databases(&active).unwrap().len(), 2);
    registry.close_all(&mut active, false).unwrap();
    assert!(registry.entry_menu_databases(&active).unwrap().is_empty());
}

#[test]
fn entry_menu_registry_shares_one_node_budget_across_active_and_parked_databases() {
    let dir = tempfile::tempdir().unwrap();
    let registry = VaultSessions::default();
    let mut active = VaultSession::default();
    for (name, count) in [
        ("synthetic-a.kdbx", MAX_MENU_NODES - 3),
        ("synthetic-b.kdbx", 1),
    ] {
        let path = dir.path().join(name);
        registry
            .open(&mut active, |fresh| {
                fresh.create(
                    &path,
                    "synthetic-menu-master",
                    "Aes",
                    "Aes256",
                    "None",
                    None,
                )
            })
            .unwrap();
        let db = active.require_db_mut().unwrap();
        for _ in 0..count {
            db.root_mut().add_entry();
        }
    }
    assert_eq!(registry.entry_menu_databases(&active).unwrap().len(), 2);
    active.require_db_mut().unwrap().root_mut().add_entry();
    assert_eq!(
        registry.entry_menu_databases(&active).err().unwrap(),
        "ENTRY_MENU_TOO_LARGE"
    );
}
