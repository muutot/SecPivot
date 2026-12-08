//! Synthetic in-memory exchange preparation; no OS clipboard or input target.
use super::*;
use keepass::db::{CustomDataItem, CustomDataValue, EntryId, Value};
use uuid::Uuid;

const ROOT: &str = "AQAAAAAAAAAAAAAAAAAAAA==";
const ENTRY: &str = "AgAAAAAAAAAAAAAAAAAAAA==";
const ICON: &str = "AwAAAAAAAAAAAAAAAAAAAA==";
const OTHER: &str = "BAAAAAAAAAAAAAAAAAAAAA==";

fn official_document() -> Vec<u8> {
    format!(r#"<?xml version="1.0" encoding="utf-8"?>
<KeePassFile><Meta><Generator>KeePass</Generator><DatabaseName>Synthetic source</DatabaseName>
<MasterKeyChangeForceOnce>True</MasterKeyChangeForceOnce>
<CustomIcons><Icon><UUID>{ICON}</UUID><Data>AAH/</Data><Name> synthetic icon </Name></Icon></CustomIcons>
<Binaries><Binary ID="41">AAH/</Binary><Binary ID="99">b3JwaGFu</Binary></Binaries></Meta>
<Root><Group><UUID>{ROOT}</UUID><Name>Exchange wrapper</Name>
<Entry><UUID>{ENTRY}</UUID><IconID>42</IconID><CustomIconUUID>{ICON}</CustomIconUUID>
<ForegroundColor>#112233</ForegroundColor><BackgroundColor>#336699</BackgroundColor><QualityCheck>False</QualityCheck>
<Times><CreationTime>2024-01-02T03:04:05Z</CreationTime><LastModificationTime>2024-01-03T00:00:00Z</LastModificationTime><LastAccessTime>2024-01-04T00:00:00Z</LastAccessTime><UsageCount>7</UsageCount><Expires>True</Expires><ExpiryTime>2030-01-01T00:00:00Z</ExpiryTime></Times>
<String><Key>Title</Key><Value>synthetic current</Value></String>
<String><Key>Password</Key><Value ProtectInMemory="True"> synthetic&#13;password </Value></String>
<String><Key>Reference</Key><Value ProtectInMemory="True">{{REF:P@I:04000000000000000000000000000000}}</Value></String>
<Binary><Key>current.bin</Key><Value Ref="41"/></Binary>
<CustomData><Item><Key>plain</Key><Value>YWJj</Value><LastModificationTime>2024-01-02T00:00:00Z</LastModificationTime></Item></CustomData>
<AutoType><Enabled>True</Enabled><DefaultSequence>{{USERNAME}}{{TAB}}{{PASSWORD}}</DefaultSequence><Association><Window>Synthetic target</Window><KeystrokeSequence>{{PASSWORD}}</KeystrokeSequence></Association></AutoType>
<History><Entry><UUID>{ENTRY}</UUID><IconID>17</IconID><CustomIconUUID>{ICON}</CustomIconUUID>
<Times><LastModificationTime>2023-01-01T00:00:00Z</LastModificationTime></Times>
<String><Key>Password</Key><Value ProtectInMemory="True">synthetic old</Value></String>
<Binary><Key>old.bin</Key><Value Ref="41"/></Binary></Entry></History></Entry>
<Entry><UUID>{OTHER}</UUID><String><Key>Title</Key><Value>synthetic other</Value></String><String><Key>Password</Key><Value ProtectInMemory="True">synthetic referred</Value></String></Entry>
</Group></Root></KeePassFile>"#).into_bytes()
}

fn session() -> (tempfile::TempDir, VaultSession, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("synthetic-exchange.kdbx");
    let mut session = VaultSession::default();
    session
        .create(&path, "synthetic-master", "Aes", "Aes256", "None", None)
        .unwrap();
    (dir, session, path)
}

#[test]
fn official_exchange_paste_retains_complete_entry_history_and_shared_resources() {
    let (_dir, mut session, path) = session();
    let original = session.require_db().unwrap().clone();
    let disk = std::fs::read(&path).unwrap();
    let before_revision = session.revision;
    let (ids, state) = session
        .paste_entries_exchange_document("root", &official_document())
        .unwrap();
    assert_eq!(ids.len(), 2);
    assert_eq!(state.revision, before_revision + 1);
    let db = session.require_db().unwrap();
    assert_eq!(db.config, original.config);
    assert!(crate::vault::meta_equal_without_journal(
        &db.meta,
        &original.meta
    ));
    assert_eq!(db.deleted_objects, original.deleted_objects);
    assert_eq!(db.num_groups(), original.num_groups());
    assert_eq!(std::fs::read(&path).unwrap(), disk);
    let id = EntryId::from_uuid(Uuid::parse_str(&ids[0]).unwrap());
    let current = db.entry(id).unwrap();
    assert_eq!(current.get_title(), Some("synthetic current"));
    assert_eq!(current.get("Password"), Some(" synthetic\rpassword "));
    assert!(current.fields["Password"].is_protected());
    assert_eq!(current.times.usage_count, Some(7));
    assert_eq!(
        current.times.creation.unwrap().to_string(),
        "2024-01-02 03:04:05"
    );
    assert_eq!(
        current.times.expiry.unwrap().to_string(),
        "2030-01-01 00:00:00"
    );
    assert!(!current.quality_check);
    assert_eq!(current.icon_builtin(), Some(42));
    assert_eq!(
        current.custom_icon().unwrap().name.as_deref(),
        Some(" synthetic icon ")
    );
    assert_eq!(
        current.background_color.as_ref().unwrap().to_string(),
        "#336699"
    );
    assert_eq!(
        current.custom_data["plain"].value,
        Some(CustomDataValue::String("YWJj".into()))
    );
    assert_eq!(
        current.attachments_named().next().unwrap().1.data.get(),
        &[0, 1, 255]
    );
    let old = current.historical(0).unwrap();
    assert_eq!(old.id(), id);
    assert_eq!(old.parent_id(), db.root().id());
    assert_eq!(old.get("Password"), Some("synthetic old"));
    assert!(old.fields["Password"].is_protected());
    assert_eq!(old.icon_builtin(), Some(17));
    assert_eq!(old.attachments_named().next().unwrap().0, "old.bin");
    assert_eq!(
        old.attachments_named().next().unwrap().1.id(),
        current.attachments_named().next().unwrap().1.id()
    );
    assert_eq!(current.parent_id(), db.root().id());
    assert!(current.previous_parent().is_none());
    assert!(old.previous_parent().is_none());
    assert_eq!(
        current.autotype.as_ref().unwrap().associations[0].window,
        "Synthetic target"
    );
    assert!(!db
        .iter_all_entries()
        .any(|e| e.fields.contains_key("KeePass Source XML")));
}

#[test]
fn repeated_official_pastes_get_fresh_ids_and_remap_in_selection_references() {
    let (_dir, mut session, _path) = session();
    let target = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_group()
        .as_ref()
        .id();
    let target_uuid = target.uuid().to_string();
    let first = session
        .paste_entries_exchange_document(&target_uuid, &official_document())
        .unwrap()
        .0;
    let second = session
        .paste_entries_exchange_document(&target_uuid, &official_document())
        .unwrap()
        .0;
    assert!(first.iter().all(|id| !second.contains(id)));
    let db = session.require_db().unwrap();
    assert_eq!(db.group(target).unwrap().entry_ids().count(), 4);
    assert_eq!(db.group(target).unwrap().group_ids().count(), 0);
    for ids in [&first, &second] {
        let id = EntryId::from_uuid(Uuid::parse_str(&ids[0]).unwrap());
        let entry = db.entry(id).unwrap();
        let referred = Uuid::parse_str(&ids[1]).unwrap();
        assert_eq!(
            entry.get("Reference"),
            Some(
                format!(
                    "{{REF:P@I:{}}}",
                    referred.simple().to_string().to_uppercase()
                )
                .as_str()
            )
        );
        assert_eq!(entry.parent_id(), target);
        assert_eq!(entry.historical(0).unwrap().parent_id(), target);
    }
}

#[test]
fn positively_identified_legacy_exchange_keeps_native_metadata_kinds() {
    let mut source = keepass::db::Database::new();
    let id = {
        let mut root = source.root_mut();
        let mut entry = root.add_entry();
        entry.set_protected("Password", "synthetic legacy");
        entry.add_attachment("legacy.bin", Value::unprotected(vec![0, 1, 255]));
        entry.custom_data.insert(
            "binary".into(),
            CustomDataItem {
                value: Some(CustomDataValue::Binary(vec![0, 1, 255])),
                last_modification_time: None,
            },
        );
        entry.custom_data.insert(
            "absent".into(),
            CustomDataItem {
                value: None,
                last_modification_time: None,
            },
        );
        entry.as_ref().id()
    };
    let document = exchange::build_entries_document(&source, &[id]).unwrap();
    let (_dir, mut session, _path) = session();
    let ids = session
        .paste_entries_exchange_document("root", &document)
        .unwrap()
        .0;
    let db = session.require_db().unwrap();
    let pasted = db
        .entry(EntryId::from_uuid(Uuid::parse_str(&ids[0]).unwrap()))
        .unwrap();
    assert_eq!(pasted.get("Password"), Some("synthetic legacy"));
    assert!(pasted.fields["Password"].is_protected());
    assert_eq!(
        pasted.custom_data["binary"].value,
        Some(CustomDataValue::Binary(vec![0, 1, 255]))
    );
    assert_eq!(pasted.custom_data["absent"].value, None);
    assert!(!pasted
        .attachments_named()
        .next()
        .unwrap()
        .1
        .data
        .is_protected());
}

#[test]
fn malformed_modern_exchange_never_falls_back_or_partially_publishes() {
    let valid = String::from_utf8(official_document()).unwrap();
    let (_dir, mut session, path) = session();
    let original = session.require_db().unwrap().clone();
    let metadata = (session.dirty, session.revision, session.modified_at.clone());
    let disk = std::fs::read(&path).unwrap();
    for document in [
        valid.replace("<Value Ref=\"41\"/>", "<Value Ref=\"404\"/>"),
        valid.replace("<Binary ID=\"99\">", "<Binary ID=\"41\">"),
        valid.replace(
            "<UUID>BAAAAAAAAAAAAAAAAAAAAA==</UUID>",
            "<UUID>AgAAAAAAAAAAAAAAAAAAAA==</UUID>",
        ),
        valid.replace(
            "<Value ProtectInMemory=\"True\">synthetic old",
            "<Value Protected=\"True\">synthetic old",
        ),
        valid
            .replace(
                "<Generator>KeePass</Generator>",
                "<Generator>SecPivot</Generator>",
            )
            .replace("<Value Ref=\"41\"/>", "<Value Ref=\"404\"/>"),
        format!("{valid}<KeePassFile/>"),
    ] {
        assert!(session
            .paste_entries_exchange_document("root", document.as_bytes())
            .is_err());
        assert_eq!(session.require_db().unwrap(), &original);
        assert_eq!(
            (session.dirty, session.revision, session.modified_at.clone()),
            metadata
        );
        assert_eq!(std::fs::read(&path).unwrap(), disk);
    }
}

#[test]
fn exchange_rejects_group_trees_empty_selections_and_missing_targets() {
    let valid = String::from_utf8(official_document()).unwrap();
    let (_dir, mut session, _path) = session();
    let original = session.require_db().unwrap().clone();
    let nested = valid.replace("<Name>Exchange wrapper</Name>", "<Name>Exchange wrapper</Name><Group><UUID>BQAAAAAAAAAAAAAAAAAAAA==</UUID><Name>nested</Name></Group>");
    let empty = format!(
        "<KeePassFile><Meta/><Root><Group><UUID>{ROOT}</UUID></Group></Root></KeePassFile>"
    );
    assert!(session
        .paste_entries_exchange_document("root", nested.as_bytes())
        .is_err());
    assert!(session
        .paste_entries_exchange_document("root", empty.as_bytes())
        .is_err());
    assert!(session
        .paste_entries_exchange_document(&Uuid::new_v4().to_string(), valid.as_bytes())
        .is_err());
    assert_eq!(session.require_db().unwrap(), &original);
}

#[test]
fn direct_flat_import_refuses_group_selection_without_changing_destination() {
    let mut target = keepass::db::Database::new();
    let original = target.clone();
    let mut source = keepass::db::Database::new();
    source.root_mut().add_entry();
    source.root_mut().add_group();
    let target_id = target.root().id();
    assert!(target.import_entry_selection(source, target_id).is_err());
    assert_eq!(target, original);
}

#[test]
fn complete_writer_keeps_selection_order_and_excludes_unselected_metadata() {
    let mut source = exchange::parse_entries_database(&official_document()).unwrap();
    let ids = source.root().entry_ids().collect::<Vec<_>>();
    source.meta.database_name = Some("Unselected synthetic database metadata".into());
    source.meta.custom_data.insert(
        "unselected metadata".into(),
        CustomDataItem {
            value: Some(CustomDataValue::String("unselected synthetic value".into())),
            last_modification_time: None,
        },
    );
    let unselected = {
        let mut root = source.root_mut();
        let mut entry = root.add_entry();
        entry.set_protected("Password", "unselected synthetic password");
        entry.add_attachment(
            "unselected.bin",
            Value::unprotected(b"unselected synthetic binary".to_vec()),
        );
        entry.as_ref().id()
    };
    let original = source.clone();
    let document = import::build_entries_exchange_document(&source, &[ids[1], ids[0]]).unwrap();
    assert_eq!(source, original);
    let text = std::str::from_utf8(&document).unwrap();
    assert!(text.starts_with("<KeePassFile>"));
    assert!(text.contains("ProtectInMemory=\"True\""));
    assert!(text.contains("2024-01-02T03:04:05Z"));
    assert!(text.contains("<History>"));
    assert!(!text.contains("Unselected synthetic"));
    assert!(!text.contains("unselected synthetic"));
    let parsed = exchange::parse_entries_database(&document).unwrap();
    assert_eq!(
        parsed
            .root()
            .entries()
            .map(|e| e.get_title().unwrap_or_default().to_owned())
            .collect::<Vec<_>>(),
        vec!["synthetic other", "synthetic current"]
    );
    assert!(parsed.entry(unselected).is_none());
    assert_eq!(parsed.num_attachments(), 1);
    assert_eq!(parsed.num_groups(), 1);
    // The standard XML importer can also read the exchanged standard fields;
    // custom extension interpretation is reserved to the exchange path.
    assert_eq!(
        prepare_keepass_xml_import(&document)
            .unwrap()
            .counts()
            .items,
        2
    );
}

#[test]
fn complete_writer_preserves_native_metadata_kinds_and_binary_memory_flags() {
    let mut source = exchange::parse_entries_database(&official_document()).unwrap();
    let id = source.root().entry_ids().next().unwrap();
    {
        let mut entry = source.entry_mut(id).unwrap();
        entry.set_unprotected("BinDes-0", "ordinary synthetic field");
        entry.custom_data.insert(
            "bytes".into(),
            CustomDataItem {
                value: Some(CustomDataValue::Binary(vec![0, 1, 255])),
                last_modification_time: None,
            },
        );
        entry.custom_data.insert(
            "absent".into(),
            CustomDataItem {
                value: None,
                last_modification_time: None,
            },
        );
        entry.attachment_by_name_mut("current.bin").unwrap().data =
            Value::unprotected(vec![0, 1, 255]);
        let mut old = entry.historical(0).unwrap();
        old.custom_data.insert(
            "bytes".into(),
            CustomDataItem {
                value: Some(CustomDataValue::Binary(vec![255, 0])),
                last_modification_time: None,
            },
        );
        old.custom_data.insert(
            "absent".into(),
            CustomDataItem {
                value: None,
                last_modification_time: None,
            },
        );
    }
    let document = import::build_entries_exchange_document(&source, &[id]).unwrap();
    let (_dir, mut session, _path) = session();
    let ids = session
        .paste_entries_exchange_document("root", &document)
        .unwrap()
        .0;
    let db = session.require_db().unwrap();
    let entry = db
        .entry(EntryId::from_uuid(Uuid::parse_str(&ids[0]).unwrap()))
        .unwrap();
    assert_eq!(entry.get("BinDes-0"), Some("ordinary synthetic field"));
    assert_eq!(
        entry.custom_data["bytes"].value,
        Some(CustomDataValue::Binary(vec![0, 1, 255]))
    );
    assert_eq!(entry.custom_data["absent"].value, None);
    assert_eq!(
        entry.custom_data["plain"].value,
        Some(CustomDataValue::String("YWJj".into()))
    );
    assert!(!entry
        .attachments_named()
        .next()
        .unwrap()
        .1
        .data
        .is_protected());
    let old = entry.historical(0).unwrap();
    assert_eq!(
        old.custom_data["bytes"].value,
        Some(CustomDataValue::Binary(vec![255, 0]))
    );
    assert_eq!(old.custom_data["absent"].value, None);
    assert!(!old
        .attachments_named()
        .next()
        .unwrap()
        .1
        .data
        .is_protected());
}

#[test]
fn malformed_native_extensions_and_shared_binary_conflicts_reject_the_whole_paste() {
    let valid = String::from_utf8(official_document()).unwrap();
    let (_dir, mut session, _path) = session();
    let original = session.require_db().unwrap().clone();
    for document in [
        valid.replace(
            "<Item><Key>plain",
            "<Item SecPivotType=\"Unknown\"><Key>plain",
        ),
        valid.replace("<Item><Key>plain", "<Item SecPivotType=\"None\"><Key>plain"),
        valid.replace(
            "<Value Ref=\"41\"/>",
            "<Value Ref=\"41\" SecPivotProtected=\"invalid\"/>",
        ),
        valid.replacen(
            "<Value Ref=\"41\"/>",
            "<Value Ref=\"41\" SecPivotProtected=\"False\"/>",
            1,
        ),
    ] {
        assert!(session
            .paste_entries_exchange_document("root", document.as_bytes())
            .is_err());
        assert_eq!(session.require_db().unwrap(), &original);
    }
}

#[test]
fn complete_exchange_preserves_nested_native_history_without_enabling_file_import() {
    let nested = String::from_utf8(official_document()).unwrap().replace(
        "<Binary><Key>old.bin</Key><Value Ref=\"41\"/></Binary></Entry>",
        &format!("<Binary><Key>old.bin</Key><Value Ref=\"41\"/></Binary><History><Entry><UUID>{ENTRY}</UUID><String><Key>Password</Key><Value ProtectInMemory=\"True\">synthetic ancestor</Value></String></Entry></History></Entry>"),
    );
    assert!(prepare_keepass_xml_import(nested.as_bytes()).is_err());
    let source = exchange::parse_entries_database(nested.as_bytes()).unwrap();
    let id = source.root().entry_ids().next().unwrap();
    let document = import::build_entries_exchange_document(&source, &[id]).unwrap();
    assert!(std::str::from_utf8(&document)
        .unwrap()
        .contains("<SecPivotHistory>"));
    assert_eq!(
        prepare_keepass_xml_import(&document)
            .unwrap()
            .counts()
            .history,
        1
    );
    let (_dir, mut session, _path) = session();
    let ids = session
        .paste_entries_exchange_document("root", &document)
        .unwrap()
        .0;
    let db = session.require_db().unwrap();
    let current = db
        .entry(EntryId::from_uuid(Uuid::parse_str(&ids[0]).unwrap()))
        .unwrap();
    let old = current.historical(0).unwrap();
    let ancestor = old.historical(0).unwrap();
    assert_eq!(ancestor.get("Password"), Some("synthetic ancestor"));
    assert!(ancestor.fields["Password"].is_protected());
    assert_eq!(ancestor.id(), current.id());
    assert_eq!(ancestor.parent_id(), db.root().id());
}

#[test]
fn complete_writer_refuses_empty_duplicate_and_missing_selection_before_mutation() {
    let source = exchange::parse_entries_database(&official_document()).unwrap();
    let original = source.clone();
    let id = source.root().entry_ids().next().unwrap();
    assert!(import::build_entries_exchange_document(&source, &[]).is_err());
    assert!(import::build_entries_exchange_document(&source, &[id, id]).is_err());
    assert!(import::build_entries_exchange_document(
        &source,
        &[EntryId::from_uuid(Uuid::new_v4())]
    )
    .is_err());
    assert_eq!(source, original);
}

#[test]
fn official_exchange_format_uses_the_captured_bounded_selection_count() {
    assert_eq!(exchange::clipboard_format_for_count(1).unwrap(), "Entry-F");
    for count in [2, 3, 4096] {
        assert_eq!(
            exchange::clipboard_format_for_count(count).unwrap(),
            "Entries-F"
        );
    }
    for count in [0, 4097, usize::MAX] {
        assert!(exchange::clipboard_format_for_count(count).is_err());
    }
}
