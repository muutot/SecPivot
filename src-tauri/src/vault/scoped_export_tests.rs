//! Scope, fidelity and refusal checks against the real KeePass XML serializer.
//! Every credential and resource below is synthetic; no native IO is involved.
use super::{VaultSession, XmlExportScope};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use keepass::db::{EntryId, GroupId, Value};
use keepass::Database;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XmlFile {
    meta: XmlMeta,
    root: XmlRoot,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XmlMeta {
    database_name: String,
    #[serde(default)]
    binaries: XmlBinaries,
    #[serde(default)]
    custom_icons: XmlIcons,
}

#[derive(Debug, Default, Deserialize)]
struct XmlBinaries {
    #[serde(rename = "Binary", default)]
    values: Vec<XmlBinary>,
}

#[derive(Debug, Deserialize)]
struct XmlBinary {
    #[serde(rename = "@ID")]
    id: usize,
    #[serde(rename = "$text", default)]
    data: String,
}

#[derive(Debug, Default, Deserialize)]
struct XmlIcons {
    #[serde(rename = "Icon", default)]
    values: Vec<XmlIcon>,
}

#[derive(Debug, Deserialize)]
struct XmlIcon {
    #[serde(rename = "Data")]
    data: String,
}

#[derive(Debug, Deserialize)]
struct XmlRoot {
    #[serde(rename = "Group")]
    group: XmlGroup,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XmlGroup {
    #[serde(rename = "UUID")]
    uuid: String,
    name: String,
    #[serde(default)]
    notes: String,
    #[serde(rename = "Group", default)]
    groups: Vec<XmlGroup>,
    #[serde(rename = "Entry", default)]
    entries: Vec<XmlEntry>,
}

#[derive(Debug, Deserialize)]
struct XmlEntry {
    #[serde(rename = "UUID")]
    uuid: String,
    #[serde(rename = "String", default)]
    fields: Vec<XmlField>,
    #[serde(rename = "Binary", default)]
    binaries: Vec<XmlReference>,
    #[serde(rename = "History", default)]
    history: XmlHistory,
}

#[derive(Debug, Default, Deserialize)]
struct XmlHistory {
    #[serde(rename = "Entry", default)]
    entries: Vec<XmlEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XmlField {
    key: String,
    value: XmlValue,
}

#[derive(Debug, Deserialize)]
struct XmlValue {
    #[serde(rename = "$text", default)]
    text: String,
    #[serde(rename = "@ProtectInMemory", default)]
    protect: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct XmlReference {
    key: String,
    value: XmlRef,
}

#[derive(Debug, Deserialize)]
struct XmlRef {
    #[serde(rename = "@Ref")]
    id: usize,
}

fn group_id(n: u128) -> GroupId {
    GroupId::from_uuid(uuid::Uuid::from_u128(n))
}

fn entry_id(n: u128) -> EntryId {
    EntryId::from_uuid(uuid::Uuid::from_u128(n))
}

fn xml_uuid(n: u128) -> String {
    BASE64.encode(uuid::Uuid::from_u128(n).as_bytes())
}

fn group_scope(n: u128) -> XmlExportScope {
    XmlExportScope::Group {
        uuid: group_id(n).uuid().to_string(),
    }
}

fn entries_scope(ids: &[u128]) -> XmlExportScope {
    XmlExportScope::Entries {
        uuids: ids
            .iter()
            .map(|n| entry_id(*n).uuid().to_string())
            .collect(),
    }
}

fn field<'a>(entry: &'a XmlEntry, key: &str) -> &'a XmlValue {
    &entry
        .fields
        .iter()
        .find(|field| field.key == key)
        .unwrap()
        .value
}

fn binary(file: &XmlFile, entry: &XmlEntry, name: &str) -> Vec<u8> {
    let id = entry
        .binaries
        .iter()
        .find(|item| item.key == name)
        .unwrap()
        .value
        .id;
    BASE64
        .decode(
            &file
                .meta
                .binaries
                .values
                .iter()
                .find(|item| item.id == id)
                .unwrap()
                .data,
        )
        .unwrap()
}

fn entry_uuids(group: &XmlGroup) -> Vec<String> {
    let mut ids: Vec<_> = group
        .entries
        .iter()
        .map(|entry| entry.uuid.clone())
        .collect();
    for child in &group.groups {
        ids.extend(entry_uuids(child));
    }
    ids
}

fn export(session: &VaultSession, scope: &XmlExportScope, parents: bool) -> XmlFile {
    let text = zeroize::Zeroizing::new(session.export_scoped_xml_content(scope, parents).unwrap());
    quick_xml::de::from_str(&text).unwrap()
}

pub(super) fn fixture() -> VaultSession {
    let mut db = Database::new_with_root_id(group_id(1));
    db.root_mut().name = "Synthetic root".into();
    db.meta.database_name = Some("Synthetic scoped export".into());
    for (parent, id, name) in [
        (1, 2, "Ancestor"),
        (2, 3, "A / B"),
        (3, 4, "Child"),
        (3, 5, ""),
        (1, 6, "Other"),
        (2, 7, "A / B"),
    ] {
        db.group_mut(group_id(parent))
            .unwrap()
            .add_group_with_id(group_id(id))
            .unwrap()
            .name = name.into();
    }
    db.group_mut(group_id(2)).unwrap().notes = Some("synthetic ancestor notes".into());
    db.group_mut(group_id(3)).unwrap().notes = Some("synthetic selected notes\r\n😀".into());
    for (parent, id, title) in [
        (1, 101, "synthetic-root-excluded"),
        (2, 102, "synthetic-ancestor-excluded"),
        (3, 103, "Synthetic selected"),
        (4, 104, "Synthetic child"),
        (6, 105, "synthetic-sibling-excluded"),
        (7, 106, "synthetic-same-name-excluded"),
        (3, 107, "Synthetic second"),
    ] {
        let mut parent = db.group_mut(group_id(parent)).unwrap();
        let mut entry = parent.add_entry_with_id(entry_id(id)).unwrap();
        entry.set_unprotected("Title", title);
        entry.set_protected("Password", format!("synthetic-secret-{id}"));
    }
    {
        let mut selected = db.entry_mut(entry_id(103)).unwrap();
        selected.set_protected("Password", "synthetic-previous");
        selected.add_attachment("old.bin", Value::Unprotected(vec![1, 2, 3, 255]));
        selected.set_icon_custom_new(b"synthetic-selected-icon".to_vec());
        let mut current = selected.track_changes();
        current.set_protected("Password", "synthetic-current\r\n😀");
        current.set_protected("Empty secret", "");
        current.set_protected("PIN", "synthetic\rline\ttab😀");
        current.set_unprotected(
            "Notes",
            "{REF:P@I:00000000000000000000000000000069}{S:PIN}{TOTP}",
        );
        current.as_mut().remove_attachment_by_name("old.bin");
        current.add_attachment("new.bin", Value::Unprotected(vec![0, 255, 13, 10]));
        current.add_attachment("empty.bin", Value::Unprotected(vec![]));
    }
    db.entry_mut(entry_id(105)).unwrap().add_attachment(
        "unrelated.bin",
        Value::Unprotected(b"synthetic-unrelated-binary".to_vec()),
    );
    db.entry_mut(entry_id(105))
        .unwrap()
        .set_icon_custom_new(b"synthetic-unrelated-icon".to_vec());
    db.group_mut(group_id(2))
        .unwrap()
        .set_icon_custom_new(b"synthetic-ancestor-icon".to_vec());
    db.group_mut(group_id(3))
        .unwrap()
        .set_icon_custom_new(b"synthetic-group-icon".to_vec());
    db.meta.recyclebin_uuid = Some(group_id(6).uuid());
    db.meta.entry_templates_group = Some(group_id(7).uuid());
    db.meta.last_selected_group = Some(group_id(3).uuid());
    db.meta.last_top_visible_group = Some(group_id(6).uuid());
    VaultSession {
        db: Some(db),
        ..Default::default()
    }
}

#[test]
fn scoped_export_all_and_root_alias_keep_complete_export() {
    let session = fixture();
    let before = session.require_db().unwrap().clone();
    let expected = session.export_xml_content().unwrap();
    for parents in [false, true] {
        for scope in [
            XmlExportScope::All {},
            group_scope(1),
            XmlExportScope::Group {
                uuid: "root".into(),
            },
        ] {
            assert_eq!(
                session.export_scoped_xml_content(&scope, parents).unwrap(),
                expected
            );
        }
    }
    let xml: XmlFile = quick_xml::de::from_str(&expected).unwrap();
    assert_eq!(entry_uuids(&xml.root.group).len(), 7);
    assert!(xml
        .meta
        .binaries
        .values
        .iter()
        .any(|value| BASE64.decode(&value.data).unwrap() == b"synthetic-unrelated-binary"));
    assert_eq!(session.require_db().unwrap(), &before);
}

#[test]
fn scoped_export_group_excludes_ancestors_and_keeps_empty_descendants() {
    let session = fixture();
    let xml = export(&session, &group_scope(3), false);
    assert_eq!(xml.meta.database_name, "Synthetic scoped export");
    assert_eq!(xml.root.group.uuid, xml_uuid(3));
    assert_eq!(xml.root.group.name, "A / B");
    assert_eq!(xml.root.group.notes, "synthetic selected notes\r\n😀");
    assert_eq!(
        xml.root
            .group
            .groups
            .iter()
            .map(|group| group.uuid.clone())
            .collect::<Vec<_>>(),
        [xml_uuid(4), xml_uuid(5)]
    );
    assert!(xml.root.group.groups[1].name.is_empty());
    assert!(xml.root.group.groups[1].entries.is_empty());
    assert_eq!(
        entry_uuids(&xml.root.group),
        [xml_uuid(103), xml_uuid(107), xml_uuid(104)]
    );
}

#[test]
fn scoped_export_group_with_parents_keeps_only_real_ancestor_shells() {
    let session = fixture();
    let xml = export(&session, &group_scope(3), true);
    let root = &xml.root.group;
    assert_eq!(root.uuid, xml_uuid(1));
    assert!(root.entries.is_empty());
    assert_eq!(root.groups.len(), 1);
    let ancestor = &root.groups[0];
    assert_eq!(ancestor.uuid, xml_uuid(2));
    assert_eq!(ancestor.notes, "synthetic ancestor notes");
    assert!(ancestor.entries.is_empty());
    assert_eq!(ancestor.groups.len(), 1);
    assert_eq!(ancestor.groups[0].uuid, xml_uuid(3));
    assert_eq!(
        entry_uuids(root),
        [xml_uuid(103), xml_uuid(107), xml_uuid(104)]
    );
}

#[test]
fn scoped_export_empty_group_preserves_identity_with_both_parent_modes() {
    let session = fixture();
    let flat = export(&session, &group_scope(5), false);
    assert_eq!(flat.root.group.uuid, xml_uuid(5));
    assert!(flat.root.group.name.is_empty());
    assert!(flat.root.group.groups.is_empty() && flat.root.group.entries.is_empty());
    let nested = export(&session, &group_scope(5), true);
    let chain = &nested.root.group.groups[0].groups[0].groups[0];
    assert_eq!(chain.uuid, xml_uuid(5));
    assert!(chain.groups.is_empty() && chain.entries.is_empty());
    assert!(entry_uuids(&nested.root.group).is_empty());
}

#[test]
fn scoped_export_flat_entries_deduplicates_and_uses_database_order() {
    let session = fixture();
    let xml = export(&session, &entries_scope(&[105, 104, 107, 103, 103]), false);
    assert!(xml.root.group.groups.is_empty());
    assert_ne!(xml.root.group.uuid, xml_uuid(1));
    assert_eq!(
        entry_uuids(&xml.root.group),
        [xml_uuid(103), xml_uuid(107), xml_uuid(104), xml_uuid(105)]
    );
}

#[test]
fn scoped_export_entries_with_parents_excludes_unselected_siblings_and_empty_groups() {
    let session = fixture();
    let xml = export(&session, &entries_scope(&[105, 104, 103, 103]), true);
    let root = &xml.root.group;
    assert!(root.entries.is_empty());
    assert_eq!(
        root.groups
            .iter()
            .map(|group| group.uuid.clone())
            .collect::<Vec<_>>(),
        [xml_uuid(2), xml_uuid(6)]
    );
    let selected = &root.groups[0].groups[0];
    assert_eq!(selected.uuid, xml_uuid(3));
    assert_eq!(selected.entries.len(), 1);
    assert_eq!(selected.groups.len(), 1);
    assert_eq!(selected.groups[0].uuid, xml_uuid(4));
    assert_eq!(
        entry_uuids(root),
        [xml_uuid(103), xml_uuid(104), xml_uuid(105)]
    );
    let root_entry = export(&session, &entries_scope(&[101]), true);
    assert_eq!(root_entry.root.group.uuid, xml_uuid(1));
    assert_eq!(entry_uuids(&root_entry.root.group), [xml_uuid(101)]);
    assert!(root_entry.root.group.groups.is_empty());
}

#[test]
fn scoped_export_preserves_current_history_fields_binaries_icons_and_literal_references() {
    let session = fixture();
    for scope in [group_scope(3), entries_scope(&[103])] {
        for parents in [false, true] {
            let text = zeroize::Zeroizing::new(
                session.export_scoped_xml_content(&scope, parents).unwrap(),
            );
            let xml: XmlFile = quick_xml::de::from_str(&text).unwrap();
            let group = if parents {
                &xml.root.group.groups[0].groups[0]
            } else {
                &xml.root.group
            };
            let entry = &group.entries[0];
            assert_eq!(entry.uuid, xml_uuid(103));
            assert_eq!(field(entry, "Password").text, "synthetic-current\r\n😀");
            assert_eq!(field(entry, "Password").protect, "True");
            assert_eq!(field(entry, "PIN").text, "synthetic\rline\ttab😀");
            assert_eq!(field(entry, "PIN").protect, "True");
            assert!(field(entry, "Empty secret").text.is_empty());
            assert_eq!(field(entry, "Empty secret").protect, "True");
            assert_eq!(
                field(entry, "Notes").text,
                "{REF:P@I:00000000000000000000000000000069}{S:PIN}{TOTP}"
            );
            let old = &entry.history.entries[0];
            assert_eq!(old.uuid, entry.uuid);
            assert_eq!(field(old, "Password").text, "synthetic-previous");
            assert_eq!(field(old, "Password").protect, "True");
            assert_eq!(binary(&xml, entry, "new.bin"), [0, 255, 13, 10]);
            assert!(binary(&xml, entry, "empty.bin").is_empty());
            assert_eq!(binary(&xml, old, "old.bin"), [1, 2, 3, 255]);
            assert_eq!(xml.meta.binaries.values.len(), 3);
            let icons = xml
                .meta
                .custom_icons
                .values
                .iter()
                .map(|icon| BASE64.decode(&icon.data).unwrap())
                .collect::<Vec<_>>();
            assert!(icons.contains(&b"synthetic-selected-icon".to_vec()));
            assert!(!icons.contains(&b"synthetic-unrelated-icon".to_vec()));
            assert_eq!(
                icons.contains(&b"synthetic-ancestor-icon".to_vec()),
                parents
            );
            assert_eq!(
                icons.contains(&b"synthetic-group-icon".to_vec()),
                parents || matches!(&scope, XmlExportScope::Group { .. })
            );
            for excluded in [
                "synthetic-root-excluded",
                "synthetic-ancestor-excluded",
                "synthetic-sibling-excluded",
                "synthetic-same-name-excluded",
                "synthetic-secret-105",
            ] {
                assert!(!text.contains(excluded));
            }
            assert!(!text.contains(" Protected="));
        }
    }
}

#[test]
fn scoped_export_refuses_empty_oversized_malformed_missing_and_mixed_scopes() {
    let session = fixture();
    let before = session.require_db().unwrap().clone();
    let mut scopes = vec![
        entries_scope(&[]),
        group_scope(999),
        entries_scope(&[999]),
        entries_scope(&[103, 999]),
        XmlExportScope::Group {
            uuid: "synthetic-invalid-group".into(),
        },
        XmlExportScope::Entries {
            uuids: vec!["synthetic-invalid-entry".into()],
        },
    ];
    scopes.push(XmlExportScope::Entries {
        uuids: vec![entry_id(103).uuid().to_string(); 4097],
    });
    for scope in scopes {
        for parents in [false, true] {
            let error = session
                .export_scoped_xml_content(&scope, parents)
                .unwrap_err();
            assert!(!error.contains("synthetic"));
            assert_eq!(session.require_db().unwrap(), &before);
        }
    }
    // The documented selection bound is inclusive, even for repeated UUIDs.
    let accepted = XmlExportScope::Entries {
        uuids: vec![entry_id(103).uuid().to_string(); 4096],
    };
    assert_eq!(
        entry_uuids(&export(&session, &accepted, false).root.group),
        [xml_uuid(103)]
    );
}

#[test]
fn scoped_export_wire_scope_rejects_unknown_fields_without_full_export_fallback() {
    for value in [
        serde_json::json!({}),
        serde_json::json!({"kind":"unknown"}),
        serde_json::json!({"kind":"all","uuid":"root"}),
        serde_json::json!({"kind":"group"}),
        serde_json::json!({"kind":"group","uuid":1}),
        serde_json::json!({"kind":"group","uuid":"root","uuids":[]}),
        serde_json::json!({"kind":"entries"}),
        serde_json::json!({"kind":"entries","uuids":"root"}),
        serde_json::json!({"kind":"entries","uuids":[1]}),
        serde_json::json!({"kind":"entries","uuids":[],"extra":true}),
    ] {
        assert!(serde_json::from_value::<XmlExportScope>(value).is_err());
    }
    assert!(matches!(
        serde_json::from_value::<XmlExportScope>(serde_json::json!({"kind":"all"})).unwrap(),
        XmlExportScope::All {}
    ));
}

#[test]
fn scoped_export_success_and_refusal_do_not_change_live_database_or_session() {
    let session = fixture();
    let before = session.require_db().unwrap().clone();
    let identity = (
        session.dirty,
        session.revision,
        session.status_revision,
        session.history_lifetime,
    );
    for parents in [false, true] {
        for scope in [
            group_scope(3),
            entries_scope(&[103, 105]),
            group_scope(999),
            entries_scope(&[103, 999]),
        ] {
            let _ = session.export_scoped_xml_content(&scope, parents);
            assert_eq!(session.require_db().unwrap(), &before);
            assert_eq!(
                (
                    session.dirty,
                    session.revision,
                    session.status_revision,
                    session.history_lifetime
                ),
                identity
            );
        }
    }
    assert!(VaultSession::default()
        .export_scoped_xml_content(&group_scope(3), false)
        .is_err());
}

#[test]
fn scoped_export_invalid_selected_xml_or_metadata_refuses_without_mutation() {
    for invalid in ['\u{0000}', '\u{000b}', '\u{fffe}', '\u{ffff}'] {
        let mut session = fixture();
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(entry_id(103))
            .unwrap()
            .set_protected("Password", format!("synthetic{invalid}invalid"));
        let before = session.require_db().unwrap().clone();
        for parents in [false, true] {
            assert!(session
                .export_scoped_xml_content(&entries_scope(&[103]), parents)
                .is_err());
            assert_eq!(session.require_db().unwrap(), &before);
            // An unrelated invalid credential must not prevent a valid subset.
            assert!(session
                .export_scoped_xml_content(&entries_scope(&[105]), parents)
                .is_ok());
        }
    }
    let mut session = fixture();
    session.require_db_mut().unwrap().meta.master_key_changed = Some(
        chrono::NaiveDate::from_ymd_opt(10000, 1, 1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap(),
    );
    let before = session.require_db().unwrap().clone();
    assert!(session
        .export_scoped_xml_content(&group_scope(3), true)
        .is_err());
    assert_eq!(session.require_db().unwrap(), &before);
}

#[test]
fn scoped_export_filters_out_of_scope_bookkeeping_and_rebinds_historical_parents() {
    let mut session = fixture();
    {
        let db = session.require_db_mut().unwrap();
        db.group_mut(group_id(3))
            .unwrap()
            .move_to(group_id(6))
            .unwrap();
        db.group_mut(group_id(3))
            .unwrap()
            .move_to(group_id(2))
            .unwrap();
        let mut entry = db.entry_mut(entry_id(103)).unwrap();
        entry.move_to(group_id(6)).unwrap();
        let mut tracked = entry.track_changes();
        tracked.set_unprotected("Title", "Synthetic moved selection");
        tracked.as_mut().move_to(group_id(3)).unwrap();
    }
    let db = session.require_db().unwrap();
    let before = db.clone();
    assert_eq!(
        db.entry(entry_id(103))
            .unwrap()
            .historical(0)
            .unwrap()
            .parent()
            .id(),
        group_id(6)
    );
    for parents in [false, true] {
        for group_selection in [false, true] {
            let subset = db
                .clone_export_subset(
                    group_selection.then_some(group_id(3)),
                    (!group_selection).then_some(&[entry_id(103)][..]),
                    parents,
                )
                .unwrap();
            let entry = subset.entry(entry_id(103)).unwrap();
            assert!(entry.previous_parent().is_none());
            assert_eq!(
                entry.historical(0).unwrap().parent().id(),
                entry.parent().id()
            );
            assert!(subset.meta.recyclebin_uuid.is_none());
            assert!(subset.meta.entry_templates_group.is_none());
            assert!(subset.meta.last_top_visible_group.is_none());
            assert_eq!(
                subset.meta.last_selected_group,
                (parents || group_selection).then_some(group_id(3).uuid())
            );
            let xml = String::from_utf8(subset.export_subset_plain_xml().unwrap()).unwrap();
            assert!(!xml.contains(&format!(
                "<PreviousParentGroup>{}</PreviousParentGroup>",
                xml_uuid(6)
            )));
            assert_eq!(db, &before);
        }
    }
}

#[test]
fn scoped_export_keeps_official_kdbx_current_and_history_payloads_without_source_write() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("synthetic.kdbx");
    let bytes = include_bytes!("../../../tests/fixtures/xml-export-official.kdbx");
    std::fs::write(&path, bytes).unwrap();
    let mut session = VaultSession::default();
    session.open(&path, "synthetic-interop", None).unwrap();
    let selected = session
        .require_db()
        .unwrap()
        .root()
        .groups()
        .find(|group| group.name == "A / B")
        .unwrap()
        .id();
    let id = session
        .require_db()
        .unwrap()
        .group(selected)
        .unwrap()
        .entry_ids()
        .next()
        .unwrap();
    let before = session.require_db().unwrap().clone();
    for parents in [false, true] {
        let xml = export(
            &session,
            &XmlExportScope::Entries {
                uuids: vec![id.uuid().to_string()],
            },
            parents,
        );
        let group = if parents {
            &xml.root.group.groups[0]
        } else {
            &xml.root.group
        };
        assert_eq!(group.entries.len(), 1);
        assert_eq!(group.groups.len(), 0);
        let entry = &group.entries[0];
        assert_eq!(field(entry, "Password").text, "synthetic-current\r\n😀");
        assert_eq!(field(entry, "Password").protect, "True");
        let old = &entry.history.entries[0];
        assert_eq!(field(old, "Password").text, "synthetic-previous");
        assert_eq!(binary(&xml, entry, "new.bin"), [0, 255, 13, 10]);
        assert_eq!(binary(&xml, old, "old.bin"), [1, 2, 3, 255]);
        assert!(binary(&xml, entry, "empty.bin").is_empty());
        assert_eq!(session.require_db().unwrap(), &before);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
    }
}

/// Explicitly selected only by the independent official comparison runner.
/// The ordinary unified suite never writes these synthetic plaintext artifacts.
#[test]
#[ignore = "requires a new synthetic official-comparison artifact directory"]
fn scoped_export_emit_official_comparison_artifacts() {
    let root =
        std::path::PathBuf::from(std::env::var("SECPIVOT_SCOPED_EXPORT_EVIDENCE_DIR").unwrap());
    std::fs::create_dir(&root).unwrap();
    let session = fixture();
    let full = zeroize::Zeroizing::new(session.export_xml_content().unwrap());
    std::fs::write(root.join("source.xml"), full.as_bytes()).unwrap();
    let mut manifest = Vec::new();
    for parents in [false, true] {
        for (name, scope, selected_groups, selected_entries) in [
            ("group", group_scope(3), vec![3u128], vec![]),
            ("empty", group_scope(5), vec![5u128], vec![]),
            (
                "entries",
                entries_scope(&[103, 104, 105]),
                vec![],
                vec![103u128, 104, 105],
            ),
            ("root-entry", entries_scope(&[101]), vec![], vec![101u128]),
        ] {
            let filename = format!("{name}-{parents}.xml");
            let xml = zeroize::Zeroizing::new(
                session.export_scoped_xml_content(&scope, parents).unwrap(),
            );
            std::fs::write(root.join(&filename), xml.as_bytes()).unwrap();
            manifest.push(serde_json::json!({
                "name": name, "parents": parents, "native": filename,
                "groups": selected_groups.iter().map(|n| xml_uuid(*n)).collect::<Vec<_>>(),
                "entries": selected_entries.iter().map(|n| xml_uuid(*n)).collect::<Vec<_>>()
            }));
        }
    }
    std::fs::write(
        root.join("cases.json"),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    )
    .unwrap();
}
