use super::*;
use serde_json::{json, Value};

fn load_raw(raw: Value) -> (tempfile::TempDir, AppConfig) {
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(directory.path().join("conf")).unwrap();
    std::fs::write(
        directory.path().join("conf/config.json"),
        serde_json::to_vec(&raw).unwrap(),
    )
    .unwrap();
    let config = ConfigStore::load(directory.path().to_owned())
        .unwrap()
        .get()
        .unwrap();
    (directory, config)
}

#[test]
fn sorting_old_and_invalid_shapes_load_without_discarding_other_preferences() {
    let default = EntryListSorting::default();
    for raw in [json!({}), json!({"general": {}})] {
        let (directory, config) = load_raw(raw);
        assert_eq!(config.general.entry_list_sorting, default);
        assert!(!directory.path().join("conf/config.json.bak").exists());
    }
    for value in [
        Value::Null,
        json!(false),
        json!(3),
        json!("title"),
        json!([]),
        json!({}),
    ] {
        let (directory, config) = load_raw(json!({
            "general": {"entryListSorting": value, "language": "en", "alwaysOnTop": true}
        }));
        assert_eq!(config.general.entry_list_sorting, default);
        assert_eq!(config.general.language, "en");
        assert!(config.general.always_on_top);
        assert!(!directory.path().join("conf/config.json.bak").exists());
    }
}

#[test]
fn sorting_malformed_fields_fall_back_independently_without_coercion() {
    for column in [
        Value::Null,
        json!(1),
        json!(false),
        json!([]),
        json!({}),
        json!(""),
        json!("password"),
        json!("totp"),
        json!("Title"),
        json!("unknown"),
        json!("Custom:X"),
    ] {
        let config: AppConfig = serde_json::from_value(json!({"general": {"entryListSorting": {
            "column": column, "direction": "desc", "databaseOrder": true
        }}}))
        .unwrap();
        assert_eq!(
            config.general.entry_list_sorting,
            EntryListSorting {
                column: "title".into(),
                direction: "desc".into(),
                database_order: true
            }
        );
    }
    for direction in [
        Value::Null,
        json!(1),
        json!(false),
        json!([]),
        json!({}),
        json!(""),
        json!("ASC"),
        json!("ascending"),
    ] {
        let config: AppConfig = serde_json::from_value(json!({"general": {"entryListSorting": {
            "column": "username", "direction": direction, "databaseOrder": true
        }}}))
        .unwrap();
        assert_eq!(
            config.general.entry_list_sorting,
            EntryListSorting {
                column: "username".into(),
                direction: "asc".into(),
                database_order: true
            }
        );
    }
    for database_order in [
        Value::Null,
        json!(0),
        json!(1),
        json!("true"),
        json!("false"),
        json!([]),
        json!({}),
    ] {
        let config: AppConfig = serde_json::from_value(json!({"general": {"entryListSorting": {
            "column": "username", "direction": "desc", "databaseOrder": database_order
        }}}))
        .unwrap();
        assert_eq!(
            config.general.entry_list_sorting,
            EntryListSorting {
                column: "username".into(),
                direction: "desc".into(),
                database_order: false
            }
        );
    }
}

#[test]
fn every_sortable_id_direction_and_database_order_round_trips_through_real_store() {
    let directory = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(directory.path().to_owned()).unwrap();
    for column in [
        "title",
        "username",
        "url",
        "notes",
        "tags",
        "created",
        "modified",
        "lastAccessTime",
        "lastPasswordModTime",
        "expires",
        "size",
        "overrideUrl",
        "uuid",
        "custom:",
        "custom:A\"/中",
        "custom: Project \n\0😀 ",
    ] {
        for direction in ["asc", "desc"] {
            for database_order in [false, true] {
                let expected = EntryListSorting {
                    column: column.into(),
                    direction: direction.into(),
                    database_order,
                };
                let mut next = AppConfig::default();
                next.general.entry_list_sorting = expected.clone();
                let ack = store.set(next).unwrap();
                assert_eq!(ack.general.entry_list_sorting, expected);
                let persisted: Value = serde_json::from_slice(
                    &std::fs::read(directory.path().join("conf/config.json")).unwrap(),
                )
                .unwrap();
                assert_eq!(
                    persisted["general"]["entryListSorting"],
                    json!({
                        "column": column, "direction": direction, "databaseOrder": database_order
                    })
                );
                assert!(persisted["general"].get("entry_list_sorting").is_none());
                assert!(persisted["general"]["entryListSorting"]
                    .get("database_order")
                    .is_none());
                let reload = ConfigStore::load(directory.path().to_owned())
                    .unwrap()
                    .get()
                    .unwrap();
                assert_eq!(reload.general.entry_list_sorting, expected);
                assert_eq!(
                    serde_json::to_value(&reload.security).unwrap(),
                    serde_json::to_value(&ack.security).unwrap()
                );
                assert_eq!(
                    serde_json::to_value(&reload.integration).unwrap(),
                    serde_json::to_value(&ack.integration).unwrap()
                );
            }
        }
    }
}

#[test]
fn native_raw_set_normalizes_invalid_sorting_and_preserves_complete_config() {
    let directory = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(directory.path().to_owned()).unwrap();
    let mut raw = AppConfig::default();
    raw.general.always_on_top = true;
    raw.general.language = "en".into();
    raw.general.entry_list_sorting = EntryListSorting {
        column: "password".into(),
        direction: "ascending".into(),
        database_order: true,
    };
    let mut expected = raw.clone();
    expected.general.entry_list_sorting = EntryListSorting {
        database_order: true,
        ..EntryListSorting::default()
    };
    let ack = store.set(raw).unwrap();
    assert_eq!(
        serde_json::to_value(&ack).unwrap(),
        serde_json::to_value(normalize_config(expected)).unwrap()
    );
    let reload = ConfigStore::load(directory.path().to_owned())
        .unwrap()
        .get()
        .unwrap();
    assert_eq!(
        serde_json::to_value(reload).unwrap(),
        serde_json::to_value(ack).unwrap()
    );
}

#[test]
fn native_sorting_uses_utf16_id_budget_and_rejects_overflow_without_truncation() {
    let directory = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(directory.path().to_owned()).unwrap();
    let maximum = format!("custom:{}x", "😀".repeat((2 * 1024 * 1024 - 7) / 2));
    assert_eq!(maximum.encode_utf16().count(), 2 * 1024 * 1024);
    for (column, accepted) in [(maximum.clone(), true), (format!("{maximum}x"), false)] {
        let mut raw = AppConfig::default();
        raw.general.entry_list_sorting = EntryListSorting {
            column: column.clone(),
            direction: "desc".into(),
            database_order: true,
        };
        store.set(raw).unwrap();
        let reload = ConfigStore::load(directory.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(
            reload.general.entry_list_sorting.column,
            if accepted { column } else { "title".into() }
        );
        assert_eq!(reload.general.entry_list_sorting.direction, "desc");
        assert!(reload.general.entry_list_sorting.database_order);
    }
}
