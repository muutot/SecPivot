//! Free functions shared by the vault session: entry/group id parsing,
//! recycle-bin helpers, OTP field resolution, auto-type match walking, and
//! database write / KDF / cipher / compression application (extracted from
//! mod.rs).

use super::{
    AES_KDF_ROUNDS, ARGON2_ITERATIONS, ARGON2_MEMORY_KIB, ARGON2_PARALLELISM, FIELD_HMAC_OTP,
    FIELD_KPRPC_CONFIG, FIELD_NOTES, FIELD_OTP, FIELD_PASSWORD, FIELD_STEAM_OTP,
    FIELD_STEAM_OTP_ALT, FIELD_TIME_OTP, FIELD_URL, FIELD_USERNAME, FIELD_WEBSITE_RULES,
    RESERVED_FIELDS, ROOT_GROUP_UUID,
};
use crate::crypto::otp;
use crate::platform::autotype;
use crate::util::{url_authority, url_host};
use keepass::config::{CompressionConfig, KdfConfig, OuterCipherConfig};
use keepass::db::{Entry, EntryId, EntryRef, GroupId, GroupRef, Times};
use keepass::{Database, DatabaseKey};
#[cfg(test)]
use std::io::Cursor;
use std::path::Path;
use uuid::Uuid;
use zeroize::Zeroize;
/// Wipe a secret `String` in place, then drop it (buffer is zeroed before
/// the heap allocation is freed). Best-effort: only this owned copy is
/// cleared — copies made by the OS, IPC, or `DatabaseKey` internals are
/// outside our control (`keepass` zeroizes its own key material on drop).
pub(crate) fn wipe_secret_string(secret: &mut String) {
    secret.zeroize();
}

/// Wipe a secret byte buffer in place (see `wipe_secret_string`).
pub(crate) fn wipe_secret_bytes(secret: &mut Vec<u8>) {
    secret.zeroize();
}

/// Combine password and/or keyfile into a `DatabaseKey`. At least one
/// component must be present.
pub(crate) fn build_database_key(
    password: &str,
    keyfile: Option<&[u8]>,
) -> Result<DatabaseKey, String> {
    if password.is_empty() && keyfile.is_none() {
        return Err("主密码不能为空".to_owned());
    }
    let mut key = DatabaseKey::new();
    if !password.is_empty() {
        key = key.with_password(password);
    }
    if let Some(bytes) = keyfile {
        let mut cursor = std::io::Cursor::new(bytes);
        key = key
            .with_keyfile(&mut cursor)
            .map_err(|e| format!("读取密钥文件失败: {e}"))?;
    }
    Ok(key)
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

pub(crate) fn parse_entry_id(s: &str) -> Result<EntryId, String> {
    Uuid::parse_str(s)
        .map(EntryId::from_uuid)
        .map_err(|_| format!("无效的条目 UUID: {s}"))
}

pub(crate) fn parse_group_id(s: &str) -> Result<GroupId, String> {
    Uuid::parse_str(s)
        .map(GroupId::from_uuid)
        .map_err(|_| format!("无效的分组 UUID: {s}"))
}

/// The recycle bin group id, when the database has one.
pub(crate) fn recycle_bin_id(db: &Database) -> Option<GroupId> {
    db.meta.recyclebin_uuid.map(GroupId::from_uuid)
}

/// Minimum match accuracy for a KeePassRPC entry (the plugin stores it as a
/// pair of booleans; the constructor maps them back to the enum).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum MatchAccuracy {
    /// `blockHostnameOnlyMatch`: only identical complete URLs count.
    Exact,
    /// `blockDomainOnlyMatch`: hostname-and-port matches count.
    Hostname,
    /// default (both flags false): registrable-domain matches count.
    #[default]
    Domain,
}

/// Parsed KeePassRPC per-entry config (`KPRPC JSON` custom field), the full
/// v1 shape Kee writes. Missing or malformed fields degrade to empty lists /
/// `Domain` accuracy, so the entry still matches on its primary URL.
#[derive(Debug, Default, Clone)]
pub(crate) struct KprpcConfig {
    /// Additional URLs that should match the entry (`altURLs`).
    pub alt_urls: Vec<String>,
    /// URLs that block the entry from matching (`blockedURLs`).
    pub blocked_urls: Vec<String>,
    /// Regular expressions that match the entry (`regExURLs`).
    pub regex_urls: Vec<String>,
    /// Regular expressions that block the entry (`regExBlockedURLs`).
    pub regex_blocked_urls: Vec<String>,
    pub accuracy: MatchAccuracy,
}

fn json_strings(value: &serde_json::Value, key: &str) -> Vec<String> {
    value
        .get(key)
        .and_then(serde_json::Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|u| u.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn json_bool(value: &serde_json::Value, key: &str) -> bool {
    value
        .get(key)
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
}

/// One extra form field Kee configured for this entry (KPRPC `Field`).
/// Sent back inside `formFieldList` so the extension can fill that control.
#[derive(Debug, Clone, PartialEq)]
pub struct KprpcFormField {
    pub html_name: String,
    pub html_id: String,
    pub display_name: String,
    pub field_type: String,
    pub value: String,
    pub page: i64,
}

/// Official `FieldType` to `FormFieldType` mapping used by the extension.
fn kprpc_form_field_type(kind: &str) -> &'static str {
    match kind.to_ascii_lowercase().as_str() {
        "password" => "FFTpassword",
        "radio" => "FFTradio",
        "checkbox" => "FFTcheckbox",
        "select" | "list" => "FFTselect",
        "text" => "FFTtext",
        _ => "FFTtext",
    }
}

/// Extra `formFieldList` items for the entry's configured Kee fields.
/// `UserName`/`Password` paths are skipped because the two standard
/// entries already carry them, and empty-valued fields are omitted like the
/// official full-detail listing.
pub(crate) fn kprpc_form_fields(entry: &keepass::db::EntryRef<'_>) -> Vec<KprpcFormField> {
    let Some(raw) = entry.get(FIELD_KPRPC_CONFIG) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let Some(fields) = value.get("Fields").and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for field in fields {
        let Some(name) = field.get("Name").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let path = field
            .get("ValuePath")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(".");
        if path.eq_ignore_ascii_case("UserName") || path.eq_ignore_ascii_case("Password") {
            continue;
        }
        let literal = field
            .get("Value")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        let value = if path == "." {
            literal.to_owned()
        } else {
            entry.get(path).unwrap_or(literal).to_owned()
        };
        if value.is_empty() {
            continue;
        }
        let matcher = field
            .get("MatcherConfigs")
            .and_then(serde_json::Value::as_array)
            .and_then(|list| {
                list.iter().find(|matcher| {
                    matcher
                        .get("CustomMatcher")
                        .is_some_and(|custom| !custom.is_null())
                })
            })
            .and_then(|matcher| matcher.get("CustomMatcher"));
        let first = |key: &str| {
            matcher
                .and_then(|custom| custom.get(key))
                .and_then(serde_json::Value::as_array)
                .and_then(|list| list.first())
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let kind = field
            .get("Type")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("Text");
        out.push(KprpcFormField {
            html_name: first("Names"),
            html_id: first("Ids"),
            display_name: name.to_owned(),
            field_type: kprpc_form_field_type(kind).to_owned(),
            value,
            page: field
                .get("Page")
                .and_then(serde_json::Value::as_i64)
                .unwrap_or(0),
        });
    }
    out
}

/// Parse the full KeePassRPC per-entry config from the `KPRPC JSON` field.
/// Malformed JSON degrades to defaults; the entry then matches via its
/// primary URL only at `Domain` accuracy.
pub(crate) fn kprpc_config(entry: &keepass::db::EntryRef<'_>) -> KprpcConfig {
    let Some(raw) = entry.get(FIELD_KPRPC_CONFIG) else {
        return KprpcConfig::default();
    };
    let value: serde_json::Value = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(_) => return KprpcConfig::default(),
    };
    let hostname_only = json_bool(&value, "blockHostnameOnlyMatch");
    let domain_only = json_bool(&value, "blockDomainOnlyMatch");
    let accuracy = if hostname_only {
        MatchAccuracy::Exact
    } else if domain_only {
        MatchAccuracy::Hostname
    } else {
        MatchAccuracy::Domain
    };
    KprpcConfig {
        alt_urls: json_strings(&value, "altURLs"),
        blocked_urls: json_strings(&value, "blockedURLs"),
        regex_urls: json_strings(&value, "regExURLs"),
        regex_blocked_urls: json_strings(&value, "regExBlockedURLs"),
        accuracy,
    }
}

/// 3-tier URL match mirroring KeePassRPC's `BestMatchAccuracyForAnyURL`
/// (abridged: no path/port wildcards). Returns `true` when the request URL is
/// at least as similar as `min` requires.
/// - `Exact`: the complete URL strings are identical.
/// - `Hostname`: same host:port (subdomains never spill).
/// - `Domain`: same host, or one is a subdomain of the other — or, when
///   `registrable` is set (config `rpc.matchByRegistrableDomain`), the same
///   registrable domain (PSL), so sibling hosts under one domain match.
fn url_matches_accuracy(
    entry_url: &str,
    request_url: &str,
    min: MatchAccuracy,
    registrable: bool,
) -> bool {
    let Some(entry_authority) = url_authority(entry_url) else {
        return false;
    };
    let Some(request_authority) = url_authority(request_url) else {
        return false;
    };
    let entry_host = &entry_authority.host;
    let request_host = &request_authority.host;
    let host_equal = entry_host == request_host;
    let subdomain_cover = request_host.ends_with(&format!(".{entry_host}"))
        || entry_host.ends_with(&format!(".{request_host}"));
    match min {
        MatchAccuracy::Exact => entry_url == request_url,
        MatchAccuracy::Hostname => entry_authority == request_authority,
        MatchAccuracy::Domain => {
            if registrable {
                registrable_domain(entry_host) == registrable_domain(request_host)
            } else {
                host_equal || subdomain_cover
            }
        }
    }
}

/// Registrable site boundary from the pinned Mozilla PSL, including private
/// hosting tenants, wildcard suffixes and exceptions. IPs and hosts without
/// a registrable domain retain their full identity; two lookup failures must
/// never collapse into the same empty site. No runtime network fetch is needed.
pub(crate) fn registrable_domain(host: &str) -> &str {
    let host = host.trim_end_matches('.');
    if host.parse::<std::net::IpAddr>().is_ok() {
        return host;
    }
    psl::domain_str(host).unwrap_or(host)
}

/// Compile a user regex; empty and malformed patterns never match (Kee ignores
/// them too rather than failing the whole login lookup). Patterns come from
/// vault content (shared/imported databases), so bound the compile: oversized
/// patterns never match instead of burning CPU on every login lookup/hotkey.
pub(crate) fn regex_matches(pattern: &str, text: &str) -> bool {
    if pattern.is_empty() || pattern.len() > 256 || text.len() > 4096 {
        return false;
    }
    regex::RegexBuilder::new(pattern)
        .size_limit(100_000)
        .build()
        .ok()
        .is_some_and(|re| re.is_match(text))
}

/// Whether a request URL falls under a blocked URL: the blocked host blocks
/// itself and everything below it (`blog.example.com` blocks that host only,
/// never the parent `example.com`). Mirrors KeePassRPC's blocked-URL
/// semantics where the stored rule is the "at-or-under" boundary.
fn host_at_or_below(blocked_url: &str, request_url: &str) -> bool {
    let blocked_host = url_host(blocked_url).unwrap_or_default();
    let request_host = url_host(request_url).unwrap_or_default();
    if blocked_host.is_empty() || request_host.is_empty() {
        return false;
    }
    request_host == blocked_host || request_host.ends_with(&format!(".{blocked_host}"))
}

/// Whether `request_url` matches the entry under its full KeePassRPC rules:
/// blocked lists take precedence, then regex match URLs, then the host-tier
/// match over the primary URL + `altURLs`. This is the single source of truth
/// for bridge, RPC, and auto-type URL matching. `registrable` selects whether
/// the Domain tier compares registrable domains (KeePassRPC's PSL behavior)
/// or strict host/subdomain.
/// A managed native policy replaces positive legacy rules; legacy blocks still veto.
pub(crate) fn kprpc_matches_url(
    entry: &keepass::db::EntryRef<'_>,
    request_url: &str,
    registrable: bool,
) -> bool {
    let cfg = kprpc_config(entry);
    // Blocked first: either list vetoes the match regardless of anything else.
    if cfg
        .blocked_urls
        .iter()
        .any(|b| host_at_or_below(b, request_url))
        || cfg
            .regex_blocked_urls
            .iter()
            .any(|r| regex_matches(r, request_url))
    {
        return false;
    }
    // Native policies replace all legacy positive rules. Malformed policies and
    // foreign OverrideURL conflicts fail closed, never falling back to legacy.
    if let Some(raw) = entry.get(FIELD_WEBSITE_RULES) {
        if entry
            .override_url
            .as_deref()
            .is_some_and(|u| !u.trim().is_empty())
        {
            return false;
        }
        return super::ValidatedWebsiteRules::from_json(raw)
            .is_ok_and(|rules| rules.matches(request_url));
    }
    // A regex match URL wins even if the host tier would miss.
    if cfg.regex_urls.iter().any(|r| regex_matches(r, request_url)) {
        return true;
    }
    // Otherwise the amount of host/path similarity decides under `accuracy`.
    let mut urls: Vec<String> = entry_primary_url(entry)
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    urls.extend(cfg.alt_urls.iter().cloned());
    urls.iter()
        .any(|u| url_matches_accuracy(u, request_url, cfg.accuracy, registrable))
}

/// The entry's effective primary URL for matching: the `OverrideURL` field
/// when set, else the `URL` field (KeePass semantics — `OverrideURL` replaces
/// `URL` for auto-type window detection and browser/bridge matching).
pub(crate) fn entry_primary_url<'a>(entry: &'a keepass::db::EntryRef<'_>) -> &'a str {
    entry
        .override_url
        .as_deref()
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| entry.get(FIELD_URL).unwrap_or_default())
}

/// Every URL an entry exposes to browser-bridge and auto-type matching (for
/// DTO `url` lists and title scoring): the effective primary URL
/// (`OverrideURL` when set, else the `URL` field, space-separated) plus any
/// KeePassRPC `altURLs`. Entries edited in Kee match their alternative URLs
/// too; empty entries (no URL, no altURLs) never match.
/// Native policies expose launchable URL rules; Regex/Never and invalid/conflicting
/// policies expose none. A regular expression must never become a launch URL.
pub(crate) fn entry_match_urls(entry: &keepass::db::EntryRef<'_>) -> Vec<String> {
    if let Some(raw) = entry.get(FIELD_WEBSITE_RULES) {
        if entry
            .override_url
            .as_deref()
            .is_some_and(|u| !u.trim().is_empty())
        {
            return Vec::new();
        }
        return super::ValidatedWebsiteRules::from_json(raw)
            .map(|rules| {
                rules
                    .config()
                    .rules
                    .iter()
                    .filter(|rule| {
                        !matches!(
                            rule.mode,
                            super::WebsiteMode::Never | super::WebsiteMode::Regex
                        )
                    })
                    .filter_map(|rule| {
                        if rules.config().bitwarden.is_some() {
                            super::bitwarden_uri::launch_url(&rule.url)
                        } else {
                            Some(rule.url.clone())
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
    }
    let mut urls: Vec<String> = entry_primary_url(entry)
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    urls.extend(kprpc_config(entry).alt_urls);
    urls
}

/// Resolve the KDBX tri-state without treating explicit true as inheritance.
pub(crate) fn group_searching_enabled(setting: Option<bool>, inherited: bool) -> bool {
    setting.unwrap_or(inherited)
}

/// Depth-first scan of `group`'s subtree for a `{REF:...}` match. First
/// matching entry wins (KeePass semantics); the recycle bin is skipped.
/// `inherited_searchable` carries the parent chain's `EnableSearching`
/// resolution: only an absent flag inherits; explicit true/false overrides it.
pub(crate) fn walk_ref_match(
    group: GroupRef<'_>,
    bin_id: Option<GroupId>,
    spec: autotype::RefSpec<'_>,
    out: &mut Option<String>,
    inherited_searchable: bool,
) {
    if bin_id == Some(group.id()) {
        return;
    }
    let searchable = group_searching_enabled(group.enable_searching, inherited_searchable);
    let needle = spec.text.to_lowercase();
    for entry in group.entries() {
        if !searchable {
            break;
        }
        let matched = match spec.search.to_ascii_uppercase().as_str() {
            "T" => entry
                .get_title()
                .unwrap_or_default()
                .to_lowercase()
                .contains(&needle),
            "U" => entry
                .get(FIELD_USERNAME)
                .unwrap_or_default()
                .to_lowercase()
                .contains(&needle),
            "P" => entry
                .get(FIELD_PASSWORD)
                .unwrap_or_default()
                .to_lowercase()
                .contains(&needle),
            "A" => entry
                .get(FIELD_URL)
                .unwrap_or_default()
                .to_lowercase()
                .contains(&needle),
            "N" => entry
                .get(FIELD_NOTES)
                .unwrap_or_default()
                .to_lowercase()
                .contains(&needle),
            "I" => entry
                .id()
                .uuid()
                .to_string()
                .replace('-', "")
                .to_lowercase()
                .contains(&needle.replace('-', "")),
            "O" => entry.fields.keys().any(|name| {
                !RESERVED_FIELDS.contains(&name.as_str())
                    && name.to_lowercase() == spec.text.to_lowercase()
            }),
            _ => false,
        };
        if matched {
            let upper_field = spec.field.to_ascii_uppercase();
            let value = match upper_field.as_str() {
                "T" => entry.get_title().unwrap_or_default().to_owned(),
                "U" => entry.get(FIELD_USERNAME).unwrap_or_default().to_owned(),
                "P" => entry.get(FIELD_PASSWORD).unwrap_or_default().to_owned(),
                "A" => entry.get(FIELD_URL).unwrap_or_default().to_owned(),
                "N" => entry.get(FIELD_NOTES).unwrap_or_default().to_owned(),
                "I" => entry.id().uuid().to_string(),
                // KeePass: any other target field names a custom string
                // field, matched case-insensitively; empty when the matched
                // entry has no such field.
                _ => entry
                    .fields
                    .iter()
                    .find(|(name, _)| {
                        !RESERVED_FIELDS.contains(&name.as_str())
                            && name.eq_ignore_ascii_case(spec.field)
                    })
                    .map(|(_, value)| value.get().to_owned())
                    .unwrap_or_default(),
            };
            *out = Some(value);
            return;
        }
    }
    for child in group.groups() {
        walk_ref_match(child, bin_id, spec, out, searchable);
    }
}

/// Entry disable wins; otherwise the nearest explicit group flag wins.
/// KeePass defaults to enabled when all groups inherit.
pub(crate) fn entry_autotype_enabled(entry: &EntryRef<'_>) -> bool {
    if entry
        .autotype
        .as_ref()
        .is_some_and(|config| !config.enabled)
    {
        return false;
    }
    let db = entry.database();
    let mut current = Some(entry.parent().id());
    while let Some(id) = current {
        let Some(group) = db.group(id) else {
            return false;
        };
        if let Some(enabled) = group.enable_autotype {
            return enabled;
        }
        current = group.parent().map(|parent| parent.id());
    }
    true
}

/// Return a non-root recycle bin, creating safe defaults on first use.
pub(crate) fn ensure_recycle_bin(db: &mut Database, collapse: bool) -> Result<GroupId, String> {
    if let Some(id) = recycle_bin_id(db) {
        if id == db.root().id() {
            return Err("回收站配置无效".to_owned());
        }
        if db.group(id).is_some() {
            return Ok(id);
        }
    }
    let bin_id = {
        let mut root = db.root_mut();
        let mut bin = root.add_group();
        bin.name = "回收站".to_owned();
        bin.set_icon_builtin(43); // KeePass PwIcon.TrashBin
        bin.enable_autotype = Some(false);
        bin.enable_searching = Some(false);
        bin.is_expanded = !collapse;
        bin.id()
    };
    db.meta.recyclebin_uuid = Some(bin_id.uuid());
    Ok(bin_id)
}

/// KeePass Touch(false) accounting without content modification or history.
/// Preserve absent native counters and saturate instead of wrapping them.
pub(crate) fn touch_access(times: &mut Times, now: chrono::NaiveDateTime) {
    times.last_access = Some(now);
    times.usage_count = times.usage_count.map(|count| count.saturating_add(1));
}

/// Touch the current group and its ancestors, after a recycled object moves.
pub(crate) fn touch_group_access(db: &mut Database, id: GroupId, now: chrono::NaiveDateTime) {
    let mut current = Some(id);
    while let Some(id) = current {
        let Some(mut group) = db.group_mut(id) else {
            break;
        };
        current = group.parent_mut().map(|parent| parent.id());
        touch_access(&mut group.times, now);
    }
}

/// Whether `group_id` is `ancestor` itself or nested inside it.
pub(crate) fn group_contains(db: &Database, ancestor: GroupId, group_id: GroupId) -> bool {
    let mut current = Some(group_id);
    while let Some(id) = current {
        if id == ancestor {
            return true;
        }
        current = db
            .group(id)
            .and_then(|group| group.parent().map(|p| p.id()));
    }
    false
}

/// Map the virtual `"root"` id to the DB root group id, validating the rest.
pub(crate) fn resolve_group_id(db: &Database, uuid: &str) -> Result<GroupId, String> {
    if uuid == ROOT_GROUP_UUID {
        return Ok(db.root().id());
    }
    let id = parse_group_id(uuid)?;
    if db.group(id).is_some() {
        Ok(id)
    } else {
        Err("目标分组不存在".to_owned())
    }
}

/// Find the first non-empty OTP seed field on an entry, in KeeOtp priority
/// order: `HmacOtp` (HOTP), `SteamOtp`/`steam` (Steam Guard), then the TOTP
/// forms `otp`/`TimeOtp`. Returns the field name and its raw value.
fn entry_otp_field(entry: &Entry) -> Option<(&'static str, &str)> {
    const ORDER: [&str; 5] = [
        FIELD_HMAC_OTP,
        FIELD_STEAM_OTP,
        FIELD_STEAM_OTP_ALT,
        FIELD_TIME_OTP,
        FIELD_OTP,
    ];
    for name in ORDER {
        if let Some(value) = entry.get(name) {
            if !value.is_empty() {
                return Some((name, value));
            }
        }
    }
    None
}

/// Whether the entry carries any OTP seed (TOTP, HOTP or Steam). Used by the
/// snapshot builder in `vault_serialize`.
pub(crate) fn entry_has_otp(entry: &Entry) -> bool {
    entry_otp_field(entry).is_some()
        || super::otp_fields::has_official_otp(entry, otp::OtpKind::Hotp)
        || super::otp_fields::has_official_otp(entry, otp::OtpKind::Totp)
}

/// Resolve an entry's OTP seed into a computation spec, picking the parser by
/// the field that actually holds the seed.
pub(crate) fn parse_entry_otp_spec(entry: &Entry) -> Result<otp::OtpSpec, String> {
    if let Some(spec) = super::otp_fields::parse_official_otp(entry, otp::OtpKind::Hotp) {
        return spec;
    }
    if let Some((field, value)) = entry_otp_field(entry) {
        match field {
            FIELD_HMAC_OTP => return parse_entry_otp_spec_for_kind(entry, otp::OtpKind::Hotp),
            FIELD_STEAM_OTP | FIELD_STEAM_OTP_ALT => return otp::parse_steam_seed(value),
            _ => {}
        }
    }
    if let Some(spec) = super::otp_fields::parse_official_otp(entry, otp::OtpKind::Totp) {
        return spec;
    }
    let (field, value) = entry_otp_field(entry).ok_or_else(|| "该条目没有 OTP 种子".to_owned())?;
    match field {
        FIELD_HMAC_OTP => otp::parse_hotp_seed(value),
        FIELD_STEAM_OTP | FIELD_STEAM_OTP_ALT => otp::parse_steam_seed(value),
        _ => otp::parse_totp_seed(value),
    }
}

pub(crate) fn parse_entry_otp_spec_for_kind(
    entry: &Entry,
    kind: otp::OtpKind,
) -> Result<otp::OtpSpec, String> {
    if let Some(spec) = super::otp_fields::parse_official_otp(entry, kind) {
        return spec;
    }
    let spec = match kind {
        otp::OtpKind::Hotp => {
            let seed = entry
                .get(FIELD_HMAC_OTP)
                .filter(|seed| !seed.is_empty())
                .ok_or("OTP_SEED_MISSING")?;
            let parts: Vec<_> = seed.split(':').collect();
            if parts.len() > 3
                || parts
                    .get(1)
                    .is_some_and(|s| !s.is_empty() && s.parse::<u32>().is_err())
                || parts
                    .get(2)
                    .is_some_and(|s| !s.is_empty() && s.parse::<u64>().is_err())
            {
                return Err("OTP_SEED_INVALID".into());
            }
            otp::parse_hotp_seed(seed)
        }
        otp::OtpKind::Totp => {
            let seed = [FIELD_TIME_OTP, FIELD_OTP]
                .iter()
                .find_map(|name| entry.get(name).filter(|seed| !seed.is_empty()))
                .ok_or("OTP_SEED_MISSING")?;
            otp::parse_totp_seed(seed)
        }
        otp::OtpKind::Steam => {
            let seed = [FIELD_STEAM_OTP, FIELD_STEAM_OTP_ALT]
                .iter()
                .find_map(|name| entry.get(name).filter(|seed| !seed.is_empty()))
                .ok_or("OTP_SEED_MISSING")?;
            otp::parse_steam_seed(seed)
        }
    }
    .map_err(|_| "OTP_SEED_INVALID")?;
    if spec.kind != kind {
        let _spec = super::otp_fields::SensitiveOtpSpec(spec);
        return Err("OTP_KIND_MISMATCH".into());
    }
    Ok(spec)
}

pub(crate) fn otp_kind_name(kind: otp::OtpKind) -> &'static str {
    match kind {
        otp::OtpKind::Totp => "totp",
        otp::OtpKind::Hotp => "hotp",
        otp::OtpKind::Steam => "steam",
    }
}

pub(crate) fn classify_open_error<E: std::fmt::Display>(e: E) -> String {
    let msg = format!("{e}");
    let lower = msg.to_lowercase();
    if lower.contains("hmac")
        || lower.contains("mac")
        || lower.contains("decrypt")
        || lower.contains("padding")
        || lower.contains("key")
    {
        "无法打开数据库: 密码或密钥文件错误".to_owned()
    } else {
        format!(
            "无法打开数据库: {msg}；若文件损坏，可在 KeePass 中导出为 XML 后通过「导入 XML」恢复"
        )
    }
}

/// Result of a cheap header probe of a vault file (no decryption attempted).
pub(crate) struct VaultProbe {
    pub kind: &'static str,
    pub note: String,
}

/// KeePass signature bytes: `03 D9 A2 9A` + version marker `67 FB 4B B5`
/// (KDBX) or `65 FB 4B B5` (legacy KDB).
const KDBX_SIGNATURE: [u8; 8] = [0x03, 0xD9, 0xA2, 0x9A, 0x67, 0xFB, 0x4B, 0xB5];
const KDB_SIGNATURE: [u8; 8] = [0x03, 0xD9, 0xA2, 0x9A, 0x65, 0xFB, 0x4B, 0xB5];

/// Inspect a file's header and size without attempting decryption: classifies
/// it as `kdbx`, `kdb` or `unknown`. Missing/unreadable files are errors.
/// Test-only: production open paths probe the bytes they already hold via
/// [`probe_vault_bytes`].
#[cfg(test)]
pub(crate) fn probe_vault(path: &Path) -> Result<VaultProbe, String> {
    let data = std::fs::read(path).map_err(|e| format!("无法读取数据库文件: {e}"))?;
    Ok(probe_vault_bytes(&data))
}

/// Pure half of [`probe_vault`] over already-read bytes, so open paths that
/// hold the file content don't read it from disk a second time.
pub(crate) fn probe_vault_bytes(data: &[u8]) -> VaultProbe {
    let head: [u8; 8] = data
        .get(..8)
        .and_then(|slice| slice.try_into().ok())
        .unwrap_or_default();
    let size = data.len() as u64;
    if head == KDBX_SIGNATURE {
        VaultProbe {
            kind: "kdbx",
            note: format!("KeePass 数据库文件（KDBX，大小 {size} 字节）"),
        }
    } else if head == KDB_SIGNATURE {
        VaultProbe {
            kind: "kdb",
            note: format!("KeePass 1.x 数据库（KDB，暂不支持打开，大小 {size} 字节）"),
        }
    } else {
        VaultProbe {
            kind: "unknown",
            note: format!(
                "不是 KeePass 数据库文件（缺少 KDBX 头，大小 {size} 字节），可能已损坏或选择了错误文件"
            ),
        }
    }
}

#[cfg(test)]
pub(crate) fn save_database(db: &Database, path: &Path, key: DatabaseKey) -> Result<(), String> {
    let mut buffer = Vec::new();
    db.save(&mut Cursor::new(&mut buffer), key)
        .map_err(|e| format!("序列化数据库失败: {e}"))?;
    write_database_bytes(path, &buffer)
}

/// Write already-serialized KDBX bytes (local vault save). Desktop paths keep
/// the atomic temp-and-rename; mobile document URIs go through the fs plugin.
pub(crate) fn write_database_bytes(path: &Path, buffer: &[u8]) -> Result<(), String> {
    super::file_io::write(path, buffer)
}

pub(crate) fn apply_kdf(db: &mut Database, kdf: &str) -> Result<(), String> {
    db.config.kdf_config = default_kdf_config(kdf)?;
    Ok(())
}

pub(crate) fn default_kdf_config(kdf: &str) -> Result<KdfConfig, String> {
    Ok(match kdf {
        "Argon2id" => KdfConfig::Argon2id {
            iterations: ARGON2_ITERATIONS,
            memory: u64::from(ARGON2_MEMORY_KIB) * 1024,
            parallelism: ARGON2_PARALLELISM,
            version: argon2::Version::Version13,
        },
        "Argon2" => KdfConfig::Argon2 {
            iterations: ARGON2_ITERATIONS,
            memory: u64::from(ARGON2_MEMORY_KIB) * 1024,
            parallelism: ARGON2_PARALLELISM,
            version: argon2::Version::Version13,
        },
        "Aes" => KdfConfig::Aes {
            rounds: AES_KDF_ROUNDS,
        },
        other => {
            return Err(format!(
                "kdf 取值 {other:?} 不受支持 (可用: Argon2id / Argon2 / Aes)"
            ))
        }
    })
}

pub(crate) fn apply_cipher(db: &mut Database, cipher: &str) -> Result<(), String> {
    db.config.outer_cipher_config = match cipher {
        "Aes256" => OuterCipherConfig::AES256,
        "ChaCha20" => OuterCipherConfig::ChaCha20,
        other => {
            return Err(format!(
                "cipher 取值 {other:?} 不受支持 (可用: Aes256 / ChaCha20)"
            ))
        }
    };
    Ok(())
}

pub(crate) fn apply_compression(db: &mut Database, compression: &str) -> Result<(), String> {
    db.config.compression_config = match compression {
        "None" => CompressionConfig::None,
        "Gzip" => CompressionConfig::GZip,
        other => {
            return Err(format!(
                "compression 取值 {other:?} 不受支持 (可用: None / Gzip)"
            ))
        }
    };
    Ok(())
}
