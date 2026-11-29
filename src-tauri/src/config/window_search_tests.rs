use super::*;

fn window_options(config: &AppConfig) -> [bool; 5] {
    let g = &config.general;
    [
        g.focus_results_after_quick_find,
        g.focus_quick_find_on_restore,
        g.focus_quick_find_on_untray,
        g.minimize_after_opening_database,
        g.start_minimized_and_locked,
    ]
}

#[test]
fn window_search_defaults_legacy_partial_and_all_combinations_survive_native_reload() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(directory.path().join("conf")).unwrap();
    let path = directory.path().join("conf/config.json");
    for legacy in [r#"{}"#, r#"{"general":{}}"#] {
        std::fs::write(&path, legacy).unwrap();
        let config = ConfigStore::load(directory.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(window_options(&config), [false; 5]);
    }
    let store = ConfigStore::load(directory.path().to_owned()).unwrap();
    for mask in 0..32 {
        let expected = [
            mask & 1 != 0,
            mask & 2 != 0,
            mask & 4 != 0,
            mask & 8 != 0,
            mask & 16 != 0,
        ];
        let mut config = store.get().unwrap();
        config.general.focus_results_after_quick_find = expected[0];
        config.general.focus_quick_find_on_restore = expected[1];
        config.general.focus_quick_find_on_untray = expected[2];
        config.general.minimize_after_opening_database = expected[3];
        config.general.start_minimized_and_locked = expected[4];
        config.general.language = "en".into();
        store.set(config).unwrap();
        let loaded = ConfigStore::load(directory.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(window_options(&loaded), expected);
        assert_eq!(loaded.general.language, "en");
    }
}

#[test]
fn native_window_search_booleans_reject_malformed_types_before_loading_or_persistence() {
    let keys = [
        "focusResultsAfterQuickFind",
        "focusQuickFindOnRestore",
        "focusQuickFindOnUntray",
        "minimizeAfterOpeningDatabase",
        "startMinimizedAndLocked",
    ];
    for key in keys {
        for malformed in [
            serde_json::Value::Null,
            serde_json::json!(0),
            serde_json::json!("true"),
            serde_json::json!([]),
            serde_json::json!({}),
        ] {
            let raw = serde_json::json!({"general": {(key): malformed}});
            assert!(serde_json::from_value::<AppConfig>(raw).is_err());
        }
        let partial: AppConfig =
            serde_json::from_value(serde_json::json!({"general": {(key): true}})).unwrap();
        let encoded = serde_json::to_value(partial).unwrap();
        for candidate in keys {
            assert_eq!(encoded["general"][candidate], candidate == key);
        }
    }
}
