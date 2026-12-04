use super::*;
use serde_json::json;
use std::fs;
use tempfile::TempDir;

#[test]
fn local_font_legacy_defaults_and_strict_json_shapes_cover_all_three_preferences() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [
        json!({}),
        json!({"general":{}}),
        json!({"general":{
            "standardFont":{"family":"mono"}, "passwordFont":{"family":"serif"},
            "dataEditorFont":{"family":"sans"}
        }}),
    ] {
        fs::write(dir.path().join("conf/config.json"), old.to_string()).unwrap();
        let config = ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        let encoded = serde_json::to_value(config).unwrap();
        for key in ["standardFont", "passwordFont", "dataEditorFont"] {
            assert_eq!(encoded["general"][key]["customFamily"], "");
        }
    }
    for key in ["standardFont", "passwordFont", "dataEditorFont"] {
        for invalid in [json!(null), json!(true), json!(1), json!([]), json!({})] {
            let mut general = serde_json::Map::new();
            general.insert(key.into(), json!({"customFamily":invalid}));
            assert!(serde_json::from_value::<GeneralSettings>(general.into()).is_err());
        }
    }
}

#[test]
fn local_font_native_normalization_retains_unicode_and_matches_utf16_limits() {
    for (source, expected) in [
        ("  Segoe UI  ".into(), "Segoe UI".into()),
        (
            "\u{a0}\u{1680}\u{2000}\u{202f}\u{205f}\u{3000}\u{feff}思源宋体\u{feff}".into(),
            "思源宋体".into(),
        ),
        ("A😀B".into(), "A😀B".into()),
        ("x".repeat(128), "x".repeat(128)),
        ("😀".repeat(64), "😀".repeat(64)),
        ("x".repeat(129), String::new()),
        ("😀".repeat(65), String::new()),
        ("bad\nname".into(), String::new()),
        ("bad\tname".into(), String::new()),
        ("bad\0name".into(), String::new()),
        ("bad\u{85}name".into(), String::new()),
        ("bad\u{2028}name".into(), String::new()),
        ("bad\u{2029}name".into(), String::new()),
        ("   ".into(), String::new()),
        ("A, serif; color:red".into(), "A, serif; color:red".into()),
    ] {
        let mut config = AppConfig::default();
        for font in [
            &mut config.general.standard_font,
            &mut config.general.password_font,
        ] {
            font.family = "custom".into();
            font.custom_family = source.clone();
        }
        config.general.data_editor_font.family = "custom".into();
        config.general.data_editor_font.custom_family = source;
        let encoded = serde_json::to_value(normalize_config(config)).unwrap();
        for key in ["standardFont", "passwordFont", "dataEditorFont"] {
            assert_eq!(encoded["general"][key]["family"], "custom");
            assert_eq!(encoded["general"][key]["customFamily"], expected);
        }
    }
}

#[test]
fn local_font_saved_names_disable_and_reset_preserve_independent_neighbors() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let config = serde_json::from_value(json!({"general":{
        "standardFont":{"enabled":true,"family":"custom","customFamily":"Segoe UI","size":18},
        "passwordFont":{"enabled":true,"family":"custom","customFamily":"Consolas","size":20,"bold":true},
        "dataEditorFont":{"family":"custom","customFamily":"思源宋体","size":32,"italic":true}
    }})).unwrap();
    store.set(config).unwrap();
    let read = || {
        ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap()
    };
    let first = read();
    assert_eq!(first.general.standard_font.custom_family, "Segoe UI");
    assert_eq!(first.general.password_font.custom_family, "Consolas");
    assert_eq!(first.general.data_editor_font.custom_family, "思源宋体");
    let before = serde_json::to_value(&first).unwrap();
    let mut disabled = first;
    disabled.general.standard_font.enabled = false;
    store.set(disabled).unwrap();
    let mut loaded = read();
    assert!(!loaded.general.standard_font.enabled);
    assert_eq!(loaded.general.standard_font.custom_family, "Segoe UI");
    loaded.general.standard_font = DisplayFont::default();
    store.set(loaded).unwrap();
    let final_config = serde_json::to_value(read()).unwrap();
    assert_eq!(
        final_config["general"]["standardFont"],
        serde_json::to_value(DisplayFont::default()).unwrap()
    );
    for key in ["passwordFont", "dataEditorFont", "fontSizes", "density"] {
        assert_eq!(final_config["general"][key], before["general"][key]);
    }
}
