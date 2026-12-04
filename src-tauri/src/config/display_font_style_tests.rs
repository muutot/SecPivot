use super::*;
use serde_json::json;
use std::fs;
use tempfile::TempDir;

#[test]
fn display_font_styles_load_legacy_defaults_and_refuse_non_boolean_json() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for key in ["standardFont", "passwordFont"] {
        let mut legacy = json!({"general":{}});
        legacy["general"][key] = json!({
            "enabled":true,"family":"custom","customFamily":"Segoe UI",
            "size":8.25,"sizeUnit":"pt","bold":true,"italic":true
        });
        for old in [json!({}), json!({"general":{}}), legacy] {
            fs::write(dir.path().join("conf/config.json"), old.to_string()).unwrap();
            let config = ConfigStore::load(dir.path().to_owned())
                .unwrap()
                .get()
                .unwrap();
            for font in [&config.general.standard_font, &config.general.password_font] {
                assert!(!font.underline && !font.strikeout);
            }
            if let Some(expected) = old["general"].get(key) {
                let encoded = serde_json::to_value(config).unwrap();
                for field in [
                    "enabled",
                    "family",
                    "customFamily",
                    "size",
                    "sizeUnit",
                    "bold",
                    "italic",
                ] {
                    assert_eq!(encoded["general"][key][field], expected[field]);
                }
            }
        }
        for style in ["underline", "strikeout"] {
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
                font.insert(style.into(), invalid);
                let mut encoded = json!({"general":{}});
                encoded["general"][key] = serde_json::Value::Object(font);
                assert!(serde_json::from_value::<AppConfig>(encoded).is_err());
            }
        }
    }
}

#[test]
fn all_display_style_pairs_roundtrip_and_each_reset_preserves_other_fonts() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let read = || {
        ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap()
    };
    let mut config = AppConfig::default();
    config.general.data_editor_font.underline = true;
    config.general.data_editor_font.strikeout = true;
    config.general.data_editor_word_wrap = false;
    let before = serde_json::to_value(&config).unwrap();
    for underline in [false, true] {
        for strikeout in [false, true] {
            for password_underline in [false, true] {
                for password_strikeout in [false, true] {
                    config.general.standard_font = serde_json::from_value(json!({
                        "enabled":true,"family":"custom","customFamily":"Segoe UI",
                        "size":8.25,"sizeUnit":"pt","bold":true,"italic":true,
                        "underline":underline,"strikeout":strikeout
                    }))
                    .unwrap();
                    config.general.password_font = serde_json::from_value(json!({
                        "enabled":true,"family":"mono","size":0,"sizeUnit":"px",
                        "bold":false,"italic":false,
                        "underline":password_underline,"strikeout":password_strikeout
                    }))
                    .unwrap();
                    store.set(config.clone()).unwrap();
                    let loaded = read();
                    let encoded = serde_json::to_value(&loaded).unwrap();
                    for key in ["standardFont", "passwordFont"] {
                        assert_eq!(
                            encoded["general"][key],
                            serde_json::to_value(&config).unwrap()["general"][key]
                        );
                    }
                    assert_eq!(loaded.general.standard_font.size, 8.25);
                    assert_eq!(loaded.general.standard_font.size_unit, "pt");
                    for key in ["dataEditorFont", "dataEditorWordWrap", "fontSizes"] {
                        assert_eq!(encoded["general"][key], before["general"][key]);
                    }
                }
            }
        }
    }
    let paired = serde_json::to_value(read()).unwrap();
    let mut config = read();
    config.general.standard_font.enabled = false;
    store.set(config).unwrap();
    assert!(read().general.standard_font.underline && read().general.standard_font.strikeout);
    let mut config = read();
    config.general.standard_font = DisplayFont::default();
    store.set(config).unwrap();
    let encoded = serde_json::to_value(read()).unwrap();
    assert_eq!(
        encoded["general"]["standardFont"],
        serde_json::to_value(DisplayFont::default()).unwrap()
    );
    assert_eq!(
        encoded["general"]["passwordFont"],
        paired["general"]["passwordFont"]
    );
    let mut config = read();
    config.general.standard_font =
        serde_json::from_value(paired["general"]["standardFont"].clone()).unwrap();
    config.general.password_font = DisplayFont::default();
    store.set(config).unwrap();
    let encoded = serde_json::to_value(read()).unwrap();
    assert_eq!(
        encoded["general"]["passwordFont"],
        serde_json::to_value(DisplayFont::default()).unwrap()
    );
    assert_eq!(
        encoded["general"]["standardFont"],
        paired["general"]["standardFont"]
    );
    for key in ["dataEditorFont", "dataEditorWordWrap", "fontSizes"] {
        assert_eq!(encoded["general"][key], before["general"][key]);
    }
}
