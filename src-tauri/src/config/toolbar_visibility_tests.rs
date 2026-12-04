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
