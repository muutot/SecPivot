use super::*;
use serde_json::json;
use std::io::{Cursor, Write};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

fn item() -> Json {
    json!({
        "uuid":"same-source-id", "categoryUuid":"001", "state":"active", "favIndex":1,
        "createdAt":1700000000i64, "updatedAt":1700000010i64,
        "overview":{"title":"Synthetic Login", "url":"https://first.example", "urls":[{"label":"second","url":"https://second.example"}], "tags":[" a/b ","测试"]},
        "details":{"notesPlain":"first\r\nsecond", "loginFields":[
            {"designation":"username", "value":" demo ", "fieldType":"T"},
            {"designation":"password", "value":" synthetic-password ", "fieldType":"P"}
        ], "sections":[{"title":"Extra", "fields":[
            {"title":"Password", "guarded":false, "value":{"concealed":"synthetic-pin"}},
            {"title":"Password", "value":{"string":"synthetic-other"}},
            {"title":"OTP", "value":{"totp":"JBSWY3DPEHPK3PXP"}},
            {"title":"Unknown", "value":{"newType":{"value":"synthetic-unknown"}}},
            {"title":"Document", "value":{"file":{"documentId":"doc","fileName":"note.bin"}}}
        ]}], "documentAttributes":{"documentId":"doc","fileName":"note.bin","decryptedSize":3},
        "passwordHistory":[{"value":"prior-synthetic","time":1700000000i64}]}
    })
}

fn data() -> Json {
    let mut archived = item();
    archived["state"] = json!("archived");
    archived["overview"]["title"] = json!("Archived Synthetic");
    archived["categoryUuid"] = json!("002");
    json!({"accounts":[{"attrs":{"uuid":"account-a","name":" Same / Account "},"vaults":[
        {"attrs":{"uuid":"vault-a","name":" Same / Vault "},"items":[item()]},
        {"attrs":{"uuid":"vault-b","name":" Same / Vault "},"items":[archived]}
    ]}], "futureMetadata":{"concealed":"synthetic-parent-secret"}})
}

fn bytes(data: &Json, files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, content) in [
        ("export.attributes", br#"{"version":3}"#.as_slice()),
        ("export.data", serde_json::to_vec(data).unwrap().as_slice()),
    ] {
        writer.start_file(name, options).unwrap();
        writer.write_all(content).unwrap();
    }
    for (name, content) in files {
        writer.start_file(*name, options).unwrap();
        writer.write_all(content).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn fixture(data: &Json) -> Vec<u8> {
    bytes(
        data,
        &[
            ("files/doc__note.bin", b"\0\xffx"),
            ("files/empty___empty.bin", b""),
            ("files/unrelated.bin", b"synthetic-orphan"),
        ],
    )
}

fn session() -> (tempfile::TempDir, VaultSession, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    (dir, session, path)
}

fn repair_imported_tags_before_save(session: &mut VaultSession, path: &std::path::Path) {
    let original = session.require_db().unwrap().clone();
    let disk = std::fs::read(path).unwrap();
    let previous = (session.revision, session.dirty);
    assert!(
        session.save().is_err(),
        "literal imported edge whitespace must refuse lossy output"
    );
    assert_eq!(session.require_db().unwrap(), &original);
    assert_eq!((session.revision, session.dirty), previous);
    assert_eq!(std::fs::read(path).unwrap(), disk);
    let offer = session
        .database_maintenance_offer(session.revision)
        .unwrap();
    let result = session
        .maintain_database(
            crate::vault::DatabaseMaintenanceKind::RepairTags,
            offer.revision,
            uuid::Uuid::parse_str(&offer.token).unwrap(),
        )
        .unwrap();
    assert_eq!((result.deleted, result.changed), (0, 2));
}

#[test]
fn native_migration_masks_secrets_and_preserves_identity_names_and_reopened_binaries() {
    let (_dir, mut session, path) = session();
    let plan = prepare_1pux_import(&fixture(&data())).unwrap();
    let counts = plan.counts();
    assert_eq!(
        (
            counts.accounts,
            counts.vaults,
            counts.items,
            counts.archived,
            counts.attachments,
            counts.unreferenced_files
        ),
        (1, 2, 2, 1, 2, 2)
    );
    let before = session.state().unwrap().unwrap();
    let state = session.import_1pux(plan, "root").unwrap();
    assert_eq!(state.revision, before.revision + 1);
    assert!(state.dirty);
    let wire = serde_json::to_string(&state).unwrap();
    for marker in [
        "synthetic-password",
        "synthetic-pin",
        "synthetic-other",
        "JBSWY3DPEHPK3PXP",
        "prior-synthetic",
        "synthetic-parent-secret",
        "synthetic-orphan",
    ] {
        assert!(!wire.contains(marker));
    }
    repair_imported_tags_before_save(&mut session, &path);
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    let db = session.require_db().unwrap();
    let db_root = db.root();
    let root = db_root.groups().find(|g| g.name == "1Password").unwrap();
    let account = root.groups().next().unwrap();
    assert_eq!(account.name, " Same / Account ");
    let vaults: Vec<_> = account.groups().collect();
    assert_eq!(vaults.len(), 2);
    assert_eq!(vaults[0].name, " Same / Vault ");
    assert_eq!(vaults[1].name, " Same / Vault ");
    let live = vaults[0].entries().next().unwrap();
    let archived = vaults[1].groups().next().unwrap();
    assert_eq!(archived.name, "归档");
    let archived = archived.entries().next().unwrap();
    assert_ne!(live.id(), archived.id());
    assert_eq!(live.get("UserName"), Some(" demo "));
    assert_eq!(live.get("Password"), Some(" synthetic-password "));
    assert!(live.fields["Password"].is_protected());
    assert!(live.fields["otp"].is_protected());
    assert_eq!(live.get("Notes"), Some("first\r\nsecond"));
    assert_eq!(
        live.times.creation.unwrap().and_utc().timestamp(),
        1700000000
    );
    assert_eq!(
        live.times.last_modification.unwrap().and_utc().timestamp(),
        1700000010
    );
    assert!(live.quality_check && !archived.quality_check);
    assert_eq!(live.get("SecPivot.Favorite"), Some("true"));
    // Explicit consent repairs only native tag metadata; source JSON keeps originals.
    assert_eq!(live.tags, ["a/b", "测试"]);
    assert_eq!(
        live.history
            .as_ref()
            .map_or(0, |history| history.get_entries().len()),
        0
    );
    assert!(live.fields["1Password Source Item"].is_protected());
    let source: Json = serde_json::from_str(live.get("1Password Source Item").unwrap()).unwrap();
    assert_eq!(
        source["details"]["passwordHistory"][0]["value"],
        "prior-synthetic"
    );
    assert_eq!(
        source["overview"]["urls"][0]["url"],
        "https://second.example"
    );
    assert!(live.fields["1Password Extra Password"].is_protected());
    assert_eq!(source["overview"]["tags"][0], " a/b ");
    assert!(live.fields["1Password Extra Password (2)"].is_protected());
    let attached = live
        .attachments_named()
        .find(|(name, _)| *name == "note.bin")
        .unwrap()
        .1;
    assert!(attached.data.is_protected());
    assert_eq!(attached.data.get(), b"\0\xffx");
    let metadata = root.entries().next().unwrap();
    assert!(metadata.fields["1Password Export Data"].is_protected());
    let unused: Vec<_> = metadata.attachments_named().collect();
    assert_eq!(unused.len(), 2);
    assert!(unused.iter().all(|(_, a)| a.data.is_protected()));
    assert!(unused
        .iter()
        .any(|(name, a)| *name == "files/empty___empty.bin" && a.data.get().is_empty()));
}

#[test]
fn exact_double_triple_separator_and_empty_documents_are_supported() {
    let mut data = data();
    for vault in data["accounts"][0]["vaults"].as_array_mut().unwrap() {
        let item = &mut vault["items"][0];
        item["details"]["documentAttributes"] =
            json!({"documentId":"empty","fileName":"empty.bin","decryptedSize":0});
        item["details"]["sections"] = json!([]);
    }
    let (_dir, mut session, _) = session();
    let plan = prepare_1pux_import(&fixture(&data)).unwrap();
    assert_eq!(plan.counts().attachments, 2);
    session.import_1pux(plan, "root").unwrap();
    fn count_empty(group: &keepass::db::GroupRef<'_>) -> usize {
        let count = group
            .entries()
            .map(|entry| {
                entry
                    .attachments_named()
                    .filter(|(name, a)| {
                        if *name != "empty.bin" {
                            return false;
                        }
                        assert!(a.data.get().is_empty());
                        true
                    })
                    .count()
            })
            .sum::<usize>();
        count
            + group
                .groups()
                .map(|group| count_empty(&group))
                .sum::<usize>()
    }
    let count = count_empty(&session.require_db().unwrap().root());
    assert_eq!(count, 2);
}

#[test]
fn malformed_identity_fields_and_documents_reject_before_mutation() {
    let original = data();
    for (pointer, value) in [
        ("/accounts/0/attrs/uuid", json!("")),
        ("/accounts/0/vaults/1/attrs/uuid", json!("vault-a")),
        (
            "/accounts/0/vaults/0/items/0/details/loginFields/1/designation",
            json!("username"),
        ),
        (
            "/accounts/0/vaults/0/items/0/details/loginFields/0/fieldType",
            json!("P"),
        ),
        (
            "/accounts/0/vaults/0/items/0/details/loginFields/1/value",
            json!(false),
        ),
        (
            "/accounts/0/vaults/0/items/0/details/documentAttributes/decryptedSize",
            json!(4),
        ),
        ("/accounts/0/vaults/0/items/0/state", json!("deleted")),
        ("/accounts/0/vaults/0/items/0/overview/tags", json!([false])),
        ("/accounts/0/vaults/0/items/0/createdAt", json!(i64::MAX)),
        (
            "/accounts/0/vaults/0/items/0/details/sections/0/fields/0/value",
            json!("raw"),
        ),
    ] {
        let mut data = original.clone();
        *data.pointer_mut(pointer).unwrap() = value;
        assert_eq!(
            prepare_1pux_import(&fixture(&data)).err().as_deref(),
            Some(INVALID)
        );
    }
    let mut data = original.clone();
    let duplicated = data["accounts"][0]["vaults"][0]["items"][0].clone();
    data["accounts"][0]["vaults"][0]["items"]
        .as_array_mut()
        .unwrap()
        .push(duplicated);
    assert!(prepare_1pux_import(&fixture(&data)).is_err());
    assert!(prepare_1pux_import(&bytes(&original, &[])).is_err());
    assert!(prepare_1pux_import(&bytes(
        &original,
        &[
            ("files/doc__note.bin", b"\0\xffx"),
            ("files/doc___note.bin", b"\0\xffx")
        ]
    ))
    .is_err());
    assert!(prepare_1pux_import(&bytes(
        &original,
        &[("files/unrelated/doc__note.bin", b"\0\xffx")]
    ))
    .is_err());
}

#[test]
fn bad_target_read_only_closed_and_snapshot_failure_leave_exact_previous_database() {
    let fixture = fixture(&data());
    let (_dir, mut session, _) = session();
    for target in ["bad-id", "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee"] {
        let before = session.require_db().unwrap().clone();
        let state = session.state().unwrap().unwrap();
        assert!(session
            .import_1pux(prepare_1pux_import(&fixture).unwrap(), target)
            .is_err());
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(session.state().unwrap().unwrap().revision, state.revision);
    }
    let before = session.require_db().unwrap().clone();
    let before_revision = session.revision;
    session.path = None; // Deterministic final-snapshot failure seam.
    assert!(session
        .import_1pux(prepare_1pux_import(&fixture).unwrap(), "root")
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(session.revision, before_revision);
    session.save_failures = u32::MAX;
    assert!(session
        .import_1pux(prepare_1pux_import(&fixture).unwrap(), "root")
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    session.close();
    assert!(session
        .import_1pux(prepare_1pux_import(&fixture).unwrap(), "root")
        .is_err());
    assert!(session.require_db().is_err());
}

#[test]
fn tiny_budget_prevents_repeated_binary_copies_and_field_plan_growth() {
    let mut budget = Budget {
        binary: 256 * 1024 * 1024 - 1,
        ..Default::default()
    };
    assert_eq!(budget.binary(b"ab").err().as_deref(), Some(LIMIT));
    let mut budget = Budget {
        fields: 65_536,
        ..Default::default()
    };
    assert_eq!(budget.text("a", true).err().as_deref(), Some(LIMIT));
    let mut budget = Budget {
        groups: 8192,
        ..Default::default()
    };
    assert_eq!(budget.group("a").err().as_deref(), Some(LIMIT));
}

#[test]
fn guarded_username_and_type_aliases_cannot_expose_a_secret() {
    let mut data = data();
    let field = &mut data["accounts"][0]["vaults"][0]["items"][0]["details"]["loginFields"][0];
    field["guarded"] = json!(true);
    field["value"] = json!("synthetic-hidden-username");
    let (_dir, mut session, _) = session();
    let state = session
        .import_1pux(prepare_1pux_import(&fixture(&data)).unwrap(), "root")
        .unwrap();
    assert!(!serde_json::to_string(&state)
        .unwrap()
        .contains("synthetic-hidden-username"));
    let field = &mut data["accounts"][0]["vaults"][0]["items"][0]["details"]["loginFields"][0];
    field["type"] = json!("P");
    assert!(prepare_1pux_import(&fixture(&data)).is_err());
}

#[test]
fn existing_target_group_receives_the_whole_import_without_merging_equal_names() {
    let (_dir, mut session, _) = session();
    let target = {
        let db = session.require_db_mut().unwrap();
        let mut root = db.root_mut();
        let mut target = root.add_group();
        target.name = "Target / Group".into();
        target.id().uuid().to_string()
    };
    session
        .import_1pux(prepare_1pux_import(&fixture(&data())).unwrap(), &target)
        .unwrap();
    let db = session.require_db().unwrap();
    let root = db.root();
    assert_eq!(root.groups().filter(|g| g.name == "1Password").count(), 0);
    let target = db.group(parse_group_id(&target).unwrap()).unwrap();
    assert_eq!(target.groups().filter(|g| g.name == "1Password").count(), 1);
}

#[test]
fn recognized_scalar_fields_return_usable_values_through_the_reopened_secret_getter() {
    let (_dir, mut session, path) = session();
    session
        .import_1pux(prepare_1pux_import(&fixture(&data())).unwrap(), "root")
        .unwrap();
    repair_imported_tags_before_save(&mut session, &path);
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    let id = {
        let db = session.require_db().unwrap();
        let root = db.root();
        let imported = root.groups().find(|g| g.name == "1Password").unwrap();
        let account = imported.groups().next().unwrap();
        let vault = account.groups().next().unwrap();
        let entry = vault.entries().next().unwrap();
        entry.id().uuid().to_string()
    };
    assert_eq!(
        session
            .get_custom_field_value(&id, "1Password Extra Password")
            .unwrap()
            .as_deref(),
        Some("synthetic-pin")
    );
    assert_eq!(
        session
            .get_custom_field_value(&id, "1Password Extra Password (2)")
            .unwrap()
            .as_deref(),
        Some("synthetic-other")
    );
}

#[test]
fn typed_string_values_keep_exact_bytes_protection_and_complete_source_typing() {
    let cases = [
        ("concealed", ""),
        ("string", " scalar first\r\nscalar second \t"),
        ("url", "https://synthetic.example/A?Case=Yes"),
        ("phone", "+1 (000) 123-4567"),
        ("futureString", "测试 field"),
    ];
    let mut data = data();
    let fields: Vec<_> = cases
        .iter()
        .enumerate()
        .map(|(index, (kind, value))| {
            let mut typed = Map::new();
            typed.insert((*kind).to_owned(), json!(value));
            json!({"title":format!("Value {index}"),"guarded":false,"value":typed})
        })
        .collect();
    data["accounts"][0]["vaults"][0]["items"][0]["details"]["sections"] =
        json!([{"title":"Types","fields":fields}]);
    let (_dir, mut session, path) = session();
    let state = session
        .import_1pux(prepare_1pux_import(&fixture(&data)).unwrap(), "root")
        .unwrap();
    let wire = serde_json::to_string(&state).unwrap();
    for (_, value) in cases.iter().filter(|(_, value)| !value.is_empty()) {
        assert!(!wire.contains(&serde_json::to_string(value).unwrap()));
    }
    repair_imported_tags_before_save(&mut session, &path);
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    let db = session.require_db().unwrap();
    let root = db.root();
    let imported = root.groups().find(|g| g.name == "1Password").unwrap();
    let account = imported.groups().next().unwrap();
    let vault = account.groups().next().unwrap();
    let entry = vault.entries().next().unwrap();
    let source: Json = serde_json::from_str(entry.get("1Password Source Item").unwrap()).unwrap();
    for (index, (kind, value)) in cases.iter().enumerate() {
        let name = format!("1Password Types Value {index}");
        assert!(entry.fields[&name].is_protected());
        assert_eq!(entry.get(&name), Some(*value));
        assert_eq!(
            source["details"]["sections"][0]["fields"][index]["value"][*kind],
            *value
        );
    }
}

#[test]
fn compound_and_multi_key_values_are_not_flattened_or_lost() {
    let mut budget = Budget::default();
    for source in [
        json!({"address":{"street":"Synthetic", "city":"Test"}}),
        json!({"string":"one", "concealed":"two"}),
        json!({"futureType":[1,2,3]}),
        json!({"date":1700000000}),
    ] {
        let value = section_value(&source, &mut budget).unwrap();
        assert!(value.is_protected());
        let stored: Json = serde_json::from_str(value.get()).unwrap();
        assert_eq!(stored, source);
    }
}

#[test]
fn website_records_remain_individually_usable_protected_and_ordered_after_reopen() {
    let websites = json!([
        {"label":"duplicate", "url":"https://synthetic-first.example", "futureMode":"unknown"},
        {"label":"duplicate", "url":"https://synthetic-second.example"},
        {"label":"", "url":""},
        {"label":" raw label \t", "url":" raw synthetic website \t"},
        {"label":"SecPivot.WebsiteRules", "url":"literal {PASSWORD}"},
        {"label":"duplicate", "url":"https://synthetic-second.example"}
    ]);
    for primary in ["", "https://synthetic-primary.example"] {
        let mut data = data();
        data["accounts"][0]["vaults"]
            .as_array_mut()
            .unwrap()
            .truncate(1);
        let source = &mut data["accounts"][0]["vaults"][0]["items"][0];
        source["overview"]["url"] = json!(primary);
        source["overview"]["urls"] = websites.clone();
        source["overview"]["tags"] = json!(["safe"]);
        source["details"]["sections"] = json!([{
            "title":"Website 1", "fields":[{
                "title":"URL", "value":{"string":"synthetic section collision"}
            }]
        }]);
        let (_dir, mut session, path) = session();
        let plan = prepare_1pux_import(&fixture(&data)).unwrap();
        assert_eq!(plan.counts().items, 1);
        let state = session.import_1pux(plan, ROOT_GROUP_UUID).unwrap();
        let wire = serde_json::to_string(&state).unwrap();
        for hidden in [
            "synthetic-second.example",
            "raw synthetic website",
            "literal {PASSWORD}",
            "synthetic section collision",
        ] {
            assert!(!wire.contains(hidden));
        }
        session.save().unwrap();
        session.close();
        session.open(&path, "synthetic-master", None).unwrap();
        let id = {
            let db = session.require_db().unwrap();
            let entry = db
                .iter_all_entries()
                .find(|entry| entry.get("Title") == Some("Synthetic Login"))
                .unwrap();
            assert_eq!(
                entry.get("URL"),
                Some(if primary.is_empty() {
                    "https://synthetic-first.example"
                } else {
                    primary
                })
            );
            assert!(!entry.fields.contains_key("SecPivot.WebsiteRules"));
            let archived: Json =
                serde_json::from_str(entry.get("1Password Source Item").unwrap()).unwrap();
            assert_eq!(archived["overview"]["urls"], websites);
            for (index, website) in websites.as_array().unwrap().iter().enumerate() {
                for suffix in ["URL", "Label"] {
                    let key = format!("1Password Website {} {suffix}", index + 1);
                    let source_key = if suffix == "URL" { "url" } else { "label" };
                    assert!(entry.fields[&key].is_protected());
                    assert_eq!(entry.get(&key), website[source_key].as_str());
                }
            }
            assert!(entry.fields["1Password Website 1 URL (2)"].is_protected());
            assert_eq!(
                entry.get("1Password Website 1 URL (2)"),
                Some("synthetic section collision")
            );
            entry.id().uuid().to_string()
        };
        for (index, website) in websites.as_array().unwrap().iter().enumerate() {
            let key = format!("1Password Website {} URL", index + 1);
            assert_eq!(
                session
                    .get_custom_field_value(&id, &key)
                    .unwrap()
                    .as_deref(),
                website["url"].as_str()
            );
        }
        assert!(session.get_entry_website_rules(&id).unwrap().is_none());
        session.close();
    }
}

#[test]
fn website_record_shape_and_aggregate_field_budget_refuse_before_publication() {
    let original = data();
    for key in ["label", "url"] {
        for value in [json!(false), json!(7), json!({}), json!([])] {
            let mut data = original.clone();
            data["accounts"][0]["vaults"][0]["items"][0]["overview"]["urls"][0][key] = value;
            assert_eq!(
                prepare_1pux_import(&fixture(&data)).err().as_deref(),
                Some(INVALID)
            );
        }
    }
    let archive = parse_1pux_archive(&fixture(&original)).unwrap();
    let mut budget = Budget {
        fields: 65_536 - 4,
        ..Default::default()
    };
    let mut used = HashSet::new();
    let mut counts = OnePuxCounts::default();
    assert_eq!(
        prepare_item(
            &item(),
            "accounts[0].vaults[0].items[0]",
            &archive,
            &mut used,
            &mut budget,
            &mut counts
        )
        .err()
        .as_deref(),
        Some(LIMIT)
    );
}

#[test]
fn website_metadata_and_source_positions_remain_protected_exact_and_separate_after_reopen() {
    let mut data = data();
    data["accounts"][0]["vaults"]
        .as_array_mut()
        .unwrap()
        .truncate(1);
    let websites = json!([
        {"label":null,"url":" raw synthetic URI \t", "uuid":"website-source-id", "futureBehavior":{"mode":"uninterpreted","enabled":false}},
        {"label":"same","url":"https://same.synthetic.example", "futureBehavior":null},
        {"label":"same","url":"https://same.synthetic.example", "unknown":[1,null,"source-value"]},
        {"label":"","url":"", "SecPivot.WebsiteRules":"source data only"}
    ]);
    let source = &mut data["accounts"][0]["vaults"][0]["items"][0];
    source["overview"]["urls"] = websites.clone();
    source["overview"]["tags"] = json!(["safe"]);
    source["details"]["sections"] = json!([{"title":"Website 1","fields":[
        {"title":"Source","value":{"string":"source field collision"}},
        {"title":"Metadata","value":{"string":"metadata field collision"}}
    ]}]);
    let (_dir, mut session, path) = session();
    let state = session
        .import_1pux(
            prepare_1pux_import(&fixture(&data)).unwrap(),
            ROOT_GROUP_UUID,
        )
        .unwrap();
    let wire = serde_json::to_string(&state).unwrap();
    for hidden in [
        "website-source-id",
        "uninterpreted",
        "source-value",
        "source field collision",
        "metadata field collision",
    ] {
        assert!(!wire.contains(hidden));
    }
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    let id = {
        let db = session.require_db().unwrap();
        let entry = db
            .iter_all_entries()
            .find(|entry| entry.get("Title") == Some("Synthetic Login"))
            .unwrap();
        assert!(!entry.fields.contains_key("SecPivot.WebsiteRules"));
        assert_eq!(entry.get("1Password Website 1 Label"), Some(""));
        assert_eq!(
            entry.get("1Password Website 1 Source (2)"),
            Some("source field collision")
        );
        assert_eq!(
            entry.get("1Password Website 1 Metadata (2)"),
            Some("metadata field collision")
        );
        assert!(entry.fields["1Password Website 1 Source (2)"].is_protected());
        assert!(entry.fields["1Password Website 1 Metadata (2)"].is_protected());
        for (index, website) in websites.as_array().unwrap().iter().enumerate() {
            let source_key = format!("1Password Website {} Source", index + 1);
            let metadata_key = format!("1Password Website {} Metadata", index + 1);
            assert!(entry.fields[&source_key].is_protected());
            assert!(entry.fields[&metadata_key].is_protected());
            assert_eq!(
                entry.get(&source_key),
                Some(format!("accounts[0].vaults[0].items[0].overview.urls[{index}]").as_str())
            );
            let metadata: Json = serde_json::from_str(entry.get(&metadata_key).unwrap()).unwrap();
            assert_eq!(&metadata, website);
        }
        entry.id().uuid().to_string()
    };
    for (index, website) in websites.as_array().unwrap().iter().enumerate() {
        let key = format!("1Password Website {} Metadata", index + 1);
        let text = session.get_custom_field_value(&id, &key).unwrap().unwrap();
        assert_eq!(&serde_json::from_str::<Json>(&text).unwrap(), website);
    }
    assert!(session.get_entry_website_rules(&id).unwrap().is_none());
    session.close();
}

#[test]
fn website_sources_keep_full_account_vault_item_positions_instead_of_source_uuid_aliases() {
    let mut first = data()["accounts"][0].clone();
    first["vaults"].as_array_mut().unwrap().truncate(1);
    first["vaults"][0]["items"][0]["overview"]["tags"] = json!(["safe"]);
    let mut second = first.clone();
    second["attrs"]["uuid"] = json!("account-b");
    let mut vault = second["vaults"][0].clone();
    vault["attrs"]["uuid"] = json!("vault-b");
    let mut second_item = vault["items"][0].clone();
    second_item["uuid"] = json!("second-item-id");
    vault["items"].as_array_mut().unwrap().push(second_item);
    second["vaults"].as_array_mut().unwrap().push(vault);
    let data = json!({"accounts":[first,second]});
    let (_dir, mut session, _path) = session();
    let plan = prepare_1pux_import(&fixture(&data)).unwrap();
    let counts = plan.counts();
    assert_eq!((counts.accounts, counts.vaults, counts.items), (2, 3, 4));
    session.import_1pux(plan, ROOT_GROUP_UUID).unwrap();
    let db = session.require_db().unwrap();
    let sources = db
        .iter_all_entries()
        .filter(|entry| entry.get("Title") == Some("Synthetic Login"))
        .map(|entry| entry.get("1Password Website 1 Source").unwrap().to_owned())
        .collect::<HashSet<_>>();
    assert_eq!(
        sources,
        [
            "accounts[0].vaults[0].items[0].overview.urls[0]",
            "accounts[1].vaults[0].items[0].overview.urls[0]",
            "accounts[1].vaults[1].items[0].overview.urls[0]",
            "accounts[1].vaults[1].items[1].overview.urls[0]",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect()
    );
}

#[test]
fn website_occurrences_are_bounded_before_field_expansion_and_keep_existing_primary_selection() {
    for count in [128, 129] {
        let mut data = data();
        data["accounts"][0]["vaults"]
            .as_array_mut()
            .unwrap()
            .truncate(1);
        let source = &mut data["accounts"][0]["vaults"][0]["items"][0];
        source["overview"]["url"] = json!("");
        source["overview"]["urls"] = Json::Array((0..count).map(|index| json!({"url":if index == 0 { "" } else { "later synthetic URI" },"label":null})).collect());
        source["overview"]["tags"] = json!(["safe"]);
        let (_dir, mut session, _path) = session();
        let before = session.require_db().unwrap().clone();
        let revision = session.revision;
        let plan = prepare_1pux_import(&fixture(&data));
        if count == 129 {
            assert_eq!(plan.err().as_deref(), Some(LIMIT));
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!(session.revision, revision);
        } else {
            session.import_1pux(plan.unwrap(), ROOT_GROUP_UUID).unwrap();
            let db = session.require_db().unwrap();
            let entry = db
                .iter_all_entries()
                .find(|entry| entry.get("Title") == Some("Synthetic Login"))
                .unwrap();
            assert_eq!(entry.get("URL"), Some(""));
            assert!(entry.fields.contains_key("1Password Website 128 Metadata"));
            assert!(!entry.fields.contains_key("1Password Website 129 Metadata"));
        }
    }
}

#[test]
fn snapshot_refusal_restores_real_reload_candidate_and_success_invalidates_it() {
    use crate::vault::file_reload::{check_file, reload_file, ReloadStatus, STALE};

    for snapshot_refuses in [true, false] {
        let (_dir, mut session, path) = session();
        let mut external = VaultSession::default();
        external.open(&path, "synthetic-master", None).unwrap();
        external
            .add_group(&crate::vault::GroupInput {
                parent_uuid: Some(ROOT_GROUP_UUID.into()),
                icon: None,
                name: "external 1pux rollback candidate".into(),
            })
            .unwrap();
        external.save().unwrap();
        external.close();
        external.open(&path, "synthetic-master", None).unwrap();
        let complete_external = external.require_db().unwrap().clone();
        external.close();
        let external_bytes = std::fs::read(&path).unwrap();
        let ticket = session.prepare_file_check().unwrap();
        let changed = check_file(&ticket).unwrap().unwrap();
        let job = session.prepare_file_reload(&ticket, changed).unwrap();
        let ready = session
            .stage_file_reload(ticket, reload_file(job).unwrap())
            .unwrap();
        assert_eq!(ready.status, ReloadStatus::Ready);
        assert!(ready.state.is_none());
        let token = ready.token.unwrap();
        session.snapshot().unwrap();
        let original_db = session.require_db().unwrap().clone();
        let original_metadata = (
            session.dirty,
            session.revision,
            session.status_revision,
            session.save_failures,
            session.modified_at.clone(),
            session.mirror_warning.clone(),
            session.local_base_hash,
            session.history_lifetime,
            serde_json::to_value(&session.cached_snapshot).unwrap(),
        );
        let lifetime = session.native_import_lifetime(ROOT_GROUP_UUID).unwrap();
        let plan = prepare_1pux_import(&fixture(&data())).unwrap();
        // Only the path is temporarily absent; the real snapshot method must
        // refuse after insertion, without stubbing the publisher or reload.
        let saved_path = snapshot_refuses.then(|| session.path.take());
        let result = session.import_1pux_for_lifetime(plan, ROOT_GROUP_UUID, lifetime);
        if snapshot_refuses {
            assert!(result.is_err());
            assert_eq!(session.require_db().unwrap(), &original_db);
            assert_eq!(
                (
                    session.dirty,
                    session.revision,
                    session.status_revision,
                    session.save_failures,
                    session.modified_at.clone(),
                    session.mirror_warning.clone(),
                    session.local_base_hash,
                    session.history_lifetime,
                    serde_json::to_value(&session.cached_snapshot).unwrap(),
                ),
                original_metadata
            );
            assert!(session.path.is_none());
            assert!(
                session.pending_file_reload.is_some(),
                "refused 1pux publication lost the real staged reload candidate"
            );
            session.path = saved_path.unwrap();
            let applied = session.apply_file_reload(&token).unwrap();
            assert_eq!(applied.status, ReloadStatus::Reloaded);
            assert!(applied
                .state
                .unwrap()
                .root
                .children
                .iter()
                .any(|group| group.name == "external 1pux rollback candidate"));
            assert_eq!(session.require_db().unwrap(), &complete_external);
            assert!(session.pending_file_reload.is_none());
            assert_eq!(session.revision, original_metadata.1 + 1);
            assert!(!session.dirty);
            assert_ne!(session.history_lifetime, lifetime);
            assert_eq!(
                session.local_base_hash,
                Some(crate::crypto::sha256_bytes(&external_bytes))
            );
            assert_eq!(
                session.apply_file_reload(&token).err().as_deref(),
                Some(STALE)
            );
        } else {
            let accepted = result.unwrap();
            assert_eq!(accepted.revision, original_metadata.1 + 1);
            assert!(accepted.dirty);
            assert!(accepted
                .root
                .children
                .iter()
                .any(|group| group.name == "1Password"));
            assert!(accepted
                .root
                .children
                .iter()
                .all(|group| group.name != "external 1pux rollback candidate"));
            assert!(session.pending_file_reload.is_none());
            assert_eq!(session.history_lifetime, lifetime);
            assert_eq!(session.local_base_hash, original_metadata.6);
            let accepted_db = session.require_db().unwrap().clone();
            let accepted_cache = serde_json::to_value(&session.cached_snapshot).unwrap();
            let accepted_metadata = (
                session.dirty,
                session.revision,
                session.status_revision,
                session.modified_at.clone(),
                session.history_lifetime,
            );
            assert_eq!(
                session.apply_file_reload(&token).err().as_deref(),
                Some(STALE)
            );
            assert_eq!(session.require_db().unwrap(), &accepted_db);
            assert_eq!(
                serde_json::to_value(&session.cached_snapshot).unwrap(),
                accepted_cache
            );
            assert_eq!(
                (
                    session.dirty,
                    session.revision,
                    session.status_revision,
                    session.modified_at.clone(),
                    session.history_lifetime,
                ),
                accepted_metadata
            );
        }
        assert_eq!(session.password.as_deref(), Some("synthetic-master"));
        assert!(session.keyfile.is_none());
        assert_eq!(std::fs::read(&path).unwrap(), external_bytes);
        session.close();
    }
}
