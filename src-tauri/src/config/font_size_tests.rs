use super::*;
use serde_json::json;
use std::fs;
use tempfile::TempDir;

#[test]
fn font_units_load_legacy_integer_sizes_and_refuse_wrong_json_types() {
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("conf")).unwrap();
    for old in [
        json!({}),
        json!({"general":{}}),
        json!({"general":{
            "standardFont":{"size":18}, "passwordFont":{"size":20}, "dataEditorFont":{"size":32}
        }}),
    ] {
        fs::write(dir.path().join("conf/config.json"), old.to_string()).unwrap();
        let encoded = serde_json::to_value(
            ConfigStore::load(dir.path().to_owned())
                .unwrap()
                .get()
                .unwrap(),
        )
        .unwrap();
        for key in ["standardFont", "passwordFont", "dataEditorFont"] {
            assert_eq!(encoded["general"][key]["sizeUnit"], "px");
            let expected = old["general"][key]["size"].as_f64().unwrap_or(0.0);
            assert_eq!(encoded["general"][key]["size"].as_f64(), Some(expected));
        }
    }
    for key in ["standardFont", "passwordFont", "dataEditorFont"] {
        for invalid in [json!(null), json!(true), json!(1), json!([]), json!({})] {
            let mut general = serde_json::Map::new();
            general.insert(key.into(), json!({"sizeUnit":invalid}));
            assert!(serde_json::from_value::<GeneralSettings>(general.into()).is_err());
        }
        for invalid in [
            json!(null),
            json!(true),
            json!("8.25"),
            json!([]),
            json!({}),
        ] {
            let mut general = serde_json::Map::new();
            general.insert(key.into(), json!({"size":invalid,"sizeUnit":"pt"}));
            assert!(serde_json::from_value::<GeneralSettings>(general.into()).is_err());
        }
    }
}

#[test]
fn font_unit_normalization_covers_all_three_bounds_and_nonfinite_native_values() {
    for key in ["standardFont", "passwordFont", "dataEditorFont"] {
        let max = if key == "dataEditorFont" { 32.0 } else { 20.0 };
        for unit in ["px", "pt", "em", "PT"] {
            for size in [
                0.0_f64,
                -1.0,
                5.999,
                6.0,
                7.0,
                8.0,
                8.25,
                8.123456789,
                15.0,
                15.001,
                20.0,
                24.0,
                24.001,
                32.0,
                33.0,
            ] {
                let mut general = serde_json::Map::new();
                general.insert(key.into(), json!({"size":size,"sizeUnit":unit,"family":"custom","customFamily":"Segoe UI","bold":true,"italic":true}));
                let config =
                    normalize_config(serde_json::from_value(json!({"general":general})).unwrap());
                let encoded = serde_json::to_value(config).unwrap();
                let effective_unit = if unit == "pt" { "pt" } else { "px" };
                let valid = size == 0.0
                    || if effective_unit == "pt" {
                        (6.0..=max * 0.75).contains(&size)
                    } else {
                        size.fract() == 0.0 && (8.0..=max).contains(&size)
                    };
                assert_eq!(
                    encoded["general"][key]["size"].as_f64(),
                    Some(if valid { size } else { 0.0 })
                );
                assert_eq!(encoded["general"][key]["sizeUnit"], effective_unit);
                assert_eq!(encoded["general"][key]["customFamily"], "Segoe UI");
                assert_eq!(encoded["general"][key]["bold"], true);
                assert_eq!(encoded["general"][key]["italic"], true);
            }
        }
    }
    for size in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut config = AppConfig::default();
        for font in [
            &mut config.general.standard_font,
            &mut config.general.password_font,
        ] {
            font.size = size;
            font.size_unit = "pt".into();
        }
        config.general.data_editor_font.size = size;
        config.general.data_editor_font.size_unit = "pt".into();
        let encoded = serde_json::to_value(normalize_config(config)).unwrap();
        for key in ["standardFont", "passwordFont", "dataEditorFont"] {
            assert_eq!(encoded["general"][key]["size"].as_f64(), Some(0.0));
            assert_eq!(encoded["general"][key]["sizeUnit"], "pt");
        }
    }
}

#[test]
fn point_font_sizes_roundtrip_disable_reset_and_preserve_independent_neighbors() {
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let config = serde_json::from_value(json!({"general":{
        "standardFont":{"enabled":true,"family":"custom","customFamily":"Segoe UI","size":8.123456789,"sizeUnit":"pt"},
        "passwordFont":{"enabled":true,"family":"custom","customFamily":"Consolas","size":15,"sizeUnit":"pt","bold":true},
        "dataEditorFont":{"family":"serif","size":24,"sizeUnit":"pt","italic":true}
    }})).unwrap();
    store.set(config).unwrap();
    let read = || {
        ConfigStore::load(dir.path().to_owned())
            .unwrap()
            .get()
            .unwrap()
    };
    let first = read();
    assert_eq!(first.general.standard_font.size, 8.123456789);
    assert_eq!(first.general.password_font.size, 15.0);
    assert_eq!(first.general.data_editor_font.size, 24.0);
    let before = serde_json::to_value(&first).unwrap();
    for key in ["standardFont", "passwordFont", "dataEditorFont"] {
        assert_eq!(before["general"][key]["sizeUnit"], "pt");
    }
    let mut next = first;
    next.general.standard_font.enabled = false;
    store.set(next).unwrap();
    let mut next = read();
    assert!(!next.general.standard_font.enabled);
    assert_eq!(next.general.standard_font.size, 8.123456789);
    assert_eq!(next.general.standard_font.size_unit, "pt");
    next.general.standard_font = DisplayFont::default();
    next.general.password_font.size = 20.0;
    next.general.password_font.size_unit = "px".into();
    store.set(next).unwrap();
    let final_config = serde_json::to_value(read()).unwrap();
    assert_eq!(
        final_config["general"]["standardFont"],
        serde_json::to_value(DisplayFont::default()).unwrap()
    );
    assert_eq!(
        final_config["general"]["passwordFont"]["size"].as_f64(),
        Some(20.0)
    );
    assert_eq!(final_config["general"]["passwordFont"]["sizeUnit"], "px");
    for key in ["dataEditorFont", "fontSizes", "density"] {
        assert_eq!(final_config["general"][key], before["general"][key]);
    }
}
