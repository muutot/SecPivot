//! Window-title matching preferences. No password/context reads or mutation.
use super::helpers::{
    entry_autotype_enabled, entry_match_urls, group_searching_enabled, kprpc_config, regex_matches,
};
use super::FIELD_WEBSITE_RULES;
use crate::config::AutoTypeMatchingSettings;
use crate::util::url_host;
use chrono::NaiveDateTime;
use keepass::db::{EntryRef, GroupId, GroupRef};

pub(crate) const DEFAULT_SEQUENCE: &str = "{USERNAME}{TAB}{PASSWORD}{ENTER}";
pub(crate) const MANUAL_DEFAULT_SEQUENCE: &str = "{USERNAME}{TAB}{PASSWORD}";
pub(crate) const PASSWORD_SEQUENCE: &str = "{PASSWORD}";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AutoTypeMode {
    Default,
    Password,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AutoTypeRequestKind {
    Match,
    Selected,
}

pub(crate) struct PendingAutoTypeRequest {
    pub id: String,
    pub window: String,
    pub mode: AutoTypeMode,
    pub kind: AutoTypeRequestKind,
    pub expires: std::time::Instant,
}

impl PendingAutoTypeRequest {
    pub fn new(window: &str, mode: AutoTypeMode, kind: AutoTypeRequestKind) -> Self {
        let seconds = if kind == AutoTypeRequestKind::Match {
            120
        } else {
            10
        };
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            window: window.to_owned(),
            mode,
            kind,
            expires: std::time::Instant::now() + std::time::Duration::from_secs(seconds),
        }
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SelectedAutoTypeRequest {
    pub session_id: String,
    pub request_id: String,
}

pub(crate) enum AutoTypeAction {
    Pick(AutoTypePickRequest),
    Run(String, crate::platform::autotype::AutotypeContext),
    #[cfg(desktop)]
    RunOtp(
        String,
        crate::platform::autotype::AutotypeContext,
        Box<super::VaultState>,
    ),
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AutoTypePickRequest {
    pub session_id: String,
    pub request_id: String,
    pub candidates: Vec<super::AutotypeCandidate>,
}

/// Trim and normalize the seven dash characters used by KeePass AutoType.
pub(crate) fn normalize(value: &str, dashes: bool) -> String {
    value
        .trim()
        .chars()
        .map(|ch| {
            if dashes && matches!(ch, '\u{2010}'..='\u{2015}' | '\u{2212}') {
                '-'
            } else {
                ch
            }
        })
        .collect()
}

#[cfg(windows)]
fn ordinal_equal(left: &[u16], right: &[u16]) -> bool {
    use windows_sys::Win32::Globalization::{CompareStringOrdinal, CSTR_EQUAL};
    // Explicit lengths refer to live UTF-16 slices, with no NUL requirement.
    unsafe {
        CompareStringOrdinal(
            left.as_ptr(),
            left.len() as i32,
            right.as_ptr(),
            right.len() as i32,
            1,
        ) == CSTR_EQUAL
    }
}

/// Return byte boundaries while Windows compares UTF-16 ordinal text. ASCII
/// stays on the fast path; no case expansion or canonical folding occurs there.
fn find_case_insensitive(window: &str, value: &str) -> Option<(usize, usize)> {
    if window.is_ascii() && value.is_ascii() {
        return window
            .to_ascii_lowercase()
            .find(&value.to_ascii_lowercase())
            .map(|start| (start, start + value.len()));
    }
    #[cfg(windows)]
    {
        let text: Vec<u16> = window.encode_utf16().collect();
        let value: Vec<u16> = value.encode_utf16().collect();
        let mut positions = Vec::new();
        let mut units = 0;
        for (byte, ch) in window.char_indices() {
            positions.push((units, byte));
            units += ch.len_utf16();
        }
        positions.push((units, window.len()));
        for &(start, byte) in &positions {
            let end = start + value.len();
            if end > text.len() {
                break;
            }
            if ordinal_equal(&text[start..end], &value) {
                if let Ok(index) = positions.binary_search_by_key(&end, |&(units, _)| units) {
                    return Some((byte, positions[index].1));
                }
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        let count = value.chars().count();
        for (start, _) in window.char_indices() {
            let rest = &window[start..];
            let end = rest
                .char_indices()
                .nth(count)
                .map(|(byte, _)| byte)
                .unwrap_or(rest.len());
            if rest[..end].to_lowercase() == value.to_lowercase() {
                return Some((start, start + end));
            }
        }
        None
    }
}

fn starts_case_insensitive(window: &str, value: &str) -> bool {
    find_case_insensitive(window, value).is_some_and(|(start, _)| start == 0)
}

fn ends_case_insensitive(window: &str, value: &str) -> bool {
    #[cfg(windows)]
    {
        if !window.is_ascii() || !value.is_ascii() {
            let text: Vec<u16> = window.encode_utf16().collect();
            let value: Vec<u16> = value.encode_utf16().collect();
            return value.len() <= text.len()
                && ordinal_equal(&text[text.len() - value.len()..], &value);
        }
    }
    window.to_lowercase().ends_with(&value.to_lowercase())
}

fn contains(window: &str, value: &str, dashes: bool) -> bool {
    let value = normalize(value, dashes);
    !value.is_empty() && value.len() <= 4096 && find_case_insensitive(window, &value).is_some()
}

/// Literal filters are exact; '*' is the KeePass simple wildcard. //...//
/// uses bounded Rust regex syntax; unsupported/invalid regex never matches.
pub(crate) fn window_matches(pattern: &str, window: &str, dashes: bool) -> bool {
    if pattern.len() > 4096 || window.len() > 4096 {
        return false;
    }
    let pattern = normalize(pattern, dashes);
    let window = normalize(window, dashes);
    if pattern.len() > 4 && pattern.starts_with("//") && pattern.ends_with("//") {
        let regex = &pattern[2..pattern.len() - 2];
        return regex.len() <= 256
            && regex::RegexBuilder::new(regex)
                .case_insensitive(true)
                .size_limit(100_000)
                .build()
                .ok()
                .is_some_and(|re| re.is_match(&window));
    }
    if !pattern.contains('*') {
        return find_case_insensitive(&window, &pattern)
            .is_some_and(|(start, end)| start == 0 && end == window.len());
    }
    let parts: Vec<_> = pattern.split('*').filter(|part| !part.is_empty()).collect();
    if parts.is_empty() {
        return true;
    }
    if window.is_empty() {
        return false;
    }
    if !pattern.starts_with('*') && !starts_case_insensitive(&window, parts[0]) {
        return false;
    }
    if !pattern.ends_with('*') && !ends_case_insensitive(&window, parts[parts.len() - 1]) {
        return false;
    }
    let mut rest = window.as_str();
    for (index, part) in parts.iter().enumerate() {
        let Some((_, end)) = find_case_insensitive(rest, part) else {
            return false;
        };
        rest = &rest[end..];
        if rest.is_empty() {
            return index + 1 == parts.len();
        }
    }
    true
}

/// KeePass's fault-tolerant UrlUtil.GetHost and HTTP(S) www-prefix rule.
/// This is window text matching, not a browser origin authorization check.
pub(crate) fn host_text(url: &str) -> String {
    let mut clean = url.to_owned();
    while let Some(start) = clean.find('{') {
        let Some(end) = clean[start..].find('}') else {
            break;
        };
        clean.replace_range(start..start + end + 1, "");
    }
    let clean = clean.trim();
    let mut host = String::new();
    let mut after_colon = false;
    for ch in clean.chars() {
        if after_colon {
            if ch == '/' {
                if !host.is_empty() {
                    break;
                }
            } else {
                host.push(ch);
            }
        } else if ch == ':' {
            after_colon = true;
        }
    }
    if host.is_empty() {
        host = clean.to_owned();
    }
    if let Some(index) = host.find('@') {
        host = host[index + 1..].to_owned();
    }
    if let Some(index) = host.rfind(':') {
        host.truncate(index);
    }
    if (clean
        .get(..5)
        .is_some_and(|p| p.eq_ignore_ascii_case("http:"))
        || clean
            .get(..6)
            .is_some_and(|p| p.eq_ignore_ascii_case("https:")))
        && host
            .get(..4)
            .is_some_and(|p| p.eq_ignore_ascii_case("www."))
    {
        host = host[4..].to_owned();
    }
    host
}

fn score(
    entry: &EntryRef<'_>,
    window: &str,
    options: &AutoTypeMatchingSettings,
    now: NaiveDateTime,
) -> Option<i32> {
    if !entry_autotype_enabled(entry) || entry.fields.contains_key(FIELD_WEBSITE_RULES) {
        return None;
    }
    if !options.allow_expired
        && entry.times.expires == Some(true)
        && entry.times.expiry.is_some_and(|expiry| expiry <= now)
    {
        return None;
    }
    let cfg = kprpc_config(entry);
    let lower = window.to_lowercase();
    // Preserve the existing browser-policy veto independently of positive options.
    if cfg
        .blocked_urls
        .iter()
        .any(|url| url_host(url).is_some_and(|host| !host.is_empty() && lower.contains(&host)))
        || cfg
            .regex_blocked_urls
            .iter()
            .any(|regex| regex_matches(regex, &lower))
    {
        return None;
    }
    let mut score = 0;
    if entry.autotype.as_ref().is_some_and(|auto| {
        auto.associations.iter().any(|association| {
            window_matches(&association.window, window, options.normalize_dashes)
        })
    }) {
        score += 4;
    }
    let urls = if options.match_url || options.match_host {
        entry_match_urls(entry)
    } else {
        Vec::new()
    };
    if (options.match_url
        && urls
            .iter()
            .any(|url| contains(window, url, options.normalize_dashes)))
        || (options.match_host
            && urls
                .iter()
                .any(|url| contains(window, &host_text(url), options.normalize_dashes)))
        || ((options.match_url || options.match_host)
            && cfg
                .regex_urls
                .iter()
                .any(|regex| regex_matches(regex, &lower)))
    {
        score += 2;
    }
    if options.match_title
        && contains(
            window,
            entry.get_title().unwrap_or_default(),
            options.normalize_dashes,
        )
    {
        score += 1;
    }
    if options.match_tags {
        let mut hit = entry
            .tags
            .iter()
            .any(|tag| contains(window, tag, options.normalize_dashes));
        let db = entry.database();
        let mut group_id = Some(entry.parent().id());
        while !hit {
            let Some(id) = group_id else {
                break;
            };
            let Some(group) = db.group(id) else {
                break;
            };
            hit = group
                .tags
                .iter()
                .any(|tag| contains(window, tag, options.normalize_dashes));
            group_id = group.parent().map(|parent| parent.id());
        }
        if hit {
            score += 1;
        }
    }
    (score > 0).then_some(score)
}

pub(crate) fn walk(
    group: GroupRef<'_>,
    bin: Option<GroupId>,
    window: &str,
    options: &AutoTypeMatchingSettings,
    now: NaiveDateTime,
    out: &mut Vec<(i32, String)>,
    inherited_searchable: bool,
) {
    if bin == Some(group.id()) {
        return;
    }
    let searchable = group_searching_enabled(group.enable_searching, inherited_searchable);
    if searchable {
        for entry in group.entries() {
            if let Some(score) = score(&entry, window, options, now) {
                out.push((score, entry.id().uuid().to_string()));
            }
        }
    }
    for child in group.groups() {
        walk(child, bin, window, options, now, out, searchable);
    }
}
