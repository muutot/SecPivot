// Native183–196 icon transactions; the shared fixture uses disposable local KDBX only.
fn icon_raster(format: image::ImageFormat, width: u32, height: u32) -> Vec<u8> {
    let pixels = image::RgbaImage::from_fn(width, height, |x, y| {
        image::Rgba([(x % 251) as u8, (y % 239) as u8, ((x + y) % 233) as u8, 255])
    });
    let image = image::DynamicImage::ImageRgba8(pixels);
    let image = if format == image::ImageFormat::Jpeg {
        image::DynamicImage::ImageRgb8(image.to_rgb8())
    } else {
        image
    };
    let mut output = std::io::Cursor::new(Vec::new());
    image.write_to(&mut output, format).unwrap();
    output.into_inner()
}

fn icon_resource_xml(depth: usize) -> (Vec<u8>, EntryId, uuid::Uuid) {
    let uuid = |n| BASE64.encode(uuid::Uuid::from_u128(n).as_bytes());
    let owner = EntryId::from_uuid(uuid::Uuid::from_u128(2));
    let icon = uuid::Uuid::from_u128(10);
    let image = BASE64.encode(icon_raster(image::ImageFormat::Png, 2, 3));
    let version = |n: u128, title: &str, children: &str, future: bool| {
        let modified = if future {
            "2099-01-01T00:00:00Z"
        } else {
            "2020-01-01T00:00:00Z"
        };
        format!("<Entry><UUID>{}</UUID><IconID>{}</IconID><CustomIconUUID>{}</CustomIconUUID><String><Key>Title</Key><Value>{title}</Value></String><String><Key>Password</Key><Value Protected=\"True\">c3ludGhldGljLXNlY3JldA==</Value></String><Binary><Key>one</Key><Value Ref=\"0\"/></Binary><Binary><Key>alias</Key><Value Ref=\"0\"/></Binary><Times><LastModificationTime>{modified}</LastModificationTime></Times>{children}</Entry>", uuid(n), (n % 69), uuid(10))
    };
    let mut nested = version(1000, "deep-leaf", "", true);
    for n in 0..depth.saturating_sub(1) {
        nested = version(
            100 + n as u128,
            "deep-node",
            &format!("<History>{nested}</History>"),
            true,
        );
    }
    let nested = format!("<History>{nested}</History>");
    let old = version(3, "old-direct", "", false);
    let future = version(4, "future-direct", &nested, true);
    let current = version(
        2,
        "current-owner",
        &format!("<History>{old}{future}</History>"),
        false,
    );
    let xml = format!("<KeePassFile><Meta><CustomIcons><Icon><UUID>{}</UUID><Data>{image}</Data><Name>Synthetic icon</Name></Icon></CustomIcons></Meta><Root><Group><UUID>{}</UUID><Name>Synthetic resource root</Name><IconID>48</IconID><CustomIconUUID>{}</CustomIconUUID>{current}</Group></Root></KeePassFile>",uuid(10),uuid(1),uuid(10));
    (xml.into_bytes(), owner, icon)
}

fn install_icon_resource_xml(
    session: &mut VaultSession,
    depth: usize,
) -> (EntryId, keepass::db::CustomIconId) {
    let (xml, owner, icon_uuid) = icon_resource_xml(depth);
    let config = session.require_db().unwrap().config.clone();
    let mut database =
        keepass::Database::from_unencrypted_inner_xml(&xml, &[Value::protected(vec![1, 2, 255])])
            .unwrap();
    database.config = config;
    let icon = database
        .iter_all_custom_icons()
        .find(|i| i.id().uuid() == icon_uuid)
        .unwrap()
        .id();
    *session.require_db_mut().unwrap() = database;
    session.mark_dirty();
    session.snapshot().unwrap();
    (owner, icon)
}

#[test]
fn native_group_icons_cover_all69_custom_fallback_reset_noops_and_untouched_descendants() {
    let (dir, mut session, entry, destination) = fixture();
    let group_id = helpers::parse_group_id(&destination).unwrap();
    let original_entry = (*session.require_db().unwrap().entry(entry).unwrap()).clone();
    let original_root = (*session.require_db().unwrap().root()).clone();
    for index in 0..69 {
        let token = batch_option_token(&session);
        let revision = session.revision;
        let reply = session
            .set_group_icon_selection(
                &destination,
                Some(&entry_quick_edit::EntryIconSelection::BuiltIn { index }),
                revision,
                token,
            )
            .unwrap();
        assert_eq!(reply.changed, 1);
        let db = session.require_db().unwrap();
        assert_eq!(
            db.group(group_id).unwrap().icon(),
            Some(&keepass::db::Icon::BuiltIn(index as usize))
        );
        assert_eq!(*db.entry(entry).unwrap(), original_entry);
        assert_eq!(*db.root(), original_root);
    }
    let icon = session
        .require_db_mut()
        .unwrap()
        .create_custom_icon(icon_raster(image::ImageFormat::Png, 2, 3))
        .id();
    let token = batch_option_token(&session);
    let revision = session.revision;
    assert_eq!(
        session
            .set_group_icon_selection(
                &destination,
                Some(&entry_quick_edit::EntryIconSelection::Custom {
                    uuid: icon.to_string()
                }),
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
            .group(group_id)
            .unwrap()
            .icon_builtin(),
        Some(68)
    );
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .custom_icon(icon)
            .unwrap()
            .groups()
            .count(),
        1
    );
    let token = batch_option_token(&session);
    let revision = session.revision;
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    assert_eq!(
        session
            .set_group_icon_selection(
                &destination,
                Some(&entry_quick_edit::EntryIconSelection::Custom {
                    uuid: icon.to_string()
                }),
                revision,
                token
            )
            .unwrap()
            .changed,
        0
    );
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), previous);
    reopen(&dir, &mut session);
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .group(group_id)
            .unwrap()
            .icon_builtin(),
        Some(68)
    );
    let token = batch_option_token(&session);
    let revision = session.revision;
    assert_eq!(
        session
            .set_group_icon_selection(&destination, None, revision, token)
            .unwrap()
            .changed,
        1
    );
    assert!(session
        .require_db()
        .unwrap()
        .group(group_id)
        .unwrap()
        .icon()
        .is_none());
    let token = batch_option_token(&session);
    let revision = session.revision;
    let before = session.require_db().unwrap().clone();
    for selection in [
        None,
        Some(entry_quick_edit::EntryIconSelection::BuiltIn { index: 48 }),
    ] {
        assert_eq!(
            session
                .set_group_icon_selection(&destination, selection.as_ref(), revision, token)
                .unwrap()
                .changed,
            0
        );
        assert_eq!(session.require_db().unwrap(), &before);
    }
}

#[test]
fn native_group_icon_admission_invalid_missing_readonly_and_old_origins_are_atomic() {
    let (_dir, mut session, _, destination) = fixture();
    session.snapshot().unwrap();
    let revision = session.revision;
    let token = batch_option_token(&session);
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    for (group, selection, revision, token) in [
        (
            destination.clone(),
            Some(entry_quick_edit::EntryIconSelection::BuiltIn { index: 69 }),
            revision,
            token,
        ),
        (
            destination.clone(),
            Some(entry_quick_edit::EntryIconSelection::Custom {
                uuid: uuid::Uuid::new_v4().to_string(),
            }),
            revision,
            token,
        ),
        ("root".into(), None, revision, token),
        (uuid::Uuid::new_v4().to_string(), None, revision, token),
        (destination.clone(), None, revision + 1, token),
        (destination.clone(), None, revision, uuid::Uuid::new_v4()),
    ] {
        assert!(session
            .set_group_icon_selection(&group, selection.as_ref(), revision, token)
            .is_err());
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), previous);
    }
    session.save_failures = u32::MAX;
    assert!(session
        .set_group_icon_selection(&destination, None, revision, token)
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
}

#[test]
fn native_icon_catalog_and_age_retention_preserve_real_depth65_binary_aliases_and_kdbx() {
    let (dir, mut session, _, _) = fixture();
    let (owner, icon) = install_icon_resource_xml(&mut session, 64);
    let token = batch_option_token(&session);
    let catalog = session
        .get_custom_icon_catalog(session.revision, token)
        .unwrap();
    assert_eq!(catalog.icons.len(), 1);
    assert_eq!(
        (
            catalog.icons[0].current_references,
            catalog.icons[0].historical_references,
            catalog.icons[0].group_references
        ),
        (1, 66, 1)
    );
    let db = session.require_db().unwrap();
    let current = db.entry(owner).unwrap();
    let resource = db.custom_icon(icon).unwrap();
    let leaf = resource
        .entries(true)
        .find(|entry| {
            entry.owner_id() == owner && entry.history_path() == [vec![1], vec![0; 64]].concat()
        })
        .unwrap();
    assert_eq!(leaf.history_path().len(), 65);
    assert_eq!(leaf.get_title(), Some("deep-leaf"));
    assert_ne!(leaf.id(), owner);
    let survivor = db.entry(owner).unwrap().historical(1).unwrap().clone();
    let binary = db
        .entry(owner)
        .unwrap()
        .attachment_by_name("one")
        .unwrap()
        .id();
    let original_current = (*current).clone();
    let offer = session
        .database_maintenance_offer(session.revision)
        .unwrap();
    let reply = session
        .maintain_database_with_history_days(
            DatabaseMaintenanceKind::OldHistory,
            offer.revision,
            uuid::Uuid::parse_str(&offer.token).unwrap(),
            Some(0),
        )
        .unwrap();
    assert_eq!(reply.deleted, 1);
    let current = session.require_db().unwrap().entry(owner).unwrap();
    assert_eq!(current.history.as_ref().unwrap().get_entries(), &[survivor]);
    assert_eq!(current.fields, original_current.fields);
    assert_eq!(current.times, original_current.times);
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .custom_icon(icon)
            .unwrap()
            .entries(true)
            .count(),
        66
    );
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .attachment(binary)
            .unwrap()
            .entries(true)
            .count(),
        66
    );
    reopen(&dir, &mut session);
    let resource = session.require_db().unwrap().custom_icon(icon).unwrap();
    let leaf = resource
        .entries(true)
        .find(|entry| entry.owner_id() == owner && entry.history_path() == vec![0; 65])
        .unwrap();
    assert_eq!(leaf.get_title(), Some("deep-leaf"));
    assert_eq!(leaf.history_path().len(), 65);
    assert_eq!(
        leaf.attachment_by_name("one").unwrap().data.get(),
        &[1, 2, 255]
    );
    assert_eq!(leaf.icon_builtin(), Some((1000 % 69) as usize));
}

#[test]
fn native_custom_icon_delete_restores_all_recursive_fallbacks_and_records_only_explicit_tombstones()
{
    let (dir, mut session, _, _) = fixture();
    let (owner, icon) = install_icon_resource_xml(&mut session, 3);
    let db = session.require_db().unwrap();
    let original_current = (*db.entry(owner).unwrap()).clone();
    let binary = db
        .entry(owner)
        .unwrap()
        .attachment_by_name("one")
        .unwrap()
        .id();
    let token = batch_option_token(&session);
    let revision = session.revision;
    let result = session
        .delete_custom_icons(
            &[icon.to_string(), icon.to_string().to_uppercase()],
            revision,
            token,
        )
        .unwrap();
    assert_eq!(result.changed, 1);
    let db = session.require_db().unwrap();
    assert!(db.custom_icon(icon).is_none());
    assert!(db
        .deleted_objects
        .get(&icon.uuid())
        .is_some_and(|date| date.is_some()));
    assert_eq!(db.root().icon(), Some(&keepass::db::Icon::BuiltIn(48)));
    let current = db.entry(owner).unwrap();
    assert_eq!(current.icon(), Some(&keepass::db::Icon::BuiltIn(2)));
    assert_eq!(current.fields, original_current.fields);
    assert_eq!(current.times, original_current.times);
    assert_eq!(current.history.as_ref().unwrap().get_entries().len(), 2);
    assert_eq!(
        current.historical(1).unwrap().historical(0).unwrap().icon(),
        Some(&keepass::db::Icon::BuiltIn((101 % 69) as usize))
    );
    assert!(db.attachment(binary).is_some());
    reopen(&dir, &mut session);
    assert_eq!(
        session
            .require_db()
            .unwrap()
            .entry(owner)
            .unwrap()
            .historical(1)
            .unwrap()
            .historical(0)
            .unwrap()
            .icon(),
        Some(&keepass::db::Icon::BuiltIn((101 % 69) as usize))
    );
}

#[test]
fn native_custom_icon_rename_exact_names_decimal_normalization_noops_and_readonly_catalog() {
    let (_dir, mut session, _, _) = fixture();
    let icon = session
        .require_db_mut()
        .unwrap()
        .create_custom_icon(icon_raster(image::ImageFormat::Png, 2, 3))
        .id();
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    for name in ["", "123", "１２３", "١٢٣", "123\n"] {
        let token = batch_option_token(&session);
        assert_eq!(
            session
                .rename_custom_icon(&icon.to_string(), name, session.revision, token)
                .unwrap()
                .changed,
            0
        );
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), previous);
    }
    for name in ["  literal  ", "123\n\n", "Ⅻ", "A１２３", "名称"] {
        let token = batch_option_token(&session);
        assert_eq!(
            session
                .rename_custom_icon(&icon.to_string(), name, session.revision, token)
                .unwrap()
                .changed,
            1
        );
        let db = session.require_db().unwrap();
        assert_eq!(db.custom_icon(icon).unwrap().name.as_deref(), Some(name));
        assert!(db
            .custom_icon(icon)
            .unwrap()
            .last_modification_time
            .is_some());
        assert!(db.custom_icon(icon).unwrap().entries(true).next().is_none());
    }
    let before = session.require_db().unwrap().clone();
    let token = batch_option_token(&session);
    for name in ["x".repeat(4097), "bad\0name".into()] {
        assert!(session
            .rename_custom_icon(&icon.to_string(), &name, session.revision, token)
            .is_err());
        assert_eq!(session.require_db().unwrap(), &before);
    }
    session.save_failures = u32::MAX;
    assert_eq!(
        session
            .get_custom_icon_catalog(session.revision, token)
            .unwrap()
            .icons
            .len(),
        1
    );
    assert!(session
        .rename_custom_icon(&icon.to_string(), "new", session.revision, token)
        .is_err());
    assert!(session
        .delete_custom_icons(&[icon.to_string()], session.revision, token)
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
}

#[test]
fn native_icon_rasters_all_seven_formats_import_preview_export_geometry_and_invalid_admission() {
    for format in [
        image::ImageFormat::Png,
        image::ImageFormat::Jpeg,
        image::ImageFormat::Gif,
        image::ImageFormat::Bmp,
        image::ImageFormat::Ico,
        image::ImageFormat::Tiff,
        image::ImageFormat::WebP,
    ] {
        let (dir, mut session, _, _) = fixture();
        let before_entries = session
            .require_db()
            .unwrap()
            .iter_all_entries()
            .map(|e| (*e).clone())
            .collect::<Vec<_>>();
        let bytes = icon_raster(format, 10, 20);
        let token = batch_option_token(&session);
        let prepared = custom_icons::prepare_custom_icon(&bytes, Some("123")).unwrap();
        let result = session
            .import_custom_icons(vec![prepared], session.revision, token)
            .unwrap();
        assert_eq!(result.uuids.len(), 1);
        let icon = session
            .require_db()
            .unwrap()
            .iter_all_custom_icons()
            .next()
            .unwrap();
        assert_eq!(icon.name.as_deref(), Some("123"));
        assert!(icon.last_modification_time.is_none());
        assert_eq!(icon.entries(true).count(), 0);
        assert_eq!(icon.groups().count(), 0);
        assert_eq!(
            (
                image::load_from_memory(&icon.data).unwrap().width(),
                image::load_from_memory(&icon.data).unwrap().height()
            ),
            (10, 20)
        );
        assert!(icon.data.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert_eq!(
            session
                .require_db()
                .unwrap()
                .iter_all_entries()
                .map(|e| (*e).clone())
                .collect::<Vec<_>>(),
            before_entries
        );
        reopen(&dir, &mut session);
        assert_eq!(session.require_db().unwrap().num_custom_icons(), 1);
    }
    let large = icon_raster(image::ImageFormat::Png, 256, 64);
    let preview = custom_icons::encode_custom_icon_preview(&large).unwrap();
    let exported = custom_icons::encode_custom_icon_png(&large).unwrap();
    let preview = image::load_from_memory(&preview).unwrap();
    let exported = image::load_from_memory(&exported).unwrap();
    assert_eq!((preview.width(), preview.height()), (128, 32));
    assert_eq!((exported.width(), exported.height()), (256, 64));
    let (_dir, mut session, _, _) = fixture();
    let token = batch_option_token(&session);
    let imported = custom_icons::prepare_custom_icon(&large, Some("nonsquare")).unwrap();
    session
        .import_custom_icons(vec![imported], session.revision, token)
        .unwrap();
    let icon = session
        .require_db()
        .unwrap()
        .iter_all_custom_icons()
        .next()
        .unwrap();
    let normalized = image::load_from_memory(&icon.data).unwrap();
    assert_eq!((normalized.width(), normalized.height()), (128, 128));
    for invalid in [
        vec![],
        b"<svg/>".to_vec(),
        b"RIFFsyntheticbad".to_vec(),
        vec![0; 8 * 1024 * 1024 + 1],
        icon_raster(image::ImageFormat::Png, 4097, 1),
    ] {
        assert!(custom_icons::prepare_custom_icon(&invalid, None).is_err());
        assert!(custom_icons::encode_custom_icon_preview(&invalid).is_err());
    }
    assert!(custom_icons::prepare_custom_icon(&large, Some(&"x".repeat(4097))).is_err());
    assert!(custom_icons::prepare_custom_icon(&large, Some("bad\0name")).is_err());
}

#[test]
fn native_icon_pool_import_bounds_and_raw_preview_caps_are_atomic_and_readonly() {
    let (_dir, mut session, _, _) = fixture();
    let bytes = icon_raster(image::ImageFormat::Png, 1, 1);
    let token = batch_option_token(&session);
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    let prepared = (0..65)
        .map(|_| custom_icons::prepare_custom_icon(&bytes, None).unwrap())
        .collect();
    assert!(session
        .import_custom_icons(prepared, session.revision, token)
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), previous);
    for _ in 0..512 {
        session
            .require_db_mut()
            .unwrap()
            .create_custom_icon(vec![0]);
    }
    assert_eq!(
        session
            .custom_icon_preview_inputs(session.revision, token)
            .unwrap()
            .len(),
        512
    );
    let before = session.require_db().unwrap().clone();
    assert!(session
        .import_custom_icons(
            vec![custom_icons::prepare_custom_icon(&bytes, None).unwrap()],
            session.revision,
            token
        )
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    session
        .require_db_mut()
        .unwrap()
        .create_custom_icon(vec![0]);
    assert!(session
        .custom_icon_preview_inputs(session.revision, token)
        .is_err());
    let (_dir, mut session, _, _) = fixture();
    let token = batch_option_token(&session);
    session.save_failures = u32::MAX;
    for _ in 0..4 {
        session
            .require_db_mut()
            .unwrap()
            .create_custom_icon(vec![0; 3 * 1024 * 1024]);
    }
    let before = session.require_db().unwrap().clone();
    assert_eq!(
        session
            .custom_icon_preview_inputs(session.revision, token)
            .unwrap()
            .len(),
        4
    );
    assert_eq!(session.require_db().unwrap(), &before);
    session
        .require_db_mut()
        .unwrap()
        .create_custom_icon(vec![0]);
    assert!(session
        .custom_icon_preview_inputs(session.revision, token)
        .is_err());
    let (_dir, mut session, _, _) = fixture();
    let token = batch_option_token(&session);
    session
        .require_db_mut()
        .unwrap()
        .create_custom_icon(vec![0; 3 * 1024 * 1024 + 1]);
    let before = session.require_db().unwrap().clone();
    assert!(session
        .custom_icon_preview_inputs(session.revision, token)
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
}

#[test]
fn native_icon_mutation_publication_failures_preserve_complete_session_and_pending_reload_retry() {
    let (dir, mut session, _, destination) = fixture();
    let icon = session
        .require_db_mut()
        .unwrap()
        .create_custom_icon(icon_raster(image::ImageFormat::Png, 1, 1))
        .id();
    session.mark_dirty();
    session.save().unwrap();
    let mut external = VaultSession::default();
    external
        .open(
            &dir.path().join("synthetic-full-editor.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    external.require_db_mut().unwrap().meta.database_name = Some("Synthetic icon reload".into());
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
    let revision = session.revision;
    let token = batch_option_token(&session);
    for kind in ["group", "rename", "delete", "import"] {
        let path = session.path.take();
        let refused = match kind {
            "group" => session
                .set_group_icon_selection(
                    &destination,
                    Some(&entry_quick_edit::EntryIconSelection::BuiltIn { index: 68 }),
                    revision,
                    token,
                )
                .is_err(),
            "rename" => session
                .rename_custom_icon(&icon.to_string(), "changed", revision, token)
                .is_err(),
            "delete" => session
                .delete_custom_icons(&[icon.to_string()], revision, token)
                .is_err(),
            "import" => session
                .import_custom_icons(
                    vec![custom_icons::prepare_custom_icon(
                        &icon_raster(image::ImageFormat::Png, 1, 1),
                        None,
                    )
                    .unwrap()],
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
        Some("Synthetic icon reload")
    );
}
