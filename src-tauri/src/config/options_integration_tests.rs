use super::*;
use serde_json::{json, Value};

#[test]
fn save_directory_independent_unicode_and_path_corpus_survives_actual_config_reload() {
    let corpus: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/options-save-directory.json"
    ))
    .unwrap();
    let directory = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(directory.path().join("conf")).unwrap();
    let path = directory.path().join("conf/config.json");
    let cases = corpus["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 101);
    for case in cases {
        let raw = json!({"general":{"showImportStatusDialog":true},
            "database":{"fileSaveAsDirectory":case["input"]}});
        std::fs::write(&path, serde_json::to_vec(&raw).unwrap()).unwrap();
        let store = ConfigStore::load(directory.path().to_owned()).unwrap();
        let mut config = store.get().unwrap();
        assert_eq!(
            config.database.file_save_as_directory,
            case["expected"].as_str().unwrap(),
            "{}",
            case["name"]
        );
        assert!(config.general.show_import_status_dialog);
        config.general.show_import_status_dialog = false;
        store.set(config).unwrap();
        let loaded = ConfigStore::load(directory.path().to_owned())
            .unwrap()
            .get()
            .unwrap();
        assert_eq!(
            loaded.database.file_save_as_directory,
            case["expected"].as_str().unwrap(),
            "{}",
            case["name"]
        );
        assert!(!loaded.general.show_import_status_dialog);
    }
}

#[test]
fn legacy_and_invalid_import_status_fields_default_safely_without_resetting_valid_directory() {
    for raw in [json!({}), json!({"general":{},"database":{}})] {
        let config: AppConfig = serde_json::from_value(raw).unwrap();
        assert!(!config.general.show_import_status_dialog);
        assert!(config.database.file_save_as_directory.is_empty());
    }
    for invalid in [Value::Null, json!(0), json!("true"), json!([]), json!({})] {
        let config: AppConfig = serde_json::from_value(json!({
            "general":{"showImportStatusDialog":invalid},
            "database":{"fileSaveAsDirectory":"C:\\synthetic vaults"}
        }))
        .unwrap();
        assert!(!config.general.show_import_status_dialog);
        assert_eq!(
            config.database.file_save_as_directory,
            "C:\\synthetic vaults"
        );
    }
}

#[test]
fn option_batch_defaults_and_independent_boolean_writes_survive_native_reload() {
    let fields = [
        ("general", "quickFindSearchInPasswords", false),
        ("general", "quickFindDerefData", false),
        ("general", "minimizeAfterClipboardCopy", false),
        ("general", "alternatingRowColors", false),
        ("general", "entryListAutoResizeColumns", false),
        ("general", "disableSaveIfNotModified", false),
        ("general", "hideCloseDatabaseButton", true),
        ("general", "entrySelGroupSel", true),
        ("general", "showDbMaintenanceResultsDialog", true),
        ("general", "dataEditorWordWrap", true),
        ("general", "showImportStatusDialog", false),
        ("integration", "checkHotKeys", true),
        ("security", "clipboardClearOnExit", true),
    ];
    let directory = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(directory.path().to_owned()).unwrap();
    let baseline = serde_json::to_value(store.get().unwrap()).unwrap();
    for (section, key, expected) in fields {
        assert_eq!(baseline[section][key], expected, "{section}.{key}");
        let mut changed = baseline.clone();
        changed[section][key] = json!(!expected);
        store.set(serde_json::from_value(changed).unwrap()).unwrap();
        let loaded = serde_json::to_value(
            ConfigStore::load(directory.path().to_owned())
                .unwrap()
                .get()
                .unwrap(),
        )
        .unwrap();
        for (other_section, other_key, other_default) in fields {
            assert_eq!(
                loaded[other_section][other_key],
                if (section, key) == (other_section, other_key) {
                    !expected
                } else {
                    other_default
                },
                "{section}.{key} changed {other_section}.{other_key}"
            );
        }
    }
}

#[test]
fn grouping_legacy_migration_and_editor_font_ranges_preserve_explicit_options() {
    for (legacy, expected) in [(true, "auto"), (false, "off")] {
        let config = normalize_config(
            serde_json::from_value(json!({"general":{"showGroupSeparators":legacy}})).unwrap(),
        );
        assert_eq!(
            serde_json::to_value(config).unwrap()["general"]["listGrouping"],
            expected
        );
    }
    for (mode, separators) in [("auto", true), ("on", true), ("off", false)] {
        let config = normalize_config(
            serde_json::from_value(
                json!({"general":{"listGrouping":mode,"showGroupSeparators":false}}),
            )
            .unwrap(),
        );
        let encoded = serde_json::to_value(config).unwrap();
        assert_eq!(encoded["general"]["listGrouping"], mode);
        assert_eq!(encoded["general"]["showGroupSeparators"], separators);
    }
    for (family, expected_family) in [
        ("default", "default"),
        ("mono", "mono"),
        ("sans", "sans"),
        ("serif", "serif"),
        ("url(synthetic.invalid)", "default"),
    ] {
        for (size, expected_size) in [(-1, 0), (0, 0), (7, 0), (8, 8), (32, 32), (33, 0)] {
            let config = normalize_config(serde_json::from_value(json!({"general":{"dataEditorFont":{"family":family,"size":size,"bold":true,"italic":true}}})).unwrap());
            let font = config.general.data_editor_font;
            assert_eq!(font.family, expected_family);
            assert_eq!(font.size, f64::from(expected_size));
            assert!(font.bold);
            assert!(font.italic);
        }
    }
}
