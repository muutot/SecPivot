use super::*;
use serde_json::json;

#[test]
fn details_preference_defaults_and_real_store_reload_preserve_independent_layout() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(directory.path().join("conf")).unwrap();
    std::fs::write(
        directory.path().join("conf/config.json"),
        b"{\"general\":{}}",
    )
    .unwrap();
    let store = ConfigStore::load(directory.path().to_owned()).unwrap();
    assert!(store.get().unwrap().general.show_detail_on_select);
    for visible in [false, true] {
        let mut config = store.get().unwrap();
        config.general.show_detail_on_select = visible;
        config.general.detail_pane_position = "bottom".to_owned();
        config.general.detail_pane_height = 235;
        let expected = serde_json::to_value(normalize_config(config.clone())).unwrap();
        let ack = store.set(config).unwrap();
        assert_eq!(serde_json::to_value(ack).unwrap(), expected);
        let persisted: serde_json::Value = serde_json::from_slice(
            &std::fs::read(directory.path().join("conf/config.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(persisted["general"]["showDetailOnSelect"], json!(visible));
        assert!(persisted["general"].get("show_detail_on_select").is_none());
        let reload = ConfigStore::load(directory.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(serde_json::to_value(reload).unwrap(), expected);
    }
}
