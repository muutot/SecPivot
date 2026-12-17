use super::*;
use serde_json::json;

#[test]
fn toolbar_visibility_old_and_malformed_files_preserve_other_preferences() {
    for value in [
        None,
        Some(json!(null)),
        Some(json!(0)),
        Some(json!(1)),
        Some(json!("false")),
        Some(json!([])),
        Some(json!({})),
        Some(json!(false)),
        Some(json!(true)),
    ] {
        let directory = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(directory.path().join("conf")).unwrap();
        let mut input = json!({"general":{"language":"en","showDetailOnSelect":false,"detailPanePosition":"bottom","detailPaneHeight":235}});
        if let Some(value) = &value {
            input["general"]["showToolbar"] = value.clone();
        }
        std::fs::write(
            directory.path().join("conf/config.json"),
            serde_json::to_vec(&input).unwrap(),
        )
        .unwrap();
        let config = ConfigStore::load(directory.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(
            config.general.show_toolbar,
            value.and_then(|v| v.as_bool()).unwrap_or(true)
        );
        assert_eq!(config.general.language, "en");
        assert!(!config.general.show_detail_on_select);
        assert_eq!(config.general.detail_pane_position, "bottom");
        assert_eq!(config.general.detail_pane_height, 235);
    }
}

#[test]
fn toolbar_visibility_real_store_ack_disk_and_reload_preserve_full_configuration() {
    let directory = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(directory.path().to_owned()).unwrap();
    assert!(store.get().unwrap().general.show_toolbar);
    for visible in [false, true] {
        let mut config = store.get().unwrap();
        config.general.show_toolbar = visible;
        config.general.show_detail_on_select = false;
        config.general.detail_pane_position = "bottom".to_owned();
        config.general.detail_pane_height = 235;
        let expected = serde_json::to_value(normalize_config(config.clone())).unwrap();
        assert_eq!(
            serde_json::to_value(store.set(config).unwrap()).unwrap(),
            expected
        );
        let disk: serde_json::Value = serde_json::from_slice(
            &std::fs::read(directory.path().join("conf/config.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(disk["general"]["showToolbar"], json!(visible));
        assert!(disk["general"].get("show_toolbar").is_none());
        let reloaded = ConfigStore::load(directory.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(serde_json::to_value(reloaded).unwrap(), expected);
    }
}

#[test]
fn toolbar_group_defaults_match_frontend_contract() {
    let defaults = GeneralSettings::default();
    assert_eq!(
        defaults.toolbar_full_order,
        vec![
            "newEntry",
            "save",
            "saveAs",
            "lock",
            "toggleDetail",
            "securityReport",
            "similarPasswords",
            "hibpCheck",
            "expiredEntries",
            "importMenu",
            "exportMenu",
            "clearHistory",
            "dbSettings",
            "appSettings",
            "moreMenu",
            "windowMinimize",
            "windowMaximize",
            "windowClose",
        ]
    );
    assert_eq!(
        defaults.toolbar_separators,
        vec![
            "toggleDetail",
            "expiredEntries",
            "clearHistory",
            "exportMenu"
        ]
    );
    assert_eq!(
        defaults.toolbar_full_separators,
        vec![
            "saveAs",
            "toggleDetail",
            "expiredEntries",
            "exportMenu",
            "dbSettings",
            "appSettings",
            "moreMenu",
        ]
    );
}

#[test]
fn legacy_full_separator_default_migrates_without_overwriting_explicit_lists() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(directory.path().join("conf")).unwrap();
    std::fs::write(
        directory.path().join("conf/config.json"),
        serde_json::to_vec(&json!({"general":{"toolbarFullSeparators":["saveAs"]}})).unwrap(),
    )
    .unwrap();
    let migrated = ConfigStore::load(directory.path().to_owned())
        .unwrap()
        .get()
        .unwrap();
    assert_eq!(
        migrated.general.toolbar_full_separators,
        default_toolbar_full_separators()
    );

    for (stored, expected) in [
        (json!([]), Vec::<String>::new()),
        (json!(["lock"]), vec!["lock".to_owned()]),
    ] {
        let directory = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(directory.path().join("conf")).unwrap();
        std::fs::write(
            directory.path().join("conf/config.json"),
            serde_json::to_vec(&json!({"general":{"toolbarFullSeparators": stored}})).unwrap(),
        )
        .unwrap();
        let loaded = ConfigStore::load(directory.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(loaded.general.toolbar_full_separators, expected);
    }
}

#[test]
fn explicit_single_save_as_divider_survives_normalize_and_store_round_trip() {
    let defaults = default_toolbar_full_order();
    let mut config = AppConfig::default();
    config.general.toolbar_full_order = defaults.clone();
    config.general.toolbar_full_separators = vec!["saveAs".into()];
    let normalized = normalize_config(config.clone());
    assert_eq!(normalized.general.toolbar_full_order, defaults);
    assert_eq!(
        normalized.general.toolbar_full_separators,
        vec!["saveAs".to_owned()]
    );
    assert_eq!(
        normalize_config(normalized.clone())
            .general
            .toolbar_full_separators,
        vec!["saveAs".to_owned()]
    );
    let directory = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(directory.path().to_owned()).unwrap();
    let stored = store.set(config).unwrap();
    assert_eq!(
        stored.general.toolbar_full_separators,
        vec!["saveAs".to_owned()]
    );
    let reloaded = ConfigStore::load(directory.path().to_owned())
        .unwrap()
        .get()
        .unwrap();
    assert_eq!(
        reloaded.general.toolbar_full_separators,
        vec!["saveAs".to_owned()]
    );
}

#[test]
fn legacy_default_pair_migrates_together_once_and_sanitized_lists_stay_explicit() {
    let mut legacy = AppConfig::default();
    legacy.general.toolbar_full_order = [
        "newEntry",
        "save",
        "saveAs",
        "lock",
        "toggleDetail",
        "securityReport",
        "similarPasswords",
        "hibpCheck",
        "expiredEntries",
        "clearHistory",
        "importMenu",
        "exportMenu",
        "dbSettings",
        "appSettings",
        "moreMenu",
        "windowMinimize",
        "windowMaximize",
        "windowClose",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    legacy.general.toolbar_full_separators = vec!["saveAs".into()];
    legacy.general.toolbar_divider_migration_done = false;
    let migrated = normalize_config(legacy);
    assert_eq!(
        migrated.general.toolbar_full_order,
        default_toolbar_full_order()
    );
    assert_eq!(
        migrated.general.toolbar_full_separators,
        default_toolbar_full_separators()
    );
    assert_eq!(
        serde_json::to_value(normalize_config(migrated.clone())).unwrap(),
        serde_json::to_value(migrated).unwrap()
    );
    for separators in [
        vec!["saveAs".to_owned(), "unknown".to_owned()],
        vec!["saveAs".to_owned(), "saveAs".to_owned()],
    ] {
        let mut explicit = AppConfig::default();
        explicit.general.toolbar_full_order = super::settings::legacy_default_toolbar_full_order();
        explicit.general.toolbar_full_separators = separators;
        explicit.general.toolbar_divider_migration_done = false;
        let normalized = normalize_config(explicit);
        assert_eq!(
            normalized.general.toolbar_full_order,
            super::settings::legacy_default_toolbar_full_order()
        );
        assert_eq!(
            normalized.general.toolbar_full_separators,
            vec!["saveAs".to_owned()]
        );
        assert_eq!(
            serde_json::to_value(normalize_config(normalized.clone())).unwrap(),
            serde_json::to_value(normalized).unwrap()
        );
    }

    for stored in [json!(["saveAs", "unknown"]), json!(["saveAs", "saveAs"])] {
        let directory = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(directory.path().join("conf")).unwrap();
        std::fs::write(
            directory.path().join("conf/config.json"),
            serde_json::to_vec(&json!({
                "general": {
                    "toolbarFullOrder": default_toolbar_full_order(),
                    "toolbarFullSeparators": stored,
                }
            }))
            .unwrap(),
        )
        .unwrap();
        let loaded = ConfigStore::load(directory.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(
            loaded.general.toolbar_full_separators,
            vec!["saveAs".to_owned()]
        );
        assert_eq!(
            normalize_config(loaded.clone())
                .general
                .toolbar_full_separators,
            vec!["saveAs".to_owned()]
        );
    }
    for stored in [json!(["saveAs", "unknown"]), json!(["saveAs", "saveAs"])] {
        let directory = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(directory.path().join("conf")).unwrap();
        std::fs::write(
            directory.path().join("conf/config.json"),
            serde_json::to_vec(&json!({
                "general": { "toolbarFullSeparators": stored }
            }))
            .unwrap(),
        )
        .unwrap();
        let loaded = ConfigStore::load(directory.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(
            loaded.general.toolbar_full_order,
            default_toolbar_full_order()
        );
        assert_eq!(
            loaded.general.toolbar_full_separators,
            vec!["saveAs".to_owned()]
        );
    }
}
