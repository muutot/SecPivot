//! TLS trust and outbound proxy configuration shared by every `reqwest`
//! client.
//!
//! TLS: `reqwest` 0.13's `rustls` feature selects `rustls-platform-verifier`
//! when no explicit roots are configured. On Android that verifier needs JNI
//! plus a Kotlin component that Tauri does not ship, so the first handshake
//! panics with "Expect rustls-platform-verifier to be initialized" and takes
//! down the client's event loop. Supplying an explicit Mozilla root bundle
//! switches `reqwest` to the webpki verifier and never touches the platform
//! verifier.
//!
//! Consequence: user-installed enterprise CAs are not trusted on Android. That
//! is the deliberate trade-off for a client that can connect at all; revisit if
//! Android ever initializes the platform verifier for us.
//!
//! Proxy: mirrors KeePass `AceIntegration.ProxyType / ProxyAddress / ProxyPort
//! / ProxyAuthType / ProxyUserName / ProxyPassword` and
//! `IOConnection.GetWebProxyServer` / `AssignCredentials` as closely as the
//! HTTP stack allows. See `docs/KEEPASS-PROXY-SETTINGS.md` for the mapping and
//! the documented platform limits (OS default credentials and NTLM are not
//! implemented by `reqwest`).

use crate::config::ProxySettings;

/// Apply the Android trust overrides to an async client builder. Desktop and
/// iOS keep the platform verifier.
pub(crate) fn client_builder(builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
    #[cfg(target_os = "android")]
    {
        builder.tls_certs_only(android_roots())
    }
    #[cfg(not(target_os = "android"))]
    {
        builder
    }
}

/// Blocking-client counterpart of [`client_builder`] (S3 / WebDAV transports).
pub(crate) fn blocking_client_builder(
    builder: reqwest::blocking::ClientBuilder,
) -> reqwest::blocking::ClientBuilder {
    #[cfg(target_os = "android")]
    {
        builder.tls_certs_only(android_roots())
    }
    #[cfg(not(target_os = "android"))]
    {
        builder
    }
}

#[cfg(target_os = "android")]
fn android_roots() -> impl Iterator<Item = reqwest::Certificate> {
    webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .filter_map(|der| reqwest::Certificate::from_der(der.as_ref()).ok())
}

/// Resolved proxy authentication. `Default` means KeePass's
/// `CredentialCache.DefaultCredentials`; `reqwest` has no OS default
/// credential provider, so the plan keeps the intent (affecting cache keys and
/// documentation) while the client applies no explicit credentials.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum ProxyAuth {
    None,
    Default,
    Manual { username: String, password: String },
}

impl std::fmt::Debug for ProxyAuth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::None => f.write_str("None"),
            Self::Default => f.write_str("Default"),
            Self::Manual { username, .. } => f
                .debug_struct("Manual")
                .field("username", username)
                .finish_non_exhaustive(),
        }
    }
}

/// Outbound proxy decision for one client build.
///
/// - `Direct`: KeePass `ProxyServerType.None` (`no_proxy()`; environment and
///   OS proxy settings are ignored).
/// - `System`: use the platform's automatic system proxy (Windows registry is
///   resolved to `Explicit` before this variant; elsewhere relies on
///   `reqwest`'s `system-proxy` support).
/// - `Explicit`: a manual proxy URL, with resolved authentication.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum ProxyPlan {
    Direct,
    System { auth: ProxyAuth },
    Explicit { url: String, auth: ProxyAuth },
}

impl std::fmt::Debug for ProxyPlan {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Direct => f.write_str("Direct"),
            Self::System { auth } => f.debug_struct("System").field("auth", auth).finish(),
            Self::Explicit { url, auth } => f
                .debug_struct("Explicit")
                .field("url", url)
                .field("auth", auth)
                .finish(),
        }
    }
}

/// Resolve KeePass's `ProxyAuthType` (`None`, `Default`, `Manual`, `Auto`).
/// `Auto` is the default/upgrade state: it resolves to `Manual` when a user
/// name or password is present and to `Default` otherwise, exactly like
/// `IOConnection.AssignCredentials`.
pub(crate) fn resolve_proxy_auth(settings: &ProxySettings) -> ProxyAuth {
    match settings.auth_type.trim().to_ascii_lowercase().as_str() {
        "none" => ProxyAuth::None,
        "default" => ProxyAuth::Default,
        "manual" => manual_auth(&settings.user_name, &settings.password),
        // "auto" and any legacy/unknown value: KeePass's upgrade default.
        _ => {
            if !settings.user_name.is_empty() || !settings.password.is_empty() {
                manual_auth(&settings.user_name, &settings.password)
            } else {
                ProxyAuth::Default
            }
        }
    }
}

fn manual_auth(username: &str, password: &str) -> ProxyAuth {
    if username.is_empty() && password.is_empty() {
        ProxyAuth::None
    } else {
        ProxyAuth::Manual {
            username: username.to_owned(),
            password: password.to_owned(),
        }
    }
}

/// Build the manual proxy URL the way `IOConnection.GetWebProxyServer` builds
/// `new WebProxy(address, port)`:
/// - empty address → `None` (caller falls back to the system proxy);
/// - scheme-less address gets `http://` (the WinINET/.NET default proxy scheme);
/// - non-empty port must parse as a valid TCP port (1–65535), otherwise the
///   official code warns and falls back to the system proxy;
/// - any path/query/fragment on the address is dropped (WebProxy keeps host
///   and port only).
pub(crate) fn manual_proxy_url(address: &str, port: &str) -> Option<String> {
    let address = address.trim();
    if address.is_empty() {
        return None;
    }
    let candidate = if address.contains("://") {
        address.to_owned()
    } else {
        format!("http://{address}")
    };
    let mut url = url::Url::parse(&candidate).ok()?;
    if url.host_str().is_none() {
        return None;
    }
    if !port.trim().is_empty() {
        let parsed: u16 = port.trim().parse().ok()?;
        if parsed == 0 {
            return None;
        }
        url.set_port(Some(parsed)).ok()?;
    }
    url.set_path("");
    url.set_query(None);
    url.set_fragment(None);
    Some(url.as_str().trim_end_matches('/').to_owned())
}

/// Pure proxy plan builder, parameterized by the detected system proxy URL so
/// both Windows registry behavior and fallback paths are unit-testable.
pub(crate) fn proxy_plan_with_system(
    settings: &ProxySettings,
    system_url: Option<String>,
) -> ProxyPlan {
    let mode = settings.mode.trim().to_ascii_lowercase();
    let mode = mode.as_str();
    if mode == "none" {
        return ProxyPlan::Direct;
    }
    let auth = resolve_proxy_auth(settings);
    if mode == "manual" {
        if let Some(url) = manual_proxy_url(&settings.address, &settings.port) {
            return ProxyPlan::Explicit { url, auth };
        }
        // Empty or unparseable manual address/port: KeePass warns and falls
        // back to the system proxy rather than silently going direct.
    }
    match system_url {
        Some(url) => ProxyPlan::Explicit { url, auth },
        None => ProxyPlan::System { auth },
    }
}

/// Resolve the plan from saved settings and the live system proxy.
pub(crate) fn proxy_plan(settings: &ProxySettings) -> ProxyPlan {
    proxy_plan_with_system(settings, system_proxy_url())
}

/// Stable cache key for a plan. The proxy password contributes only its
/// SHA-256 digest, so secret material never sits in cache keys or logs.
impl ProxyPlan {
    pub(crate) fn cache_key(&self) -> String {
        match self {
            Self::Direct => "direct".to_owned(),
            Self::System { auth } => format!("system|{}", auth_cache_key(auth)),
            Self::Explicit { url, auth } => format!("explicit|{url}|{}", auth_cache_key(auth)),
        }
    }

    /// Whether the plan disables every proxy (KeePass `ProxyServerType.None`).
    #[cfg(test)]
    pub(crate) fn is_direct(&self) -> bool {
        matches!(self, Self::Direct)
    }
}

fn auth_cache_key(auth: &ProxyAuth) -> String {
    match auth {
        ProxyAuth::None => "none".to_owned(),
        ProxyAuth::Default => "default".to_owned(),
        ProxyAuth::Manual { username, password } => {
            let digest = crate::crypto::hex(&crate::crypto::sha256_bytes(password.as_bytes()));
            format!("manual|{}:{username}|{digest}", username.len())
        }
    }
}

/// Apply a proxy plan to an async client builder. Errors are configuration
/// errors (an invalid manual proxy URL), never secret-bearing.
pub(crate) fn apply_proxy_to_builder(
    builder: reqwest::ClientBuilder,
    plan: &ProxyPlan,
) -> Result<reqwest::ClientBuilder, String> {
    match plan {
        ProxyPlan::Direct => Ok(builder.no_proxy()),
        // Left to reqwest's system-proxy auto detection (environment variables
        // and OS settings). Explicit credentials on a system proxy only work
        // when an explicit URL was resolved (Windows registry path).
        ProxyPlan::System { .. } => Ok(builder),
        ProxyPlan::Explicit { url, auth } => {
            let proxy =
                reqwest::Proxy::all(url).map_err(|e| format!("无效的代理地址 {url}: {e}"))?;
            let proxy = match auth {
                ProxyAuth::Manual { username, password } => proxy.basic_auth(username, password),
                ProxyAuth::None | ProxyAuth::Default => proxy,
            };
            Ok(builder.proxy(proxy))
        }
    }
}

/// Blocking-client counterpart of [`apply_proxy_to_builder`].
pub(crate) fn apply_proxy_to_blocking_builder(
    builder: reqwest::blocking::ClientBuilder,
    plan: &ProxyPlan,
) -> Result<reqwest::blocking::ClientBuilder, String> {
    match plan {
        ProxyPlan::Direct => Ok(builder.no_proxy()),
        ProxyPlan::System { .. } => Ok(builder),
        ProxyPlan::Explicit { url, auth } => {
            let proxy =
                reqwest::Proxy::all(url).map_err(|e| format!("无效的代理地址 {url}: {e}"))?;
            let proxy = match auth {
                ProxyAuth::Manual { username, password } => proxy.basic_auth(username, password),
                ProxyAuth::None | ProxyAuth::Default => proxy,
            };
            Ok(builder.proxy(proxy))
        }
    }
}

/// Windows system proxy for https targets, as `http://host:port`, read from the
/// WinINET Internet Settings registry hive (the same source .NET/KeePass
/// uses). Returns `None` when the system proxy is disabled or cannot be parsed.
#[cfg(windows)]
pub(crate) fn system_proxy_url() -> Option<String> {
    use std::ptr;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE,
        RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
    };

    fn u16z(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let mut hkey: HKEY = ptr::null_mut();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            u16z("Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings").as_ptr(),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        )
    };
    if status != 0 {
        return None;
    }
    let mut enabled: u32 = 0;
    let mut len = std::mem::size_of::<u32>() as u32;
    let ok = unsafe {
        RegGetValueW(
            hkey,
            ptr::null(),
            u16z("ProxyEnable").as_ptr(),
            RRF_RT_REG_DWORD,
            ptr::null_mut(),
            &mut enabled as *mut u32 as *mut _,
            &mut len,
        )
    };
    if ok != 0 || enabled == 0 {
        unsafe { RegCloseKey(hkey) };
        return None;
    }
    let mut buf = [0u16; 1024];
    len = (buf.len() * 2) as u32;
    let ok = unsafe {
        RegGetValueW(
            hkey,
            ptr::null(),
            u16z("ProxyServer").as_ptr(),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            buf.as_mut_ptr() as *mut _,
            &mut len,
        )
    };
    unsafe { RegCloseKey(hkey) };
    if ok != 0 {
        return None;
    }
    let raw = String::from_utf16_lossy(&buf[..len as usize / 2]);
    parse_proxy_server(raw.trim_end_matches('\0')).map(|p| format!("http://{p}"))
}

#[cfg(not(windows))]
pub(crate) fn system_proxy_url() -> Option<String> {
    None
}

/// Parse a WinINET `ProxyServer` value: plain `host:port`, scheme-qualified
/// `http=host:port;https=host:port;…`, or default-plus-`secure=` form
/// `host:port;secure=host:port`. Returns the proxy for https traffic.
#[cfg(any(windows, test))]
pub(crate) fn parse_proxy_server(raw: &str) -> Option<String> {
    let parts: Vec<&str> = raw
        .split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() {
        return None;
    }
    let picked = if parts
        .iter()
        .any(|p| p.starts_with("https=") || p.starts_with("http="))
    {
        parts
            .iter()
            .find_map(|part| part.strip_prefix("https="))
            .or_else(|| parts.iter().find_map(|part| part.strip_prefix("http=")))
    } else if parts.iter().any(|p| p.starts_with("secure=")) {
        parts.iter().find_map(|part| part.strip_prefix("secure="))
    } else if !parts[0].contains('=') {
        Some(parts[0])
    } else {
        None
    };
    picked
        .map(|value| value.strip_prefix("http://").unwrap_or(value))
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manual(address: &str, port: &str, auth_type: &str, user: &str, pw: &str) -> ProxySettings {
        ProxySettings {
            mode: "manual".into(),
            address: address.into(),
            port: port.into(),
            auth_type: auth_type.into(),
            user_name: user.into(),
            password: pw.into(),
        }
    }

    #[test]
    fn default_settings_resolve_to_system_mode() {
        let settings = ProxySettings::default();
        assert_eq!(settings.mode, "system");
        assert_eq!(settings.auth_type, "auto");
        assert_eq!(
            proxy_plan_with_system(&settings, Some("http://sys:3128".into())),
            ProxyPlan::Explicit {
                url: "http://sys:3128".into(),
                auth: ProxyAuth::Default,
            }
        );
    }

    #[test]
    fn none_mode_disables_proxy_and_ignores_credentials() {
        let settings = ProxySettings {
            mode: "none".into(),
            address: "proxy.local".into(),
            port: "8080".into(),
            auth_type: "manual".into(),
            user_name: "u".into(),
            password: "p".into(),
        };
        assert!(proxy_plan_with_system(&settings, Some("http://sys:3128".into())).is_direct());
    }

    #[test]
    fn manual_mode_builds_address_and_port_like_keepass() {
        let settings = manual("proxy.local", "8080", "none", "", "");
        assert_eq!(
            proxy_plan_with_system(&settings, None),
            ProxyPlan::Explicit {
                url: "http://proxy.local:8080".into(),
                auth: ProxyAuth::None,
            }
        );
        let with_scheme = manual("https://proxy.local", "443", "none", "", "");
        assert_eq!(
            proxy_plan_with_system(&with_scheme, None),
            ProxyPlan::Explicit {
                // url::Url normalizes away the scheme's default port.
                url: "https://proxy.local".into(),
                auth: ProxyAuth::None,
            }
        );
        let with_explicit_port = manual("https://proxy.local", "8443", "none", "", "");
        assert_eq!(
            proxy_plan_with_system(&with_explicit_port, None),
            ProxyPlan::Explicit {
                url: "https://proxy.local:8443".into(),
                auth: ProxyAuth::None,
            }
        );
    }

    #[test]
    fn manual_empty_or_invalid_address_port_falls_back_to_system() {
        let system = Some("http://sys:3128".to_owned());
        // Empty address falls back to the system proxy (IOConnection).
        let empty = manual("", "8080", "none", "", "");
        assert_eq!(
            proxy_plan_with_system(&empty, system.clone()),
            ProxyPlan::Explicit {
                url: "http://sys:3128".into(),
                auth: ProxyAuth::None,
            }
        );
        // Invalid port (the official code warns and falls back).
        for bad_port in ["abc", "0", "70000"] {
            let invalid = manual("proxy.local", bad_port, "none", "", "");
            assert_eq!(
                proxy_plan_with_system(&invalid, system.clone()),
                ProxyPlan::Explicit {
                    url: "http://sys:3128".into(),
                    auth: ProxyAuth::None,
                }
            );
        }
        // No system proxy: system plan delegated to reqwest auto detection.
        let fallback = manual("", "", "none", "", "");
        assert_eq!(
            proxy_plan_with_system(&fallback, None),
            ProxyPlan::System {
                auth: ProxyAuth::None,
            }
        );
    }

    #[test]
    fn manual_auth_resolution_matches_keepass() {
        let settings = manual("proxy.local", "8080", "manual", "alice", "s3cret");
        assert_eq!(
            proxy_plan_with_system(&settings, None),
            ProxyPlan::Explicit {
                url: "http://proxy.local:8080".into(),
                auth: ProxyAuth::Manual {
                    username: "alice".into(),
                    password: "s3cret".into(),
                },
            }
        );
        // Manual credentials with both fields empty produce no credential.
        let blank = manual("proxy.local", "8080", "manual", "", "");
        assert_eq!(
            proxy_plan_with_system(&blank, None),
            ProxyPlan::Explicit {
                url: "http://proxy.local:8080".into(),
                auth: ProxyAuth::None,
            }
        );
        // Auto resolves to Manual when user or password is nonempty.
        let auto = manual("proxy.local", "8080", "auto", "alice", "");
        assert!(matches!(
            proxy_plan_with_system(&auto, None),
            ProxyPlan::Explicit {
                auth: ProxyAuth::Manual { .. },
                ..
            }
        ));
        // Auto with no credentials resolves to Default.
        let auto_blank = manual("proxy.local", "8080", "auto", "", "");
        assert_eq!(
            proxy_plan_with_system(&auto_blank, None),
            ProxyPlan::Explicit {
                url: "http://proxy.local:8080".into(),
                auth: ProxyAuth::Default,
            }
        );
        // None ignores configured username/password.
        let auth_none = manual("proxy.local", "8080", "none", "alice", "s3cret");
        assert_eq!(
            proxy_plan_with_system(&auth_none, None),
            ProxyPlan::Explicit {
                url: "http://proxy.local:8080".into(),
                auth: ProxyAuth::None,
            }
        );
    }

    #[test]
    fn credentials_apply_to_system_proxy_too() {
        let settings = ProxySettings {
            mode: "system".into(),
            auth_type: "manual".into(),
            user_name: "alice".into(),
            password: "s3cret".into(),
            ..ProxySettings::default()
        };
        assert_eq!(
            proxy_plan_with_system(&settings, Some("http://sys:3128".into())),
            ProxyPlan::Explicit {
                url: "http://sys:3128".into(),
                auth: ProxyAuth::Manual {
                    username: "alice".into(),
                    password: "s3cret".into(),
                },
            }
        );
    }

    #[test]
    fn cache_key_hides_password_and_changes_with_auth() {
        let first = proxy_plan_with_system(
            &manual("proxy.local", "8080", "manual", "alice", "s3cret"),
            None,
        );
        let second = proxy_plan_with_system(
            &manual("proxy.local", "8080", "manual", "alice", "other"),
            None,
        );
        assert!(!first.cache_key().contains("s3cret"));
        assert!(!second.cache_key().contains("other"));
        assert_ne!(first.cache_key(), second.cache_key());
        let debug = format!("{first:?}");
        assert!(!debug.contains("s3cret"));
    }

    #[test]
    fn builders_accept_every_plan() {
        let plans = [
            ProxyPlan::Direct,
            ProxyPlan::System {
                auth: ProxyAuth::Default,
            },
            ProxyPlan::Explicit {
                url: "http://proxy.local:8080".into(),
                auth: ProxyAuth::Manual {
                    username: "alice".into(),
                    password: "s3cret".into(),
                },
            },
        ];
        for plan in &plans {
            let builder = apply_proxy_to_builder(reqwest::Client::builder(), plan).unwrap();
            builder.build().unwrap();
            let builder =
                apply_proxy_to_blocking_builder(reqwest::blocking::Client::builder(), plan)
                    .unwrap();
            // Blocking build creates a runtime; keep it out of async tests (none here).
            builder.build().unwrap();
        }
    }

    #[test]
    fn parse_proxy_server_handles_wininet_forms() {
        assert_eq!(
            parse_proxy_server("127.0.0.1:51400").as_deref(),
            Some("127.0.0.1:51400")
        );
        assert_eq!(
            parse_proxy_server("host:8080;secure=10.0.0.1:8443").as_deref(),
            Some("10.0.0.1:8443")
        );
        assert_eq!(
            parse_proxy_server("http=127.0.0.1:7890;https=127.0.0.1:7891").as_deref(),
            Some("127.0.0.1:7891")
        );
        assert_eq!(
            parse_proxy_server("https=proxy.local:3128").as_deref(),
            Some("proxy.local:3128")
        );
        assert_eq!(
            parse_proxy_server("ftp=ftp.local:21;http=127.0.0.1:8080").as_deref(),
            Some("127.0.0.1:8080")
        );
        assert_eq!(
            parse_proxy_server("http://127.0.0.1:51400").as_deref(),
            Some("127.0.0.1:51400")
        );
        assert_eq!(parse_proxy_server("").as_deref(), None);
        assert_eq!(parse_proxy_server("ftp=ftp.local:21").as_deref(), None);
    }
}
