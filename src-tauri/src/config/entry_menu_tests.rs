use super::*;

#[test]
fn entry_menu_hotkey_loads_legacy_partial_config_and_survives_reload_without_changing_other_bindings(
) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    let path = dir.path().join("conf/config.json");
    for legacy in [
        r#"{}"#,
        r#"{"keyboard":{}}"#,
        r#"{"keyboard":{"autoTypeGlobal":"Ctrl+Alt+A"}}"#,
    ] {
        std::fs::write(&path, legacy).unwrap();
        let store = ConfigStore::load(dir.path().to_owned()).unwrap();
        assert!(store.get().unwrap().keyboard.entry_menu_global.is_empty());
    }
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    for binding in ["Ctrl+Alt+M", "Ctrl+Alt+Shift+M", ""] {
        let mut config = store.get().unwrap();
        let other = config.keyboard.auto_type_global.clone();
        config.keyboard.entry_menu_global = binding.into();
        store.set(config).unwrap();
        let loaded = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(loaded.keyboard.entry_menu_global, binding);
        assert_eq!(loaded.keyboard.auto_type_global, other);
        assert_eq!(
            serde_json::to_value(&loaded).unwrap()["keyboard"]["entryMenuGlobal"],
            binding
        );
    }
}
