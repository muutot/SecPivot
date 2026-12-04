use super::*;
use serde_json::json;
use std::fs;
use tempfile::TempDir;

#[test]
fn attachment_font_styles_load_legacy_defaults_and_refuse_non_boolean_json() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [
        json!({}),
        json!({"general":{}}),
        json!({"general":{"dataEditorFont":{
            "family":"custom","customFamily":"Segoe UI","size":8.25,"sizeUnit":"pt","bold":true,"italic":true
        }}}),
    ] {
        fs::write(dir.path().join("conf/config.json"), old.to_string()).unwrap();
        let config = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert!(!config.general.data_editor_font.underline);
        assert!(!config.general.data_editor_font.strikeout);
    }
    for key in ["underline", "strikeout"] {
        for invalid in [
            json!(null),
            json!(0),
            json!(1),
            json!("true"),
            json!("false"),
            json!([]),
            json!({}),
        ] {
            let mut font = serde_json::Map::new();
            font.insert(key.into(), invalid);
            assert!(serde_json::from_value::<AppConfig>(
                json!({"general":{"dataEditorFont":font}})
            )
            .is_err());
        }
    }
}

#[test]
fn attachment_font_style_combinations_roundtrip_and_reset_without_mutating_display_fonts() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let read = || {
        ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap()
    };
    let mut config = AppConfig::default();
    config.general.standard_font.enabled = true;
    config.general.standard_font.size = 8.25;
    config.general.standard_font.size_unit = "pt".into();
    config.general.password_font.family = "mono".into();
    let before = serde_json::to_value(&config).unwrap();
    for underline in [false, true] {
        for strikeout in [false, true] {
            config.general.data_editor_font = serde_json::from_value(json!({
                "family":"custom","customFamily":"Segoe UI","size":24,"sizeUnit":"pt",
                "bold":true,"italic":true,"underline":underline,"strikeout":strikeout
            }))
            .unwrap();
            store.set(config.clone()).unwrap();
            let loaded = read();
            let font = &loaded.general.data_editor_font;
            assert_eq!(font.underline, underline);
            assert_eq!(font.strikeout, strikeout);
            assert_eq!(font.size, 24.0);
            assert_eq!(font.size_unit, "pt");
            assert_eq!(font.custom_family, "Segoe UI");
            assert!(font.bold && font.italic);
            let encoded = serde_json::to_value(loaded).unwrap();
            for key in [
                "standardFont",
                "passwordFont",
                "fontSizes",
                "dataEditorWordWrap",
            ] {
                assert_eq!(encoded["general"][key], before["general"][key]);
            }
        }
    }
    let mut config = read();
    config.general.data_editor_font = DataEditorFont::default();
    store.set(config).unwrap();
    let encoded = serde_json::to_value(read()).unwrap();
    assert_eq!(
        encoded["general"]["dataEditorFont"],
        serde_json::to_value(DataEditorFont::default()).unwrap()
    );
    for key in [
        "standardFont",
        "passwordFont",
        "fontSizes",
        "dataEditorWordWrap",
    ] {
        assert_eq!(encoded["general"][key], before["general"][key]);
    }
}
