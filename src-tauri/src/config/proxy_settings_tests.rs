use super::store::ConfigStore;
use super::{normalize_config, AppConfig, ProxySettings};
use tempfile::TempDir;

#[test]
fn proxy_defaults_follow_keepass_ace_integration() {
    let proxy = ProxySettings::default();
    assert_eq!(proxy.mode, "system");
    assert_eq!(proxy.auth_type, "auto");
    assert!(proxy.address.is_empty());
    assert!(proxy.port.is_empty());
    assert!(proxy.user_name.is_empty());
    assert!(proxy.password.is_empty());

    // Configs saved before proxy support existed deserialize with the same
    // defaults instead of failing or dropping the section.
    let config: AppConfig = serde_json::from_str(r#"{"integration":{"urlOverride":"x"}}"#).unwrap();
    assert_eq!(config.integration.proxy, ProxySettings::default());
    let wire = serde_json::to_value(&config.integration).unwrap();
    assert_eq!(wire["proxy"]["mode"], "system");
    assert_eq!(wire["proxy"]["authType"], "auto");
}

#[test]
fn proxy_normalization_clamps_modes_and_preserves_password_bytes() {
    let mut config = AppConfig::default();
    config.integration.proxy = ProxySettings {
        mode: "  Manual ".into(),
        address: "  proxy.local ".into(),
        port: " 8080 ".into(),
        auth_type: " MANUAL ".into(),
        user_name: " alice ".into(),
        password: "  p@ss ".into(),
    };
    let normalized = normalize_config(config).integration.proxy;
    assert_eq!(normalized.mode, "manual");
    assert_eq!(normalized.address, "proxy.local");
    assert_eq!(normalized.port, "8080");
    assert_eq!(normalized.auth_type, "manual");
    assert_eq!(normalized.user_name, "alice");
    // Password whitespace (and any non-empty value) is significant.
    assert_eq!(normalized.password, "  p@ss ");

    let mut unknown = AppConfig::default();
    unknown.integration.proxy.mode = "socks".into();
    unknown.integration.proxy.auth_type = "ntlm".into();
    let normalized = normalize_config(unknown).integration.proxy;
    assert_eq!(normalized.mode, "system");
    assert_eq!(normalized.auth_type, "auto");
}

#[test]
fn proxy_secret_is_protected_masked_kept_and_cleared() {
    // Same headless keyring gate as the remote credential persistence tests.
    if let Err(e) =
        crate::platform::remote_secret::store("probe", "secpivot-test://proxy-store-probe")
    {
        eprintln!("credential store unavailable, skipping: {e}");
        return;
    }
    let dir = TempDir::new().unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    let mut config = AppConfig::default();
    config.integration.proxy = ProxySettings {
        mode: "manual".into(),
        address: "proxy.local".into(),
        port: "8080".into(),
        auth_type: "manual".into(),
        user_name: "alice".into(),
        password: "proxy-s3cret".into(),
    };
    let echoed = store.set(config).unwrap();

    // Persisted file carries only the protected representation; both IPC
    // snapshots (get_masked and the set echo) blank the password.
    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(!text.contains("proxy-s3cret"));
    assert!(text.contains("\"userName\": \"alice\""));
    assert!(echoed.integration.proxy.password.is_empty());
    assert!(store
        .get_masked()
        .unwrap()
        .integration
        .proxy
        .password
        .is_empty());
    // Backend resolves the real value and reports presence.
    assert_eq!(store.proxy_settings().unwrap().password, "proxy-s3cret");
    assert!(store.proxy_secret_presence().unwrap());
    assert!(!store.proxy_password_unreadable());

    // Reload decrypts from disk.
    let reloaded = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    assert_eq!(reloaded.proxy_settings().unwrap().password, "proxy-s3cret");

    // Placeholder-keep: an empty incoming password keeps the stored one.
    let mut incoming = reloaded.get_masked().unwrap();
    incoming.integration.proxy.password.clear();
    reloaded.set(incoming).unwrap();
    assert_eq!(reloaded.proxy_settings().unwrap().password, "proxy-s3cret");

    // A new non-empty value replaces it.
    let mut replacement = reloaded.get_masked().unwrap();
    replacement.integration.proxy.password = "new-proxy-secret".into();
    reloaded.set(replacement).unwrap();
    assert_eq!(
        reloaded.proxy_settings().unwrap().password,
        "new-proxy-secret"
    );

    // Explicit clear wipes memory and config reference.
    let cleared = reloaded.clear_proxy_secret().unwrap();
    assert!(cleared.password.is_empty());
    assert!(!reloaded.proxy_secret_presence().unwrap());
    let text = std::fs::read_to_string(dir.path().join("conf").join("config.json")).unwrap();
    assert!(!text.contains("new-proxy-secret"));
}

#[test]
fn unresolvable_proxy_reference_is_reported_unreadable_not_plaintext() {
    let dir = TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join("conf")).unwrap();
    std::fs::write(
        dir.path().join("conf").join("config.json"),
        r#"{"integration":{"proxy":{"mode":"manual","address":"proxy.local","port":"8080","authType":"manual","userName":"u","password":"keyring1:secpivot-test://missing-proxy-secret"}}}"#,
    )
    .unwrap();
    let store = ConfigStore::load(dir.path().to_path_buf()).unwrap();
    // The raw reference never becomes a credential and is flagged for the UI.
    assert!(store.proxy_settings().unwrap().password.is_empty());
    assert!(!store.proxy_secret_presence().unwrap());
    assert!(store.proxy_password_unreadable());
    assert!(!store
        .get_masked()
        .unwrap()
        .integration
        .proxy
        .password
        .contains("keyring1:"));
}
