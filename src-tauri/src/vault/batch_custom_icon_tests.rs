// Complete native batch edit transactions with disposable synthetic icons.
fn batch_icon_catalog(
    session: &mut VaultSession,
) -> (keepass::db::CustomIconId, keepass::db::CustomIconId) {
    let first = session
        .require_db_mut()
        .unwrap()
        .create_custom_icon(vec![17, 18, 19])
        .id();
    let second = session
        .require_db_mut()
        .unwrap()
        .create_custom_icon(vec![27, 28, 29])
        .id();
    (first, second)
}

#[test]
fn batch_custom_icon_preserves_individual_fallback_and_tracks_only_effective_unique_targets() {
    let (dir, mut session, ids) = fixture();
    let (selected, old) = batch_icon_catalog(&mut session);
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(ids[0]).unwrap();
        entry.set_icon_builtin(37);
        entry.set_icon_custom(selected).unwrap();
    }
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(ids[1]).unwrap();
        entry.set_icon_none();
        entry.set_icon_custom(old).unwrap();
    }
    session.mark_dirty();
    reopen(&dir, &mut session);
    let before = session.require_db().unwrap().clone();
    let revision = session.revision;
    let mut targets = uuids(&ids);
    targets.push(ids[1].to_string().to_uppercase());
    let patch = EntryPatch {
        custom_icon: Some(selected.to_string()),
        ..EntryPatch::default()
    };
    session.update_entries(&targets, &patch).unwrap();
    assert_eq!(session.revision, revision + 1);
    assert!(
        *session.require_db().unwrap().entry(ids[0]).unwrap() == *before.entry(ids[0]).unwrap(),
        "Unchanged custom target retains its complete native entry"
    );
    let entry = session.require_db().unwrap().entry(ids[1]).unwrap();
    assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(selected)));
    assert_eq!(entry.icon_builtin(), None);
    assert_eq!(entry.history.as_ref().unwrap().get_entries().len(), 1);
    assert!(entry
        .historical(0)
        .unwrap()
        .content_eq(&before.entry(ids[1]).unwrap()));
    assert_eq!(
        entry.historical(0).unwrap().times,
        before.entry(ids[1]).unwrap().times
    );
    let before = session.require_db().unwrap().clone();
    let published = state(&session);
    session.update_entries(&targets, &patch).unwrap();
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), published);
    reopen(&dir, &mut session);
    for (id, fallback) in [(ids[0], Some(37)), (ids[1], None)] {
        let entry = session.require_db().unwrap().entry(id).unwrap();
        assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(selected)));
        assert_eq!(entry.icon_builtin(), fallback);
    }
}

#[test]
fn batch_custom_icon_and_content_share_one_history_with_retention_reopen_and_reset() {
    for cap in [0, 1] {
        let (dir, mut session, ids) = fixture();
        let (selected, _) = batch_icon_catalog(&mut session);
        session.require_db_mut().unwrap().meta.history_max_items = Some(cap);
        session.mark_dirty();
        let before = session.require_db().unwrap().clone();
        let revision = session.revision;
        let patch = EntryPatch {
            custom_icon: Some(selected.to_string()),
            title: Some("Synthetic combined batch".into()),
            ..EntryPatch::default()
        };
        let result = session.update_entries(&uuids(&ids), &patch).unwrap();
        assert_eq!(session.revision, revision + 1);
        assert!(!serde_json::to_string(&result)
            .unwrap()
            .contains("synthetic-password"));
        for id in &ids {
            let entry = session.require_db().unwrap().entry(*id).unwrap();
            assert_eq!(entry.get_title(), Some("Synthetic combined batch"));
            assert_eq!(entry.icon(), Some(&keepass::db::Icon::Custom(selected)));
            assert_eq!(
                entry
                    .history
                    .as_ref()
                    .map_or(0, |history| history.get_entries().len()),
                cap as usize
            );
            if cap == 1 {
                assert!(entry
                    .historical(0)
                    .unwrap()
                    .content_eq(&before.entry(*id).unwrap()));
            }
            assert_eq!(entry.attachments_named().count(), 1);
            assert!(entry.fields["Source"].is_protected());
            assert_eq!(
                entry.foreground_color,
                before.entry(*id).unwrap().foreground_color
            );
            assert_eq!(entry.override_url, before.entry(*id).unwrap().override_url);
        }
        reopen(&dir, &mut session);
        for patch in [
            EntryPatch {
                icon: Some(68),
                ..EntryPatch::default()
            },
            EntryPatch {
                clear_icon: true,
                ..EntryPatch::default()
            },
        ] {
            session.update_entries(&uuids(&ids), &patch).unwrap();
            for id in &ids {
                let entry = session.require_db().unwrap().entry(*id).unwrap();
                assert_eq!(entry.icon_builtin(), patch.icon.map(|index| index as usize));
                assert!(!matches!(entry.icon(), Some(keepass::db::Icon::Custom(_))));
                assert_eq!(entry.attachments_named().count(), 1);
            }
        }
        reopen(&dir, &mut session);
        assert!(session
            .require_db()
            .unwrap()
            .iter_all_custom_icons()
            .any(|icon| icon.id() == selected));
    }
}

#[test]
fn batch_custom_icon_invalid_catalog_pairing_bounds_and_target_refuse_all_changes() {
    let (_dir, mut session, ids) = fixture();
    let (selected, _) = batch_icon_catalog(&mut session);
    session.mark_dirty();
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let published = state(&session);
    for mut patch in [
        EntryPatch {
            custom_icon: Some(selected.to_string()),
            icon: Some(1),
            ..EntryPatch::default()
        },
        EntryPatch {
            custom_icon: Some(selected.to_string()),
            clear_icon: true,
            ..EntryPatch::default()
        },
        EntryPatch {
            custom_icon: Some("invalid".into()),
            ..EntryPatch::default()
        },
        EntryPatch {
            custom_icon: Some(uuid::Uuid::nil().to_string()),
            ..EntryPatch::default()
        },
        EntryPatch {
            icon: Some(69),
            ..EntryPatch::default()
        },
    ] {
        patch.title = Some("Synthetic refused".into());
        assert!(session.update_entries(&uuids(&ids), &patch).is_err());
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), published);
    }
    let patch = EntryPatch {
        custom_icon: Some(selected.to_string()),
        ..EntryPatch::default()
    };
    assert!(session
        .update_entries(&[ids[0].to_string(), uuid::Uuid::nil().to_string()], &patch)
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), published);
}

#[test]
fn batch_custom_icon_failed_publication_restores_complete_database_and_session() {
    let (_dir, mut session, ids) = fixture();
    let (selected, _) = batch_icon_catalog(&mut session);
    session.mark_dirty();
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let published = state(&session);
    let patch = EntryPatch {
        custom_icon: Some(selected.to_string()),
        title: Some("Synthetic refused batch".into()),
        ..EntryPatch::default()
    };
    let path = session.path.take();
    let refused = session.update_entries(&uuids(&ids), &patch).is_err();
    session.path = path;
    assert!(refused);
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), published);
}
