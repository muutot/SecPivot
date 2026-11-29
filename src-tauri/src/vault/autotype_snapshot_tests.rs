//! Shared wire projections exercise native DTO serialization, not hand-built DTOs.
use super::*;
use keepass::db::{AutoType, AutoTypeAssociation, DataTransferObfuscation};
use serde_json::{json, Value};

fn expected() -> Value {
    serde_json::from_str(include_str!(
        "../../../tests/fixtures/autotype-snapshots.json"
    ))
    .unwrap()
}

fn fixture() -> (tempfile::TempDir, VaultSession) {
    let dir = tempfile::tempdir().unwrap();
    let mut session = VaultSession::default();
    session
        .create(
            &dir.path().join("synthetic-wire.kdbx"),
            "synthetic-master",
            "Aes",
            "Aes256",
            "None",
            None,
        )
        .unwrap();
    for title in ["full", "default", "empty", "absent"] {
        let state = session.add_entry(&serde_json::from_value(json!({
            "groupUuid":"root", "title":title, "username":"", "password":"", "url":"", "notes":""
        })).unwrap()).unwrap();
        let id = helpers::parse_entry_id(&state.root.entries.last().unwrap().uuid).unwrap();
        session
            .require_db_mut()
            .unwrap()
            .entry_mut(id)
            .unwrap()
            .autotype = match title {
            "absent" => None,
            "default" => Some(AutoType {
                enabled: true,
                default_sequence: None,
                data_transfer_obfuscation: DataTransferObfuscation::None,
                associations: vec![],
            }),
            "empty" => Some(AutoType {
                enabled: false,
                default_sequence: Some(String::new()),
                data_transfer_obfuscation: DataTransferObfuscation::None,
                associations: vec![],
            }),
            _ => Some(AutoType {
                enabled: false,
                default_sequence: Some("{USERNAME}{TAB}{PASSWORD}{ENTER}".to_owned()),
                data_transfer_obfuscation: DataTransferObfuscation::UseClipboard,
                associations: vec![
                    AutoTypeAssociation {
                        window: "Synthetic first *".to_owned(),
                        sequence: "{TITLE}{ENTER}".to_owned(),
                    },
                    AutoTypeAssociation {
                        window: "Synthetic second *".to_owned(),
                        sequence: "{USERNAME}{TAB}".to_owned(),
                    },
                ],
            }),
        };
    }
    {
        let db = session.require_db_mut().unwrap();
        let mut root = db.root_mut();
        root.enable_autotype = Some(false);
        root.default_autotype_sequence = Some("{TITLE}".to_owned());
    }
    for (name, enabled, sequence) in [
        ("enabled", Some(true), None),
        ("disabled", Some(false), None),
        ("inherit-sequence", None, Some("{USERNAME}")),
        ("empty-sequence", None, Some("")),
        ("absent", None, None),
    ] {
        let state = session
            .add_group(&GroupInput {
                parent_uuid: Some("root".to_owned()),
                name: name.to_owned(),
                icon: None,
            })
            .unwrap();
        let uuid = &state
            .root
            .children
            .iter()
            .find(|g| g.name == name)
            .unwrap()
            .uuid;
        let id = helpers::parse_group_id(uuid).unwrap();
        let db = session.require_db_mut().unwrap();
        let mut group = db.group_mut(id).unwrap();
        group.enable_autotype = enabled;
        group.default_autotype_sequence = sequence.map(str::to_owned);
    }
    session.mark_dirty();
    (dir, session)
}

// Retain the actual serialized key. Only unrelated fields and root display name
// are normalized; this must fail if serde emits `autotype` again.
fn pick(value: &Value, label: &str) -> Value {
    Value::Object(
        value
            .as_object()
            .unwrap()
            .iter()
            .filter(|(key, _)| key.as_str() == label || key.to_lowercase() == "autotype")
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
    )
}
fn projection(state: &VaultState) -> Value {
    let wire = serde_json::to_value(state).unwrap();
    let root = &wire["root"];
    let mut groups = vec![pick(root, "name")];
    groups[0]["name"] = json!("root");
    groups.extend(
        root["children"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| pick(g, "name")),
    );
    json!({"entries":root["entries"].as_array().unwrap().iter().map(|e|pick(e,"title")).collect::<Vec<_>>(), "groups":groups})
}

#[test]
fn autotype_snapshot_full_cached_and_light_wire_match_shared_contract() {
    let (_dir, mut session) = fixture();
    let expected = expected();
    assert_eq!(projection(&session.snapshot().unwrap()), expected);
    assert_eq!(projection(&session.state().unwrap().unwrap()), expected);
    let light = session.snapshot_without_icons().unwrap();
    assert!(light.custom_icons.is_none());
    assert_eq!(projection(&light), expected);
}

#[test]
fn autotype_snapshot_wire_inputs_preserve_entry_group_and_template_after_reopen() {
    let (dir, mut session) = fixture();
    let state = session.snapshot().unwrap();
    let wire = serde_json::to_value(&state).unwrap();
    let uuid = &state.root.entries[0].uuid;
    let id = helpers::parse_entry_id(uuid).unwrap();
    let before = session
        .require_db()
        .unwrap()
        .entry(id)
        .unwrap()
        .autotype
        .clone();
    let config = wire["root"]["entries"][0]
        .get("autoType")
        .expect("entry wire key")
        .clone();
    session.save_entry(&serde_json::from_value(json!({
        "target":{"mode":"edit","uuid":uuid}, "input":{"groupUuid":"root","title":"full","username":"","password":"","url":"","notes":""}, "autoType":config
    })).unwrap()).unwrap();
    let created = session.save_entry(&serde_json::from_value(json!({
        "target":{"mode":"create"}, "input":{"groupUuid":"root","title":"template-copy","username":"","password":"","url":"","notes":""}, "autoType":config
    })).unwrap()).unwrap();
    for group in std::iter::once(&state.root).chain(
        state
            .root
            .children
            .iter()
            .filter(|g| g.name != "empty-sequence"),
    ) {
        let group_wire = serde_json::to_value(group).unwrap();
        let input =
            serde_json::from_value(group_wire.get("autoType").cloned().unwrap_or(json!({})))
                .unwrap();
        session.update_group_autotype(&group.uuid, &input).unwrap();
    }
    session.save().unwrap();
    session.close();
    let reopened = session
        .open(
            &dir.path().join("synthetic-wire.kdbx"),
            "synthetic-master",
            None,
        )
        .unwrap();
    assert!(session.require_db().unwrap().entry(id).unwrap().autotype == before);
    let copy_id = helpers::parse_entry_id(&created.uuid).unwrap();
    let copy = session.require_db().unwrap().entry(copy_id).unwrap();
    assert_eq!(
        copy.autotype.as_ref().unwrap().data_transfer_obfuscation,
        DataTransferObfuscation::None
    );
    assert_eq!(
        pick(
            &serde_json::to_value(
                reopened
                    .root
                    .entries
                    .iter()
                    .find(|e| e.uuid == created.uuid)
                    .unwrap()
            )
            .unwrap(),
            "title"
        )["autoType"],
        config
    );
    let projected = projection(&reopened);
    assert_eq!(projected["groups"][0], expected()["groups"][0]);
    for index in [1, 2, 3, 5] {
        assert_eq!(projected["groups"][index], expected()["groups"][index]);
    }
}
