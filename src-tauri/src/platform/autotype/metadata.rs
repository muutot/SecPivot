//! Deterministic date/URL projections for native sequence compilation.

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

/// This native implementation supports absolute HTTP(S) entry URLs for URI
/// components. It does not launch a URL or resolve nested sequence syntax.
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
    if value.len() > 64 * 1024
        || value
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control() || ch == '\\')
    {
        return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
    }
    let authority = value
        .split_once(':')
        .and_then(|(_, rest)| rest.strip_prefix("//"))
        .and_then(|rest| rest.split(['/', '?', '#']).next())
        .filter(|authority| !authority.is_empty());
    if authority.is_none() {
        return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
    }
    let url =
        url::Url::parse(value).map_err(|_| AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()))?;
    if !matches!(url.scheme(), "http" | "https") || url.host().is_none() {
        return Err(AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()));
    }
    let result = match part {
        "RMVSCM" => value
            .split_once("://")
            .map(|(_, rest)| rest)
            .ok_or_else(|| AutotypeError::Policy("AUTOTYPE_URL_INVALID".into()))?
            .to_owned(),
        "SCM" => value
            .split_once(':')
            .map(|(scheme, _)| scheme)
            .unwrap_or_default()
            .to_owned(),
        "HOST" => url.host_str().unwrap_or_default().to_owned(),
        "PORT" => url
            .port_or_known_default()
            .map(|port| port.to_string())
            .unwrap_or_default(),
        "PATH" => url.path().to_owned(),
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

#[cfg(test)]
#[path = "metadata_tests.rs"]
mod tests;
