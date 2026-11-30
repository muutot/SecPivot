use super::*;
use serde_json::{json, Value};

const FLAGS: [(&str, &str, bool); 6] = [
    ("general", "entryListShowDerefData", false),
    ("general", "entryListShowDerefDataAsync", false),
    ("general", "entryListShowDerefDataAndRefs", true),
    ("security", "lockOnSessionSwitch", false),
    ("security", "lockOnSuspend", false),
    ("security", "lockOnRemoteControlChange", false),
];

#[test]
fn old_and_partial_config_files_load_all_six_official_defaults() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    for raw in [json!({}), json!({"general": {}, "security": {}})] {
        std::fs::write(
            dir.path().join("conf/config.json"),
            serde_json::to_vec(&raw).unwrap(),
        )
        .unwrap();
        let loaded = ConfigStore::load(dir.path().to_owned()).unwrap();
        let value = serde_json::to_value(loaded.get().unwrap()).unwrap();
        for (section, key, expected) in FLAGS {
            assert_eq!(value[section][key], expected, "{section}.{key}");
        }
        let prefs = loaded.entry_list_deref_settings().unwrap();
        assert!(!prefs.enabled && !prefs.asynchronous && prefs.and_refs);
        #[cfg(desktop)]
        assert_eq!(loaded.system_lock_preferences().unwrap(), 0);
    }
}

#[test]
fn all_six_flag_masks_survive_native_set_and_disk_reload_independently() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let baseline = serde_json::to_value(store.get().unwrap()).unwrap();
    for mask in 0_u8..64 {
        let mut config = baseline.clone();
        for (index, (section, key, _)) in FLAGS.iter().enumerate() {
            config[section][key] = json!(mask & (1 << index) != 0);
        }
        store.set(serde_json::from_value(config).unwrap()).unwrap();
        let loaded = ConfigStore::load(dir.path().to_owned()).unwrap();
        let value = serde_json::to_value(loaded.get().unwrap()).unwrap();
        for (index, (section, key, _)) in FLAGS.iter().enumerate() {
            assert_eq!(
                value[section][key],
                mask & (1 << index) != 0,
                "mask {mask}: {section}.{key}"
            );
        }
        let prefs = loaded.entry_list_deref_settings().unwrap();
        assert_eq!(
            (prefs.enabled, prefs.asynchronous, prefs.and_refs),
            (mask & 1 != 0, mask & 2 != 0, mask & 4 != 0)
        );
        #[cfg(desktop)]
        assert_eq!(loaded.system_lock_preferences().unwrap(), (mask >> 3) & 7);
    }
}

#[test]
fn malformed_new_flags_default_without_salvaging_away_other_valid_preferences() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    for (section, key, expected) in FLAGS {
        for invalid in [Value::Null, json!(1), json!("true"), json!([]), json!({})] {
            let mut raw = json!({"general": {"entryListShowDerefData": true, "entryListShowDerefDataAsync": true, "entryListShowDerefDataAndRefs": false, "showImportStatusDialog": true}, "security": {"lockOnSessionSwitch": true, "lockOnSuspend": true, "lockOnRemoteControlChange": true}});
            raw[section][key] = invalid;
            std::fs::write(
                dir.path().join("conf/config.json"),
                serde_json::to_vec(&raw).unwrap(),
            )
            .unwrap();
            let loaded = ConfigStore::load(dir.path().to_owned()).unwrap();
            let value = serde_json::to_value(loaded.get().unwrap()).unwrap();
            assert_eq!(value[section][key], expected, "{section}.{key}");
            assert_eq!(value["general"]["showImportStatusDialog"], true);
            for (other_section, other_key, default) in FLAGS {
                if (section, key) != (other_section, other_key) {
                    assert_eq!(
                        value[other_section][other_key], !default,
                        "preserve {other_section}.{other_key}"
                    );
                }
            }
        }
    }
}
