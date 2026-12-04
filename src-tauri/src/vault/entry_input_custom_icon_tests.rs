// Full native editor/add/import routes; only disposable synthetic KDBX is used.
fn editor_test_icon(session: &mut VaultSession, seed: u8) -> keepass::db::CustomIconId {
    session
        .require_db_mut()
        .unwrap()
        .create_custom_icon(vec![seed, seed.wrapping_add(1), seed.wrapping_add(2)])
        .id()
}

fn editor_icon_route(
    session: &mut VaultSession,
    id: EntryId,
    input: EntryInput,
    route: &str,
) -> Result<VaultState, String> {
    match route {
        "update" => session.update_entry(&id.to_string(), &input),
        "edit" => session.save_entry(&request(id, input)).map(|r| r.state),
        "create" => {
            let mut request = request(id, input);
            request.target = entry_save::EntrySaveTarget::Create {};
            session.save_entry(&request).map(|r| r.state)
        }
        "add" => session.add_entry(&input),
        "batch" => {
            let mut first = input.clone();
            first.custom_icon = None;
            first.icon = Some(Some(4));
            session.add_entries(&[first, input])
        }
        _ => panic!("undeclared synthetic route"),
    }
}

#[test]
fn entry_input_custom_icon_and_content_share_one_history_publication_and_reopen() {
    for modern in [false, true] {
        let (dir, mut session, id, destination) = fixture();
        let icon = editor_test_icon(&mut session, 3);
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .set_icon_builtin(37);
        session.mark_dirty();
        reopen(&dir, &mut session);
        let original = session.require_db().unwrap().clone();
        let revision = session.revision;
        let mut input = input_from(&session, id);
        input.custom_icon = Some(icon.to_string().to_uppercase());
        input.title = "Synthetic combined icon edit".into();
        input.group_uuid = destination;
        let result = run(&mut session, id, modern, &request(id, input)).unwrap();
        assert_eq!(result.revision, revision + 1);
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(icon)));
        assert_eq!(entry.icon_builtin(), Some(37));
        assert_eq!(entry.history.as_ref().unwrap().get_entries().len(), 1);
        assert!(entry
            .historical(0)
            .unwrap()
            .content_eq(&original.entry(id).unwrap()));
        assert_eq!(
            entry.historical(0).unwrap().times,
            original.entry(id).unwrap().times
        );
        assert_eq!(entry.get_title(), Some("Synthetic combined icon edit"));
        assert_eq!(entry.attachments_named().count(), 2);
        assert!(!serde_json::to_string(&result)
            .unwrap()
            .contains("synthetic-password"));
        reopen(&dir, &mut session);
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(icon)));
        assert_eq!(entry.icon_builtin(), Some(37));
        let mut input = input_from(&session, id);
        input.custom_icon = Some(icon.to_string());
        session.snapshot().unwrap();
        let before = session.require_db().unwrap().clone();
        let published = state(&session);
        run(&mut session, id, modern, &request(id, input)).unwrap();
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), published);
    }
}

#[test]
fn entry_input_custom_icon_omission_replacement_builtin_and_reset_preserve_versions() {
    for modern in [false, true] {
        let (_dir, mut session, id, _) = fixture();
        let first = editor_test_icon(&mut session, 7);
        let second = editor_test_icon(&mut session, 17);
        {
            let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
            entry.set_icon_builtin(19);
            entry.set_icon_custom(first).unwrap();
        }
        session.mark_dirty();
        let mut versions = vec![session.require_db().unwrap().clone()];
        let mut input = input_from(&session, id);
        input.title = "Synthetic preserve icon".into();
        run(&mut session, id, modern, &request(id, input)).unwrap();
        assert_eq!(
            session.require_db().unwrap().entry(id).unwrap().icon(),
            Some(&keepass::db::Icon::Custom(first))
        );
        versions.push(session.require_db().unwrap().clone());
        let mut input = input_from(&session, id);
        input.custom_icon = Some(second.to_string());
        run(&mut session, id, modern, &request(id, input)).unwrap();
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(second)));
        assert_eq!(entry.icon_builtin(), Some(19));
        assert_eq!(
            entry.historical(1).unwrap().icon(),
            Some(&keepass::db::Icon::Custom(first))
        );
        for icon in [Some(68), None] {
            versions.push(session.require_db().unwrap().clone());
            let mut input = input_from(&session, id);
            input.icon = Some(icon);
            run(&mut session, id, modern, &request(id, input)).unwrap();
            let entry = session.require_db().unwrap().entry(id).unwrap();
            assert_eq!(entry.icon_builtin(), icon.map(|index| index as usize));
            assert!(!matches!(entry.icon(), Some(keepass::db::Icon::Custom(_))));
        }
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.history.as_ref().unwrap().get_entries().len(), 4);
        // History::add_entry inserts at zero, so the most recent prior state is first.
        assert_eq!(
            entry.historical(0).unwrap().icon(),
            Some(&keepass::db::Icon::BuiltIn(68))
        );
        assert_eq!(
            entry.historical(1).unwrap().icon(),
            Some(&keepass::db::Icon::Custom(second))
        );
        assert_eq!(
            entry.historical(2).unwrap().icon(),
            Some(&keepass::db::Icon::Custom(first))
        );
        assert_eq!(
            entry.historical(3).unwrap().icon(),
            Some(&keepass::db::Icon::Custom(first))
        );
        assert_eq!(versions.len(), 4);
        for (index, database) in versions.iter().rev().enumerate() {
            let historical = entry.historical(index).unwrap();
            let before = database.entry(id).unwrap();
            assert!(historical.content_eq(&before));
            assert_eq!(historical.times, before.times);
            assert_eq!(historical.icon_builtin(), before.icon_builtin());
            assert_eq!(historical.parent().id(), before.parent().id());
        }
        assert!(entry.historical(4).is_none());
        assert!(session.require_db().unwrap().custom_icon(first).is_some());
        assert!(session.require_db().unwrap().custom_icon(second).is_some());
    }
}

#[test]
fn entry_input_icon_invalid_selection_refuses_every_route_without_partial_batch() {
    let (_dir, mut session, id, _) = fixture();
    let icon = editor_test_icon(&mut session, 31);
    session.mark_dirty();
    session.snapshot().unwrap();
    let original = session.require_db().unwrap().clone();
    let published = state(&session);
    for (custom, builtin) in [
        (Some(icon.to_string()), Some(Some(1))),
        (Some(icon.to_string()), Some(None)),
        (Some("invalid".into()), None),
        (Some(uuid::Uuid::nil().to_string()), None),
        (Some("a".repeat(37)), None),
        (None, Some(Some(69))),
    ] {
        for route in ["update", "edit", "create", "add", "batch"] {
            let mut input = input_from(&session, id);
            input.title = "Synthetic refused".into();
            input.custom_icon = custom.clone();
            input.icon = builtin;
            assert!(
                editor_icon_route(&mut session, id, input, route).is_err(),
                "{route}"
            );
            assert_eq!(session.require_db().unwrap(), &original, "{route}");
            assert_eq!(state(&session), published, "{route}");
        }
    }
}

#[test]
fn entry_input_custom_icons_create_and_import_publish_once_and_survive_kdbx() {
    for route in ["create", "add", "batch"] {
        let (dir, mut session, id, destination) = fixture();
        let icon = editor_test_icon(&mut session, 47);
        session.mark_dirty();
        let mut input = input_from(&session, id);
        input.group_uuid = destination.clone();
        input.custom_icon = Some(icon.to_string());
        let revision = session.revision;
        let result = editor_icon_route(&mut session, id, input, route).unwrap();
        assert_eq!(result.revision, revision + 1);
        let group_id = helpers::parse_group_id(&destination).unwrap();
        let entries: Vec<_> = session
            .require_db()
            .unwrap()
            .group(group_id)
            .unwrap()
            .entries()
            .map(|e| e.id())
            .collect();
        assert_eq!(entries.len(), if route == "batch" { 2 } else { 1 });
        let added = *entries.last().unwrap();
        let entry = session.require_db().unwrap().entry(added).unwrap();
        assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(icon)));
        assert_eq!(entry.icon_builtin(), None);
        assert!(entry.history.as_ref().unwrap().get_entries().is_empty());
        assert!(entry.historical(0).is_none());
        reopen(&dir, &mut session);
        let entry = session.require_db().unwrap().entry(added).unwrap();
        assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(icon)));
        assert_eq!(entry.icon_builtin(), None);
        assert!(entry.history.as_ref().unwrap().get_entries().is_empty());
        assert!(entry.historical(0).is_none());
    }
}

#[test]
fn entry_input_icon_publication_failure_rolls_back_current_history_catalog_and_session() {
    for route in ["update", "edit", "create", "add", "batch"] {
        let (_dir, mut session, id, _) = fixture();
        let icon = editor_test_icon(&mut session, 61);
        session.mark_dirty();
        session.snapshot().unwrap();
        let mut input = input_from(&session, id);
        input.custom_icon = Some(icon.to_string());
        input.title = "Synthetic publication refusal".into();
        let original = session.require_db().unwrap().clone();
        let published = state(&session);
        let path = session.path.take();
        let refused = editor_icon_route(&mut session, id, input, route).is_err();
        session.path = path;
        assert!(refused, "{route}");
        assert_eq!(session.require_db().unwrap(), &original, "{route}");
        assert_eq!(state(&session), published, "{route}");
    }
}
