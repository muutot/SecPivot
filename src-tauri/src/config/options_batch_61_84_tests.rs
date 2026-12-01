use super::*;
use serde_json::{json, Value};

const FIELDS: &[(&str, &str, bool)] = &[
    ("general", "minimizeAfterAutoType", false),
    ("general", "dropToBackAfterClipboardCopy", false),
    ("general", "minimizeAfterClipboardCopy", false),
    ("general", "optimizeForScreenReader", false),
    ("general", "showDbOpenUnkVerDialog", true),
    ("general", "showCmdUriConfirmDialog", true),
    ("integration", "autoTypeAdjustKeyboardLayout", true),
    ("database", "exportPostOpen", false),
    ("database", "exportPostShow", false),
    ("security", "lockOnWindowMinimize", false),
];

#[test]
fn old_empty_and_section_configs_load_complete_unified_defaults() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(directory.path().join("conf")).unwrap();
    for raw in [
        json!({}),
        json!({"general":{},"integration":{},"security":{},"database":{}}),
    ] {
        std::fs::write(
            directory.path().join("conf/config.json"),
            serde_json::to_vec(&raw).unwrap(),
        )
        .unwrap();
        let loaded = serde_json::to_value(
            ConfigStore::load(directory.path().to_owned())
                .unwrap()
                .get()
                .unwrap(),
        )
        .unwrap();
        for &(section, key, expected) in FIELDS {
            assert_eq!(loaded[section][key], expected, "{section}.{key}");
        }
    }
}

#[test]
fn native_unified_settings_reject_non_boolean_values_without_coercion() {
    let baseline = serde_json::to_value(AppConfig::default()).unwrap();
    for &(section, key, _) in FIELDS {
        for invalid in [
            Value::Null,
            json!("true"),
            json!("false"),
            json!(1),
            json!(0),
            json!([]),
            json!({}),
        ] {
            let mut raw = baseline.clone();
            raw[section][key] = invalid;
            if (section, key) == ("security", "lockOnWindowMinimize") {
                raw["security"]["lockOnMinimizeToTray"] = json!(true);
                raw["security"]["lockOnSessionSwitch"] = json!(true);
                raw["security"]["lockOnSuspend"] = json!(false);
                raw["security"]["lockOnRemoteControlChange"] = json!(true);
                let loaded =
                    serde_json::to_value(serde_json::from_value::<AppConfig>(raw.clone()).unwrap())
                        .unwrap();
                assert_eq!(loaded[section][key], false, "{section}.{key}");
                raw[section][key] = json!(false);
                let control =
                    serde_json::to_value(serde_json::from_value::<AppConfig>(raw).unwrap())
                        .unwrap();
                assert_eq!(loaded, control);
            } else {
                assert!(
                    serde_json::from_value::<AppConfig>(raw).is_err(),
                    "{section}.{key}"
                );
            }
        }
    }
}

#[test]
fn native_saved_unified_actions_survive_fresh_config_store_without_cross_enabling() {
    let directory = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(directory.path().to_owned()).unwrap();
    let baseline = serde_json::to_value(store.get().unwrap()).unwrap();
    for &(section, key, expected) in FIELDS {
        let mut raw = baseline.clone();
        raw[section][key] = json!(!expected);
        store.set(serde_json::from_value(raw).unwrap()).unwrap();
        let loaded = serde_json::to_value(
            ConfigStore::load(directory.path().to_owned())
                .unwrap()
                .get()
                .unwrap(),
        )
        .unwrap();
        for &(other_section, other_key, other_default) in FIELDS {
            assert_eq!(
                loaded[other_section][other_key],
                if (section, key) == (other_section, other_key) {
                    !expected
                } else {
                    other_default
                }
            );
        }
    }
}

#[test]
fn all_off_all_on_and_alternating_native_preferences_round_trip() {
    let directory = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(directory.path().to_owned()).unwrap();
    for pattern in 0..4 {
        let mut raw = serde_json::to_value(AppConfig::default()).unwrap();
        for (index, &(section, key, _)) in FIELDS.iter().enumerate() {
            raw[section][key] = json!(
                pattern == 1 || pattern == 2 && index % 2 == 0 || pattern == 3 && index % 2 == 1
            );
        }
        store
            .set(serde_json::from_value(raw.clone()).unwrap())
            .unwrap();
        let loaded = serde_json::to_value(
            ConfigStore::load(directory.path().to_owned())
                .unwrap()
                .get()
                .unwrap(),
        )
        .unwrap();
        for &(section, key, _) in FIELDS {
            assert_eq!(loaded[section][key], raw[section][key]);
        }
    }
}
