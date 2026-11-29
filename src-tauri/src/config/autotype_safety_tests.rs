use super::*;

#[test]
fn autotype_safety_legacy_partial_configs_and_all_boolean_combinations_survive_reload() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    let path = dir.path().join("conf/config.json");
    for legacy in [
        r#"{}"#,
        r#"{"integration":{}}"#,
        r#"{"integration":{"autoTypeSafety":{}}}"#,
    ] {
        std::fs::write(&path, legacy).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert_eq!(
            store.get().unwrap().integration.auto_type_safety,
            AutoTypeSafetySettings::default()
        );
    }
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    for mask in 0..8 {
        let options = AutoTypeSafetySettings {
            allow_interleaved: mask & 1 != 0,
            cancel_on_window_change: mask & 2 != 0,
            cancel_on_title_change: mask & 4 != 0,
            abort_on_windows: vec!["Synthetic *".into(), "//^Synthetic [0-9]+$//".into()],
        };
        let mut config = store.get().unwrap();
        config.integration.auto_type_safety = options.clone();
        store.set(config).unwrap();
        assert_eq!(
            ConfigStore::load(dir.path().to_owned())
                .unwrap()
                .get()
                .unwrap()
                .integration
                .auto_type_safety,
            options
        );
    }
    let partial: IntegrationSettings =
        serde_json::from_str(r#"{"autoTypeSafety":{"cancelOnTitleChange":true}}"#).unwrap();
    assert_eq!(
        partial.auto_type_safety,
        AutoTypeSafetySettings {
            cancel_on_title_change: true,
            ..Default::default()
        }
    );
}

#[test]
fn autotype_safety_list_validation_preserves_order_and_refuses_complete_invalid_inputs() {
    let options = AutoTypeSafetySettings {
        abort_on_windows: vec![
            "  Synthetic *  ".into(),
            "".into(),
            "Synthetic *".into(),
            "//^Allowed$//".into(),
        ],
        ..Default::default()
    };
    assert_eq!(
        options.validate_abort_windows().unwrap(),
        vec!["Synthetic *", "//^Allowed$//"]
    );
    for bad in [
        "X".repeat(4097),
        "synthetic\nprivate-marker".into(),
        "synthetic\0private-marker".into(),
        "//(//".into(),
        format!("//{}//", "a".repeat(257)),
    ] {
        let options = AutoTypeSafetySettings {
            abort_on_windows: vec!["Valid first".into(), bad],
            ..Default::default()
        };
        assert_eq!(
            options.validate_abort_windows().unwrap_err(),
            "AUTOTYPE_FILTER_INVALID:2"
        );
    }
    let options = AutoTypeSafetySettings {
        abort_on_windows: vec!["".into(); 129],
        ..Default::default()
    };
    assert_eq!(
        options.validate_abort_windows().unwrap_err(),
        "AUTOTYPE_FILTER_LIMIT"
    );
    assert_eq!(
        AutoTypeSafetySettings {
            abort_on_windows: vec!["X".repeat(4096)],
            ..Default::default()
        }
        .validate_abort_windows()
        .unwrap()[0]
            .len(),
        4096
    );
}

#[test]
fn autotype_safety_failed_native_set_preserves_disk_memory_and_policy_revision() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let mut valid = store.get().unwrap();
    valid.integration.auto_type_safety.abort_on_windows = vec!["Synthetic *".into()];
    store.set(valid).unwrap();
    let before = std::fs::read(store.config_path()).unwrap();
    let policy = store.autotype_policy_after(None).unwrap().unwrap();
    let mut invalid = store.get().unwrap();
    invalid.integration.auto_type_safety.abort_on_windows =
        vec!["Valid".into(), "synthetic\nprivate-marker".into()];
    assert_eq!(store.set(invalid).unwrap_err(), "AUTOTYPE_FILTER_INVALID:2");
    assert_eq!(std::fs::read(store.config_path()).unwrap(), before);
    assert_eq!(store.autotype_policy_after(None).unwrap().unwrap(), policy);
    assert_eq!(
        store
            .get()
            .unwrap()
            .integration
            .auto_type_safety
            .abort_on_windows,
        vec!["Synthetic *"]
    );
}

#[test]
fn autotype_policy_revision_changes_for_safety_or_dash_policy_but_not_unrelated_settings() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let (initial, _, _) = store.autotype_policy_after(None).unwrap().unwrap();
    let mut config = store.get().unwrap();
    config.general.language = "en".into();
    store.set(config).unwrap();
    assert!(store
        .autotype_policy_after(Some(initial))
        .unwrap()
        .is_none());
    let mut config = store.get().unwrap();
    config.integration.auto_type_safety.cancel_on_window_change = true;
    store.set(config).unwrap();
    let (changed, options, dashes) = store.autotype_policy_after(Some(initial)).unwrap().unwrap();
    assert_ne!(changed, initial);
    assert!(options.cancel_on_window_change && dashes);
    let mut config = store.get().unwrap();
    config.integration.auto_type_matching.normalize_dashes = false;
    store.set(config).unwrap();
    let (last, _, dashes) = store.autotype_policy_after(Some(changed)).unwrap().unwrap();
    assert_ne!(last, changed);
    assert!(!dashes);
}
