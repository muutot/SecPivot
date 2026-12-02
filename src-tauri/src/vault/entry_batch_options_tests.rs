// Complete native166–182 transactions using the existing synthetic editor fixture.
fn batch_option_ids(id: EntryId) -> Vec<String> {
    vec![id.to_string(), id.to_string().to_uppercase()]
}
fn batch_option_token(session: &VaultSession) -> uuid::Uuid {
    uuid::Uuid::parse_str(
        &session
            .entry_quick_edit_offer(session.revision)
            .unwrap()
            .token,
    )
    .unwrap()
}
fn batch_option_tag_token(session: &VaultSession) -> uuid::Uuid {
    uuid::Uuid::parse_str(&session.entry_tag_offer(session.revision).unwrap().token).unwrap()
}

#[test]
fn native_entry_tag_add_preserves_literal_order_duplicates_and_one_complete_prior_version() {
    let (dir, mut session, id, _) = fixture();
    {
        let db = session.require_db_mut().unwrap();
        db.root_mut().tags = vec!["ancestor".into()];
        db.entry_mut(id).unwrap().tags = vec!["dup".into(), "dup".into(), "Case".into()];
    }
    let original = (*session.require_db().unwrap().entry(id).unwrap()).clone();
    let revision = session.revision;
    let token = batch_option_tag_token(&session);
    let result = session
        .mutate_entry_tags(
            &batch_option_ids(id),
            &["new".into(), "new".into(), "case".into()],
            entry_tags::EntryTagOperation::Add,
            revision,
            token,
        )
        .unwrap();
    assert_eq!(result.changed, 1);
    assert_eq!(session.revision, revision + 1);
    {
        let db = session.require_db().unwrap();
        let current = db.entry(id).unwrap();
        assert_eq!(current.tags, ["dup", "dup", "Case", "new", "case"]);
        let mut expected_prior = original.clone();
        // track_changes admits a prior version without a nested history container.
        expected_prior.history = None;
        assert_eq!(
            current.history.as_ref().unwrap().get_entries()[0],
            expected_prior
        );
        assert_eq!(current.fields, original.fields);
        assert_eq!(current.autotype, original.autotype);
        assert_eq!(current.override_url, original.override_url);
        assert_eq!(current.foreground_color, original.foreground_color);
        assert_eq!(db.root().tags, ["ancestor"]);
    }
    reopen(&dir, &mut session);
    assert_eq!(
        session.require_db().unwrap().entry(id).unwrap().tags,
        ["dup", "dup", "Case", "new", "case"]
    );
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .get(FIELD_PASSWORD),
        Some("synthetic-password")
    );
    assert!(session.require_db().unwrap().entry(id).unwrap().fields[FIELD_PASSWORD].is_protected());
}

#[test]
fn native_entry_tag_remove_is_exact_and_noop_keeps_full_database_and_session() {
    let (_dir, mut session, id, _) = fixture();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .tags = vec![
        "bad;tag".into(),
        "bad;tag".into(),
        "Case".into(),
        "case".into(),
    ];
    let revision = session.revision;
    let token = batch_option_tag_token(&session);
    let result = session
        .mutate_entry_tags(
            &[id.to_string()],
            &["bad;tag".into(), "Case".into()],
            entry_tags::EntryTagOperation::Remove,
            revision,
            token,
        )
        .unwrap();
    assert_eq!(result.changed, 1);
    assert_eq!(
        session.require_db().unwrap().entry(id).unwrap().tags,
        ["case"]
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
            .get_entries()[0]
            .tags,
        ["bad;tag", "bad;tag", "Case", "case"]
    );
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    let token = batch_option_tag_token(&session);
    let revision = session.revision;
    for (operation, tags) in [
        (
            entry_tags::EntryTagOperation::Remove,
            vec!["missing".into()],
        ),
        (
            entry_tags::EntryTagOperation::Add,
            vec!["case".into(), "case".into()],
        ),
    ] {
        assert_eq!(
            session
                .mutate_entry_tags(&batch_option_ids(id), &tags, operation, revision, token)
                .unwrap()
                .changed,
            0
        );
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), previous);
    }
    assert!(
        session.save().is_err(),
        "exact removal must not silently normalize the retained invalid-tag backup"
    );
    assert_eq!(session.require_db().unwrap(), &before);
}

#[test]
fn native_entry_tag_validation_and_source_refusal_are_atomic() {
    let (_dir, mut session, id, _) = fixture();
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    let revision = session.revision;
    let token = batch_option_tag_token(&session);
    for tags in [
        vec!["".into()],
        vec!["a\0b".into()],
        vec!["x".repeat(4097)],
        vec!["a,b".into()],
        vec!["a;b".into()],
        vec!["a\tb".into()],
        vec![" edge ".into()],
        (0..129).map(|i| format!("tag{i}")).collect(),
    ] {
        assert!(session
            .mutate_entry_tags(
                &[id.to_string()],
                &tags,
                entry_tags::EntryTagOperation::Add,
                revision,
                token
            )
            .is_err());
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), previous);
    }
    for (ids, revision, token) in [
        (
            vec![id.to_string(), uuid::Uuid::new_v4().to_string()],
            revision,
            token,
        ),
        (vec![id.to_string()], revision + 1, token),
        (vec![id.to_string()], revision, uuid::Uuid::new_v4()),
    ] {
        assert!(session
            .mutate_entry_tags(
                &ids,
                &["new".into()],
                entry_tags::EntryTagOperation::Add,
                revision,
                token
            )
            .is_err());
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), previous);
    }
}

#[test]
fn native_quick_expiry_retains_dormant_dates_and_explicit_now_records_one_batch_instant() {
    let (dir, mut session, id, _) = fixture();
    {
        let mut entry = session.require_db_mut().unwrap().entry_mut(id).unwrap();
        entry.times.expires = None;
        entry.times.expiry = Some(old_time());
    }
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    let token = batch_option_token(&session);
    let revision = session.revision;
    assert_eq!(
        session
            .set_entries_expiry(
                &batch_option_ids(id),
                entry_quick_edit::EntryExpiryAction::Never,
                revision,
                token
            )
            .unwrap()
            .changed,
        0
    );
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), previous);
    let start = Times::now() - chrono::Duration::seconds(1);
    assert_eq!(
        session
            .set_entries_expiry(
                &batch_option_ids(id),
                entry_quick_edit::EntryExpiryAction::Now,
                revision,
                token
            )
            .unwrap()
            .changed,
        1
    );
    let end = Times::now() - chrono::Duration::seconds(1);
    let expiry = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .times
        .expiry
        .unwrap();
    assert!(expiry >= start && expiry <= end);
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .times
            .expires,
        Some(true)
    );
    let history = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .history
        .as_ref()
        .unwrap()
        .get_entries()
        .len();
    let token = batch_option_token(&session);
    let revision = session.revision;
    assert_eq!(
        session
            .set_entries_expiry(
                &[id.to_string()],
                entry_quick_edit::EntryExpiryAction::Now,
                revision,
                token
            )
            .unwrap()
            .changed,
        1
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
        history + 1
    );
    let expiry = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .times
        .expiry;
    let token = batch_option_token(&session);
    let revision = session.revision;
    assert_eq!(
        session
            .set_entries_expiry(
                &[id.to_string()],
                entry_quick_edit::EntryExpiryAction::Never,
                revision,
                token
            )
            .unwrap()
            .changed,
        1
    );
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .times
            .expiry,
        expiry
    );
    reopen(&dir, &mut session);
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .times
            .expires,
        Some(false)
    );
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .times
            .expiry,
        expiry
    );
}

#[test]
fn native_quick_color_preserves_other_properties_and_standard_noops_with_exact_raw_state() {
    let (dir, mut session, id, _) = fixture();
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    let token = batch_option_token(&session);
    let revision = session.revision;
    assert_eq!(
        session
            .set_entries_color(&batch_option_ids(id), Some("#112233"), revision, token)
            .unwrap()
            .changed,
        0
    );
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), previous);
    for color in ["#123", "#zzzzzz", "112233", "#1234567"] {
        assert!(session
            .set_entries_color(&[id.to_string()], Some(color), revision, token)
            .is_err());
        assert_eq!(session.require_db().unwrap(), &before);
    }
    let original = (*session.require_db().unwrap().entry(id).unwrap()).clone();
    assert_eq!(
        session
            .set_entries_color(&batch_option_ids(id), Some("#aabbcc"), revision, token)
            .unwrap()
            .changed,
        1
    );
    let current = session.require_db().unwrap().entry(id).unwrap();
    assert_eq!(current.background_color, Some("#AABBCC".parse().unwrap()));
    let mut expected_prior = original.clone();
    // Compare every admitted prior property after the explicit history boundary.
    expected_prior.history = None;
    assert_eq!(
        current.history.as_ref().unwrap().get_entries()[0],
        expected_prior
    );
    assert_eq!(current.fields, original.fields);
    assert_eq!(current.foreground_color, original.foreground_color);
    let token = batch_option_token(&session);
    let revision = session.revision;
    assert_eq!(
        session
            .set_entries_color(&[id.to_string()], None, revision, token)
            .unwrap()
            .changed,
        1
    );
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    let token = batch_option_token(&session);
    let revision = session.revision;
    assert_eq!(
        session
            .set_entries_color(&[id.to_string()], None, revision, token)
            .unwrap()
            .changed,
        0
    );
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), previous);
    reopen(&dir, &mut session);
    assert!(session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .background_color
        .is_none());
}

#[test]
fn native_quick_icon_covers_all69_indices_and_preserves_custom_history_resources() {
    let (dir, mut session, id, _) = fixture();
    for index in 0..=68 {
        let token = batch_option_token(&session);
        let revision = session.revision;
        session
            .set_entries_icon(
                &batch_option_ids(id),
                &entry_quick_edit::EntryIconSelection::BuiltIn { index },
                revision,
                token,
            )
            .unwrap();
        let effective = session
            .require_db()
            .unwrap()
            .entry(id)
            .unwrap()
            .icon()
            .cloned()
            .unwrap_or(keepass::db::Icon::BuiltIn(0));
        assert_eq!(effective, keepass::db::Icon::BuiltIn(index as usize));
    }
    let png = BASE64.decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+a9WsAAAAASUVORK5CYII=").unwrap();
    let icon = {
        let db = session.require_db_mut().unwrap();
        let icon = db.root_mut().set_icon_custom_new(png.clone()).id();
        db.root_mut().set_icon_none();
        icon
    };
    let selection = entry_quick_edit::EntryIconSelection::Custom {
        uuid: icon.uuid().to_string(),
    };
    let token = batch_option_token(&session);
    let revision = session.revision;
    assert_eq!(
        session
            .set_entries_icon(&[id.to_string()], &selection, revision, token)
            .unwrap()
            .changed,
        1
    );
    // Give the custom prior version a future age so explicit age maintenance
    // must retain it while removing surrounding built-in versions.
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .times
        .last_modification = Some(Times::now() + chrono::Duration::days(1));
    let token = batch_option_token(&session);
    let revision = session.revision;
    assert_eq!(
        session
            .set_entries_icon(
                &[id.to_string()],
                &entry_quick_edit::EntryIconSelection::BuiltIn { index: 1 },
                revision,
                token
            )
            .unwrap()
            .changed,
        1
    );
    {
        let db = session.require_db().unwrap();
        assert_eq!(db.custom_icon(icon).unwrap().data, png);
        assert_eq!(db.custom_icon(icon).unwrap().entries(true).count(), 1);
        assert_eq!(
            db.entry(id)
                .unwrap()
                .history
                .as_ref()
                .unwrap()
                .get_entries()[0]
                .icon(),
            Some(&keepass::db::Icon::Custom(icon))
        );
    }
    for step in 1..=2 {
        let revision = session.revision;
        let token = batch_option_token(&session);
        if step == 1 {
            assert_eq!(
                session
                    .set_entries_color(&[id.to_string()], Some("#010203"), revision, token)
                    .unwrap()
                    .changed,
                1
            );
        } else {
            assert_eq!(
                session
                    .mutate_entry_tags(
                        &[id.to_string()],
                        &["custom-owner".into()],
                        entry_tags::EntryTagOperation::Add,
                        revision,
                        token
                    )
                    .unwrap()
                    .changed,
                1
            );
        }
        let db = session.require_db().unwrap();
        let custom = db.custom_icon(icon).unwrap();
        let owners = custom.entries(true).collect::<Vec<_>>();
        assert_eq!(owners.len(), 1);
        assert_eq!(owners[0].icon(), Some(&keepass::db::Icon::Custom(icon)));
        assert_eq!(
            db.entry(id).unwrap().historical(step).unwrap().icon(),
            Some(&keepass::db::Icon::Custom(icon))
        );
        assert_eq!(db.custom_icon(icon).unwrap().entries(false).count(), 0);
    }
    reopen(&dir, &mut session);
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .custom_icon(icon)
            .unwrap()
            .data,
        png
    );
    assert_eq!(
        session.require_db().unwrap().entry(id).unwrap().icon(),
        Some(&keepass::db::Icon::BuiltIn(1))
    );
    let history_count = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .history
        .as_ref()
        .unwrap()
        .get_entries()
        .len();
    let offer = session
        .database_maintenance_offer(session.revision)
        .unwrap();
    let token = uuid::Uuid::parse_str(&offer.token).unwrap();
    let result = session
        .maintain_database_with_history_days(
            DatabaseMaintenanceKind::OldHistory,
            offer.revision,
            token,
            Some(0),
        )
        .unwrap();
    assert_eq!(result.deleted, history_count - 1);
    {
        let db = session.require_db().unwrap();
        let current = db.entry(id).unwrap();
        let versions = current.history.as_ref().unwrap().get_entries();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].icon(), Some(&keepass::db::Icon::Custom(icon)));
        let custom = db.custom_icon(icon).unwrap();
        let owners = custom.entries(true).collect::<Vec<_>>();
        assert_eq!(owners.len(), 1);
        assert_eq!(owners[0].icon(), Some(&keepass::db::Icon::Custom(icon)));
    }
    reopen(&dir, &mut session);
    let db = session.require_db().unwrap();
    assert_eq!(db.custom_icon(icon).unwrap().data, png);
    assert_eq!(db.custom_icon(icon).unwrap().entries(true).count(), 1);
    assert_eq!(
        db.entry(id).unwrap().historical(0).unwrap().icon(),
        Some(&keepass::db::Icon::Custom(icon))
    );
}

#[test]
fn native_quick_edits_refuse_invalid_targets_and_restore_pending_reload_after_publication_failure()
{
    let (dir, mut session, id, _) = fixture();
    let mut external = VaultSession::default();
    external
        .open(
            &dir.path().join("synthetic-full-editor.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    external.require_db_mut().unwrap().meta.database_name =
        Some("Synthetic external quick edit".into());
    external.mark_dirty();
    external.save().unwrap();
    external.close();
    let ticket = session.prepare_file_check().unwrap();
    let changed = file_reload::check_file(&ticket).unwrap().unwrap();
    let loaded =
        file_reload::reload_file(session.prepare_file_reload(&ticket, changed).unwrap()).unwrap();
    let reload_token = session
        .stage_file_reload(ticket, loaded)
        .unwrap()
        .token
        .unwrap();
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    let token = batch_option_token(&session);
    let revision = session.revision;
    for selection in [
        entry_quick_edit::EntryIconSelection::BuiltIn { index: 69 },
        entry_quick_edit::EntryIconSelection::Custom {
            uuid: uuid::Uuid::new_v4().to_string(),
        },
    ] {
        assert!(session
            .set_entries_icon(&[id.to_string()], &selection, revision, token)
            .is_err());
    }
    assert!(session
        .set_entries_color(
            &[id.to_string(), uuid::Uuid::new_v4().to_string()],
            Some("#AABBCC"),
            revision,
            token
        )
        .is_err());
    assert!(session
        .set_entries_expiry(
            &[id.to_string()],
            entry_quick_edit::EntryExpiryAction::Now,
            revision + 1,
            token
        )
        .is_err());
    assert!(session
        .set_entries_color(&[id.to_string()], None, revision, uuid::Uuid::new_v4())
        .is_err());
    for kind in ["tags", "expiry", "color", "icon"] {
        let path = session.path.take();
        let refused = match kind {
            "tags" => session
                .mutate_entry_tags(
                    &[id.to_string()],
                    &["new".into()],
                    entry_tags::EntryTagOperation::Add,
                    revision,
                    token,
                )
                .is_err(),
            "expiry" => session
                .set_entries_expiry(
                    &[id.to_string()],
                    entry_quick_edit::EntryExpiryAction::Now,
                    revision,
                    token,
                )
                .is_err(),
            "color" => session
                .set_entries_color(&[id.to_string()], None, revision, token)
                .is_err(),
            "icon" => session
                .set_entries_icon(
                    &[id.to_string()],
                    &entry_quick_edit::EntryIconSelection::BuiltIn { index: 68 },
                    revision,
                    token,
                )
                .is_err(),
            _ => unreachable!(),
        };
        session.path = path;
        assert!(refused, "{kind}");
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), previous);
        assert!(session.pending_file_reload.is_some());
    }
    assert_eq!(
        session
            .apply_file_reload(&reload_token)
            .unwrap()
            .state
            .unwrap()
            .database_name
            .as_deref(),
        Some("Synthetic external quick edit")
    );
}

#[test]
fn native_old_history_keeps_current_future_missing_dates_and_local_reopen_fidelity() {
    let (dir, mut session, id, _) = fixture();
    let original = (*session.require_db().unwrap().entry(id).unwrap()).clone();
    let mut old = original.clone();
    old.times.last_modification = Some(old_time());
    old.set_unprotected(FIELD_TITLE, "Synthetic old version");
    let mut future = original.clone();
    future.times.last_modification = Some(Times::now() + chrono::Duration::days(1));
    future.set_unprotected(FIELD_TITLE, "Synthetic future version");
    let mut missing = original.clone();
    missing.times.last_modification = None;
    missing.set_unprotected(FIELD_TITLE, "Synthetic undated version");
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .history = Some(keepass::db::History::from_entries(vec![
        future.clone(),
        old,
        missing.clone(),
    ]));
    // History::from_entries strips nested containers before maintenance executes.
    // Capture those actual admitted survivors, preserving full raw Entry equality.
    let admitted = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .history
        .as_ref()
        .unwrap()
        .get_entries()
        .clone();
    assert_eq!(admitted.len(), 3);
    let survivors = vec![admitted[0].clone(), admitted[2].clone()];
    let offer = session
        .database_maintenance_offer(session.revision)
        .unwrap();
    let token = uuid::Uuid::parse_str(&offer.token).unwrap();
    let result = session
        .maintain_database_with_history_days(
            DatabaseMaintenanceKind::OldHistory,
            offer.revision,
            token,
            Some(0),
        )
        .unwrap();
    assert_eq!((result.deleted, result.changed), (1, 0));
    let db = session.require_db().unwrap();
    let current = db.entry(id).unwrap();
    assert_eq!(current.fields, original.fields);
    assert_eq!(current.times, original.times);
    assert_eq!(current.history.as_ref().unwrap().get_entries(), &survivors);
    assert_eq!(db.meta.maintenance_history_days, Some(0));
    reopen(&dir, &mut session);
    assert_eq!(
        session
            .database_maintenance_offer(session.revision)
            .unwrap()
            .history_days,
        0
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
}

#[test]
fn native_old_history_metadata_noop_validation_and_publication_refusal_preserve_state() {
    let (_dir, mut session, _id, _) = fixture();
    session
        .require_db_mut()
        .unwrap()
        .meta
        .maintenance_history_days = Some(365);
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    let offer = session
        .database_maintenance_offer(session.revision)
        .unwrap();
    let token = uuid::Uuid::parse_str(&offer.token).unwrap();
    assert_eq!(
        session
            .maintain_database(DatabaseMaintenanceKind::OldHistory, offer.revision, token)
            .unwrap()
            .deleted,
        0
    );
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), previous);
    for (kind, days) in [
        (DatabaseMaintenanceKind::OldHistory, 3651),
        (DatabaseMaintenanceKind::RepairTags, 7),
    ] {
        assert!(session
            .maintain_database_with_history_days(kind, offer.revision, token, Some(days))
            .is_err());
    }
    let path = session.path.take();
    assert!(session
        .maintain_database_with_history_days(
            DatabaseMaintenanceKind::OldHistory,
            offer.revision,
            token,
            Some(7)
        )
        .is_err());
    session.path = path;
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), previous);
    let revision = session.revision;
    assert_eq!(
        session
            .maintain_database_with_history_days(
                DatabaseMaintenanceKind::OldHistory,
                revision,
                token,
                Some(7)
            )
            .unwrap()
            .deleted,
        0
    );
    assert_eq!(session.revision, revision + 1);
    assert!(session.dirty);
    assert_eq!(
        session.require_db().unwrap().meta.maintenance_history_days,
        Some(7)
    );
}
