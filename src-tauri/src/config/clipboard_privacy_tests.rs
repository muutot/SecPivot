use super::*;
use serde_json::json;

#[test]
fn legacy_partial_and_invalid_privacy_values_keep_true_defaults() {
    for value in [
        json!({}),
        json!({"security":{}}),
        json!({"security":{"clipboardClearSeconds":0}}),
    ] {
        let cfg: AppConfig = serde_json::from_value(value).unwrap();
        assert!(cfg.security.clipboard_no_persist);
        assert!(cfg.security.use_clipboard_viewer_ignore_format);
    }
    for field in ["clipboardNoPersist", "useClipboardViewerIgnoreFormat"] {
        for invalid in [
            json!(null),
            json!(0),
            json!(1),
            json!("false"),
            json!([]),
            json!({}),
        ] {
            let mut value = json!({"security":{"clipboardNoPersist":false,"useClipboardViewerIgnoreFormat":false,"clipboardClearSeconds":0,"clearOnLock":false}});
            value["security"][field] = invalid;
            let cfg: AppConfig = serde_json::from_value(value).unwrap();
            let normalized = serde_json::to_value(cfg).unwrap();
            assert_eq!(normalized["security"][field], true);
            let other = if field == "clipboardNoPersist" {
                "useClipboardViewerIgnoreFormat"
            } else {
                "clipboardNoPersist"
            };
            assert_eq!(normalized["security"][other], false);
            assert_eq!(normalized["security"]["clipboardClearSeconds"], 0);
            assert_eq!(normalized["security"]["clearOnLock"], false);
        }
    }
}

#[test]
fn saved_privacy_combinations_survive_native_disk_reload_and_scalar_projection() {
    let dir = tempfile::tempdir().unwrap();
    let conf = dir.path().join("conf");
    std::fs::create_dir_all(&conf).unwrap();
    std::fs::write(
        conf.join("config.json"),
        r#"{"security":{"clipboardClearSeconds":0}}"#,
    )
    .unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let (privacy, seconds) = store.clipboard_preferences().unwrap();
    assert_eq!(
        privacy,
        crate::platform::clipboard::ClipboardPrivacy::default()
    );
    assert_eq!(seconds, 0);
    for no_persist in [false, true] {
        for viewer_ignore in [false, true] {
            for seconds in [0, 20, 300] {
                let mut cfg = store.get().unwrap();
                cfg.security.clipboard_no_persist = no_persist;
                cfg.security.use_clipboard_viewer_ignore_format = viewer_ignore;
                cfg.security.clipboard_clear_seconds = seconds;
                store.set(cfg).unwrap();
                let loaded = ConfigStore::load(dir.path().to_owned()).unwrap();
                let (privacy, saved_seconds) = loaded.clipboard_preferences().unwrap();
                assert_eq!(
                    privacy,
                    crate::platform::clipboard::ClipboardPrivacy {
                        no_persist,
                        viewer_ignore
                    }
                );
                assert_eq!(saved_seconds, seconds as u64);
                let saved: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(loaded.config_path()).unwrap()).unwrap();
                assert_eq!(saved["security"]["clipboardNoPersist"], no_persist);
                assert_eq!(
                    saved["security"]["useClipboardViewerIgnoreFormat"],
                    viewer_ignore
                );
            }
        }
    }
}
