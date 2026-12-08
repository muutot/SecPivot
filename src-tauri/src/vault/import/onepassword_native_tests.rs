use super::*;
use crate::vault::ROOT_GROUP_UUID;

const STANDARD: &str = r#"{"typeName":"webforms.WebForm","title":"Standard","location":"https://one.example","secureContents":{"password":" synthetic-native-password ","notesPlain":"note\r\nnext","fields":[{"designation":"username","value":"user"}],"sections":[{"title":"Admin","fields":[{"n":"pin","t":"PIN","v":"synthetic-native-pin","k":"concealed"},{"n":"TOTP_main","t":"OTP","v":"JBSWY3DPEHPK3PXP"}]}]},"sourceExtension":{"preserve":true}}"#;
const WINDOWS: &str = r#"{"overview":{"title":"Windows","url":"https://primary.example","URLs":[{"u":" https://raw.example ","label":"first","extension":{"scope":"source-only"}},{"u":"","label":"empty"}]},"details":{"password":"synthetic-windows-password","fields":[{"designation":"username","value":"hidden-native-user","type":"P"}]}}"#;

fn fixture() -> String {
    format!("\u{feff}{STANDARD}\n***aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee***\n{WINDOWS}\n")
}

fn session() -> (tempfile::TempDir, VaultSession, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("native-onepif.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    (dir, session, path)
}

#[test]
fn native_plan_preserves_complete_legacy_row_mapping_without_serializing_credentials() {
    let text = fixture();
    let rows = parse_1pif(&text).unwrap();
    let plan = prepare_1pif_import(text.as_bytes()).unwrap();
    assert_eq!(plan.counts().items, 2);
    assert_eq!(plan.inputs.len(), rows.len());
    for (native, row) in plan.inputs.iter().zip(rows) {
        let input = &native.input;
        assert!(input.group_uuid.is_empty());
        assert_eq!(input.title, row.title);
        assert_eq!(input.username, row.username);
        assert_eq!(input.password, row.password);
        assert_eq!(input.url, row.url);
        assert_eq!(input.notes, row.notes);
        assert_eq!(input.totp, row.totp);
        assert_eq!(native.quality_check, row.quality_check);
        assert_eq!(native.favorite, row.favorite);
        assert!(input.expires.is_none() && input.icon.is_none() && input.custom_icon.is_none());
        assert!(
            input.custom_icon_fallback.is_none() && input.color.is_none() && input.tags.is_none()
        );
        assert!(input.attachments.is_empty());
        assert_eq!(input.custom_fields.len(), row.custom_fields.len());
        for (actual, expected) in input.custom_fields.iter().zip(&row.custom_fields) {
            assert_eq!(actual.name, expected.name);
            assert_eq!(actual.value, expected.value);
            assert_eq!(actual.protected, expected.protected);
        }
    }
}

#[test]
fn native_import_is_one_flat_destination_publication_with_protected_kdbx_reopen() {
    let _domain_guard = crate::vault::domain_worker_test_guard();
    let (_dir, mut session, path) = session();
    let target = {
        let mut root = session.db.as_mut().unwrap().root_mut();
        let mut group = root.add_group();
        group.name = "Chosen".into();
        group.id().uuid().to_string()
    };
    session.mark_dirty();
    session.save().unwrap();
    let encrypted_before = std::fs::read(&path).unwrap();
    let revision = session.revision;
    let metadata = session.require_db().unwrap().meta.clone();
    let lifetime = session.native_import_lifetime(&target).unwrap();
    let state = session
        .import_1pif_for_lifetime(
            prepare_1pif_import(fixture().as_bytes()).unwrap(),
            &target,
            lifetime,
        )
        .unwrap();
    assert_eq!(state.revision, revision + 1);
    assert!(state.dirty);
    assert!(state.root.entries.is_empty());
    assert_eq!(state.root.children.len(), 1);
    let entries = &state.root.children[0].entries;
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].title, "Standard");
    assert_eq!(entries[1].title, "Windows");
    let standard = entries[0].uuid.clone();
    let windows = entries[1].uuid.clone();
    assert_ne!(standard, windows);
    assert_eq!(Uuid::parse_str(&standard).unwrap().get_version_num(), 4);
    assert_eq!(Uuid::parse_str(&windows).unwrap().get_version_num(), 4);
    let masked = serde_json::to_string(&state).unwrap();
    for marker in [
        "synthetic-native-password",
        "synthetic-native-pin",
        "synthetic-windows-password",
        "hidden-native-user",
        "source-only",
    ] {
        assert!(!masked.contains(marker));
    }
    assert!(crate::vault::meta_equal_without_journal(
        &session.require_db().unwrap().meta,
        &metadata
    ));
    assert_eq!(std::fs::read(&path).unwrap(), encrypted_before);
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    assert_eq!(
        session.get_entry_password(&standard).unwrap(),
        " synthetic-native-password "
    );
    assert_eq!(
        session.get_entry_totp(&standard).unwrap().as_deref(),
        Some("JBSWY3DPEHPK3PXP")
    );
    assert_eq!(
        session
            .get_custom_field_value(&standard, "1Password Admin: PIN")
            .unwrap()
            .as_deref(),
        Some("synthetic-native-pin")
    );
    assert_eq!(
        session
            .get_custom_field_value(&standard, "1Password Source Item")
            .unwrap()
            .as_deref(),
        Some(STANDARD)
    );
    assert_eq!(
        session
            .get_custom_field_value(&windows, "1Password Source Item")
            .unwrap()
            .as_deref(),
        Some(WINDOWS)
    );
    assert_eq!(
        session
            .get_custom_field_value(&windows, "1Password Website 1 URL")
            .unwrap()
            .as_deref(),
        Some(" https://raw.example ")
    );
    let reopened = session.snapshot().unwrap();
    assert!(reopened.root.children[0]
        .entries
        .iter()
        .all(|entry| entry.history_count == 0));
}

#[test]
fn native_preflight_and_parser_refuse_complete_invalid_or_over_budget_documents() {
    for bytes in [
        vec![0xff],
        vec![b' '; MAX_BYTES + 1],
        b"{bad}".to_vec(),
        format!("{STANDARD}\n{{bad}}").into_bytes(),
        b"{\"typeName\":\"webforms.WebForm\",\"typeName\":\"again\"}".to_vec(),
    ] {
        let error = prepare_1pif_import(&bytes).err().unwrap();
        assert!(!error.contains("synthetic-native"));
    }
    assert!(prepare_1pif_import("[".repeat(64).as_bytes()).is_err());
    assert!(prepare_1pif_import(",".repeat(262_145).as_bytes()).is_err());
    let trashed = "{\"trashed\":true}\n";
    assert_eq!(
        prepare_1pif_import(trashed.repeat(8192).as_bytes())
            .unwrap()
            .counts()
            .items,
        0
    );
    assert!(prepare_1pif_import(trashed.repeat(8193).as_bytes()).is_err());
    let mut source: serde_json::Value = serde_json::from_str(STANDARD).unwrap();
    source["folderUuid"] = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee".into();
    assert!(prepare_1pif_import(source.to_string().as_bytes()).is_err());
    source.as_object_mut().unwrap().remove("folderUuid");
    source["secureContents"]["attachments"] = serde_json::json!([{"name":"synthetic-native-file"}]);
    assert!(prepare_1pif_import(source.to_string().as_bytes()).is_err());
    source["secureContents"]
        .as_object_mut()
        .unwrap()
        .remove("attachments");
    source["secureContents"]["fields"] = serde_json::json!((0..4097)
        .map(|n| serde_json::json!({"name":n.to_string(),"value":"value"}))
        .collect::<Vec<_>>());
    assert!(prepare_1pif_import(source.to_string().as_bytes()).is_err());
}

#[test]
fn native_publication_rejects_stale_readonly_missing_target_and_snapshot_failure_atomically() {
    let _domain_guard = crate::vault::domain_worker_test_guard();
    let (_dir, mut session, path) = session();
    let lifetime = session.native_import_lifetime(ROOT_GROUP_UUID).unwrap();
    let before = session.require_db().unwrap().clone();
    let meta = (session.dirty, session.revision, session.modified_at.clone());
    let cache = session
        .cached_snapshot
        .as_ref()
        .map(|(r, s)| (*r, serde_json::to_value(s).unwrap()));
    session.path = None;
    assert!(session
        .import_1pif_for_lifetime(
            prepare_1pif_import(fixture().as_bytes()).unwrap(),
            ROOT_GROUP_UUID,
            lifetime
        )
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    assert_eq!(
        (session.dirty, session.revision, session.modified_at.clone()),
        meta
    );
    assert_eq!(
        session
            .cached_snapshot
            .as_ref()
            .map(|(r, s)| (*r, serde_json::to_value(s).unwrap())),
        cache
    );
    session.path = Some(path.to_string_lossy().into_owned());
    session.save_failures = u32::MAX;
    assert!(session
        .import_1pif_for_lifetime(
            prepare_1pif_import(fixture().as_bytes()).unwrap(),
            ROOT_GROUP_UUID,
            lifetime
        )
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    session.save_failures = 0;
    assert!(session
        .import_1pif_for_lifetime(
            prepare_1pif_import(fixture().as_bytes()).unwrap(),
            &Uuid::new_v4().to_string(),
            lifetime
        )
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    let reopened = session.require_db().unwrap().clone();
    assert!(session
        .import_1pif_for_lifetime(
            prepare_1pif_import(fixture().as_bytes()).unwrap(),
            ROOT_GROUP_UUID,
            lifetime
        )
        .is_err());
    assert_eq!(session.require_db().unwrap(), &reopened);
}

#[test]
fn native_favorite_metadata_moves_through_the_existing_plan_and_legacy_wire() {
    for index in [None, Some(0), Some(5)] {
        let mut source: serde_json::Value = serde_json::from_str(STANDARD).unwrap();
        if let Some(index) = index {
            source["openContents"] = serde_json::json!({"faveIndex":index});
        }
        let raw = source.to_string();
        let rows = parse_1pif(&raw).unwrap();
        let plan = prepare_1pif_import(raw.as_bytes()).unwrap();
        let expected = index.map(|index| index != 0);
        assert_eq!(plan.counts().items, 1);
        assert_eq!(rows[0].favorite, expected);
        assert_eq!(plan.inputs[0].favorite, expected);
        let mut wire = serde_json::to_value(&rows[0]).unwrap();
        wire["groupUuid"] = ROOT_GROUP_UUID.into();
        let input: ImportEntryInput = serde_json::from_value(wire).unwrap();
        assert_eq!(input.favorite, expected);
        assert_eq!(input.input.password, plan.inputs[0].input.password);
        assert_eq!(
            input.input.custom_fields.len(),
            plan.inputs[0].input.custom_fields.len()
        );
        for (actual, expected) in input
            .input
            .custom_fields
            .iter()
            .zip(&plan.inputs[0].input.custom_fields)
        {
            assert_eq!(actual.name, expected.name);
            assert_eq!(actual.value, expected.value);
            assert_eq!(actual.protected, expected.protected);
        }
    }
}

#[test]
fn native_onepif_favorites_publish_once_and_survive_protected_kdbx_reopen() {
    let _domain_guard = crate::vault::domain_worker_test_guard();
    let (_dir, mut session, path) = session();
    let raw_records: Vec<String> = [Some(7), Some(0), None]
        .into_iter()
        .enumerate()
        .map(|(index, rank)| {
            let mut source = serde_json::json!({
                "typeName":"webforms.WebForm", "title":format!("Synthetic favorite {index}"),
                "secureContents":{"password":"synthetic-onepif-favorite-password", "fields":[
                    {"name":"SecPivot.Favorite", "value":"synthetic-source-shadow", "type":"P"}
                ]},
                "sourceExtension":{"preserved":"synthetic-favorite-extension"}
            });
            if let Some(rank) = rank {
                source["openContents"] = serde_json::json!({"faveIndex":rank});
            }
            source.to_string()
        })
        .collect();
    let raw = raw_records.join("\n");
    let before_file = std::fs::read(&path).unwrap();
    let revision = session.revision;
    let lifetime = session.native_import_lifetime(ROOT_GROUP_UUID).unwrap();
    let state = session
        .import_1pif_for_lifetime(
            prepare_1pif_import(raw.as_bytes()).unwrap(),
            ROOT_GROUP_UUID,
            lifetime,
        )
        .unwrap();
    assert_eq!(state.revision, revision + 1);
    assert!(state.dirty);
    assert!(state.root.children.is_empty());
    assert_eq!(state.root.entries.len(), 3);
    assert_eq!(std::fs::read(&path).unwrap(), before_file);
    assert_eq!(
        state
            .root
            .entries
            .iter()
            .map(|entry| entry.favorite)
            .collect::<Vec<_>>(),
        vec![true, false, false]
    );
    let ids: Vec<_> = state
        .root
        .entries
        .iter()
        .map(|entry| entry.uuid.clone())
        .collect();
    assert_eq!(
        ids.iter().collect::<std::collections::HashSet<_>>().len(),
        3
    );
    let masked = serde_json::to_string(&state).unwrap();
    for secret in [
        "synthetic-onepif-favorite-password",
        "synthetic-source-shadow",
        "synthetic-favorite-extension",
    ] {
        assert!(!masked.contains(secret));
    }
    session.save().unwrap();
    session.close();
    session.open(&path, "synthetic-master", None).unwrap();
    let reopened = session.snapshot().unwrap();
    assert_eq!(
        reopened
            .root
            .entries
            .iter()
            .map(|entry| entry.favorite)
            .collect::<Vec<_>>(),
        vec![true, false, false]
    );
    for (id, source) in ids.iter().zip(&raw_records) {
        let entry = reopened
            .root
            .entries
            .iter()
            .find(|entry| &entry.uuid == id)
            .unwrap();
        assert_eq!(entry.history_count, 0);
        assert_eq!(
            session.get_entry_password(id).unwrap(),
            "synthetic-onepif-favorite-password"
        );
        assert_eq!(
            session
                .get_custom_field_value(id, "1Password SecPivot.Favorite")
                .unwrap()
                .as_deref(),
            Some("synthetic-source-shadow")
        );
        assert_eq!(
            session
                .get_custom_field_value(id, "1Password Source Item")
                .unwrap()
                .as_deref(),
            Some(source.as_str())
        );
        assert!(entry
            .custom_fields
            .iter()
            .all(|field| field.protected && field.value.is_empty()));
    }
}
