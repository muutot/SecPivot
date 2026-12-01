use super::*;
use serde_json::json;

#[test]
fn tray_and_hiding_defaults_and_independent_saved_flags_survive_disk_reload() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let defaults = serde_json::to_value(store.get().unwrap()).unwrap();
    for key in [
        "trayShowOnlyIfTrayed",
        "trayGrayIcon",
        "traySingleClickDefault",
    ] {
        assert_eq!(defaults["general"][key], false);
    }
    for (key, value) in [
        ("rememberHidingPasswordsMain", false),
        ("hidePasswordsMain", true),
        ("separateHidingSettings", false),
        ("hideInEntryWindow", true),
        ("unhideEmptyData", false),
        ("unhideButtonAlsoUnhidesSource", false),
    ] {
        assert_eq!(defaults["security"][key], value);
    }
    for mask in 0..8 {
        let mut cfg = store.get().unwrap();
        cfg.general.tray_show_only_if_trayed = mask & 1 != 0;
        cfg.general.tray_gray_icon = mask & 2 != 0;
        cfg.general.tray_single_click_default = mask & 4 != 0;
        store.set(cfg).unwrap();
        let loaded = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(loaded.general.tray_show_only_if_trayed, mask & 1 != 0);
        assert_eq!(loaded.general.tray_gray_icon, mask & 2 != 0);
        assert_eq!(loaded.general.tray_single_click_default, mask & 4 != 0);
    }
    for mask in 0..64 {
        let mut cfg = store.get().unwrap();
        cfg.security.remember_hiding_passwords_main = mask & 1 != 0;
        cfg.security.hide_passwords_main = mask & 2 != 0;
        cfg.security.separate_hiding_settings = mask & 4 != 0;
        cfg.security.hide_in_entry_window = mask & 8 != 0;
        cfg.security.unhide_empty_data = mask & 16 != 0;
        cfg.security.unhide_button_also_unhides_source = mask & 32 != 0;
        store.set(cfg).unwrap();
        let loaded = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap()
            .security;
        assert_eq!(loaded.remember_hiding_passwords_main, mask & 1 != 0);
        assert_eq!(loaded.hide_passwords_main, mask & 2 != 0);
        assert_eq!(loaded.separate_hiding_settings, mask & 4 != 0);
        assert_eq!(loaded.hide_in_entry_window, mask & 8 != 0);
        assert_eq!(loaded.unhide_empty_data, mask & 16 != 0);
        assert_eq!(loaded.unhide_button_also_unhides_source, mask & 32 != 0);
    }
}

#[test]
fn malformed_visibility_flags_use_conservative_defaults_without_dropping_other_settings() {
    for (section, key, default) in [
        ("general", "trayShowOnlyIfTrayed", false),
        ("general", "trayGrayIcon", false),
        ("general", "traySingleClickDefault", false),
        ("security", "rememberHidingPasswordsMain", false),
        ("security", "hidePasswordsMain", true),
        ("security", "separateHidingSettings", false),
        ("security", "hideInEntryWindow", true),
        ("security", "unhideEmptyData", false),
        ("security", "unhideButtonAlsoUnhidesSource", false),
    ] {
        for invalid in [json!(null), json!(1), json!("true"), json!([]), json!({})] {
            let mut value = json!({"general":{"language":"en"},"security":{"clearOnLock":true}});
            value[section][key] = invalid;
            let cfg: AppConfig = serde_json::from_value(value).unwrap();
            let output = serde_json::to_value(cfg).unwrap();
            assert_eq!(output[section][key], default, "{section}.{key}");
            assert_eq!(output["general"]["language"], "en");
            assert_eq!(output["security"]["clearOnLock"], true);
        }
    }
}

#[test]
fn replay_delay_accepts_integral_json_numbers_and_normalizes_invalid_values() {
    for (raw, expected) in [
        ("-1", -1),
        ("-2", -1),
        ("0", 0),
        ("1.0", 1),
        ("1e3", 1000),
        ("2147483648", i32::MAX),
        ("18446744073709551615", i32::MAX),
        ("null", -1),
        ("true", -1),
        ("\"35\"", -1),
        ("[]", -1),
        ("{}", -1),
        ("1.5", -1),
    ] {
        let config: AppConfig = serde_json::from_str(&format!(
            "{{\"integration\":{{\"autoTypeInterKeyDelay\":{raw},\"checkHotKeys\":true}}}}"
        ))
        .unwrap();
        assert_eq!(
            config.integration.auto_type_inter_key_delay, expected,
            "{raw}"
        );
        assert!(config.integration.check_hot_keys);
    }
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    assert_eq!(store.autotype_inter_key_delay().unwrap(), -1);
    for value in [-1, 0, 1, 35, 1000, i32::MAX] {
        let mut config = store.get().unwrap();
        config.integration.auto_type_inter_key_delay = value;
        store.set(config).unwrap();
        assert_eq!(
            ConfigStore::load(dir.path().to_owned())
                .unwrap()
                .autotype_inter_key_delay()
                .unwrap(),
            value
        );
    }
}

#[cfg(desktop)]
#[test]
fn character_picker_defaults_use_main_hiding_and_visible_column_independently_of_entry_policy() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    for hidden in [false, true] {
        for visible in [false, true] {
            for reveal in [false, true] {
                let mut config = store.get().unwrap();
                config.security.hide_passwords_main = hidden;
                config.security.hide_in_entry_window = !hidden;
                config.security.separate_hiding_settings = true;
                config.security.unhide_button_also_unhides_source = reveal;
                config.general.entry_columns = vec![EntryColumnState {
                    id: "password".into(),
                    visible,
                    ..Default::default()
                }];
                store.set(config).unwrap();
                assert_eq!(
                    store.char_picker_preferences().unwrap(),
                    (hidden || !visible, reveal)
                );
            }
        }
    }
}
