// Complete native editor/add/import routes with disposable synthetic catalogs.
fn editor_fallback_route(
    session: &mut VaultSession,
    id: EntryId,
    input: EntryInput,
    route: &str,
) -> Result<VaultState, String> {
    if route == "batch" {
        let mut first = input.clone();
        first.custom_icon = None;
        first.custom_icon_fallback = None;
        first.icon = Some(Some(4));
        session.add_entries(&[first, input])
    } else {
        editor_icon_route(session, id, input, route)
    }
}

#[test]
fn entry_input_custom_fallback_create_and_import_preserve_both_native_values() {
    for route in ["create", "add", "batch"] {
        for fallback in [Some(68), None] {
            let (dir, mut session, id, destination) = fixture();
            let icon = editor_test_icon(&mut session, 67);
            session.mark_dirty();
            let mut input = input_from(&session, id);
            input.group_uuid = destination.clone();
            input.custom_icon = Some(icon.to_string());
            input.custom_icon_fallback = Some(fallback);
            let revision = session.revision;
            editor_fallback_route(&mut session, id, input, route).unwrap();
            assert_eq!(session.revision, revision + 1);
            let group = helpers::parse_group_id(&destination).unwrap();
            let entries: Vec<_> = session
                .require_db()
                .unwrap()
                .group(group)
                .unwrap()
                .entries()
                .map(|entry| entry.id())
                .collect();
            assert_eq!(entries.len(), if route == "batch" { 2 } else { 1 });
            let added = *entries.last().unwrap();
            let entry = session.require_db().unwrap().entry(added).unwrap();
            assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(icon)));
            assert_eq!(entry.icon_builtin(), fallback.map(|index| index as usize));
            assert!(entry.history.as_ref().unwrap().get_entries().is_empty());
            assert!(entry.historical(0).is_none());
            reopen(&dir, &mut session);
            let entry = session.require_db().unwrap().entry(added).unwrap();
            assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(icon)));
            assert_eq!(entry.icon_builtin(), fallback.map(|index| index as usize));
            assert!(entry.history.as_ref().unwrap().get_entries().is_empty());
            assert!(entry.historical(0).is_none());
        }
    }
}

#[test]
fn entry_input_custom_fallback_edit_reset_and_noop_share_history_transaction() {
    for route in ["update", "edit"] {
        let (dir, mut session, id, _) = fixture();
        let icon = editor_test_icon(&mut session, 71);
        session.mark_dirty();
        let before = session.require_db().unwrap().clone();
        let mut input = input_from(&session, id);
        input.custom_icon = Some(icon.to_string());
        input.custom_icon_fallback = Some(Some(37));
        let revision = session.revision;
        editor_fallback_route(&mut session, id, input.clone(), route).unwrap();
        assert_eq!(session.revision, revision + 1);
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(icon)));
        assert_eq!(entry.icon_builtin(), Some(37));
        assert_eq!(entry.history.as_ref().unwrap().get_entries().len(), 1);
        assert!(entry
            .historical(0)
            .unwrap()
            .content_eq(&before.entry(id).unwrap()));
        let before = session.require_db().unwrap().clone();
        let published = state(&session);
        editor_fallback_route(&mut session, id, input.clone(), route).unwrap();
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), published);
        input.custom_icon_fallback = Some(None);
        editor_fallback_route(&mut session, id, input, route).unwrap();
        assert_eq!(
            session
                .require_db()
                .unwrap()
                .entry(id)
                .unwrap()
                .icon_builtin(),
            None
        );
        assert_eq!(
            session
                .require_db()
                .unwrap()
                .entry(id)
                .unwrap()
                .history
                .as_ref()
                .unwrap()
                .get_entries()
                .len(),
            2
        );
        reopen(&dir, &mut session);
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(icon)));
        assert_eq!(entry.icon_builtin(), None);
    }
}

#[test]
fn entry_input_custom_fallback_invalid_pairing_refuses_all_routes_without_partial_batch() {
    let (_dir, mut session, id, _) = fixture();
    let icon = editor_test_icon(&mut session, 79);
    session.mark_dirty();
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let published = state(&session);
    for (custom, fallback) in [
        (None, Some(None)),
        (None, Some(Some(1))),
        (Some(icon.to_string()), Some(Some(69))),
    ] {
        for route in ["update", "edit", "create", "add", "batch"] {
            let mut input = input_from(&session, id);
            input.title = "Synthetic refused fallback".into();
            input.custom_icon = custom.clone();
            input.custom_icon_fallback = fallback;
            assert!(
                editor_fallback_route(&mut session, id, input, route).is_err(),
                "{route}"
            );
            assert_eq!(session.require_db().unwrap(), &before, "{route}");
            assert_eq!(state(&session), published, "{route}");
        }
    }
}

#[test]
fn entry_input_custom_fallback_publication_failure_preserves_complete_live_state() {
    for route in ["update", "edit", "create", "add", "batch"] {
        let (_dir, mut session, id, _) = fixture();
        let icon = editor_test_icon(&mut session, 83);
        session.mark_dirty();
        session.snapshot().unwrap();
        let mut input = input_from(&session, id);
        input.custom_icon = Some(icon.to_string());
        input.custom_icon_fallback = Some(Some(68));
        let before = session.require_db().unwrap().clone();
        let published = state(&session);
        let path = session.path.take();
        let refused = editor_fallback_route(&mut session, id, input, route).is_err();
        session.path = path;
        assert!(refused, "{route}");
        assert_eq!(session.require_db().unwrap(), &before, "{route}");
        assert_eq!(state(&session), published, "{route}");
    }
}

#[test]
fn entry_input_custom_fallback_json_preserves_absent_null_and_integer_admission() {
    let (_dir, session, id, _) = fixture();
    let input = input_from(&session, id);
    let attachments: Vec<_> = input
        .attachments
        .iter()
        .map(|attachment| serde_json::json!({ "name": attachment.name, "data": attachment.data }))
        .collect();
    let mut encoded = serde_json::json!({
        "groupUuid": input.group_uuid,
        "title": input.title,
        "username": input.username,
        "password": input.password,
        "url": input.url,
        "notes": input.notes,
        "totp": input.totp,
        "expires": input.expires,
        "icon": input.icon,
        "customIcon": input.custom_icon,
        "customIconFallback": input.custom_icon_fallback,
        "color": input.color,
        "tags": input.tags,
        "customFields": input.custom_fields,
        "attachments": attachments,
    });
    if input.icon.is_none() {
        encoded.as_object_mut().unwrap().remove("icon");
    }
    encoded
        .as_object_mut()
        .unwrap()
        .remove("customIconFallback");
    let absent: EntryInput = serde_json::from_value(encoded.clone()).unwrap();
    assert_eq!(absent.custom_icon_fallback, None);
    encoded["customIconFallback"] = serde_json::Value::Null;
    let clear: EntryInput = serde_json::from_value(encoded.clone()).unwrap();
    assert_eq!(clear.custom_icon_fallback, Some(None));
    encoded["customIconFallback"] = serde_json::json!(68);
    let selected: EntryInput = serde_json::from_value(encoded.clone()).unwrap();
    assert_eq!(selected.custom_icon_fallback, Some(Some(68)));
    for invalid in [
        serde_json::json!(-1),
        serde_json::json!(1.5),
        serde_json::json!(true),
        serde_json::json!("37"),
        serde_json::json!(4294967296u64),
        serde_json::json!([]),
    ] {
        encoded["customIconFallback"] = invalid;
        assert!(serde_json::from_value::<EntryInput>(encoded.clone()).is_err());
    }
}
