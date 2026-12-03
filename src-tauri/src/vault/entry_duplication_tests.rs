use super::*;
use crate::config::EntryDuplicationSettings;
use keepass::db::{
    AutoType, AutoTypeAssociation, CustomDataItem, CustomDataValue, EntryId, MemoryProtection,
    Times, Value,
};
use serde_json::json;

fn fixture() -> (tempfile::TempDir, VaultSession, EntryId) {
    let dir = tempfile::tempdir().unwrap();
    let mut session = VaultSession::default();
    session
        .create(
            &dir.path().join("synthetic-duplicate.kdbx"),
            "synthetic-master",
            "Aes",
            "Aes256",
            "None",
            None,
        )
        .unwrap();
    let db = session.require_db_mut().unwrap();
    let previous = db.root_mut().add_group().id();
    let group = db.root_mut().add_group().id();
    let id = db.group_mut(previous).unwrap().add_entry().id();
    let mut entry = db.entry_mut(id).unwrap();
    entry.move_to(group).unwrap();
    entry.set_protected(FIELD_TITLE, "Synthetic {REF:P@I:literal}");
    entry.set_unprotected(FIELD_USERNAME, "synthetic-user{ENTER}");
    entry.set_protected(FIELD_PASSWORD, "synthetic-secret{CMD:literal}\r\n");
    entry.set_protected("Synthetic empty", "");
    entry.set_protected("Synthetic custom", "synthetic-private");
    entry.set_unprotected(FIELD_FAVORITE, FIELD_FAVORITE_TRUE);
    entry.set_protected(
        FIELD_OTP,
        "otpauth://totp/Synthetic?secret=JBSWY3DPEHPK3PXP",
    );
    entry.set_protected(
        FIELD_WEBSITE_RULES,
        r#"{"version":1,"rules":[{"url":"https://synthetic.example/","mode":"exact"}]}"#,
    );
    entry.tags = vec!["synthetic one".into(), "synthetic two".into()];
    entry.foreground_color = Some("#123456".parse().unwrap());
    entry.background_color = Some("#abcdef".parse().unwrap());
    entry.override_url = Some(" cmd://synthetic/{PASSWORD} ".into());
    entry.quality_check = false;
    entry.autotype = Some(AutoType {
        enabled: false,
        default_sequence: Some("  {USERNAME}{TAB}{PASSWORD}  ".into()),
        data_transfer_obfuscation: keepass::db::DataTransferObfuscation::UseClipboard,
        associations: vec![AutoTypeAssociation {
            window: "Synthetic *".into(),
            sequence: "{PASSWORD}".into(),
        }],
    });
    entry.custom_data.insert(
        "Synthetic data".into(),
        CustomDataItem {
            value: Some(CustomDataValue::String("synthetic-text".into())),
            last_modification_time: Some(Times::epoch()),
        },
    );
    entry.times.creation = Some(Times::epoch());
    entry.times.last_access = Some(Times::epoch());
    entry.times.last_modification = Some(Times::epoch());
    entry.times.location_changed = Some(Times::epoch());
    entry.times.usage_count = Some(17);
    entry.times.expires = Some(true);
    entry.times.expiry = Some(Times::epoch());
    entry.add_attachment(
        "historical.txt",
        Value::protected(b"synthetic-historical".to_vec()),
    );
    entry.set_icon_custom_new(b"synthetic-old-icon".to_vec());
    entry.edit_tracking(|tracked| {
        let mut entry = tracked.as_mut();
        entry.remove_attachment_by_name("historical.txt");
        entry.add_attachment(
            "current.txt",
            Value::unprotected(b"synthetic-current".to_vec()),
        );
        entry.set_icon_custom_new(b"synthetic-current-icon".to_vec());
        entry.times.last_modification = Some(Times::epoch());
    });
    session.mark_dirty();
    session.save().unwrap();
    (dir, session, id)
}

fn modeled(session: &VaultSession, id: EntryId) -> serde_json::Value {
    let entry = session.require_db().unwrap().entry(id).unwrap();
    fn project(entry: &keepass::db::EntryRef<'_>) -> serde_json::Value {
        let fields = entry
            .fields
            .iter()
            .map(|(name, value)| {
                (
                    name.clone(),
                    json!({"value":value.get(),"protected":value.is_protected()}),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        let mut attachments = serde_json::Map::new();
        for (name, attachment) in entry.attachments_named() {
            attachments.insert(
                name.to_owned(),
                json!({"value":attachment.data.get(),"protected":attachment.data.is_protected()}),
            );
        }
        let custom_data = entry.custom_data.iter().map(|(key, item)| {
            let value = match &item.value { Some(CustomDataValue::String(v)) => json!({"string":v}), Some(CustomDataValue::Binary(v)) => json!({"binary":v}), None => serde_json::Value::Null };
            (key.clone(), json!({"value":value,"modified":item.last_modification_time.map(serialize::format_iso)}))
        }).collect::<serde_json::Map<_,_>>();
        let times = &entry.times;
        let auto = entry.autotype.as_ref().map(|auto| json!({"enabled":auto.enabled,"sequence":auto.default_sequence,
            "obfuscation":match auto.data_transfer_obfuscation { keepass::db::DataTransferObfuscation::None=>0, keepass::db::DataTransferObfuscation::UseClipboard=>1 },
            "associations":auto.associations.iter().map(|a|json!({"window":a.window,"sequence":a.sequence})).collect::<Vec<_>>()}));
        let icon = entry.icon().map(|icon| match icon {
            keepass::db::Icon::BuiltIn(id) => json!({"builtin":id}),
            keepass::db::Icon::Custom(id) => json!({"custom":id.uuid().to_string()}),
        });
        json!({"id":entry.id().uuid().to_string(),"parent":entry.parent().id().uuid().to_string(),
            "previousParent":entry.previous_parent().map(|g|g.id().uuid().to_string()),"fields":fields,"attachments":attachments,"customData":custom_data,
            "tags":entry.tags,"icon":icon,"autotype":auto,"qualityCheck":entry.quality_check,"overrideUrl":entry.override_url,
            "foreground":entry.foreground_color.as_ref().map(ToString::to_string),"background":entry.background_color.as_ref().map(ToString::to_string),
            "times":{"creation":times.creation.map(serialize::format_iso),"last_access":times.last_access.map(serialize::format_iso),
              "last_modification":times.last_modification.map(serialize::format_iso),"location_changed":times.location_changed.map(serialize::format_iso),
              "expiry":times.expiry.map(serialize::format_iso),"expires":times.expires,"usageCount":times.usage_count},
            "history":entry.history.as_ref().map(|history|json!({"entries":(0..history.get_entries().len()).map(|index|project(&entry.historical(index).unwrap())).collect::<Vec<_>>()}))})
    }
    project(&entry)
}

#[test]
fn entry_duplication_all_options_preserve_complete_native_metadata_and_reopen() {
    for mask in 0..8 {
        let (dir, mut session, id) = fixture();
        session.require_db_mut().unwrap().meta.memory_protection = Some(MemoryProtection {
            protect_title: mask & 1 != 0,
            protect_username: mask & 2 != 0,
            protect_password: mask & 4 != 0,
            ..MemoryProtection::default()
        });
        let original = modeled(&session, id);
        let revision = session.revision;
        let options = EntryDuplicationSettings {
            extend_title: mask & 1 != 0,
            create_field_references: mask & 2 != 0,
            copy_history: mask & 4 != 0,
        };
        let result = session
            .duplicate_entries(&[id.to_string(), id.to_string()], &options, "Copy")
            .unwrap();
        assert_eq!(result.uuids.len(), 1);
        assert_eq!(result.state.revision, revision + 1);
        assert!(result.state.dirty);
        let new_id = parse_entry_id(&result.uuids[0]).unwrap();
        assert_ne!(new_id, id);
        assert!(modeled(&session, id) == original, "source changed");
        let copy = modeled(&session, new_id);
        let mut expected = original.clone();
        expected["id"] = copy["id"].clone();
        for key in ["creation", "last_access", "location_changed"] {
            expected["times"][key] = copy["times"][key].clone();
        }
        if options.extend_title {
            expected["fields"][FIELD_TITLE] = copy["fields"][FIELD_TITLE].clone();
        }
        if options.create_field_references {
            for field in [FIELD_USERNAME, FIELD_PASSWORD] {
                expected["fields"][field] = copy["fields"][field].clone();
            }
        }
        if options.copy_history {
            for history in expected["history"]["entries"].as_array_mut().unwrap() {
                history["id"] = copy["id"].clone();
            }
        } else {
            expected["history"] = json!({"entries":[]});
        }
        assert!(
            copy == expected,
            "unexposed native metadata changed in case {mask}"
        );
        {
            let db = session.require_db().unwrap();
            let entry = db.entry(new_id).unwrap();
            assert_eq!(
                entry.get_title(),
                Some(if options.extend_title {
                    "Synthetic {REF:P@I:literal} - Copy"
                } else {
                    "Synthetic {REF:P@I:literal}"
                })
            );
            if options.create_field_references {
                assert!(
                    entry.get(FIELD_USERNAME).unwrap()
                        == format!(
                            "{{REF:U@I:{}}}",
                            id.uuid().simple().to_string().to_uppercase()
                        )
                );
                assert_eq!(
                    entry.fields[FIELD_USERNAME].is_protected(),
                    options.create_field_references
                );
                assert_eq!(
                    entry.fields[FIELD_PASSWORD].is_protected(),
                    options.copy_history
                );
                assert!(
                    session.get_entry_password(&new_id.to_string()).unwrap()
                        == "synthetic-secret{CMD:literal}\r\n"
                );
                assert!(
                    session.get_entry_username(&new_id.to_string()).unwrap()
                        == "synthetic-user{ENTER}"
                );
                assert!(
                    session
                        .autotype_context(&new_id.to_string())
                        .unwrap()
                        .password
                        == "synthetic-secret{CMD:literal}\r\n"
                );
            }
            assert!(entry.times.creation > Some(Times::epoch()));
            assert_eq!(entry.times.last_modification, Some(Times::epoch()));
            assert_eq!(entry.times.usage_count, Some(17));
        }
        let response = serde_json::to_string(&result).unwrap();
        assert!(
            !response.contains("synthetic-secret")
                && !response.contains("synthetic-private")
                && !response.contains("JBSWY3DPEHPK3PXP")
        );
        session.save().unwrap();
        let mut reopened = VaultSession::default();
        reopened
            .open(
                &dir.path().join("synthetic-duplicate.kdbx"),
                "synthetic-master",
                None,
            )
            .unwrap();
        assert!(modeled(&reopened, new_id) == copy);
        // Once the source is removed, copied current/history resource ownership
        // must independently retain every binary and icon needed by the copy.
        reopened
            .delete_entries_with_policy(&[id.to_string()], true, false)
            .unwrap();
        let entry = reopened.require_db().unwrap().entry(new_id).unwrap();
        assert!(
            entry
                .attachment_by_name("current.txt")
                .unwrap()
                .get()
                .as_slice()
                == b"synthetic-current"
        );
        assert!(entry.custom_icon().is_some());
        if options.copy_history {
            let history = entry.historical(0).unwrap();
            assert!(
                history
                    .attachment_by_name("historical.txt")
                    .unwrap()
                    .get()
                    .as_slice()
                    == b"synthetic-historical"
            );
            assert!(history.custom_icon().is_some());
        }
        reopened.save().unwrap();
        reopened.close();
        reopened
            .open(
                &dir.path().join("synthetic-duplicate.kdbx"),
                "synthetic-master",
                None,
            )
            .unwrap();
        assert!(modeled(&reopened, new_id) == copy);
    }
}

#[test]
fn entry_duplication_batch_validation_readonly_and_snapshot_failures_are_atomic() {
    let (_dir, mut session, id) = fixture();
    let other = session
        .require_db_mut()
        .unwrap()
        .root_mut()
        .add_entry()
        .id();
    let original = session.require_db().unwrap().clone();
    let revision = session.revision;
    let options = EntryDuplicationSettings::default();
    for invalid in ["not-an-id".to_owned(), uuid::Uuid::new_v4().to_string()] {
        assert!(session
            .duplicate_entries(&[id.to_string(), invalid], &options, "副本")
            .is_err());
        assert!(session.require_db().unwrap() == &original);
        assert_eq!(session.revision, revision);
    }
    assert!(session
        .duplicate_entries(&[], &options, "Copy")
        .unwrap()
        .uuids
        .is_empty());
    assert_eq!(session.revision, revision);
    let path = session.path.take();
    let cached = serde_json::to_value(&session.cached_snapshot).unwrap();
    assert!(session
        .duplicate_entries(&[id.to_string(), other.to_string()], &options, "Copy")
        .is_err());
    session.path = path;
    assert!(session.require_db().unwrap() == &original);
    assert_eq!(session.revision, revision);
    assert!(serde_json::to_value(&session.cached_snapshot).unwrap() == cached);
    while !session.is_read_only() {
        session.note_save_failure();
    }
    assert!(session
        .duplicate_entries(&[id.to_string()], &options, "Copy")
        .is_err());
    assert!(session.require_db().unwrap() == &original);
    session.save_failures = 0;
    let result = session
        .duplicate_entries(
            &[id.to_string(), other.to_string(), id.to_string()],
            &options,
            "副本",
        )
        .unwrap();
    assert_eq!(result.uuids.len(), 2);
    assert_eq!(result.state.revision, revision + 1);
    for (source, copy) in [id, other].into_iter().zip(&result.uuids) {
        let db = session.require_db().unwrap();
        assert_eq!(
            db.entry(source).unwrap().parent().id(),
            db.entry(parse_entry_id(copy).unwrap())
                .unwrap()
                .parent()
                .id()
        );
    }
}

#[test]
fn entry_duplication_reference_chains_follow_live_credentials_and_refuse_cycles_missing_and_recycled(
) {
    let (_dir, mut session, id) = fixture();
    let options = EntryDuplicationSettings {
        extend_title: false,
        create_field_references: true,
        copy_history: false,
    };
    let first = session
        .duplicate_entries(&[id.to_string()], &options, "Copy")
        .unwrap()
        .uuids[0]
        .clone();
    let second = session
        .duplicate_entries(std::slice::from_ref(&first), &options, "Copy")
        .unwrap()
        .uuids[0]
        .clone();
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "synthetic-changed{ENTER}");
    assert!(session.get_entry_password(&second).unwrap() == "synthetic-changed{ENTER}");
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(
            FIELD_PASSWORD,
            format!(
                "{{REF:P@I:{}}}",
                parse_entry_id(&second).unwrap().uuid().simple()
            ),
        );
    assert!(session
        .get_entry_password(&second)
        .unwrap_err()
        .contains("循环"));
    session
        .require_db_mut()
        .unwrap()
        .entry_mut(id)
        .unwrap()
        .set_protected(FIELD_PASSWORD, "synthetic-terminal");
    session.delete_entry(&id.to_string()).unwrap();
    assert!(session
        .get_entry_password(&second)
        .unwrap_err()
        .contains("回收站"));
    session
        .delete_entries_with_policy(&[id.to_string()], true, false)
        .unwrap();
    assert!(session
        .get_entry_password(&second)
        .unwrap_err()
        .contains("不存在"));
}

#[path = "group_batch_245_256_tests.rs"]
mod group_batch_acceptance;

#[path = "entry_batch_257_273_tests.rs"]
mod entry_batch_257_273_acceptance;
