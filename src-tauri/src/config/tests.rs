use super::settings::{col, normalize_file_extension};
use super::RECENT_FILES_MAX;
use super::*;
use std::fs;
use tempfile::TempDir;

#[test]
fn detail_pane_legacy_config_and_malformed_fields_preserve_loadability() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [serde_json::json!({}), serde_json::json!({"general":{}})] {
        fs::write(dir.path().join("conf/config.json"), old.to_string()).unwrap();
        let loaded = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(loaded.general.detail_pane_position, "right");
        assert_eq!(loaded.general.detail_pane_height, 220);
        assert_eq!(loaded.general.panel_widths.detail, 300);
    }
    for malformed in [
        serde_json::Value::Null,
        serde_json::json!(false),
        serde_json::json!([]),
        serde_json::json!({}),
        serde_json::json!("220"),
        serde_json::json!(119),
        serde_json::json!(481),
        serde_json::json!(120.5),
        serde_json::json!(1e30),
    ] {
        fs::write(
            dir.path().join("conf/config.json"),
            serde_json::json!({
                "general":{"detailPanePosition":malformed,"detailPaneHeight":malformed}
            })
            .to_string(),
        )
        .unwrap();
        let loaded = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(loaded.general.detail_pane_position, "right");
        assert_eq!(loaded.general.detail_pane_height, 220);
    }
}

#[test]
fn detail_pane_native_normalization_keeps_two_dimensions_independent() {
    for position in ["right", "bottom", "unknown", "Bottom", " bottom "] {
        for height in [119, 120, 220, 480, 481] {
            let mut config = AppConfig::default();
            config.general.detail_pane_position = position.into();
            config.general.detail_pane_height = height;
            config.general.panel_widths.detail = 420;
            let normalized = normalize_config(config);
            assert_eq!(
                normalized.general.detail_pane_position,
                if matches!(position, "right" | "bottom") {
                    position
                } else {
                    "right"
                }
            );
            assert_eq!(
                normalized.general.detail_pane_height,
                if (120..=480).contains(&height) {
                    height
                } else {
                    220
                }
            );
            assert_eq!(normalized.general.panel_widths.detail, 420);
        }
    }
}

#[test]
fn detail_pane_real_settings_save_reload_preserves_height_width_and_position() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let mut config = store.get().unwrap();
    config.general.detail_pane_position = "bottom".into();
    config.general.detail_pane_height = 310;
    config.general.panel_widths.detail = 410;
    store.set(config).unwrap();
    let loaded = ConfigStore::load(dir.path().to_owned())
        .unwrap()
        .get()
        .unwrap();
    assert_eq!(loaded.general.detail_pane_position, "bottom");
    assert_eq!(loaded.general.detail_pane_height, 310);
    assert_eq!(loaded.general.panel_widths.detail, 410);
    let raw: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.path().join("conf/config.json")).unwrap()).unwrap();
    assert_eq!(raw["general"]["detailPanePosition"], "bottom");
    assert_eq!(raw["general"]["detailPaneHeight"], 310);
    assert_eq!(raw["general"]["panelWidths"]["detail"], 410);
}
#[test]
fn recent_capacity_legacy_defaults_strict_json_and_bounded_native_ranges() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [r#"{}"#, r#"{"general":{}}"#] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        assert_eq!(
            ConfigStore::load(dir.path().to_owned())
                .unwrap()
                .get()
                .unwrap()
                .general
                .recent_files_max,
            12
        );
    }
    for invalid in [
        serde_json::json!("12"),
        serde_json::json!(true),
        serde_json::Value::Null,
        serde_json::json!([]),
        serde_json::json!({}),
        serde_json::json!(1.5),
        serde_json::json!(2147483648_i64),
    ] {
        assert!(serde_json::from_value::<AppConfig>(
            serde_json::json!({"general":{"recentFilesMax":invalid}})
        )
        .is_err());
    }
    for (capacity, expected) in [
        (-1, 12),
        (0, 0),
        (1, 1),
        (12, 12),
        (99, 99),
        (100, 100),
        (101, 12),
    ] {
        let config: AppConfig =
            serde_json::from_value(serde_json::json!({"general":{"recentFilesMax":capacity}}))
                .unwrap();
        assert_eq!(normalize_config(config).general.recent_files_max, expected);
    }
}

#[test]
fn recent_capacity_real_config_save_reload_prunes_paths_names_and_preserves_remember_last() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let mut paths = vec![
        "  C:/synthetic/first.kdbx  ".to_owned(),
        "C:/synthetic/first.kdbx".to_owned(),
        "C:/synthetic/FIRST.kdbx".to_owned(),
    ];
    paths.extend((0..110).map(|n| format!("C:/synthetic/database-{n}.kdbx")));
    let mut expected = vec![
        "C:/synthetic/first.kdbx".to_owned(),
        "C:/synthetic/FIRST.kdbx".to_owned(),
    ];
    expected.extend((0..110).map(|n| format!("C:/synthetic/database-{n}.kdbx")));
    for capacity in [0, 1, 12, 100] {
        let mut config = store.get().unwrap();
        config.general.recent_files_max = capacity;
        config.general.remember_last_database = false;
        config.general.recent_files = paths.clone();
        config.general.recent_file_names = expected
            .iter()
            .map(|p| (p.clone(), " Public label ".to_owned()))
            .collect();
        config.general.recent_file_names.insert(
            "C:/synthetic/first.kdbx".into(),
            format!(" {} ", "😀".repeat(130)),
        );
        config
            .general
            .recent_file_names
            .insert("stale".into(), "Stale label".into());
        store.set(config).unwrap();
        let fresh = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(fresh.general.recent_files_max, capacity);
        assert_eq!(
            fresh.general.recent_files,
            expected
                .iter()
                .take(capacity as usize)
                .cloned()
                .collect::<Vec<_>>()
        );
        assert!(fresh
            .general
            .recent_file_names
            .keys()
            .all(|p| fresh.general.recent_files.contains(p)));
        assert!(!fresh.general.remember_last_database);
        if capacity > 0 {
            assert_eq!(
                fresh.general.recent_file_names["C:/synthetic/first.kdbx"]
                    .chars()
                    .count(),
                120
            );
        } else {
            assert!(fresh.general.recent_file_names.is_empty());
        }
    }
    let mut config = store.get().unwrap();
    config.general.recent_files_max = 1;
    store.set(config).unwrap();
    let mut config = store.get().unwrap();
    config.general.recent_files_max = 100;
    store.set(config).unwrap();
    assert_eq!(store.get().unwrap().general.recent_files.len(), 1);
    let mut config = store.get().unwrap();
    config.general.recent_files.clear();
    store.set(config).unwrap();
    let fresh = ConfigStore::load(dir.path().to_owned())
        .unwrap()
        .get()
        .unwrap();
    assert!(fresh.general.recent_files.is_empty() && fresh.general.recent_file_names.is_empty());
    assert_eq!(fresh.general.recent_files_max, 100);
    assert!(!fresh.general.remember_last_database);
}

#[test]
fn display_fonts_legacy_defaults_strict_types_and_compact_native_normalization() {
    let default = serde_json::json!({"enabled":false,"family":"default","customFamily":"","size":0.0,"sizeUnit":"px","bold":false,"italic":false,"underline":false,"strikeout":false});
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [r#"{}"#, r#"{"general":{}}"#] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let config = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(
            serde_json::to_value(config.general.standard_font).unwrap(),
            default
        );
        assert_eq!(
            serde_json::to_value(config.general.password_font).unwrap(),
            default
        );
    }
    for key in ["standardFont", "passwordFont"] {
        for (field, invalid) in [
            ("enabled", serde_json::json!("true")),
            ("bold", serde_json::json!(1)),
            ("italic", serde_json::Value::Null),
            ("family", serde_json::json!([])),
            ("size", serde_json::json!("18")),
            ("sizeUnit", serde_json::json!([])),
        ] {
            let mut font = serde_json::Map::new();
            font.insert(field.into(), invalid);
            let mut general = serde_json::Map::new();
            general.insert(key.into(), serde_json::Value::Object(font));
            assert!(
                serde_json::from_value::<GeneralSettings>(serde_json::Value::Object(general))
                    .is_err()
            );
        }
    }
    for family in [
        "default",
        "mono",
        "sans",
        "serif",
        "Arial",
        "url(https://invalid.example/font)",
    ] {
        for size in [0.0, -1.0, 7.0, 8.0, 8.5, 9.0, 12.0, 19.0, 20.0, 21.0, 32.0] {
            let mut config = AppConfig::default();
            for font in [
                &mut config.general.standard_font,
                &mut config.general.password_font,
            ] {
                font.enabled = true;
                font.family = family.into();
                font.size = size;
                font.bold = true;
                font.italic = true;
            }
            let config = normalize_config(config);
            for font in [config.general.standard_font, config.general.password_font] {
                assert_eq!(
                    font.family,
                    if matches!(family, "default" | "mono" | "sans" | "serif") {
                        family
                    } else {
                        "default"
                    }
                );
                assert_eq!(
                    font.size,
                    if size == 0.0 || (size.fract() == 0.0 && (8.0..=20.0).contains(&size)) {
                        size
                    } else {
                        0.0
                    }
                );
                assert!(font.enabled && font.bold && font.italic);
            }
        }
    }
}

#[test]
fn display_fonts_saved_roundtrip_disable_and_reset_remain_independent() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let standard = DisplayFont {
        enabled: true,
        family: "serif".into(),
        custom_family: String::new(),
        size: 18.0,
        size_unit: "px".into(),
        bold: true,
        italic: true,
        underline: false,
        strikeout: false,
    };
    let password = DisplayFont {
        enabled: true,
        family: "sans".into(),
        custom_family: String::new(),
        size: 20.0,
        size_unit: "px".into(),
        bold: false,
        italic: false,
        underline: false,
        strikeout: false,
    };
    let mut config = store.get().unwrap();
    config.general.standard_font = standard.clone();
    config.general.password_font = password.clone();
    config.general.data_editor_font.size = 32.0;
    store.set(config).unwrap();
    let read = || {
        ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap()
    };
    let same = |a: DisplayFont, b: &DisplayFont| {
        assert_eq!(
            serde_json::to_value(a).unwrap(),
            serde_json::to_value(b).unwrap()
        )
    };
    same(read().general.standard_font, &standard);
    same(read().general.password_font, &password);
    let mut config = read();
    config.general.standard_font.enabled = false;
    store.set(config).unwrap();
    same(
        read().general.standard_font,
        &DisplayFont {
            enabled: false,
            ..standard.clone()
        },
    );
    same(read().general.password_font, &password);
    let mut config = read();
    config.general.standard_font = DisplayFont::default();
    store.set(config).unwrap();
    same(read().general.standard_font, &DisplayFont::default());
    same(read().general.password_font, &password);
    let mut config = read();
    config.general.standard_font = standard.clone();
    config.general.password_font = DisplayFont::default();
    store.set(config).unwrap();
    same(read().general.standard_font, &standard);
    same(read().general.password_font, &DisplayFont::default());
    assert_eq!(read().general.data_editor_font.size, 32.0);
}

#[test]
fn password_reference_confirmation_defaults_strict_types_and_fresh_saved_policy() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    assert!(GeneralSettings::default().show_ref_p_plh_confirm_dialog);
    for old in [r#"{}"#, r#"{"general":{}}"#] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert!(store.password_reference_confirmation().unwrap());
    }
    for value in [
        serde_json::Value::Null,
        serde_json::json!("true"),
        serde_json::json!(0),
        serde_json::json!([]),
        serde_json::json!({}),
    ] {
        assert!(serde_json::from_value::<GeneralSettings>(
            serde_json::json!({"showRefPPlhConfirmDialog":value})
        )
        .is_err());
        fs::write(
            dir.path().join("conf/config.json"),
            serde_json::to_vec(&serde_json::json!({"general":{"showRefPPlhConfirmDialog":value}}))
                .unwrap(),
        )
        .unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert!(store.password_reference_confirmation().unwrap());
        assert_eq!(
            serde_json::to_value(store.get().unwrap()).unwrap(),
            serde_json::to_value(normalize_config(AppConfig::default())).unwrap()
        );
    }
    fs::write(dir.path().join("conf/config.json"), b"{}").unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    for enabled in [false, true, false] {
        let mut config = store.get().unwrap();
        config.general.show_ref_p_plh_confirm_dialog = enabled;
        let neighboring = config.general.show_cmd_uri_confirm_dialog;
        store.set(config).unwrap();
        assert_eq!(store.password_reference_confirmation().unwrap(), enabled);
        let saved: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.path().join("conf/config.json")).unwrap())
                .unwrap();
        assert_eq!(saved["general"]["showRefPPlhConfirmDialog"], enabled);
        let fresh = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert_eq!(fresh.password_reference_confirmation().unwrap(), enabled);
        assert_eq!(
            fresh.get().unwrap().general.show_cmd_uri_confirm_dialog,
            neighboring
        );
    }
}

#[test]
fn advanced_autotype_columns_defaults_strict_masks_and_persistence() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [r#"{}"#, r#"{"general":{}}"#] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let config = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert!(!config.general.show_adv_auto_type_commands);
        assert_eq!(config.general.auto_type_ctx_flags, 0x2b);
    }
    for mask in 0..128u32 {
        let settings: GeneralSettings =
            serde_json::from_value(serde_json::json!({"autoTypeCtxFlags":mask})).unwrap();
        let expected = 1 | [2, 8, 16, 32, 64]
            .into_iter()
            .filter(|bit| mask & bit != 0)
            .sum::<u32>();
        assert_eq!(settings.auto_type_ctx_flags, expected);
    }
    for value in [
        serde_json::Value::Null,
        serde_json::json!(true),
        serde_json::json!("43"),
        serde_json::json!(-1),
        serde_json::json!(128),
        serde_json::json!(1.5),
        serde_json::json!({}),
        serde_json::json!([]),
    ] {
        let settings: GeneralSettings =
            serde_json::from_value(serde_json::json!({"autoTypeCtxFlags":value})).unwrap();
        assert_eq!(settings.auto_type_ctx_flags, 0x2b);
    }
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    for (enabled, mask) in [(true, 127), (false, 0), (true, 43)] {
        let mut config = store.get().unwrap();
        config.general.show_adv_auto_type_commands = enabled;
        config.general.auto_type_ctx_flags = mask;
        store.set(config).unwrap();
        let loaded = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(loaded.general.show_adv_auto_type_commands, enabled);
        assert_eq!(
            loaded.general.auto_type_ctx_flags,
            super::settings::normalize_autotype_ctx_flags(mask)
        );
    }
}

#[test]
fn autotype_matching_defaults_partial_config_and_all_options_survive_reload() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [
        r#"{}"#,
        r#"{"integration":{}}"#,
        r#"{"integration":{"autoTypeMatching":{}}}"#,
    ] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert_eq!(
            store.get().unwrap().integration.auto_type_matching,
            AutoTypeMatchingSettings::default()
        );
    }
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    for mask in 0..128 {
        let options = AutoTypeMatchingSettings {
            match_title: mask & 1 != 0,
            match_url: mask & 2 != 0,
            match_host: mask & 4 != 0,
            match_tags: mask & 8 != 0,
            normalize_dashes: mask & 16 != 0,
            allow_expired: mask & 32 != 0,
            always_show_selection: mask & 64 != 0,
        };
        let mut config = store.get().unwrap();
        config.integration.auto_type_matching = options.clone();
        store.set(config).unwrap();
        assert_eq!(
            ConfigStore::load(dir.path().to_owned())
                .unwrap()
                .get()
                .unwrap()
                .integration
                .auto_type_matching,
            options
        );
    }
    let partial: IntegrationSettings =
        serde_json::from_str(r#"{"autoTypeMatching":{"matchTags":true}}"#).unwrap();
    assert_eq!(
        partial.auto_type_matching,
        AutoTypeMatchingSettings {
            match_tags: true,
            ..AutoTypeMatchingSettings::default()
        }
    );
}

#[test]
fn entry_duplication_defaults_partial_settings_and_all_preferences_survive_reload() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [
        r#"{}"#,
        r#"{"database":{}}"#,
        r#"{"database":{"duplication":{}}}"#,
    ] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert_eq!(
            store.get().unwrap().database.duplication,
            EntryDuplicationSettings::default()
        );
        for mask in 0..8 {
            let options = EntryDuplicationSettings {
                extend_title: mask & 1 != 0,
                create_field_references: mask & 2 != 0,
                copy_history: mask & 4 != 0,
            };
            let mut settings = store.get().unwrap();
            settings.database.duplication = options.clone();
            store.set(settings).unwrap();
            let loaded = ConfigStore::load(dir.path().to_owned())
                .unwrap()
                .get()
                .unwrap();
            assert_eq!(loaded.database.duplication, options);
            let json = serde_json::to_value(&loaded).unwrap();
            assert_eq!(
                json["database"]["duplication"]["copyHistory"],
                options.copy_history
            );
        }
    }
    let partial: DatabaseDefaults =
        serde_json::from_str(r#"{"duplication":{"copyHistory":false}}"#).unwrap();
    assert_eq!(
        partial.duplication,
        EntryDuplicationSettings {
            copy_history: false,
            ..EntryDuplicationSettings::default()
        }
    );
}

#[test]
fn recycle_bin_collapse_defaults_off_and_survives_config_reload() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [r#"{}"#, r#"{"database":{}}"#] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert!(!store.get().unwrap().database.recycle_bin_collapse);
        for collapse in [true, false] {
            let mut config = store.get().unwrap();
            config.database.recycle_bin_collapse = collapse;
            store.set(config).unwrap();
            let reloaded = ConfigStore::load(dir.path().to_owned())
                .unwrap()
                .get()
                .unwrap();
            assert_eq!(reloaded.database.recycle_bin_collapse, collapse);
            let serialized = serde_json::to_value(&reloaded).unwrap();
            assert_eq!(serialized["database"]["recycleBinCollapse"], collapse);
        }
    }
}

#[test]
fn copy_window_handoff_defaults_off_and_survives_config_reload() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [r#"{}"#, r#"{"general":{}}"#] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert!(
            !store
                .get()
                .unwrap()
                .general
                .drop_to_back_after_clipboard_copy
        );
        for enabled in [true, false] {
            let mut config = store.get().unwrap();
            config.general.drop_to_back_after_clipboard_copy = enabled;
            store.set(config).unwrap();
            assert_eq!(
                ConfigStore::load(dir.path().to_owned())
                    .unwrap()
                    .get()
                    .unwrap()
                    .general
                    .drop_to_back_after_clipboard_copy,
                enabled
            );
        }
    }
}

#[test]
fn escape_action_defaults_to_lock_normalizes_and_survives_config_reload() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [
        r#"{}"#,
        r#"{"general":{}}"#,
        r#"{"general":{"escapeAction":"unknown"}}"#,
    ] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert_eq!(store.get().unwrap().general.escape_action, "lock");
        for action in ["none", "lock", "minimize", "minimizeToTray", "exit"] {
            let mut config = store.get().unwrap();
            config.general.escape_action = action.into();
            store.set(config).unwrap();
            assert_eq!(
                ConfigStore::load(dir.path().to_owned())
                    .unwrap()
                    .get()
                    .unwrap()
                    .general
                    .escape_action,
                action
            );
        }
    }
}

#[test]
fn show_entries_of_sub_groups_defaults_off_and_survives_config_reload() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [r#"{}"#, r#"{"general":{}}"#] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert!(!store.get().unwrap().general.show_entries_of_sub_groups);
        for enabled in [true, false] {
            let mut config = store.get().unwrap();
            config.general.show_entries_of_sub_groups = enabled;
            store.set(config).unwrap();
            let reloaded = ConfigStore::load(dir.path().to_owned()).unwrap();
            assert_eq!(
                reloaded.get().unwrap().general.show_entries_of_sub_groups,
                enabled
            );
        }
    }
}

#[test]
fn quick_find_exclude_expired_legacy_and_explicit_values_survive_config_reload() {
    let dir = TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [r#"{}"#, r#"{"general":{}}"#] {
        std::fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert!(!store.get().unwrap().general.quick_find_exclude_expired);
        for enabled in [true, false] {
            let mut config = store.get().unwrap();
            config.general.quick_find_exclude_expired = enabled;
            store.set(config).unwrap();
            assert_eq!(
                ConfigStore::load(dir.path().to_owned())
                    .unwrap()
                    .get()
                    .unwrap()
                    .general
                    .quick_find_exclude_expired,
                enabled
            );
        }
    }
}

#[test]
fn auto_reload_defaults_off_and_both_values_survive_native_restart() {
    let dir = TempDir::new().unwrap();
    for old in [r#"{}"#, r#"{"general":{}}"#] {
        std::fs::create_dir_all(dir.path().join("conf")).unwrap();
        std::fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert!(!store.get().unwrap().general.auto_reload_changed_files);
        for enabled in [true, false] {
            let mut config = store.get().unwrap();
            config.general.auto_reload_changed_files = enabled;
            store.set(config).unwrap();
            assert_eq!(
                ConfigStore::load(dir.path().to_owned())
                    .unwrap()
                    .get()
                    .unwrap()
                    .general
                    .auto_reload_changed_files,
                enabled
            );
        }
    }
}

#[test]
fn local_backup_defaults_and_explicit_preferences_survive_native_reload() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [r#"{}"#, r#"{"localBackup":{}}"#] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        let config = store.get().unwrap();
        assert!(!config.local_backup.enabled);
        assert_eq!(config.local_backup.count, 3);
        let mut config = config;
        config.local_backup.enabled = true;
        config.local_backup.count = 2;
        config.local_backup.template = " {name}-copy-{timestamp}.{ext} ".into();
        store.set(config).unwrap();
        let loaded = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert!(loaded.local_backup.enabled);
        assert_eq!(loaded.local_backup.count, 2);
        assert_eq!(
            loaded.local_backup.template,
            "{name}-copy-{timestamp}.{ext}"
        );
        let mut disabled = loaded;
        disabled.local_backup.enabled = false;
        store.set(disabled).unwrap();
        let loaded = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert!(!loaded.local_backup.enabled);
        assert_eq!(loaded.local_backup.count, 2);
        assert_eq!(
            loaded.local_backup.template,
            "{name}-copy-{timestamp}.{ext}"
        );
        assert!(!dir.path().join(".seed.kdbx.secpivot-backups").exists());
    }
    for (count, expected) in [(-1, 1), (0, 1), (51, 50), (i32::MAX, 50)] {
        let mut config = AppConfig::default();
        config.local_backup.count = count;
        config.local_backup.template.clear();
        let config = normalize_config(config);
        assert_eq!(config.local_backup.count, expected);
        assert_eq!(config.local_backup.template, DEFAULT_BACKUP_TEMPLATE);
    }
}

#[test]
fn logging_defaults_off_and_survives_legacy_config_and_restart() {
    let dir = TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [r#"{}"#, r#"{"logging":{}}"#] {
        std::fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert!(!store.get().unwrap().logging.enabled);
        for enabled in [true, false] {
            let mut config = store.get().unwrap();
            config.logging.enabled = enabled;
            store.set(config).unwrap();
            let reloaded = ConfigStore::load(dir.path().to_owned())
                .unwrap()
                .get()
                .unwrap();
            assert_eq!(reloaded.logging.enabled, enabled);
            assert_eq!(
                serde_json::to_value(reloaded).unwrap()["logging"]["enabled"],
                enabled
            );
        }
        assert!(!dir.path().join("Logs").exists());
    }
}
#[test]
fn keyfile_search_flags_load_legacy_defaults_and_survive_native_reload() {
    let dir = TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    std::fs::write(dir.path().join("conf/config.json"), r#"{"integration":{}}"#).unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let mut config = store.get().unwrap();
    assert!(config.integration.search_key_files);
    assert!(!config.integration.search_key_files_on_removable_media);
    for (enabled, removable) in [(true, false), (true, true), (false, true), (false, false)] {
        config.integration.search_key_files = enabled;
        config.integration.search_key_files_on_removable_media = removable;
        store.set(config.clone()).unwrap();
        let reloaded = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(reloaded.integration.search_key_files, enabled);
        assert_eq!(
            reloaded.integration.search_key_files_on_removable_media,
            removable
        );
        let wire = serde_json::to_value(&reloaded).unwrap();
        assert_eq!(wire["integration"]["searchKeyFiles"], enabled);
        assert_eq!(
            wire["integration"]["searchKeyFilesOnRemovableMedia"],
            removable
        );
    }
}

#[test]
fn master_key_expiry_rules_load_legacy_defaults_and_survive_native_reload() {
    let dir = TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    std::fs::write(dir.path().join("conf/config.json"), r#"{"security":{}}"#).unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = store.get().unwrap();
    assert!(config.security.master_key_expiry_rec.is_empty());
    assert!(config.security.master_key_expiry_force.is_empty());
    for (rec, force) in [
        (" P30D ", "2026-01-01T00:00:00Z"),
        ("invalid", "-PT.5S"),
        ("", ""),
    ] {
        config.security.master_key_expiry_rec = rec.into();
        config.security.master_key_expiry_force = force.into();
        store.set(config.clone()).unwrap();
        let reloaded = ConfigStore::load(dir.path().to_path_buf())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(reloaded.security.master_key_expiry_rec, rec);
        assert_eq!(reloaded.security.master_key_expiry_force, force);
    }
}

#[test]
fn defaults_round_trip_and_persist() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let defaults = store.get().unwrap();
    assert_eq!(defaults.general.theme, "dark");
    assert_eq!(defaults.database.kdf, "Argon2id");
    assert_eq!(defaults.general.font_sizes.base, 14);
    assert_eq!(defaults.general.density.group_gap, 2);
    assert_eq!(defaults.general.density.entry_row_height, 30);
    assert_eq!(defaults.general.density.group_radius, 6);
    assert_eq!(
        defaults.general.toolbar_overflow_menu,
        cfg!(any(target_os = "android", target_os = "ios"))
    );

    let saved = store.set(defaults.clone()).unwrap();
    assert_eq!(saved.general.theme, "dark");

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert_eq!(again.general.theme, "dark");
    assert_eq!(again.general.theme_colors.accent, "#8bc34a");
    assert_eq!(again.general.density.group_gap, 2);
}

#[test]
fn old_config_without_density_loads_with_defaults() {
    let dir = TempDir::new().unwrap();
    let conf = dir.path().join("conf");
    fs::create_dir_all(&conf).unwrap();
    let text = r#"{
          "general": {
            "language": "zh-CN",
            "theme": "light",
            "themeColors": {},
            "customPresets": [],
            "compactMode": true,
            "showDescriptions": true,
            "fontSizes": { "base": 14, "secondary": 11, "cardTitle": 13, "cardPreview": 11 },
            "windowEffect": "off",
            "windowOpacity": 100,
            "rememberLastDatabase": true
          },
          "security": { "autoLockMinutes": 5, "clipboardClearSeconds": 20, "minimizeToTray": true, "clearOnLock": true, "lockAfterAction": false },
          "database": { "kdf": "Argon2id", "cipher": "Aes256", "compression": "Gzip", "generator": { "length": 20, "includeUpper": true, "includeLower": true, "includeDigits": true, "includeSymbols": true, "excludeSimilar": false, "excludeAmbiguous": false } }
        }"#;
    fs::write(conf.join("config.json"), text).unwrap();

    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let config = store.get().unwrap();
    assert_eq!(config.general.theme, "light");
    assert_eq!(config.general.density.group_gap, 2);
    assert_eq!(config.general.density.entry_row_height, 30);
    assert!(config.general.density.show_group_icon);
    assert_eq!(
        config.general.toolbar_overflow_menu,
        cfg!(any(target_os = "android", target_os = "ios"))
    );
}

#[test]
fn partial_objects_keep_true_defaults_instead_of_silently_clearing() {
    // A hand-edited config with partial objects must not flip true-default
    // bools to false on load: serde container `default` yields the field
    // type's default, so each true-default bool declares its own default fn.
    let config: crate::config::AppConfig = serde_json::from_value(serde_json::json!({
        "general": {
            "density": { "entryRowHeight": 30 },
            "toolbarItems": { "newEntry": true },
        },
        "database": { "generator": { "length": 20 } },
    }))
    .unwrap();
    assert!(config.general.density.show_group_icon);
    assert!(config.general.density.show_group_chevron);
    assert!(config.database.generator.include_upper);
    assert!(config.database.generator.include_lower);
    assert!(config.database.generator.include_digits);
    assert!(config.database.generator.include_symbols);
    assert!(config.security.minimize_to_tray);
    assert!(config.security.clear_on_lock);
    assert!(config.general.show_descriptions);
    assert!(config.general.remember_last_database);
    assert!(config.general.focus_search_on_type);
    let toolbar = config.general.toolbar_items.as_ref().unwrap();
    assert!(toolbar.save);
    assert!(toolbar.lock);
    assert!(toolbar.window_close);
    assert!(!toolbar.similar_passwords);
}

#[test]
fn builtin_url_override_flags_cover_27_unique_bits() {
    use super::settings::BUILT_IN_URL_OVERRIDES;
    assert_eq!(BUILT_IN_URL_OVERRIDES.len(), 27);
    let mut seen = std::collections::HashSet::new();
    let mut all = 0u64;
    for o in BUILT_IN_URL_OVERRIDES {
        assert!(o.flag.is_power_of_two(), "{}", o.flag);
        assert!(seen.insert(o.flag), "duplicate flag {}", o.flag);
        assert!(!o.scheme.is_empty() && !o.url_override.is_empty());
        all |= o.flag;
    }
    assert_eq!(all, 0x07ff_ffff);
}

#[test]
fn integration_url_overrides_survive_round_trip_and_normalize() {
    use super::settings::UrlSchemeOverride;

    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = store.get().unwrap();
    // KeePass defaults: global switch on, empty template, all built-ins off.
    assert!(config.integration.url_override_enabled);
    assert!(config.integration.url_override.is_empty());
    assert_eq!(config.integration.built_in_overrides_enabled, 0);
    assert!(config.integration.custom_overrides.is_empty());

    config.integration.built_in_overrides_enabled = 0x1 | 0x100;
    config.integration.custom_overrides = vec![
        UrlSchemeOverride {
            enabled: true,
            scheme: " SSH: ".into(),
            url_override: "cmd://my-ssh {BASE:RMVSCM}".into(),
        },
        UrlSchemeOverride {
            enabled: false,
            scheme: "rdp".into(),
            url_override: "cmd://mstsc.exe /v:{BASE:HOST}".into(),
        },
    ];
    let saved = store.set(config).unwrap();
    assert_eq!(saved.integration.built_in_overrides_enabled, 0x1 | 0x100);
    // Normalization trims and lowercases the scheme.
    assert_eq!(saved.integration.custom_overrides[0].scheme, "ssh");

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let config = reloaded.get().unwrap();
    assert_eq!(config.integration.built_in_overrides_enabled, 0x1 | 0x100);
    assert_eq!(config.integration.custom_overrides.len(), 2);
    assert_eq!(config.integration.custom_overrides[0].scheme, "ssh");
    assert!(!config.integration.custom_overrides[1].enabled);
    assert_eq!(
        config.integration.custom_overrides[1].url_override,
        "cmd://mstsc.exe /v:{BASE:HOST}"
    );
}

#[test]
fn global_url_template_survives_exact_save_reload_when_disabled() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = store.get().unwrap();
    let template = "  cmd://\"C:\\Program Files\\client.exe\"  \"{BASE}\"  \"{URL}\"  ";
    config.integration.url_override = template.into();
    config.integration.url_override_enabled = false;
    assert_eq!(
        store.set(config).unwrap().integration.url_override,
        template
    );
    let again = ConfigStore::load(dir.path().to_path_buf())
        .unwrap()
        .get()
        .unwrap();
    assert_eq!(again.integration.url_override, template);
    assert!(!again.integration.url_override_enabled);
}

#[test]
fn legacy_config_without_global_template_loads_existing_scheme_rules() {
    let dir = TempDir::new().unwrap();
    let conf = dir.path().join("conf");
    fs::create_dir_all(&conf).unwrap();
    fs::write(conf.join("config.json"), r#"{"integration":{"urlOverrideEnabled":false,"builtInOverridesEnabled":8,"customOverrides":[{"enabled":true,"scheme":"ssh","urlOverride":"cmd://client {BASE}"}]}}"#).unwrap();
    let config = ConfigStore::load(dir.path().to_path_buf())
        .unwrap()
        .get()
        .unwrap();
    assert!(config.integration.url_override.is_empty());
    assert!(!config.integration.url_override_enabled);
    assert_eq!(config.integration.built_in_overrides_enabled, 8);
    assert_eq!(config.integration.custom_overrides.len(), 1);
}

#[test]
fn unknown_builtin_flag_bits_are_dropped_on_normalize() {
    let config: crate::config::AppConfig = serde_json::from_value(serde_json::json!({
        "integration": {
            "builtInOverridesEnabled": 0xffff_ffff_u64,
            "customOverrides": [
                { "enabled": true, "scheme": "", "urlOverride": "cmd://x" },
                { "enabled": true, "scheme": "http", "urlOverride": "" },
                { "enabled": true, "scheme": "bad scheme", "urlOverride": "cmd://x" }
            ]
        }
    }))
    .unwrap();
    let normalized = super::settings::normalize_config(config);
    assert_eq!(
        normalized.integration.built_in_overrides_enabled,
        0x07ff_ffff
    );
    assert!(normalized.integration.custom_overrides.is_empty());
}

#[test]
fn icon_only_buttons_defaults_off_and_survives_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = store.get().unwrap();
    assert!(
        !config.general.icon_only_buttons,
        "defaults off on every platform"
    );

    config.general.icon_only_buttons = true;
    let saved = store.set(config).unwrap();
    assert!(saved.general.icon_only_buttons);

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(reloaded.get().unwrap().general.icon_only_buttons);
}

#[test]
fn mobile_columns_defaults_off_and_survives_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = store.get().unwrap();
    assert!(!config.general.mobile_columns, "defaults off");

    config.general.mobile_columns = true;
    let saved = store.set(config).unwrap();
    assert!(saved.general.mobile_columns);

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(reloaded.get().unwrap().general.mobile_columns);
}

#[test]
fn focus_search_on_type_defaults_on_and_survives_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = store.get().unwrap();
    assert!(config.general.focus_search_on_type, "defaults on");

    config.general.focus_search_on_type = false;
    let saved = store.set(config).unwrap();
    assert!(!saved.general.focus_search_on_type);

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(!reloaded.get().unwrap().general.focus_search_on_type);
}

#[test]
fn remote_profiles_survive_deserialize_write_reload() {
    // Same environment gate as the other credential-persisting tests.
    if let Err(e) =
        crate::platform::remote_secret::store("probe", "secpivot-test://config-store-probe")
    {
        eprintln!("credential store unavailable, skipping: {e}");
        return;
    }
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.remote_profiles.push(RemoteProfile {
        name: "Bitiful".into(),
        settings: RemoteSettings {
            kind: "s3".into(),
            endpoint: "http://127.0.0.1:9000".into(),
            region: "cn-east-1".into(),
            bucket: "my-vaults".into(),
            access_key: "AKIA-test".into(),
            secret_key: "s3cret".into(),
            prefix: "vaults/".into(),
            backup_count: 5,
            backup_template: "{name}.{timestamp}.{ext}.bak".into(),
        },
    });
    config.active_remote = "s3/Bitiful".into();
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"backupCount\": 5"));
    assert!(text.contains("\"remoteProfiles\""));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert_eq!(again.remote_profiles.len(), 3);
    assert_eq!(again.remote_profiles[2].name, "Bitiful");
    assert_eq!(
        again.remote_profiles[2].settings.endpoint,
        "http://127.0.0.1:9000"
    );
    assert_eq!(again.remote_profiles[2].settings.bucket, "my-vaults");
    assert_eq!(again.remote_profiles[2].settings.secret_key, "s3cret");
    assert_eq!(again.remote_profiles[2].settings.backup_count, 5);
    assert_eq!(again.active_remote, "s3/Bitiful");
}

#[test]
fn generator_custom_rules_survive_deserialize_write_reload() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.database.generator.custom_charset = Some("abcXYZ0123".into());
    config.database.generator.exclude_chars = Some("0".into());
    config.database.generator.required_chars = Some("X3".into());
    config.database.generator.pattern = Some("uuullddssaa".into());
    store.set(config.clone()).unwrap();

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert_eq!(
        again.database.generator.custom_charset.as_deref(),
        Some("abcXYZ0123")
    );
    assert_eq!(again.database.generator.exclude_chars.as_deref(), Some("0"));
    assert_eq!(
        again.database.generator.required_chars.as_deref(),
        Some("X3")
    );
    assert_eq!(
        again.database.generator.pattern.as_deref(),
        Some("uuullddssaa")
    );
}

#[test]
fn generator_profiles_survive_deserialize_write_reload_and_normalize() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    let pin = PasswordGeneratorSettings {
        name: Some("PIN".into()),
        length: 200,
        custom_charset: Some("0123456789".into()),
        ..Default::default()
    };
    config.database.generator_profiles.push(pin);
    config
        .database
        .generator_profiles
        .push(PasswordGeneratorSettings {
            name: Some("  PIN  ".into()),
            length: 4,
            include_symbols: false,
            custom_charset: Some("abcdef".into()),
            ..Default::default()
        });
    store.set(config.clone()).unwrap();

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert_eq!(again.database.generator_profiles.len(), 2);
    assert_eq!(
        again.database.generator_profiles[0].name.as_deref(),
        Some("PIN")
    );
    assert_eq!(
        again.database.generator_profiles[0]
            .custom_charset
            .as_deref(),
        Some("0123456789")
    );
    assert_eq!(again.database.generator_profiles[0].length, 128);
    assert_eq!(
        again.database.generator_profiles[1].name.as_deref(),
        Some("PIN 2")
    );
    assert!(!again.database.generator_profiles[1].include_symbols);
    assert_eq!(again.database.generator_profiles[1].length, 8);

    let blank = PasswordGeneratorSettings {
        name: Some("   ".into()),
        ..PasswordGeneratorSettings::default()
    };
    let normalized = normalize_config(AppConfig {
        database: DatabaseDefaults {
            generator_profiles: vec![blank],
            ..DatabaseDefaults::default()
        },
        ..AppConfig::default()
    });
    assert_eq!(
        normalized.database.generator_profiles[0].name.as_deref(),
        Some("配置 1")
    );
}

#[test]
fn saved_searches_survive_deserialize_write_reload_and_normalize_field() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.general.saved_searches.push(SavedSearch {
        name: "过期条目".into(),
        query: AdvancedSearchQuery {
            text: "github".into(),
            field: "bogus".into(),
            only_expired: true,
            ..Default::default()
        },
    });
    config.general.saved_searches.push(SavedSearch {
        name: "  过期条目  ".into(),
        query: AdvancedSearchQuery {
            text: "work".into(),
            ..Default::default()
        },
    });
    config.general.saved_searches.push(SavedSearch {
        name: String::new(),
        query: AdvancedSearchQuery {
            text: "blank".into(),
            ..Default::default()
        },
    });
    store.set(config.clone()).unwrap();

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert_eq!(again.general.saved_searches.len(), 3);
    assert_eq!(again.general.saved_searches[0].name, "过期条目");
    assert_eq!(again.general.saved_searches[0].query.field, "all");
    assert_eq!(again.general.saved_searches[0].query.text, "github");
    assert!(again.general.saved_searches[0].query.only_expired);
    assert_eq!(again.general.saved_searches[1].name, "过期条目 2");
    assert_eq!(again.general.saved_searches[2].name, "未命名搜索");
}

#[test]
fn remote_profiles_serialize_one_transport_shape_each() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.remote_profiles[0].settings.bucket = "vaults".into();
    config.remote_profiles[1].settings.endpoint = "https://dav.example.com".into();
    store.set(config).unwrap();

    let text = fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let profiles = json["remoteProfiles"].as_array().unwrap();
    let s3 = profiles
        .iter()
        .find(|profile| profile["settings"]["kind"] == "s3")
        .unwrap();
    let webdav = profiles
        .iter()
        .find(|profile| profile["settings"]["kind"] == "webdav")
        .unwrap();
    assert!(s3["settings"].get("region").is_some());
    assert!(s3["settings"].get("bucket").is_some());
    assert!(webdav["settings"].get("region").is_none());
    assert!(webdav["settings"].get("bucket").is_none());
    assert_eq!(json["activeRemote"], "s3/config_1");
}

#[cfg(target_os = "windows")]
#[test]
fn remote_secrets_never_persist_in_plaintext() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.remote_profiles[0].settings.access_key = "AKIA-secret-access".into();
    config.remote_profiles[0].settings.secret_key = "plaintext-s3cret".into();
    store.set(config).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(!text.contains("AKIA-secret-access"));
    assert!(!text.contains("plaintext-s3cret"));
    assert!(text.contains("\"kind\": \"s3\""));
    assert!(text.contains("\"accessKey\": \"dpapi1:"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert_eq!(
        again.remote_profiles[0].settings.access_key,
        "AKIA-secret-access"
    );
    assert_eq!(
        again.remote_profiles[0].settings.secret_key,
        "plaintext-s3cret"
    );
}

#[test]
fn masked_snapshot_never_carries_secrets_but_reports_presence() {
    // Same environment gate as the store/replace test above: headless CI on
    // keyring targets has no OS key store.
    if let Err(e) =
        crate::platform::remote_secret::store("probe", "secpivot-test://config-store-probe")
    {
        eprintln!("credential store unavailable, skipping: {e}");
        return;
    }
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.remote_profiles[0].settings.access_key = "AKIA-secret-access".into();
    config.remote_profiles[0].settings.secret_key = "plaintext-s3cret".into();
    store.set(config).unwrap();

    // What the renderer receives over IPC: no secret material anywhere.
    let masked = store.get_masked().unwrap();
    let wire = serde_json::to_string(&masked).unwrap();
    assert!(!wire.contains("AKIA-secret-access"));
    assert!(!wire.contains("plaintext-s3cret"));
    // ...but presence is queryable without revealing values.
    assert_eq!(store.secret_presence("s3/config_1").unwrap(), (true, true));
    assert_eq!(
        store.secret_presence("webdav/config_1").unwrap(),
        (false, false)
    );
    assert!(store.secret_presence("s3/missing").is_err());
    // The backend itself still resolves full credentials by profile path.
    let resolved = store.remote_settings("s3/config_1").unwrap();
    assert_eq!(resolved.secret_key, "plaintext-s3cret");
}

#[test]
fn empty_credentials_keep_stored_secrets_while_new_ones_replace() {
    // Windows persists through DPAPI (works headless); the keyring path on
    // other desktop targets needs an OS key store, which headless CI lacks —
    // skip instead of failing on the environment.
    if let Err(e) =
        crate::platform::remote_secret::store("probe", "secpivot-test://config-store-probe")
    {
        eprintln!("credential store unavailable, skipping: {e}");
        return;
    }
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.remote_profiles[0].settings.access_key = "AKIA-secret-access".into();
    config.remote_profiles[0].settings.secret_key = "plaintext-s3cret".into();
    store.set(config).unwrap();

    // Placeholder-keep: an edit round-trip from the masked snapshot (empty
    // secrets) must not wipe the stored credentials...
    let masked = store.get_masked().unwrap();
    let echoed = store.set(masked).unwrap();
    let wire = serde_json::to_string(&echoed).unwrap();
    assert!(
        !wire.contains("plaintext-s3cret"),
        "set echo must stay masked"
    );
    assert_eq!(
        store.remote_settings("s3/config_1").unwrap().secret_key,
        "plaintext-s3cret"
    );
    // ...while explicitly typed values replace them.
    let mut rotated = store.get_masked().unwrap();
    rotated.remote_profiles[0].settings.secret_key = "rotated-s3cret".into();
    store.set(rotated).unwrap();
    assert_eq!(
        store.remote_settings("s3/config_1").unwrap().secret_key,
        "rotated-s3cret"
    );
    assert_eq!(store.secret_presence("s3/config_1").unwrap(), (true, true));
}

#[test]
fn remote_defaults_and_normalization_rules() {
    let mut config = AppConfig::default();
    assert_eq!(config.remote_profiles.len(), 2);
    assert_eq!(config.remote_profiles[0].path(), "s3/config_1");
    assert_eq!(config.remote_profiles[1].path(), "webdav/config_1");
    assert_eq!(
        config.remote_profiles[0].settings.endpoint,
        "https://s3.amazonaws.com"
    );
    assert_eq!(config.remote_profiles[0].settings.backup_count, 3);
    assert_eq!(config.remote_profiles[0].settings.kind, "s3");

    config.remote_profiles[0].settings.endpoint = "  https://s3.example.com  ".into();
    config.remote_profiles[0].settings.backup_count = 99;
    config.active_remote = "s3/missing".into();
    let normalized = normalize_config(config);
    assert_eq!(
        normalized.remote_profiles[0].settings.endpoint,
        "https://s3.example.com"
    );
    assert_eq!(normalized.remote_profiles[0].settings.backup_count, 3);
    assert_eq!(normalized.active_remote, "s3/config_1");
}

#[test]
fn remote_password_content_survives_normalization() {
    for kind in ["s3", "webdav"] {
        for sample in [
            "",
            "fixture",
            " fixture",
            "fixture ",
            " fixture ",
            "   ",
            "\u{a0}fixture\u{a0}",
        ] {
            let mut config = AppConfig::default();
            let profile = config
                .remote_profiles
                .iter_mut()
                .find(|p| p.settings.kind == kind)
                .unwrap();
            profile.settings.secret_key = sample.into();
            profile.settings.endpoint = "  https://synthetic.invalid  ".into();
            let normalized = normalize_config(config);
            let settings = &normalized
                .remote_profiles
                .iter()
                .find(|p| p.settings.kind == kind)
                .unwrap()
                .settings;
            assert!(settings.secret_key == sample, "secret content changed");
            assert_eq!(settings.endpoint, "https://synthetic.invalid");
        }
    }
}

#[test]
fn remote_password_content_survives_protected_reload_and_blank_keep() {
    // Same headless keyring gate as the other credential-persisting tests.
    if let Err(e) =
        crate::platform::remote_secret::store("probe", "secpivot-test://config-store-probe")
    {
        eprintln!("credential store unavailable, skipping: {e}");
        return;
    }
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    for kind in ["s3", "webdav"] {
        let path = format!("{kind}/config_1");
        for sample in [
            " fixture",
            "fixture ",
            " fixture ",
            "   ",
            "\u{a0}fixture\u{a0}",
        ] {
            let mut config = store.get_masked().unwrap();
            let profile = config
                .remote_profiles
                .iter_mut()
                .find(|p| p.settings.kind == kind)
                .unwrap();
            profile.settings.access_key = "synthetic-user".into();
            profile.settings.secret_key = sample.into();
            let masked = store.set(config).unwrap();
            assert!(masked
                .remote_profiles
                .iter()
                .all(|p| p.settings.secret_key.is_empty()));
            assert!(store.remote_settings(&path).unwrap().secret_key == sample);
            assert_eq!(store.secret_presence(&path).unwrap(), (true, true));
            // Blank input means keep the exact stored value, including an
            // entirely whitespace replacement, rather than the previous key.
            store.set(masked).unwrap();
            let reopened = ConfigStore::load(dir.path().to_path_buf()).unwrap();
            assert!(reopened.remote_settings(&path).unwrap().secret_key == sample);
            #[cfg(target_os = "windows")]
            {
                let persisted: serde_json::Value =
                    serde_json::from_str(&fs::read_to_string(store.config_path()).unwrap())
                        .unwrap();
                let profile = persisted["remoteProfiles"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["settings"]["kind"] == kind)
                    .unwrap();
                assert!(profile["settings"]["secretKey"]
                    .as_str()
                    .unwrap()
                    .starts_with("dpapi1:"));
            }
        }
    }
}

#[test]
fn remote_profile_names_are_unique_and_suffixed_on_normalize() {
    let mut config = AppConfig::default();
    config.remote_profiles.push(RemoteProfile {
        name: "Bitiful".into(),
        settings: RemoteSettings::default(),
    });
    config.remote_profiles.push(RemoteProfile {
        name: " config 1 ".into(),
        settings: RemoteSettings::default(),
    });
    config.remote_profiles.push(RemoteProfile {
        name: "Bitiful".into(),
        settings: RemoteSettings::default(),
    });
    config.remote_profiles.push(RemoteProfile {
        name: " config 1 ".into(),
        settings: RemoteSettings::webdav_default(),
    });
    let normalized = normalize_config(config);
    let paths: Vec<String> = normalized
        .remote_profiles
        .iter()
        .map(RemoteProfile::path)
        .collect();
    assert_eq!(
        paths,
        vec![
            "s3/config_1",
            "webdav/config_1",
            "s3/Bitiful",
            "s3/config_1_2",
            "s3/Bitiful_2",
            "webdav/config_1_2",
        ]
    );
}

#[test]
fn remote_kind_normalizes_to_s3_or_webdav() {
    let mut config = AppConfig::default();
    config.remote_profiles[0].settings.kind = "  WebDAV ".into();
    let normalized = normalize_config(config);
    assert_eq!(normalized.remote_profiles[0].settings.kind, "webdav");
    assert!(normalized.remote_profiles[0].settings.region.is_empty());
    assert!(normalized.remote_profiles[0].settings.bucket.is_empty());

    let mut config = AppConfig::default();
    config.remote_profiles[0].settings.kind = "ftp".into();
    assert_eq!(
        normalize_config(config).remote_profiles[0].settings.kind,
        "s3"
    );

    let mut config = AppConfig::default();
    config.remote_profiles[0].settings.kind = "".into();
    assert_eq!(
        normalize_config(config).remote_profiles[0].settings.kind,
        "s3"
    );
}

#[test]
fn file_extension_and_backup_template_normalize() {
    let mut config = AppConfig::default();
    assert_eq!(config.database.file_extension, "kdbx");
    assert_eq!(
        config.remote_profiles[0].settings.backup_template,
        "{name}.{timestamp}.{ext}.bak"
    );

    config.database.file_extension = "  .kdb!x  ".into();
    config.remote_profiles[0].settings.backup_template = "   ".into();
    let normalized = normalize_config(config);
    assert_eq!(normalized.database.file_extension, "kdbx");

    let mut config = AppConfig::default();
    config.database.file_extension = "txt".into();
    config.remote_profiles[0].settings.backup_template = "  {name}-{timestamp}.{ext}.old  ".into();
    let normalized = normalize_config(config);
    assert_eq!(normalized.database.file_extension, "txt");
    assert_eq!(
        normalized.remote_profiles[0].settings.backup_template,
        "{name}-{timestamp}.{ext}.old"
    );
    assert_eq!(normalize_file_extension(""), "kdbx");
    assert_eq!(normalize_file_extension("..."), "kdbx");
    assert_eq!(normalize_file_extension("KDBX"), "KDBX");
}

#[test]
fn remote_settings_resolves_canonical_profile_path() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.remote_profiles.push(RemoteProfile {
        name: "Bitiful".into(),
        settings: RemoteSettings {
            endpoint: "http://127.0.0.1:9000".into(),
            ..RemoteSettings::default()
        },
    });
    config.active_remote = "s3/Bitiful".into();
    store.set(config).unwrap();

    let first = store.remote_settings("s3/config_1").unwrap();
    assert_eq!(first.endpoint, "https://s3.amazonaws.com");
    let second = store.remote_settings("s3/Bitiful").unwrap();
    assert_eq!(second.endpoint, "http://127.0.0.1:9000");

    let (path, settings) = store.remote_profile("s3/Bitiful").unwrap();
    assert_eq!(path, "s3/Bitiful");
    assert_eq!(settings.endpoint, "http://127.0.0.1:9000");
    assert!(store.remote_profile("s3/missing").is_err());
}

#[test]
fn empty_config_object_loads_with_defaults() {
    let dir = TempDir::new().unwrap();
    let conf = dir.path().join("conf");
    fs::create_dir_all(&conf).unwrap();
    fs::write(conf.join("config.json"), "{}").unwrap();

    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let config = store.get().unwrap();
    assert_eq!(config.general.theme, "dark");
    assert_eq!(config.general.density.group_gap, 2);
    assert_eq!(config.security.clipboard_clear_seconds, 20);
    assert_eq!(config.database.generator.length, 20);
    assert!(!config.security.lock_on_focus_loss);
    assert!(!config.security.remember_password);
}

#[test]
fn expired_on_open_defaults_on_and_soon_days_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    {
        let cfg = store.get().unwrap();
        // KeePass defaults: the reminder is on with a 7-day soon window.
        assert!(cfg.security.show_expired_on_open);
        assert_eq!(cfg.security.expiry_soon_days, 7);
    }

    let mut config = AppConfig::default();
    config.security.show_expired_on_open = false;
    config.security.expiry_soon_days = 30;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"showExpiredOnOpen\": false"));
    assert!(text.contains("\"expirySoonDays\": 30"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let cfg = reloaded.get().unwrap();
    assert!(!cfg.security.show_expired_on_open);
    assert_eq!(cfg.security.expiry_soon_days, 30);

    // Out-of-range soon-days clamp to 0..=365 (boundary semantics).
    let mut huge = AppConfig::default();
    huge.security.expiry_soon_days = 9_999;
    let normalized = super::normalize_config(huge);
    assert_eq!(normalized.security.expiry_soon_days, 365);
}

#[test]
fn show_window_hotkey_defaults_empty_and_survives_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert_eq!(store.get().unwrap().keyboard.show_window_global, "");

    let mut config = AppConfig::default();
    config.keyboard.show_window_global = "Ctrl+Alt+K".into();
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"showWindowGlobal\": \"Ctrl+Alt+K\""));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert_eq!(
        reloaded.get().unwrap().keyboard.show_window_global,
        "Ctrl+Alt+K"
    );
}

#[test]
fn autotype_dispatch_hotkeys_load_old_partial_configs_and_persist_binding_removal() {
    for keyboard in [
        serde_json::json!({}),
        serde_json::json!({"autoTypePasswordGlobal": "Ctrl+Alt+Shift+A"}),
        serde_json::json!({"autoTypeSelectedGlobal": "Ctrl+Alt+S"}),
    ] {
        let dir = TempDir::new().unwrap();
        std::fs::create_dir_all(dir.path().join("conf")).unwrap();
        std::fs::write(
            dir.path().join("conf/config.json"),
            serde_json::to_vec(&serde_json::json!({"keyboard": keyboard})).unwrap(),
        )
        .unwrap();
        let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
        let config = store.get().unwrap();
        assert_eq!(
            config.keyboard.auto_type_password_global,
            keyboard["autoTypePasswordGlobal"]
                .as_str()
                .unwrap_or_default()
        );
        assert_eq!(
            config.keyboard.auto_type_selected_global,
            keyboard["autoTypeSelectedGlobal"]
                .as_str()
                .unwrap_or_default()
        );
        for (password, selected) in [("Ctrl+Alt+Shift+A", "Ctrl+Alt+S"), ("", "")] {
            let mut config = store.get().unwrap();
            config.keyboard.auto_type_password_global = password.into();
            config.keyboard.auto_type_selected_global = selected.into();
            store.set(config).unwrap();
            let reloaded = ConfigStore::load(dir.path().to_path_buf())
                .unwrap()
                .get()
                .unwrap();
            assert_eq!(reloaded.keyboard.auto_type_password_global, password);
            assert_eq!(reloaded.keyboard.auto_type_selected_global, selected);
            let wire: serde_json::Value = serde_json::from_slice(
                &std::fs::read(dir.path().join("conf/config.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(wire["keyboard"]["autoTypePasswordGlobal"], password);
            assert_eq!(wire["keyboard"]["autoTypeSelectedGlobal"], selected);
        }
    }
}

#[test]
fn url_copy_and_minimize_after_locking_defaults_survive_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    {
        let cfg = store.get().unwrap();
        assert!(!cfg.general.copy_urls_instead_of_opening);
        // KeePass default: minimize after locking is on.
        assert!(cfg.security.minimize_after_locking);
    }

    let mut config = AppConfig::default();
    config.general.copy_urls_instead_of_opening = true;
    config.security.minimize_after_locking = false;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"copyUrlsInsteadOfOpening\": true"));
    assert!(text.contains("\"minimizeAfterLocking\": false"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let cfg = reloaded.get().unwrap();
    assert!(cfg.general.copy_urls_instead_of_opening);
    assert!(!cfg.security.minimize_after_locking);
}

#[test]
fn keypass_display_prefs_default_off_and_survive_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    {
        let cfg = store.get().unwrap();
        assert!(!cfg.general.alternating_row_colors);
        assert!(!cfg.general.group_tree_lines);
        assert!(!cfg.general.show_full_path_in_title);
    }

    let mut config = AppConfig::default();
    config.general.alternating_row_colors = true;
    config.general.group_tree_lines = true;
    config.general.show_full_path_in_title = true;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"alternatingRowColors\": true"));
    assert!(text.contains("\"groupTreeLines\": true"));
    assert!(text.contains("\"showFullPathInTitle\": true"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let cfg = reloaded.get().unwrap();
    assert!(cfg.general.alternating_row_colors);
    assert!(cfg.general.group_tree_lines);
    assert!(cfg.general.show_full_path_in_title);
}

#[test]
fn lock_on_minimize_to_tray_defaults_off_and_survives_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(!store.get().unwrap().security.lock_on_minimize_to_tray);

    let mut config = AppConfig::default();
    config.security.lock_on_minimize_to_tray = true;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"lockOnMinimizeToTray\": true"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(reloaded.get().unwrap().security.lock_on_minimize_to_tray);
}

#[test]
fn auto_save_after_edit_defaults_off_and_survives_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(!store.get().unwrap().security.auto_save_after_edit);

    let mut config = AppConfig::default();
    config.security.auto_save_after_edit = true;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"autoSaveAfterEdit\": true"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(reloaded.get().unwrap().security.auto_save_after_edit);
}

#[test]
fn auto_save_on_close_loads_legacy_default_and_persists_both_values() {
    let dir = TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    std::fs::write(dir.path().join("conf/config.json"), r#"{"security":{}}"#).unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(!store.get().unwrap().security.auto_save_on_close);
    for enabled in [true, false] {
        let mut config = store.get().unwrap();
        config.security.auto_save_on_close = enabled;
        store.set(config).unwrap();
        let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
        assert_eq!(reloaded.get().unwrap().security.auto_save_on_close, enabled);
        let wire: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(dir.path().join("conf/config.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(wire["security"]["autoSaveOnClose"], enabled);
    }
    assert!(
        serde_json::from_str::<AppConfig>(r#"{"security":{"autoSaveOnClose":"false"}}"#).is_err()
    );
}

#[test]
fn repeat_password_only_when_hidden_loads_legacy_defaults_and_persists_both_values() {
    let dir = TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    std::fs::write(dir.path().join("conf/config.json"), r#"{"security":{}}"#).unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(
        store
            .get()
            .unwrap()
            .security
            .repeat_password_only_when_hidden
    );
    for enabled in [false, true] {
        let mut config = store.get().unwrap();
        config.security.repeat_password_only_when_hidden = enabled;
        store.set(config).unwrap();
        let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
        assert_eq!(
            reloaded
                .get()
                .unwrap()
                .security
                .repeat_password_only_when_hidden,
            enabled
        );
        let wire: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(dir.path().join("conf/config.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(wire["security"]["repeatPasswordOnlyWhenHidden"], enabled);
    }
    assert!(serde_json::from_str::<AppConfig>(
        r#"{"security":{"repeatPasswordOnlyWhenHidden":"false"}}"#,
    )
    .is_err());
}

#[test]
fn key_transform_weak_warning_loads_legacy_default_and_persists_both_values() {
    let dir = TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    std::fs::write(dir.path().join("conf/config.json"), r#"{"security":{}}"#).unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(store.get().unwrap().security.key_transform_weak_warning);
    for enabled in [false, true] {
        let mut config = store.get().unwrap();
        config.security.key_transform_weak_warning = enabled;
        store.set(config).unwrap();
        let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
        assert_eq!(
            reloaded.get().unwrap().security.key_transform_weak_warning,
            enabled
        );
        let wire: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(dir.path().join("conf/config.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(wire["security"]["keyTransformWeakWarning"], enabled);
    }
    assert!(serde_json::from_str::<AppConfig>(
        r#"{"security":{"keyTransformWeakWarning":"false"}}"#
    )
    .is_err());
}

#[test]
fn master_key_tries_loads_legacy_default_and_persists_positive_int32_values() {
    let dir = TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    std::fs::write(dir.path().join("conf/config.json"), r#"{"security":{}}"#).unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert_eq!(store.get().unwrap().security.master_key_tries, 3);
    for (value, expected) in [
        (-10, 1),
        (0, 1),
        (1, 1),
        (3, 3),
        (7, 7),
        (i32::MAX, i32::MAX),
    ] {
        let mut config = store.get().unwrap();
        config.security.master_key_tries = value;
        store.set(config).unwrap();
        let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
        assert_eq!(reloaded.get().unwrap().security.master_key_tries, expected);
        let wire: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(dir.path().join("conf/config.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(wire["security"]["masterKeyTries"], expected);
    }
    for invalid in [
        r#"{"security":{"masterKeyTries":"3"}}"#,
        r#"{"security":{"masterKeyTries":2.5}}"#,
    ] {
        assert!(serde_json::from_str::<AppConfig>(invalid).is_err());
    }
}

#[test]
fn always_on_top_defaults_off_and_survives_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(!store.get().unwrap().general.always_on_top);

    let mut config = AppConfig::default();
    config.general.always_on_top = true;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"alwaysOnTop\": true"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(reloaded.get().unwrap().general.always_on_top);
}

#[test]
fn default_expire_days_defaults_zero_survives_round_trip_and_clamps() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert_eq!(store.get().unwrap().security.default_expire_days, 0);

    let mut config = AppConfig::default();
    config.security.default_expire_days = 30;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"defaultExpireDays\": 30"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert_eq!(reloaded.get().unwrap().security.default_expire_days, 30);

    // Out-of-range values clamp to the nearest boundary (mirrors the
    // frontend's clampInt), not silently revert to the fallback.
    let mut invalid = AppConfig::default();
    invalid.security.default_expire_days = -5;
    let normalized = super::normalize_config(invalid);
    assert_eq!(normalized.security.default_expire_days, 0);
    let mut huge = AppConfig::default();
    huge.security.default_expire_days = 99_999;
    let normalized = super::normalize_config(huge);
    assert_eq!(normalized.security.default_expire_days, 3650);
}

#[test]
fn remember_password_survives_deserialize_write_reload() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.security.remember_password = true;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"rememberPassword\": true"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert!(again.security.remember_password);
}

#[test]
fn lock_on_focus_loss_survives_deserialize_write_reload() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.security.lock_on_focus_loss = true;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"lockOnFocusLoss\": true"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert!(again.security.lock_on_focus_loss);
}

#[test]
fn entry_columns_roundtrip_keeps_ids_and_clamps_widths() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.general.entry_columns = vec![
        col("title", true, 0),
        col("username", true, 120),
        col("custom:手机号", true, 999),
        col("notes", true, 10),
    ];
    store.set(config.clone()).unwrap();
    let normalized = store.get().unwrap();
    let by_id: std::collections::HashMap<&str, &EntryColumnState> = normalized
        .general
        .entry_columns
        .iter()
        .map(|c| (c.id.as_str(), c))
        .collect();
    // title keeps its 0 flex sentinel
    assert_eq!(by_id["title"].width, 0);
    assert!(by_id["title"].visible);
    // normal widths pass through
    assert_eq!(by_id["username"].width, 120);
    // custom-field ids survive the round-trip
    assert_eq!(by_id["custom:手机号"].width, 400);
    // out-of-range widths clamp
    assert_eq!(by_id["notes"].width, 30);
    assert_eq!(normalized.general.entry_columns.len(), 4);
}

#[test]
fn empty_config_object_gets_default_entry_columns() {
    let dir = TempDir::new().unwrap();
    let conf = dir.path().join("conf");
    fs::create_dir_all(&conf).unwrap();
    fs::write(conf.join("config.json"), "{}").unwrap();

    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let config = store.get().unwrap();
    assert_eq!(
        config.general.entry_columns.len(),
        default_entry_columns().len()
    );
    assert_eq!(config.general.entry_columns[0].id, "title");
    assert_eq!(config.general.entry_columns[0].width, 0);
}

#[test]
fn screen_capture_guard_defaults_off_and_survives_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(!store.get().unwrap().security.screen_capture_guard);

    let mut config = AppConfig::default();
    config.security.screen_capture_guard = true;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"screenCaptureGuard\": true"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(reloaded.get().unwrap().security.screen_capture_guard);
}

#[test]
fn recent_files_survive_deserialize_write_reload() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.general.recent_files = vec!["C:/vault-a.kdbx".into(), "C:/vault-b.kdbx".into()];
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"recentFiles\""));
    assert!(text.contains("C:/vault-a.kdbx"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert_eq!(
        again.general.recent_files,
        vec!["C:/vault-a.kdbx".to_owned(), "C:/vault-b.kdbx".to_owned()]
    );
}

#[test]
fn recent_files_normalize_trims_dedups_and_caps() {
    let mut config = AppConfig::default();
    config.general.recent_files = vec![
        "  dup.kdbx ".into(),
        "dup.kdbx".into(),
        "".into(),
        "  ".into(),
        "keep.kdbx".into(),
    ];
    (0..RECENT_FILES_MAX).for_each(|i| config.general.recent_files.push(format!("f{i}.kdbx")));

    let normalized = normalize_config(config);
    // Dedup keeps the newest copy, blanks drop, and the list caps at
    // RECENT_FILES_MAX with the oldest overflow entries pruned first.
    let mut expected = vec!["dup.kdbx".to_owned(), "keep.kdbx".to_owned()];
    expected.extend((0..RECENT_FILES_MAX - 2).map(|i| format!("f{i}.kdbx")));
    assert_eq!(normalized.general.recent_files, expected);
    assert!(normalized.general.recent_files.len() <= RECENT_FILES_MAX);
}

#[test]
fn recent_file_names_round_trip_and_prune() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.general.recent_files = vec![
        "content://com.android.providers.downloads.documents/document/1".into(),
        "C:/vault.kdbx".into(),
    ];
    config.general.recent_file_names.insert(
        "content://com.android.providers.downloads.documents/document/1".into(),
        "  personal.kdbx  ".into(),
    );
    config
        .general
        .recent_file_names
        .insert("C:/vault.kdbx".into(), "   ".into());
    config
        .general
        .recent_file_names
        .insert("orphan.kdbx".into(), "Orphan".into());
    store.set(config).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"recentFileNames\""));
    assert!(text.contains("personal.kdbx"));

    let again = ConfigStore::load(dir.path().to_path_buf())
        .unwrap()
        .get()
        .unwrap();
    assert_eq!(again.general.recent_file_names.len(), 1);
    assert_eq!(
        again.general.recent_file_names
            ["content://com.android.providers.downloads.documents/document/1"],
        "personal.kdbx"
    );
}

#[test]
fn window_and_panel_sizes_survive_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.general.window_width = 1024;
    config.general.window_height = 768;
    config.general.panel_widths.group = 220;
    config.general.panel_widths.detail = 360;
    config.general.panel_widths.url_col = 260;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"panelWidths\""));
    assert!(text.contains("\"urlCol\": 260"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert_eq!(again.general.window_width, 1024);
    assert_eq!(again.general.window_height, 768);
    assert_eq!(again.general.panel_widths.group, 220);
    assert_eq!(again.general.panel_widths.detail, 360);
    assert_eq!(again.general.panel_widths.url_col, 260);
}

#[test]
fn window_and_panel_sizes_are_clamped() {
    let mut config = AppConfig::default();
    config.general.window_width = 300;
    config.general.window_height = 99_999;
    config.general.panel_widths.group = 100;
    config.general.panel_widths.detail = 999;
    config.general.panel_widths.url_col = 1;

    let normalized = normalize_config(config);
    assert_eq!(normalized.general.window_width, 1100);
    assert_eq!(normalized.general.window_height, 720);
    assert_eq!(normalized.general.panel_widths.group, 200);
    assert_eq!(normalized.general.panel_widths.detail, 300);
    assert_eq!(normalized.general.panel_widths.url_col, 200);
}

#[test]
fn density_survives_deserialize_write_reload() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.general.density.entry_row_height = 40;
    config.general.density.group_gap = 8;
    config.general.density.group_padding_y = 6;
    config.general.density.group_indent = 20;
    config.general.density.group_radius = 4;
    config.general.density.show_group_icon = false;
    config.general.density.show_group_chevron = false;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"density\""));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert_eq!(again.general.density.entry_row_height, 40);
    assert_eq!(again.general.density.group_gap, 8);
    assert_eq!(again.general.density.group_indent, 20);
    assert!(!again.general.density.show_group_chevron);
}

#[test]
fn link_color_survives_deserialize_write_reload_and_old_configs_default() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.general.theme_colors.link_color = "#66bde1".into();
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"linkColor\": \"#66bde1\""));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert_eq!(again.general.theme_colors.link_color, "#66bde1");

    let conf = dir.path().join("conf");
    std::fs::write(
        conf.join("config.json"),
        r##"{"general":{"theme":"light","themeColors":{"accent":"#00aa00"}}}"##,
    )
    .unwrap();
    let old = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let loaded = old.get().unwrap();
    assert_eq!(loaded.general.theme_colors.accent, "#00aa00");
    assert_eq!(loaded.general.theme_colors.link_color, "#1e90ff");
}

#[test]
fn liquid_themes_survive_normalization_write_and_reload_without_changing_custom_colors() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.general.theme_colors.accent = "#abcd12".into();
    for theme in ["liquid-dark", "light", "liquid-light", "dark", "custom"] {
        config.general.theme = theme.into();
        let saved = store.set(config.clone()).unwrap();
        assert_eq!(saved.general.theme, theme);
        let reloaded = ConfigStore::load(dir.path().to_path_buf())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(reloaded.general.theme, theme);
        assert_eq!(reloaded.general.theme_colors.accent, "#abcd12");
    }
    config.general.theme = "liquid".into();
    assert_eq!(store.set(config).unwrap().general.theme, "dark");
}

#[test]
fn toolbar_overflow_menu_uses_platform_default_and_survives_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let platform_default = cfg!(any(target_os = "android", target_os = "ios"));
    assert_eq!(
        store.get().unwrap().general.toolbar_overflow_menu,
        platform_default
    );

    let mut config = AppConfig::default();
    config.general.toolbar_overflow_menu = !platform_default;
    store.set(config).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"toolbarOverflowMenu\""));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert_eq!(
        reloaded.get().unwrap().general.toolbar_overflow_menu,
        !platform_default
    );
}

#[test]
fn keyboard_auto_type_global_round_trips_and_defaults_empty() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert_eq!(store.get().unwrap().keyboard.auto_type_global, "");
    assert_eq!(store.get().unwrap().keyboard.tcato_summon_global, "");

    let mut config = AppConfig::default();
    config.keyboard.auto_type_global = "Ctrl+Shift+A".into();
    config.keyboard.tcato_summon_global = "Ctrl+Shift+T".into();
    config
        .keyboard
        .shortcuts
        .insert("save".into(), "Ctrl+S".into());
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"autoTypeGlobal\": \"Ctrl+Shift+A\""));
    assert!(text.contains("\"tcatoSummonGlobal\": \"Ctrl+Shift+T\""));
    assert!(text.contains("\"save\": \"Ctrl+S\""));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let again = reloaded.get().unwrap();
    assert_eq!(again.keyboard.auto_type_global, "Ctrl+Shift+A");
    assert_eq!(again.keyboard.tcato_summon_global, "Ctrl+Shift+T");
    assert_eq!(
        again.keyboard.shortcuts.get("save"),
        Some(&"Ctrl+S".to_string())
    );
}

#[test]
fn old_config_without_hotkey_field_loads_with_defaults() {
    let dir = TempDir::new().unwrap();
    let conf = dir.path().join("conf");
    std::fs::create_dir_all(&conf).unwrap();
    std::fs::write(conf.join("config.json"), r#"{"general":{"theme":"light"}}"#).unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert_eq!(store.get().unwrap().keyboard.auto_type_global, "");
}

#[test]
fn legacy_global_auto_type_shortcut_migrates_into_keyboard_section() {
    let dir = TempDir::new().unwrap();
    let conf = dir.path().join("conf");
    std::fs::create_dir_all(&conf).unwrap();
    std::fs::write(
        conf.join("config.json"),
        r#"{"general":{"globalAutoTypeShortcut":"Ctrl+Shift+A"}}"#,
    )
    .unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let loaded = store.get().unwrap();
    assert_eq!(loaded.keyboard.auto_type_global, "Ctrl+Shift+A");
    assert_eq!(loaded.general.global_auto_type_shortcut, "");

    // A re-save writes it under `keyboard`, never the legacy field.
    store.set(loaded).unwrap();
    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"keyboard\""));
    assert!(text.contains("\"autoTypeGlobal\": \"Ctrl+Shift+A\""));
    assert!(!text.contains("globalAutoTypeShortcut"));
}

#[test]
fn normalization_clamps_and_fixes_enums() {
    let mut config = AppConfig::default();
    config.general.theme = "neon".into();
    config.general.window_effect = "glass".into();
    config.general.window_opacity = 500;
    config.security.auto_lock_minutes = 9999;
    config.database.kdf = "scrypt".into();
    config.database.cipher = "des".into();
    config.database.compression = "zip".into();
    config.database.generator.length = 3;
    config.general.font_sizes.base = 5;
    config.general.theme_colors.accent = "not-a-color".into();
    config.general.density.group_gap = 99;
    config.general.density.group_indent = 0;
    config.general.density.entry_row_height = 5;

    let normalized = normalize_config(config);
    assert_eq!(normalized.general.theme, "dark");
    assert_eq!(normalized.general.window_effect, "off");
    assert_eq!(normalized.general.window_opacity, 100);
    assert_eq!(normalized.security.auto_lock_minutes, 5);
    assert_eq!(normalized.database.kdf, "Argon2id");
    assert_eq!(normalized.database.cipher, "Aes256");
    assert_eq!(normalized.database.compression, "Gzip");
    assert_eq!(normalized.database.generator.length, 20);
    assert_eq!(normalized.general.font_sizes.base, 14);
    assert_eq!(normalized.general.theme_colors.accent, "#8bc34a");
    // Empty strings pass through untouched so cleared custom-color inputs
    // survive the persist round-trip (mirrors `validHex` on the frontend).
    let mut cleared = AppConfig::default();
    cleared.general.theme_colors.accent = String::new();
    assert_eq!(normalize_config(cleared).general.theme_colors.accent, "");
    assert_eq!(normalized.general.density.group_gap, 2);
    assert_eq!(normalized.general.density.group_indent, 12);
    assert_eq!(normalized.general.density.entry_row_height, 30);
}

#[test]
fn bridge_defaults_off_and_survives_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(!store.get().unwrap().bridge.enabled);

    let mut config = AppConfig::default();
    config.bridge.enabled = true;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"bridge\": {"));
    assert!(text.contains("\"enabled\": true"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(reloaded.get().unwrap().bridge.enabled);
}

#[test]
fn rpc_defaults_off_keep_session_on_and_survive_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(!store.get().unwrap().rpc.enabled);
    assert!(store.get().unwrap().rpc.keep_session_after_lock);
    assert!(!store.get().unwrap().rpc.match_by_registrable_domain);
    assert_eq!(store.get().unwrap().rpc.session_timeout_secs, 0);

    let mut config = AppConfig::default();
    config.rpc.enabled = true;
    config.rpc.keep_session_after_lock = false;
    config.rpc.match_by_registrable_domain = true;
    config.rpc.session_timeout_secs = 3600;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"rpc\": {"));
    assert!(text.contains("\"enabled\": true"));
    assert!(text.contains("\"keepSessionAfterLock\": false"));
    assert!(text.contains("\"matchByRegistrableDomain\": true"));
    assert!(text.contains("\"sessionTimeoutSecs\": 3600"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(reloaded.get().unwrap().rpc.enabled);
    assert!(!reloaded.get().unwrap().rpc.keep_session_after_lock);
    assert!(reloaded.get().unwrap().rpc.match_by_registrable_domain);
    assert_eq!(reloaded.get().unwrap().rpc.session_timeout_secs, 3600);
}

#[test]
fn favicon_auto_save_defaults_off_and_survives_round_trip() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(!store.get().unwrap().favicon.auto_save);
    assert_eq!(store.get().unwrap().favicon.concurrency, 8);

    let mut config = AppConfig::default();
    config.favicon.auto_save = true;
    store.set(config.clone()).unwrap();

    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(text.contains("\"favicon\": {"));
    assert!(text.contains("\"autoSave\": true"));

    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert!(reloaded.get().unwrap().favicon.auto_save);
}

#[test]
fn favicon_config_without_auto_save_field_loads_with_default_off() {
    let dir = TempDir::new().unwrap();
    let conf = dir.path().join("conf");
    fs::create_dir_all(&conf).unwrap();
    fs::write(
        conf.join("config.json"),
        r#"{ "favicon": { "concurrency": 4 } }"#,
    )
    .unwrap();

    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let config = store.get().unwrap();
    assert_eq!(config.favicon.concurrency, 4);
    assert!(!config.favicon.auto_save);
}

#[test]
fn normalization_is_idempotent() {
    let mut config = AppConfig::default();
    config.general.density.entry_row_height = 50;
    let once = normalize_config(config);
    let twice = normalize_config(once.clone());
    assert_eq!(
        serde_json::to_string(&once).unwrap(),
        serde_json::to_string(&twice).unwrap()
    );
}

#[test]
fn portable_marker_beside_exe_forces_portable_mode() {
    let exe_dir = TempDir::new().unwrap();
    fs::write(exe_dir.path().join("portable.flag"), b"").unwrap();
    let app_data = TempDir::new().unwrap();
    let (dir, portable) =
        super::resolve_data_dir(Some(exe_dir.path()), Some(app_data.path().to_path_buf()));
    assert!(portable);
    assert_eq!(dir, exe_dir.path());
}

#[test]
fn legacy_conf_beside_exe_stays_portable() {
    let exe_dir = TempDir::new().unwrap();
    fs::create_dir_all(exe_dir.path().join("conf")).unwrap();
    fs::write(exe_dir.path().join("conf").join("config.json"), b"{}").unwrap();
    let app_data = TempDir::new().unwrap();
    let (dir, portable) =
        super::resolve_data_dir(Some(exe_dir.path()), Some(app_data.path().to_path_buf()));
    assert!(portable);
    assert_eq!(dir, exe_dir.path());
}

#[test]
fn installed_layout_uses_app_data_dir() {
    let exe_dir = TempDir::new().unwrap();
    let app_data = TempDir::new().unwrap();
    let (dir, portable) =
        super::resolve_data_dir(Some(exe_dir.path()), Some(app_data.path().to_path_buf()));
    assert!(!portable);
    assert_eq!(dir, app_data.path());
}

#[test]
fn missing_app_data_falls_back_to_exe_dir() {
    let exe_dir = TempDir::new().unwrap();
    let (dir, portable) = super::resolve_data_dir(Some(exe_dir.path()), None);
    assert!(!portable);
    assert_eq!(dir, exe_dir.path());

    let (dir, portable) = super::resolve_data_dir(None, None);
    assert!(!portable);
    assert_eq!(dir, std::path::PathBuf::from("."));
}

#[test]
#[cfg(unix)]
fn written_config_is_owner_only_on_unix() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let defaults = store.get().unwrap();
    store.set(defaults).unwrap();
    let mode = fs::metadata(store.config_path())
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(
        mode & 0o777,
        0o600,
        "config.json must not be group/world-readable"
    );
}

#[test]
fn load_with_mode_reports_portable_flag_and_paths() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load_with_mode(dir.path().to_path_buf(), true).unwrap();
    assert!(store.is_portable());
    assert_eq!(store.data_dir(), dir.path());
    assert_eq!(
        store.config_path(),
        dir.path().join("conf").join("config.json")
    );
}

#[test]
fn config_parse_diagnostics_never_echo_input() {
    const CASE: &str = "SECPIVOT_CONFIG_DIAGNOSTIC_FIXTURE";
    const LOGGING: &str = "SECPIVOT_CONFIG_DIAGNOSTIC_LOGGING";
    const MARKER: u64 = 4242424242424242;
    if let Ok(mode) = std::env::var(CASE) {
        let mut remote = serde_json::json!({
            "kind": "webdav", "endpoint": "https://synthetic.invalid",
            "accessKey": "probe-user", "secretKey": MARKER.to_string()
        });
        match mode.as_str() {
            "invalid-secret" => remote["secretKey"] = serde_json::json!(MARKER),
            "invalid-access" => remote["accessKey"] = serde_json::json!(MARKER),
            "valid" => {}
            _ => panic!("unknown synthetic fixture"),
        }
        let text = serde_json::to_vec(&serde_json::json!({
            "remoteProfiles": [{"name": "probe", "settings": remote}]
        }))
        .unwrap();
        let dir = TempDir::new().unwrap();
        let enabled = std::env::var(LOGGING).as_deref() == Ok("1");
        crate::diagnostics::global().configure(dir.path(), enabled);
        let conf = dir.path().join("conf");
        fs::create_dir(&conf).unwrap();
        let path = conf.join("config.json");
        fs::write(&path, &text).unwrap();
        let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
        if mode == "valid" {
            assert_eq!(fs::read(&path).unwrap(), text);
            assert!(!path.with_extension("json.bak").exists());
            assert_eq!(
                store.remote_settings("webdav/probe").unwrap().secret_key,
                MARKER.to_string()
            );
            assert!(store
                .get_masked()
                .unwrap()
                .remote_profiles
                .iter()
                .all(|p| p.settings.secret_key.is_empty()));
        } else {
            assert!(!path.exists());
            assert_eq!(fs::read(path.with_extension("json.bak")).unwrap(), text);
            assert!(store.remote_settings("webdav/probe").is_err());
        }
        if enabled {
            let log =
                fs::read_to_string(crate::diagnostics::global().status().path.unwrap()).unwrap();
            assert!(!log.contains(&MARKER.to_string()));
            assert!(!log.contains("probe-user"));
            if mode != "valid" {
                assert!(
                    log.contains("category=Data")
                        && log.contains("line=1")
                        && log.contains("column="),
                    "enabled diagnostics retain typed non-content category and location"
                );
            } else {
                assert!(!log.contains("config.parse.failed"));
            }
        } else {
            assert!(!dir.path().join("Logs").exists());
        }
        crate::diagnostics::global().configure(dir.path(), false);
        return;
    }
    let mut disclosures = 0;
    for (mode, enabled) in ["invalid-secret", "invalid-access", "valid"]
        .into_iter()
        .flat_map(|mode| [false, true].map(|enabled| (mode, enabled)))
    {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "config::tests::config_parse_diagnostics_never_echo_input",
                "--nocapture",
            ])
            .env(CASE, mode)
            .env(LOGGING, if enabled { "1" } else { "0" })
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "synthetic config recovery control failed"
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            stdout.contains("1 passed;"),
            "child fixture must actually execute"
        );
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(
            stderr.is_empty(),
            "native diagnostics never bypass the local logging gate"
        );
        if stderr.contains(&MARKER.to_string()) || stdout.contains(&MARKER.to_string()) {
            disclosures += 1;
        }
    }
    assert_eq!(
        disclosures, 0,
        "config diagnostics must not contain input values"
    );
}

#[test]
fn advanced_search_options_legacy_defaults_strict_types_and_finite_field_arrays() {
    let defaults: LastUsedSearchOptions = serde_json::from_str("{}").unwrap();
    let value = serde_json::to_value(defaults).unwrap();
    assert_eq!(value["field"], "all");
    assert!(value.get("fields").is_none());
    let switches = [
        "regex",
        "matchAllTerms",
        "caseSensitive",
        "exclude",
        "onlyExpired",
        "excludeExpired",
        "ignoreGroupSearching",
        "searchInHistory",
        "derefData",
        "onlyFavorites",
        "requireQualityCheck",
    ];
    for key in switches {
        assert_eq!(value[key], false);
        for bad in [
            serde_json::Value::Null,
            serde_json::json!(0),
            serde_json::json!("true"),
            serde_json::json!([]),
            serde_json::json!({}),
        ] {
            let mut input = serde_json::json!({});
            input[key] = bad;
            assert!(
                serde_json::from_value::<LastUsedSearchOptions>(input.clone()).is_err(),
                "{key}"
            );
            assert!(
                serde_json::from_value::<AdvancedSearchQuery>(input).is_err(),
                "{key}"
            );
        }
    }
    for bad in [
        serde_json::json!("title"),
        serde_json::json!(true),
        serde_json::json!({}),
        serde_json::json!(["title", 3]),
    ] {
        assert!(serde_json::from_value::<LastUsedSearchOptions>(
            serde_json::json!({"fields":bad.clone()})
        )
        .is_err());
        assert!(
            serde_json::from_value::<AdvancedSearchQuery>(serde_json::json!({"fields":bad}))
                .is_err()
        );
    }
    for field in [
        "all",
        "title",
        "username",
        "url",
        "notes",
        "tags",
        "custom",
        "uuid",
        "groupName",
        "groupPath",
        "fieldNames",
        "password",
        "invalid",
    ] {
        let config: AppConfig = serde_json::from_value(serde_json::json!({"general":{"lastUsedSearchOptions":{"field":field},"savedSearches":[{"name":"Public", "query":{"field":field}}]}})).unwrap();
        let normalized = normalize_config(config);
        let expected = if field == "invalid" { "all" } else { field };
        assert_eq!(normalized.general.last_used_search_options.field, expected);
        assert_eq!(normalized.general.saved_searches[0].query.field, expected);
    }
    let config: AppConfig = serde_json::from_value(serde_json::json!({"general":{"lastUsedSearchOptions":{"field":"uuid","fields":["groupPath","all","groupPath","password","uuid","groupName"]},"savedSearches":[{"name":"Public","query":{"fields":["notes","notes","all","unknown","title"]}}]}})).unwrap();
    let normalized = normalize_config(config);
    assert_eq!(
        normalized.general.last_used_search_options.fields.unwrap(),
        ["groupPath", "password", "uuid", "groupName"]
    );
    assert_eq!(
        normalized.general.saved_searches[0]
            .query
            .fields
            .as_ref()
            .unwrap(),
        &["notes", "title"]
    );
}

#[test]
fn advanced_search_options_real_config_reload_keeps_explicit_empty_and_omits_automatic_text() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [r#"{}"#, r#"{"general":{}}"#] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let general = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap()
            .general;
        assert_eq!(general.last_used_search_options.field, "all");
        assert!(general.last_used_search_options.fields.is_none());
        assert!(!general.last_used_search_options.match_all_terms);
        assert!(!general.last_used_search_options.case_sensitive);
        assert!(!general.last_used_search_options.exclude_expired);
        assert!(!general.last_used_search_options.ignore_group_searching);
    }
    for fields in [
        serde_json::Value::Null,
        serde_json::json!([]),
        serde_json::json!(["uuid", "groupPath", "fieldNames", "all", "uuid", "invalid"]),
    ] {
        let config: AppConfig = serde_json::from_value(serde_json::json!({"general":{"lastUsedSearchOptions":{"field":"fieldNames","fields":fields.clone(),"regex":true,"matchAllTerms":true,"caseSensitive":true,"exclude":true,"onlyExpired":true,"excludeExpired":true,"ignoreGroupSearching":true,"onlyFavorites":true,"requireQualityCheck":true,"text":"public automatic text marker","tags":"public automatic tags marker"},"savedSearches":[{"name":"Public named", "query":{"field":"fieldNames","fields":["uuid","groupPath","fieldNames","uuid"],"matchAllTerms":true,"text":"deliberate public text","tags":"deliberate public tag","caseSensitive":true,"excludeExpired":true,"ignoreGroupSearching":true}}]}})).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        store.set(config).unwrap();
        let saved: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.path().join("conf/config.json")).unwrap())
                .unwrap();
        let automatic = &saved["general"]["lastUsedSearchOptions"];
        assert!(automatic.get("text").is_none());
        assert!(automatic.get("tags").is_none());
        assert!(!automatic.to_string().contains("marker"));
        let fresh = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        let options = &fresh.general.last_used_search_options;
        assert_eq!(options.field, "fieldNames");
        assert!(
            options.regex
                && options.match_all_terms
                && options.case_sensitive
                && options.exclude
                && options.only_expired
                && options.exclude_expired
                && options.ignore_group_searching
                && options.only_favorites
                && options.require_quality_check
        );
        let expected: Option<Vec<String>> = match fields {
            serde_json::Value::Null => None,
            serde_json::Value::Array(ref a) if a.is_empty() => Some(vec![]),
            _ => Some(vec!["uuid".into(), "groupPath".into(), "fieldNames".into()]),
        };
        assert_eq!(options.fields, expected);
        let named = &fresh.general.saved_searches[0].query;
        assert_eq!(named.text, "deliberate public text");
        assert_eq!(named.tags, "deliberate public tag");
        assert_eq!(
            named.fields.as_ref().unwrap(),
            &["uuid", "groupPath", "fieldNames"]
        );
        assert!(
            named.match_all_terms
                && named.case_sensitive
                && named.exclude_expired
                && named.ignore_group_searching
        );
    }
}

#[test]
fn native_advanced_search_flags_and_password_scopes_survive_real_config_write_reload() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    for mask in 0..4 {
        for fields in [
            serde_json::Value::Null,
            serde_json::json!([]),
            serde_json::json!(["password", "title", "password", "all", "unknown"]),
        ] {
            let input = serde_json::json!({
                "field":"password", "fields":fields, "searchInHistory":mask & 1 != 0,
                "derefData":mask & 2 != 0, "regex":true, "matchAllTerms":true,
                "caseSensitive":true, "exclude":true, "onlyExpired":true,
                "excludeExpired":true, "ignoreGroupSearching":true,
                "onlyFavorites":true, "requireQualityCheck":true,
                "text":"deliberate public marker", "tags":"deliberate-tag"
            });
            let config: AppConfig = serde_json::from_value(serde_json::json!({"general":{
                "lastUsedSearchOptions":input, "savedSearches":[{"name":"Exact 10", "query":input}]
            }}))
            .unwrap();
            store.set(config).unwrap();
            let wire: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.path().join("conf/config.json")).unwrap())
                    .unwrap();
            let automatic = &wire["general"]["lastUsedSearchOptions"];
            assert!(automatic.get("text").is_none() && automatic.get("tags").is_none());
            let fresh = ConfigStore::load(dir.path().to_owned())
                .unwrap()
                .get()
                .unwrap();
            let options = &fresh.general.last_used_search_options;
            assert_eq!(options.field, "password");
            assert_eq!(options.search_in_history, mask & 1 != 0);
            assert_eq!(options.deref_data, mask & 2 != 0);
            assert!(
                options.regex
                    && options.match_all_terms
                    && options.case_sensitive
                    && options.exclude
                    && options.only_expired
                    && options.exclude_expired
                    && options.ignore_group_searching
                    && options.only_favorites
                    && options.require_quality_check
            );
            let expected = match fields {
                serde_json::Value::Null => None,
                serde_json::Value::Array(ref values) if values.is_empty() => Some(vec![]),
                _ => Some(vec!["password".to_owned(), "title".to_owned()]),
            };
            assert_eq!(options.fields, expected);
            let named = &fresh.general.saved_searches[0];
            assert_eq!(named.name, "Exact 10");
            assert_eq!(named.query.text, "deliberate public marker");
            assert_eq!(named.query.tags, "deliberate-tag");
            assert_eq!(named.query.search_in_history, options.search_in_history);
            assert_eq!(named.query.deref_data, options.deref_data);
            assert_eq!(named.query.fields, options.fields);
        }
    }
}

#[test]
fn tray_preferences_default_strict_independent_booleans_and_native_reload() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [r#"{}"#, r#"{"general":{}}"#] {
        fs::write(dir.path().join("conf/config.json"), old).unwrap();
        let config = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert!(!config.general.tray_single_click_default);
        assert!(!config.general.tray_gray_icon);
        assert!(!config.general.tray_show_only_if_trayed);
    }
    for malformed in [
        serde_json::Value::Null,
        serde_json::json!(0),
        serde_json::json!(1),
        serde_json::json!("true"),
        serde_json::json!([]),
        serde_json::json!({}),
    ] {
        let settings: GeneralSettings = serde_json::from_value(serde_json::json!({"traySingleClickDefault":malformed,"trayGrayIcon":true,"trayShowOnlyIfTrayed":false})).unwrap();
        assert!(!settings.tray_single_click_default);
        assert!(settings.tray_gray_icon);
        assert!(!settings.tray_show_only_if_trayed);
    }
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    for mask in 0..8 {
        let mut config = store.get().unwrap();
        config.general.tray_single_click_default = mask & 1 != 0;
        config.general.tray_gray_icon = mask & 2 != 0;
        config.general.tray_show_only_if_trayed = mask & 4 != 0;
        config.general.language = "en".into();
        store.set(config).unwrap();
        let loaded = ConfigStore::load(dir.path().to_owned()).unwrap();
        let general = loaded.get().unwrap().general;
        assert_eq!(general.tray_single_click_default, mask & 1 != 0);
        assert_eq!(general.tray_gray_icon, mask & 2 != 0);
        assert_eq!(general.tray_show_only_if_trayed, mask & 4 != 0);
        assert_eq!(general.language, "en");
        #[cfg(all(desktop, target_os = "windows"))]
        {
            let flags = loaded.tray_preferences().unwrap();
            assert_eq!(flags.single_click_default, mask & 1 != 0);
            assert_eq!(flags.gray_icon, mask & 2 != 0);
            assert_eq!(flags.show_only_if_trayed, mask & 4 != 0);
        }
    }
}
