// Unified native197–209 group metadata, icon and custom-data transactions.
fn group_property_patch(value: serde_json::Value) -> GroupPropertiesPatch {
    serde_json::from_value(value).unwrap()
}
fn group_property_read(session: &VaultSession, target: &str) -> serde_json::Value {
    serde_json::to_value(
        session
            .group_properties_offer(
                target,
                session.revision,
                session
                    .custom_icon_catalog_origin(session.revision)
                    .unwrap(),
            )
            .unwrap(),
    )
    .unwrap()
}
fn group_property_edit(
    session: &mut VaultSession,
    target: &str,
    value: serde_json::Value,
) -> Result<EntryQuickEditResult, String> {
    let revision = session.revision;
    let token = session
        .custom_icon_catalog_origin(session.revision)
        .unwrap();
    session.update_group_properties(target, &group_property_patch(value), revision, token)
}
fn group_property_data() -> std::collections::HashMap<String, CustomDataItem> {
    let date = chrono::Timelike::with_nanosecond(&old_time(), 123_456_789).unwrap();
    [
        ("", None),
        (" ", Some(CustomDataValue::String(String::new()))),
        ("A;|B", Some(CustomDataValue::Binary(Vec::new()))),
        ("binary", Some(CustomDataValue::Binary(vec![0, 1, 255]))),
        (
            "text",
            Some(CustomDataValue::String("  exact 内容  ".into())),
        ),
    ]
    .into_iter()
    .map(|(key, value)| {
        (
            key.to_owned(),
            CustomDataItem {
                value,
                last_modification_time: Some(date),
            },
        )
    })
    .collect()
}
#[test]
fn native_group_property_raw_root_reads_preserve_exact_values_and_nanoseconds_without_mutation() {
    use chrono::Timelike;
    let (_dir, mut session, entry, destination) = fixture();
    {
        let db = session.require_db_mut().unwrap();
        let mut group = db.root_mut();
        group.name = "  stored root 名称  ".into();
        group.notes = Some(" literal\nnotes ".into());
        group.tags = vec!["one".into(), "one".into(), " legacy;value ".into()];
        group.enable_searching = None;
        group.enable_autotype = Some(false);
        group.default_autotype_sequence = Some(" \t{TITLE} ".into());
        group.times.expires = None;
        group.times.expiry = Some(old_time().with_nanosecond(123_456_789).unwrap());
        group.custom_data = group_property_data();
    }
    session.mark_dirty();
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    let offer = group_property_read(&session, "root");
    let group = &offer["group"];
    assert_eq!(
        group["uuid"],
        session.require_db().unwrap().root().id().to_string()
    );
    assert_ne!(group["uuid"], "root");
    assert_eq!(group["name"], "  stored root 名称  ");
    assert_eq!(group["tags"], json!(["one", "one", " legacy;value "]));
    assert!(group["searchingSetting"].is_null());
    assert!(group["expiryEnabled"].is_null());
    assert_eq!(group["expiry"], "2020-01-02T03:04:05.123456789Z");
    assert_eq!(group["autoTypeSequence"], " \t{TITLE} ");
    assert_eq!(group["searchingInherited"], true);
    assert_eq!(group["autoTypeInherited"], true);
    assert_eq!(group["autoTypeInheritedSequence"], "");
    let rows = group["customData"].as_array().unwrap();
    assert_eq!(rows.len(), 5);
    assert_eq!(
        rows.iter()
            .map(|row| row["key"].as_str().unwrap())
            .collect::<Vec<_>>(),
        vec!["", " ", "A;|B", "binary", "text"]
    );
    assert!(rows[0].get("value").is_none());
    assert_eq!(rows[1]["value"], "");
    assert_eq!(rows[2]["binary"], "");
    assert_eq!(rows[3]["binary"], "AAH/");
    assert_eq!(rows[4]["value"], "  exact 内容  ");
    assert_eq!(rows[3]["modified"], "2020-01-02T03:04:05.123456789Z");
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), previous);
    assert!(session.require_db().unwrap().entry(entry).is_some());
    assert_eq!(
        group_property_read(&session, &destination)["group"]["autoTypeInherited"],
        false
    );
    session.save_failures = u32::MAX;
    assert!(session
        .group_properties_offer(
            "root",
            session.revision,
            session
                .custom_icon_catalog_origin(session.revision)
                .unwrap()
        )
        .is_ok());
    assert!(group_property_edit(&mut session, "root", json!({"name":"blocked"})).is_err());
    assert_eq!(session.require_db().unwrap(), &before);
}
#[test]
fn native_group_property_all69_root_icons_custom_fallback_and_reset_are_source_bound() {
    let (dir, mut session, entry, destination) = fixture();
    let unchanged_entry = (*session.require_db().unwrap().entry(entry).unwrap()).clone();
    let group_id = helpers::parse_group_id(&destination).unwrap();
    let unchanged_child = (*session.require_db().unwrap().group(group_id).unwrap()).clone();
    for index in 0..69 {
        let reply = group_property_edit(
            &mut session,
            "root",
            json!({"icon":{"kind":"builtIn","index":index}}),
        )
        .unwrap();
        assert_eq!(reply.changed, 1);
        assert_eq!(
            session.require_db().unwrap().root().icon_builtin(),
            Some(index)
        );
        assert_eq!(reply.state.root.icon, Some(index as u32));
        assert_eq!(
            *session.require_db().unwrap().entry(entry).unwrap(),
            unchanged_entry
        );
        assert_eq!(
            *session.require_db().unwrap().group(group_id).unwrap(),
            unchanged_child
        );
    }
    let icon = session
        .require_db_mut()
        .unwrap()
        .create_custom_icon(icon_raster(image::ImageFormat::Png, 2, 3))
        .id();
    assert_eq!(
        group_property_edit(
            &mut session,
            "root",
            json!({"icon":{"kind":"custom","uuid":icon.to_string()}})
        )
        .unwrap()
        .changed,
        1
    );
    assert_eq!(
        session.require_db().unwrap().root().icon_builtin(),
        Some(68)
    );
    assert_eq!(
        group_property_read(&session, "root")["group"]["customIcon"],
        icon.to_string()
    );
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    assert_eq!(
        group_property_edit(
            &mut session,
            "root",
            json!({"icon":{"kind":"custom","uuid":icon.to_string()}})
        )
        .unwrap()
        .changed,
        0
    );
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), previous);
    reopen(&dir, &mut session);
    assert_eq!(
        session.require_db().unwrap().root().icon_builtin(),
        Some(68)
    );
    assert_eq!(
        session.require_db().unwrap().root().icon(),
        Some(&keepass::db::Icon::Custom(icon))
    );
    assert_eq!(
        group_property_edit(&mut session, "root", json!({"icon":{"kind":"default"}}))
            .unwrap()
            .changed,
        1
    );
    for value in [
        json!({"icon":{"kind":"default"}}),
        json!({"icon":{"kind":"builtIn","index":48}}),
    ] {
        let before = session.require_db().unwrap().clone();
        assert_eq!(
            group_property_edit(&mut session, "root", value)
                .unwrap()
                .changed,
            0
        );
        assert_eq!(session.require_db().unwrap(), &before);
    }
    let revision = session.revision;
    let token = batch_option_token(&session);
    assert_eq!(
        session
            .set_group_icon_selection(
                "root",
                Some(&EntryIconSelection::BuiltIn { index: 7 }),
                revision,
                token
            )
            .unwrap()
            .changed,
        1
    );
    assert_eq!(session.snapshot().unwrap().root.icon, Some(7));
}
#[test]
fn native_group_property_noop_and_omitted_dormant_flags_preserve_full_database_and_session() {
    let (_dir, mut session, _, destination) = fixture();
    let id = helpers::parse_group_id(&destination).unwrap();
    for flag in [None, Some(false), Some(true)] {
        for sequence in [None, Some(String::new()), Some(" \t ".to_owned())] {
            {
                let mut group = session.require_db_mut().unwrap().group_mut(id).unwrap();
                group.name = " literal ".into();
                group.notes = Some(" notes ".into());
                group.tags = vec!["one".into(), "one".into(), " legacy;value ".into()];
                group.times.expires = flag;
                group.times.expiry = Some(old_time());
                group.default_autotype_sequence = sequence.clone();
                group.enable_searching = None;
                group.enable_autotype = None;
                group.set_icon_none();
            }
            session.mark_dirty();
            session.snapshot().unwrap();
            for patch in [
                json!({}),
                json!({"name":" literal ","notes":" notes ","tags":["one","one"," legacy;value "],"searching":"inherit","autoType":{"enabled":"inherit"},"customDataRemove":[],"icon":{"kind":"builtIn","index":48}}),
            ] {
                let before = session.require_db().unwrap().clone();
                let previous = state(&session);
                assert_eq!(
                    group_property_edit(&mut session, &destination, patch)
                        .unwrap()
                        .changed,
                    0
                );
                assert_eq!(session.require_db().unwrap(), &before);
                assert_eq!(state(&session), previous);
            }
            if flag != Some(true) {
                let before = session.require_db().unwrap().clone();
                assert_eq!(
                    group_property_edit(
                        &mut session,
                        &destination,
                        json!({"expiry":{"kind":"never"}})
                    )
                    .unwrap()
                    .changed,
                    0
                );
                assert_eq!(session.require_db().unwrap(), &before);
            }
        }
    }
}
#[test]
fn native_group_property_combined_edits_remove_only_exact_target_keys_and_save_reopen() {
    let (dir, mut session, entry, destination) = fixture();
    let id = helpers::parse_group_id(&destination).unwrap();
    {
        let db = session.require_db_mut().unwrap();
        db.group_mut(id).unwrap().custom_data = group_property_data();
        db.root_mut().custom_data = group_property_data();
    }
    let before_entry = (*session.require_db().unwrap().entry(entry).unwrap()).clone();
    let before_root = (*session.require_db().unwrap().root()).clone();
    let retained = session.require_db().unwrap().group(id).unwrap().custom_data["binary"].clone();
    let revision = session.revision;
    let reply=group_property_edit(&mut session,&destination,json!({"name":"  changed 名称  ","notes":" literal\nnotes ","tags":["one","two","one"],"searching":"disabled","expiry":{"kind":"at","value":"2028-02-29T12:34:56.123456789+08:00"},"autoType":{"enabled":"enabled","sequence":{"kind":"override","value":" \t{TITLE}\n "}},"icon":{"kind":"builtIn","index":68},"customDataRemove":[""," ","A;|B"]})).unwrap();
    assert_eq!(reply.changed, 1);
    assert_eq!(session.revision, revision + 1);
    let db = session.require_db().unwrap();
    let group = db.group(id).unwrap();
    assert_eq!(group.name, "  changed 名称  ");
    assert_eq!(group.notes.as_deref(), Some(" literal\nnotes "));
    assert_eq!(group.tags, vec!["one", "two", "one"]);
    assert_eq!(group.enable_searching, Some(false));
    assert_eq!(group.enable_autotype, Some(true));
    assert_eq!(
        group.default_autotype_sequence.as_deref(),
        Some(" \t{TITLE}\n ")
    );
    assert_eq!(group.times.expires, Some(true));
    assert_eq!(
        group
            .times
            .expiry
            .unwrap()
            .and_utc()
            .to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true),
        "2028-02-29T04:34:56.123456789Z"
    );
    assert_eq!(group.icon_builtin(), Some(68));
    assert_eq!(group.custom_data.len(), 2);
    assert_eq!(group.custom_data["binary"], retained);
    assert_eq!(*db.entry(entry).unwrap(), before_entry);
    assert_eq!(*db.root(), before_root);
    reopen(&dir, &mut session);
    let group = session.require_db().unwrap().group(id).unwrap();
    assert_eq!(group.name, "  changed 名称  ");
    assert_eq!(group.custom_data["binary"].value, retained.value);
    assert!(!group.custom_data.contains_key("A;|B"));
    assert_eq!(
        group.default_autotype_sequence.as_deref(),
        Some(" \t{TITLE}\n ")
    );
}
#[test]
fn native_group_property_empty_notes_never_and_inherit_preserve_dormant_date_and_raw_empty_sequence(
) {
    let (_dir, mut session, _, destination) = fixture();
    let id = helpers::parse_group_id(&destination).unwrap();
    {
        let mut group = session.require_db_mut().unwrap().group_mut(id).unwrap();
        group.notes = Some("clear me".into());
        group.times.expires = Some(true);
        group.times.expiry = Some(old_time());
        group.enable_searching = Some(false);
        group.enable_autotype = Some(false);
        group.default_autotype_sequence = Some("own".into());
    }
    assert_eq!(group_property_edit(&mut session,&destination,json!({"notes":"","searching":"inherit","expiry":{"kind":"never"},"autoType":{"enabled":"inherit","sequence":{"kind":"inherit"}}})).unwrap().changed,1);
    let group = session.require_db().unwrap().group(id).unwrap();
    assert!(group.notes.is_none());
    assert_eq!(group.times.expires, Some(false));
    assert_eq!(group.times.expiry, Some(old_time()));
    assert!(group.enable_searching.is_none());
    assert!(group.enable_autotype.is_none());
    assert!(group.default_autotype_sequence.is_none());
    session
        .require_db_mut()
        .unwrap()
        .group_mut(id)
        .unwrap()
        .default_autotype_sequence = Some(String::new());
    let before = session.require_db().unwrap().clone();
    assert_eq!(
        group_property_edit(
            &mut session,
            &destination,
            json!({"autoType":{"sequence":{"kind":"override","value":""}}})
        )
        .unwrap()
        .changed,
        0
    );
    assert_eq!(session.require_db().unwrap(), &before);
}
#[test]
fn native_group_property_invalid_whole_patches_missing_icons_keys_dates_and_origins_are_atomic() {
    let (_dir, mut session, _, destination) = fixture();
    let id = helpers::parse_group_id(&destination).unwrap();
    session
        .require_db_mut()
        .unwrap()
        .group_mut(id)
        .unwrap()
        .custom_data = group_property_data();
    session.snapshot().unwrap();
    let before = session.require_db().unwrap().clone();
    let previous = state(&session);
    for patch in [
        json!({"name":"changed","customDataRemove":["missing"]}),
        json!({"name":"changed","customDataRemove":["",""]}),
        json!({"name":"x\0y"}),
        json!({"name":"中".repeat(1366)}),
        json!({"notes":"x".repeat(1_048_577)}),
        json!({"tags":["ordinary","bad;tag"]}),
        json!({"tags":[" padded "]}),
        json!({"tags":vec!["a";4097]}),
        json!({"autoType":{"sequence":{"kind":"override","value":"x".repeat(65537)}}}),
        json!({"icon":{"kind":"builtIn","index":69},"name":"changed"}),
        json!({"icon":{"kind":"custom","uuid":uuid::Uuid::new_v4().to_string()},"name":"changed"}),
    ] {
        assert!(group_property_edit(&mut session, &destination, patch).is_err());
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), previous);
    }
    for date in [
        "2027-02-29T00:00:00Z",
        "2028-01-01T00:00:60Z",
        "0000-01-01T00:00:00Z",
        "10000-01-01T00:00:00Z",
        "0001-01-01T00:00:00+01:00",
        "bad",
    ] {
        assert!(group_property_edit(
            &mut session,
            &destination,
            json!({"name":"changed","expiry":{"kind":"at","value":date}})
        )
        .is_err());
        assert_eq!(session.require_db().unwrap(), &before);
    }
    for value in [
        json!({"unknown":1}),
        json!({"expiry":{"kind":"never","extra":1}}),
        json!({"autoType":{"enabled":"default"}}),
        json!({"autoType":{"sequence":{"kind":"inherit","extra":1}}}),
        json!({"icon":{"kind":"default","index":48}}),
    ] {
        assert!(
            serde_json::from_value::<GroupPropertiesPatch>(value.clone()).is_err(),
            "unexpectedly accepted synthetic patch: {value}"
        );
    }
    let revision = session.revision;
    let token = batch_option_token(&session);
    let patch = group_property_patch(json!({"name":"changed"}));
    for (target, rev, lifetime) in [
        (destination.clone(), revision + 1, token),
        (destination.clone(), revision, uuid::Uuid::new_v4()),
        (uuid::Uuid::new_v4().to_string(), revision, token),
        ("ROOT".into(), revision, token),
        ("x".repeat(37), revision, token),
    ] {
        assert!(session
            .update_group_properties(&target, &patch, rev, lifetime)
            .is_err());
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(state(&session), previous);
    }
}
#[test]
fn native_group_property_raw_metadata_projection_limits_refuse_without_changing_database() {
    let (_dir, mut session, _, destination) = fixture();
    let id = helpers::parse_group_id(&destination).unwrap();
    for kind in ["items", "key", "value", "aggregate"] {
        {
            let mut group = session.require_db_mut().unwrap().group_mut(id).unwrap();
            group.custom_data.clear();
            match kind {
                "items" => {
                    for i in 0..4097 {
                        group
                            .custom_data
                            .insert(i.to_string(), CustomDataItem::default());
                    }
                }
                "key" => {
                    group
                        .custom_data
                        .insert("x".repeat(4097), CustomDataItem::default());
                }
                "value" => {
                    group.custom_data.insert(
                        "big".into(),
                        CustomDataItem {
                            value: Some(CustomDataValue::Binary(vec![0; 1_048_577])),
                            last_modification_time: None,
                        },
                    );
                }
                "aggregate" => {
                    for i in 0..4 {
                        group.custom_data.insert(
                            i.to_string(),
                            CustomDataItem {
                                value: Some(CustomDataValue::String("x".repeat(1_048_576))),
                                last_modification_time: None,
                            },
                        );
                    }
                }
                _ => unreachable!(),
            }
        }
        let before = session.require_db().unwrap().clone();
        assert!(session
            .group_properties_offer(&destination, session.revision, batch_option_token(&session))
            .is_err());
        assert_eq!(session.require_db().unwrap(), &before);
    }
}
#[test]
fn native_group_property_parent_flags_and_literal_whitespace_sequence_reach_both_runtime_paths() {
    let (_dir, mut session, entry, destination) = fixture();
    let id = helpers::parse_group_id(&destination).unwrap();
    {
        let db = session.require_db_mut().unwrap();
        let mut root = db.root_mut();
        root.enable_searching = Some(false);
        root.enable_autotype = Some(true);
        root.default_autotype_sequence = Some("parent".into());
    }
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(entry)
        .unwrap()
        .move_to(id)
        .unwrap();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(entry)
        .unwrap()
        .autotype = Some(AutoType {
        enabled: true,
        ..Default::default()
    });
    let offer = group_property_read(&session, &destination);
    assert_eq!(offer["group"]["searchingInherited"], false);
    assert_eq!(offer["group"]["autoTypeInherited"], true);
    assert_eq!(offer["group"]["autoTypeInheritedSequence"], "parent");
    for sequence in [" ", "\t\n", "  {TITLE}  "] {
        assert_eq!(
            group_property_edit(
                &mut session,
                &destination,
                json!({"autoType":{"sequence":{"kind":"override","value":sequence}}})
            )
            .unwrap()
            .changed,
            1
        );
        assert_eq!(
            session
                .resolve_autotype_sequence(&entry.to_string())
                .unwrap()
                .as_deref(),
            Some(sequence)
        );
        assert_eq!(
            session
                .resolve_autotype_sequence_for_window(
                    &entry.to_string(),
                    "unmatched synthetic window"
                )
                .unwrap()
                .as_deref(),
            Some(sequence)
        );
    }
    assert_eq!(
        group_property_edit(
            &mut session,
            &destination,
            json!({"autoType":{"sequence":{"kind":"inherit"}}})
        )
        .unwrap()
        .changed,
        1
    );
    assert_eq!(
        session
            .resolve_autotype_sequence(&entry.to_string())
            .unwrap()
            .as_deref(),
        Some("parent")
    );
}
#[test]
fn native_group_property_combined_candidate_preserves_real_depth65_history_resource_paths() {
    let (dir, mut session, _, _) = fixture();
    let (owner, icon) = install_icon_resource_xml(&mut session, 64);
    let current = (*session.require_db().unwrap().entry(owner).unwrap()).clone();
    let before_catalog = serde_json::to_value(
        session
            .get_custom_icon_catalog(session.revision, batch_option_token(&session))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(group_property_edit(&mut session,"root",json!({"name":"new root","notes":"literal","searching":"disabled","autoType":{"sequence":{"kind":"override","value":" "}}})).unwrap().changed,1);
    assert_eq!(
        *session.require_db().unwrap().entry(owner).unwrap(),
        current
    );
    let db = session.require_db().unwrap();
    let resource = db.custom_icon(icon).unwrap();
    let leaf = resource
        .entries(true)
        .find(|e| e.owner_id() == owner && e.history_path().len() == 65)
        .unwrap();
    assert_eq!(leaf.get_title(), Some("deep-leaf"));
    assert_ne!(leaf.id(), owner);
    let catalog = serde_json::to_value(
        session
            .get_custom_icon_catalog(session.revision, batch_option_token(&session))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(catalog["icons"], before_catalog["icons"]);
    reopen(&dir, &mut session);
    let db = session.require_db().unwrap();
    let resource = db.custom_icon(icon).unwrap();
    assert!(resource
        .entries(true)
        .any(|e| e.owner_id() == owner && e.history_path().len() == 65));
}
#[test]
fn native_group_property_publication_failure_restores_full_session_pending_reload_and_retry() {
    let (dir, mut session, _, destination) = fixture();
    let id = helpers::parse_group_id(&destination).unwrap();
    session
        .require_db_mut()
        .unwrap()
        .group_mut(id)
        .unwrap()
        .custom_data = group_property_data();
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
    external.require_db_mut().unwrap().meta.database_name = Some("Synthetic group reload".into());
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
    let path = session.path.take();
    let result = group_property_edit(
        &mut session,
        &destination,
        json!({"name":"changed","autoType":{"sequence":{"kind":"override","value":" "}},"icon":{"kind":"builtIn","index":68},"customDataRemove":[""]}),
    );
    session.path = path;
    assert!(result.is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(state(&session), previous);
    assert!(session.pending_file_reload.is_some());
    assert_eq!(
        session
            .apply_file_reload(&reload_token)
            .unwrap()
            .state
            .unwrap()
            .database_name
            .as_deref(),
        Some("Synthetic group reload")
    );
}
