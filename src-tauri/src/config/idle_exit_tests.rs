use super::*;
use serde_json::json;

#[test]
fn idle_exit_defaults_and_all_boolean_policies_survive_native_disk_reload() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::load(dir.path().to_owned()).unwrap();
    let defaults = store.get().unwrap().security;
    assert_eq!(defaults.lock_after_global_seconds, 0);
    assert!(!defaults.exit_instead_of_locking_after_time);
    assert!(!defaults.always_exit_instead_of_locking);
    for seconds in [0, 1, 86_400] {
        for after in [false, true] {
            for always in [false, true] {
                let mut cfg = store.get().unwrap();
                cfg.security.lock_after_global_seconds = seconds;
                cfg.security.exit_instead_of_locking_after_time = after;
                cfg.security.always_exit_instead_of_locking = always;
                store.set(cfg).unwrap();
                let loaded = ConfigStore::load(dir.path().to_owned()).unwrap();
                assert_eq!(
                    loaded.idle_lock_preferences().unwrap(),
                    (seconds, after, always)
                );
            }
        }
    }
}

#[test]
fn numeric_seconds_accept_integral_decimal_exponent_and_cap_without_dropping_valid_flags() {
    for (raw, expected) in [
        ("0", 0),
        ("1.0", 1),
        ("1e3", 1000),
        ("86400", 86400),
        ("86401", 86400),
        ("1e100", 86400),
        ("-1", 0),
        ("0.1", 0),
        ("null", 0),
        ("\"1\"", 0),
        ("true", 0),
        ("[]", 0),
        ("{}", 0),
    ] {
        let cfg: AppConfig = serde_json::from_str(&format!("{{\"security\":{{\"lockAfterGlobalSeconds\":{raw},\"alwaysExitInsteadOfLocking\":true}}}}")).unwrap();
        assert_eq!(cfg.security.lock_after_global_seconds, expected, "{raw}");
        assert!(cfg.security.always_exit_instead_of_locking);
    }
}

#[test]
fn malformed_exit_flags_use_disabled_defaults_and_preserve_other_valid_security_settings() {
    for key in [
        "exitInsteadOfLockingAfterTime",
        "alwaysExitInsteadOfLocking",
    ] {
        for invalid in [json!(null), json!(1), json!("true"), json!([]), json!({})] {
            let mut value = json!({"security":{"lockAfterGlobalSeconds":120,"exitInsteadOfLockingAfterTime":true,"alwaysExitInsteadOfLocking":true,"lockOnSuspend":true}});
            value["security"][key] = invalid;
            let cfg: AppConfig = serde_json::from_value(value).unwrap();
            let value = serde_json::to_value(cfg).unwrap();
            assert_eq!(value["security"][key], false);
            assert_eq!(value["security"]["lockAfterGlobalSeconds"], 120);
            assert_eq!(value["security"]["lockOnSuspend"], true);
        }
    }
}
