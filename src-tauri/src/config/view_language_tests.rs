use super::*;
use serde_json::json;

#[test]
fn view_language_existing_default_and_normalization_preserve_surrounding_configuration() {
    assert_eq!(GeneralSettings::default().language, "zh-CN");
    let mut baseline = AppConfig::default();
    baseline.general.show_toolbar = false;
    baseline.general.show_detail_on_select = false;
    let control = serde_json::to_value(normalize_config(baseline.clone())).unwrap();
    for language in ["", "fr", "EN", " en", "zh-CN ", "en", "zh-CN"] {
        let mut config = baseline.clone();
        config.general.language = language.to_owned();
        let mut expected = control.clone();
        expected["general"]["language"] = json!(if language == "en" || language == "zh-CN" {
            language
        } else {
            "zh-CN"
        });
        assert_eq!(
            serde_json::to_value(normalize_config(config)).unwrap(),
            expected
        );
        assert_eq!(expected["general"]["showToolbar"], json!(false));
        assert_eq!(expected["general"]["showDetailOnSelect"], json!(false));
    }
}

#[test]
fn view_language_real_config_store_ack_disk_and_fresh_reload_preserve_full_configuration() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(directory.path().join("conf")).unwrap();
    std::fs::write(
        directory.path().join("conf/config.json"),
        br#"{"general":{"showToolbar":false,"showDetailOnSelect":false}}"#,
    )
    .unwrap();
    let store = ConfigStore::load(directory.path().to_owned()).unwrap();
    assert_eq!(store.get().unwrap().general.language, "zh-CN");
    for language in ["en", "zh-CN"] {
        let mut config = store.get().unwrap();
        config.general.language = language.to_owned();
        let expected = serde_json::to_value(normalize_config(config.clone())).unwrap();
        assert_eq!(
            serde_json::to_value(store.set(config).unwrap()).unwrap(),
            expected
        );
        let disk: serde_json::Value = serde_json::from_slice(
            &std::fs::read(directory.path().join("conf/config.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(disk["general"]["language"], json!(language));
        assert_eq!(disk["general"]["showToolbar"], json!(false));
        assert_eq!(disk["general"]["showDetailOnSelect"], json!(false));
        let reloaded = ConfigStore::load(directory.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(serde_json::to_value(reloaded).unwrap(), expected);
    }
}
