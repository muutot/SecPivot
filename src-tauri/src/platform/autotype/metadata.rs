//! Deterministic date/URL projections for native sequence compilation.

use std::borrow::Cow;

use super::AutotypeError;
use chrono::{DateTime, Datelike, FixedOffset, Local, Timelike, Utc};

/// One instant shared by every local and UTC component in a compilation.
pub(crate) struct SequenceTime {
    utc: DateTime<Utc>,
    local: DateTime<FixedOffset>,
}

impl SequenceTime {
    pub(crate) fn capture() -> Self {
        let utc = Utc::now();
        let local = utc.with_timezone(&Local).fixed_offset();
        Self { utc, local }
    }

    pub(crate) fn resolve(&self, name: &str) -> Option<String> {
        let (component, utc) = if let Some(component) = name.strip_prefix("DT_UTC_") {
            (component, true)
        } else if let Some(component) = name.strip_prefix("DT_") {
            (component, false)
        } else {
            return None;
        };
        let date = if utc {
            self.utc.fixed_offset()
        } else {
            self.local
        };
        Some(match component {
            "YEAR" => format!("{:04}", date.year()),
            "MONTH" => format!("{:02}", date.month()),
            "DAY" => format!("{:02}", date.day()),
            "HOUR" => format!("{:02}", date.hour()),
            "MINUTE" => format!("{:02}", date.minute()),
            "SECOND" => format!("{:02}", date.second()),
            "SIMPLE" => format!(
                "{:04}{:02}{:02}{:02}{:02}{:02}",
                date.year(),
                date.month(),
                date.day(),
                date.hour(),
                date.minute(),
                date.second()
            ),
            _ => return None,
        })
    }
}

/// Scheme/removal are bounded literal projections; parsed URI components require
/// absolute HTTP(S)/WS(S)/FTP/file, single mailto authority or rooted DOS/UNC paths.
pub(crate) fn url_component(value: &str, name: &str) -> Result<Option<String>, AutotypeError> {
    let Some(part) = name.strip_prefix("URL:") else {
        return Ok(None);
    };
    if !matches!(
        part,
        "RMVSCM"
            | "SCM"
            | "HOST"
            | "PORT"
            | "PATH"
            | "QUERY"
            | "USERINFO"
            | "USERNAME"
            | "PASSWORD"
    ) {
        return Ok(None);
    }
    if matches!(part, "SCM" | "RMVSCM") {
        if value.len() > 64 * 1024 || value.chars().any(char::is_control) {
            return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
        }
        // KeePass UrlUtil uses the first colon without URI parsing. Remove only
        // two leading slashes; a single slash remains an absolute path marker.
        let result = match value.split_once(':') {
            Some((scheme, _)) if part == "SCM" => scheme,
            Some((_, rest)) => rest.strip_prefix("//").unwrap_or(rest),
            None if part == "SCM" => "",
            None => value,
        };
        return Ok(Some(result.to_owned()));
    }
    if value.len() > 64 * 1024 || value.chars().any(char::is_control) {
        return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
    }
    if value
        .split_once(':')
        .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("mailto"))
    {
        return mailto_component(value, part).map(Some);
    }
    let bytes = value.as_bytes();
    let implicit_dos = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && matches!(bytes[1], b':' | b'|')
        && matches!(bytes[2], b'/' | b'\\');
    let implicit_unc =
        bytes.len() >= 2 && matches!(bytes[0], b'/' | b'\\') && matches!(bytes[1], b'/' | b'\\');
    let parsed_source = if implicit_dos || implicit_unc {
        // An implicit file path has no URI query/fragment or percent escapes.
        // Normalize separators and escape reserved source characters before the
        // URI parser, without touching the filesystem or changing literal SCM.
        if value.chars().last().is_some_and(char::is_whitespace) {
            return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
        }
        let mut path = value.replace('\\', "/");
        if implicit_dos {
            path.replace_range(1..2, ":");
        } else {
            path = path.trim_start_matches('/').to_owned();
            let Some((host, _)) = path.split_once('/') else {
                return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
            };
            if host.is_empty() || matches!(host, "." | "?") {
                return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
            }
        }
        let path = path
            .replace('%', "%25")
            .replace('?', "%3F")
            .replace('#', "%23")
            .replace(' ', "%20");
        Some(if implicit_dos {
            format!("file:///{path}")
        } else {
            format!("file://{path}")
        })
    } else if value
        .split_once(':')
        .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("file"))
    {
        if value.chars().last().is_some_and(char::is_whitespace) {
            return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
        }
        // Explicit file URIs retain percent escapes and fragment separation.
        // Normalize separators/spaces here; parsed query text joins PATH below.
        Some(value.replace('\\', "/").replace(' ', "%20"))
    } else {
        if value.chars().any(|ch| ch.is_whitespace() || ch == '\\') {
            return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
        }
        None
    };
    let value = parsed_source.as_deref().unwrap_or(value);
    let file_path = value
        .split_once(':')
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("file"))
        .map(|(_, path)| path);
    let file_payload = file_path.map(|path| path.trim_start_matches('/'));
    let file_dos_drive = file_payload.is_some_and(|path| {
        let path = path.as_bytes();
        path.len() >= 2 && path[0].is_ascii_alphabetic() && matches!(path[1], b':' | b'|')
    });
    let file_dos_path =
        file_dos_drive && file_payload.is_some_and(|path| path.as_bytes().get(2) == Some(&b'/'));
    if file_path.is_some_and(|path| !path.starts_with("//")) && !file_dos_path {
        return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
    }
    let authority = value
        .split_once(':')
        .and_then(|(_, rest)| rest.strip_prefix("//"))
        .and_then(|rest| rest.split(['/', '?', '#']).next())
        .filter(|authority| !authority.is_empty());
    // An empty-host file path with a literal drive prefix must use an actual
    // root separator. System.Uri rejects encoded separators or other trailing
    // text after the drive marker instead of treating them as a rooted path.
    if authority.is_none() && file_dos_drive && !file_dos_path {
        return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
    }
    if authority.is_none() && file_path.is_none() {
        return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
    }
    let mut url =
        url::Url::parse(value).map_err(|_| AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()))?;
    let is_file = url.scheme() == "file";
    if !matches!(
        url.scheme(),
        "http" | "https" | "ws" | "wss" | "ftp" | "file"
    ) || (!is_file && url.host().is_none())
    {
        return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
    }
    // The file parser can discard an authority before a drive path. Restore
    // only a host admitted independently by the same pinned host parser.
    let file_host = authority
        .filter(|_| is_file && !file_dos_path && url.host().is_none())
        .map(url::Host::parse)
        .transpose()
        .map_err(|_| AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()))?;
    // System.Uri treats file/FTP question marks as escaped path text. Rebuild
    // the path from the pre-parser source so legacy trailing-dot compression
    // happens before standard dot-segment compression, including `.../../`.
    let mut path = raw_uri_path(value, implicit_dos, implicit_unc, file_dos_path).to_owned();
    let joined_query = if is_file || url.scheme() == "ftp" {
        url.query().map(str::to_owned)
    } else {
        None
    };
    if let Some(query) = joined_query {
        if path.is_empty() {
            path.push('/');
        }
        path.push('?');
        path.push_str(&query);
    }
    // System.Uri unescapes only path dots and separators before compression
    // for WS(S) and explicit file URLs. Query/fragment text and every other
    // escape stay encoded; implicit DOS/UNC paths retain literal percent signs.
    if matches!(url.scheme(), "ws" | "wss") || (is_file && !implicit_dos && !implicit_unc) {
        if let Some(decoded) = unescape_uri_path_dots_and_slashes(&path) {
            path = decoded.replace('\\', "/");
        }
    }
    let NormalizedUriPath {
        path,
        protected_segments,
    } = normalize_system_uri_path(&path, matches!(url.scheme(), "http" | "https" | "ftp"));
    url.set_path(&path);
    let protected_path = if protected_segments.is_empty() {
        None
    } else {
        let mut path = url.path().to_owned();
        for (marker, segment) in protected_segments {
            path = path.replace(&marker, segment);
        }
        Some(path)
    };
    if is_file || url.scheme() == "ftp" {
        url.set_query(None);
    }
    let result = match part {
        // WHATWG collapses localhost in file URLs; System.Uri retains the host
        // and treats a host-prefixed drive as a UNC path, not a DOS path.
        "HOST"
            if is_file && authority.is_some_and(|host| host.eq_ignore_ascii_case("localhost")) =>
        {
            "localhost".to_owned()
        }
        "PORT" if is_file => "-1".to_owned(),
        "PATH" if is_file && file_dos_path => {
            let mut path = url
                .path()
                .strip_prefix('/')
                .unwrap_or(url.path())
                .to_owned();
            if path.len() >= 2
                && path.as_bytes()[0].is_ascii_alphabetic()
                && path.as_bytes()[1] == b'|'
            {
                path.replace_range(1..2, ":");
            }
            path
        }
        "HOST" => file_host
            .as_ref()
            .map(uri_host)
            .unwrap_or_else(|| url.host().map(|host| uri_host(&host)).unwrap_or_default()),
        "PORT" => url
            .port_or_known_default()
            .map(|port| port.to_string())
            .unwrap_or_default(),
        "PATH" => protected_path.unwrap_or_else(|| url.path().to_owned()),
        "QUERY" => url
            .query()
            .map(|query| format!("?{query}"))
            .unwrap_or_default(),
        "USERINFO" => match url.password() {
            Some(password) => format!("{}:{password}", url.username()),
            None => url.username().to_owned(),
        },
        "USERNAME" => url.username().to_owned(),
        "PASSWORD" => url.password().unwrap_or_default().to_owned(),
        _ => unreachable!("checked URL component"),
    };
    Ok(Some(result))
}

/// Project HOST with System.Uri's expanded, uppercase IPv6 form. Domains retain
/// the parser's canonical lowercase DNS-safe form, including A-label IDNs.
fn uri_host<S: AsRef<str>>(host: &url::Host<S>) -> String {
    match host {
        url::Host::Ipv6(address) => {
            let [a, b, c, d, e, f, g, h] = address.segments();
            format!("[{a:04X}:{b:04X}:{c:04X}:{d:04X}:{e:04X}:{f:04X}:{g:04X}:{h:04X}]")
        }
        url::Host::Ipv4(address) => address.to_string(),
        url::Host::Domain(domain) => domain.as_ref().to_owned(),
    }
}

/// Extract the raw path from the source handed to `url::Url`, before its
/// standard dot-segment compression can consume legacy all-dot segments.
fn raw_uri_path(source: &str, implicit_dos: bool, implicit_unc: bool, file_dos_path: bool) -> &str {
    let Some((scheme, tail)) = source.split_once(':') else {
        return "";
    };
    let after_slashes = tail.strip_prefix("//").unwrap_or(tail);
    if implicit_dos {
        return after_slashes;
    }
    if implicit_unc {
        return after_slashes
            .find('/')
            .map(|index| &after_slashes[index..])
            .unwrap_or("");
    }
    if scheme.eq_ignore_ascii_case("file") {
        let path = if file_dos_path {
            after_slashes
        } else {
            return path_after_authority(after_slashes);
        };
        return path.split(['?', '#']).next().unwrap_or("");
    }
    path_after_authority(after_slashes)
}

fn path_after_authority(after_slashes: &str) -> &str {
    let Some(index) = after_slashes.find(['/', '?', '#']) else {
        return "";
    };
    if after_slashes.as_bytes().get(index) != Some(&b'/') {
        return "";
    }
    after_slashes[index..]
        .split(['?', '#'])
        .next()
        .unwrap_or("")
}

struct NormalizedUriPath<'a> {
    path: String,
    protected_segments: Vec<(String, &'a str)>,
}

/// Reproduce System.Uri legacy V2 path compression before standard `.`/`..`
/// handling: strip trailing ASCII dots from each segment and drop all-dot
/// segments longer than two, while preserving repeated slashes. For HTTP/FTP,
/// segments that only become WHATWG dot segments after trimming are replaced
/// by parser-safe markers and returned for restoration after `Url::set_path`.
fn normalize_system_uri_path<'a>(
    path: &'a str,
    protect_trimmed_dot_segments: bool,
) -> NormalizedUriPath<'a> {
    let segments: Vec<&str> = path.split('/').collect();
    let mut normalized: Vec<Cow<'a, str>> = Vec::with_capacity(segments.len());
    let mut protected_segments = Vec::new();
    let mut index = 0;
    while index < segments.len() {
        if is_long_dot_segment(segments[index]) {
            while index < segments.len() && is_long_dot_segment(segments[index]) {
                index += 1;
            }
            if index == segments.len() {
                normalized.push(Cow::Borrowed(""));
            }
            continue;
        }
        let segment = segments[index];
        if is_short_dot_segment(segment) {
            normalized.push(Cow::Borrowed(segment));
        } else {
            let trimmed = segment.trim_end_matches('.');
            if protect_trimmed_dot_segments
                && trimmed.len() != segment.len()
                && !is_whatwg_dot_segment(segment)
                && is_whatwg_dot_segment(trimmed)
            {
                let marker = protected_segment_marker(path, protected_segments.len());
                normalized.push(Cow::Owned(marker.clone()));
                protected_segments.push((marker, trimmed));
            } else {
                normalized.push(Cow::Borrowed(trimmed));
            }
        }
        index += 1;
    }
    let path = normalized
        .iter()
        .map(|segment| segment.as_ref())
        .collect::<Vec<_>>()
        .join("/");
    NormalizedUriPath {
        path,
        protected_segments,
    }
}

fn is_long_dot_segment(segment: &str) -> bool {
    segment.len() > 2 && segment.bytes().all(|byte| byte == b'.')
}

fn is_short_dot_segment(segment: &str) -> bool {
    !segment.is_empty() && segment.len() <= 2 && segment.bytes().all(|byte| byte == b'.')
}

fn is_whatwg_dot_segment(segment: &str) -> bool {
    matches!(segment, "." | "..")
        || matches!(
            segment,
            "%2e"
                | "%2E"
                | "%2e%2e"
                | "%2e%2E"
                | "%2E%2e"
                | "%2E%2E"
                | "%2e."
                | "%2E."
                | ".%2e"
                | ".%2E"
        )
}

fn protected_segment_marker(path: &str, index: usize) -> String {
    let mut attempt = 0;
    loop {
        let marker = format!("~secpivot-uri-dot-{index}-{attempt}~");
        if !path.contains(&marker) {
            return marker;
        }
        attempt += 1;
    }
}

/// Decode one layer of only the path characters used in System.Uri compression
/// for WS(S) and explicit file URLs. Slice boundaries are ASCII percent-triplet
/// edges.
fn unescape_uri_path_dots_and_slashes(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    let mut result = String::new();
    let mut copied = 0;
    let mut index = 0;
    while index + 2 < bytes.len() {
        if bytes[index] != b'%' {
            index += 1;
            continue;
        }
        let decoded = match (bytes[index + 1], bytes[index + 2]) {
            (b'2', b'e' | b'E') => Some('.'),
            (b'2', b'f' | b'F') => Some('/'),
            (b'5', b'c' | b'C') => Some('\\'),
            _ => None,
        };
        if let Some(decoded) = decoded {
            result.push_str(&path[copied..index]);
            result.push(decoded);
            copied = index + 3;
        }
        index += 3;
    }
    if copied == 0 {
        return None;
    }
    result.push_str(&path[copied..]);
    Some(result)
}

/// Mail-to-style authority without slashes; only the standard single-address
/// form with empty PATH is admitted. This does not send mail or resolve a host.
fn mailto_component(value: &str, part: &str) -> Result<String, AutotypeError> {
    if value.chars().any(|ch| ch.is_whitespace() || ch == '\\') {
        return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
    }
    let address = value
        .split_once(':')
        .map(|(_, rest)| rest)
        .unwrap_or_default();
    let authority = address.split(['?', '#']).next().unwrap_or_default();
    if authority.is_empty()
        || authority.chars().any(|ch| matches!(ch, '/' | ',' | ';'))
        || authority.chars().filter(|ch| *ch == '@').count() > 1
    {
        return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
    }
    // Reuse the pinned absolute authority parser for host/credential validation.
    // PATH is absent for this mail-to subset and its registered default is 25;
    // an explicit port 80 must survive the HTTP parser's default-port removal.
    let uri = url::Url::parse(&format!("http://{address}"))
        .map_err(|_| AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()))?;
    let host_port = authority.rsplit('@').next().unwrap_or_default();
    let port = host_port
        .rsplit_once(':')
        .and_then(|(_, port)| port.parse::<u16>().ok())
        .unwrap_or(25);
    Ok(match part {
        "HOST" => uri.host().map(|host| uri_host(&host)).unwrap_or_default(),
        "PORT" => port.to_string(),
        "PATH" => String::new(),
        "QUERY" => uri
            .query()
            .map(|query| format!("?{query}"))
            .unwrap_or_default(),
        "USERINFO" => match uri.password() {
            Some(password) => format!("{}:{password}", uri.username()),
            None => uri.username().to_owned(),
        },
        "USERNAME" => uri.username().to_owned(),
        "PASSWORD" => uri.password().unwrap_or_default().to_owned(),
        _ => unreachable!("validated nonliteral URL component"),
    })
}

#[cfg(test)]
#[path = "metadata_tests.rs"]
mod tests;
