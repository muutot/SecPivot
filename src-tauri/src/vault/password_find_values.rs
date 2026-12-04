//! Read-only metadata available to password-report expansion, separate from Deref.
use super::quick_find::Budget;
use crate::platform::autotype::{metadata::SequenceTime, paths::SequencePaths};
use keepass::db::Entry;
use keepass::Database;
use std::collections::HashSet;
use zeroize::Zeroizing;

const MAX_GROUPS: usize = 100_000;
const MAX_VALUE: usize = 64 * 1024;
const MAX_ENVIRONMENT_KEYS: usize = 128;

pub(super) fn same_environment_key(left: &str, right: &str) -> bool {
    if cfg!(target_os = "windows") {
        left.eq_ignore_ascii_case(right)
    } else {
        left == right
    }
}

pub(super) struct Conversion<'a> {
    pub(super) end: usize,
    pub(super) parameters: Vec<&'a str>,
    pub(super) replacement: bool,
}

/// Parse delimiters from the original source before resolving any parameter.
/// A resolved password containing that delimiter cannot inject another mode.
pub(super) fn conversion<'a>(
    text: &'a str,
    budget: &mut Budget<'_>,
) -> Result<Option<Conversion<'a>>, String> {
    let (prefix, replacement) = if text
        .get(..8)
        .is_some_and(|value| value.eq_ignore_ascii_case("{T-CONV:"))
    {
        ("{T-CONV:", false)
    } else if text
        .get(..14)
        .is_some_and(|value| value.eq_ignore_ascii_case("{T-REPLACE-RX:"))
    {
        ("{T-REPLACE-RX:", true)
    } else {
        return Ok(None);
    };
    let separator = text[prefix.len()..]
        .chars()
        .next()
        .ok_or("QUICK_FIND_UNAVAILABLE")?;
    let mut cursor = prefix.len() + separator.len_utf8();
    let mut parameters = Vec::new();
    loop {
        budget.step(0)?;
        if text[cursor..].starts_with('}') {
            return Ok(Some(Conversion {
                end: cursor + 1,
                parameters,
                replacement,
            }));
        }
        let end = text[cursor..]
            .find(separator)
            .map(|index| cursor + index)
            .ok_or("QUICK_FIND_UNAVAILABLE")?;
        budget.step(end - cursor)?;
        parameters.push(&text[cursor..end]);
        cursor = end + separator.len_utf8();
    }
}

/// Remove balanced report comments before any field or environment is read.
/// Brace bytes cannot occur inside a multibyte UTF-8 code point.
pub(super) fn remove_comments(
    text: &str,
    budget: &mut Budget<'_>,
) -> Result<Zeroizing<String>, String> {
    budget.step(text.len())?;
    if text.len() > MAX_VALUE {
        return Err("QUICK_FIND_LIMIT".into());
    }
    let bytes = text.as_bytes();
    let mut out = Zeroizing::new(String::new());
    let mut cursor = 0usize;
    let mut copied = 0;
    while cursor.saturating_add(3) <= bytes.len() {
        budget.step(0)?;
        if !bytes[cursor..cursor + 3].eq_ignore_ascii_case(b"{C:") {
            cursor += 1;
            continue;
        }
        let mut end = cursor + 3;
        let mut braces = 1usize;
        while end < bytes.len() && braces > 0 {
            budget.step(0)?;
            match bytes[end] {
                b'{' => braces += 1,
                b'}' => braces -= 1,
                _ => {}
            }
            end += 1;
        }
        if braces != 0 {
            break;
        }
        out.push_str(&text[copied..cursor]);
        copied = end;
        cursor = end;
    }
    out.push_str(&text[copied..]);
    Ok(out)
}

// Keys can themselves be password text. Keep both the key and an optional
// native value in private zeroizing allocations for this finder only.
struct EnvironmentValue {
    key: Zeroizing<String>,
    value: Option<Zeroizing<String>>,
}

pub(super) struct PasswordFindValues<'path> {
    database_path: &'path str,
    time: Option<SequenceTime>,
    paths: SequencePaths,
    environment: Vec<EnvironmentValue>,
    pub(super) replacements: crate::platform::autotype::values::TextReplacementBudget,
}

impl<'path> PasswordFindValues<'path> {
    pub(super) fn new(database_path: &'path str) -> Self {
        Self {
            database_path,
            time: None,
            paths: SequencePaths::default(),
            environment: Vec::new(),
            replacements: Default::default(),
        }
    }

    pub(super) fn environment(
        &mut self,
        key: &str,
        budget: &mut Budget<'_>,
    ) -> Result<Option<Zeroizing<String>>, String> {
        budget.step(key.len())?;
        // Reject invalid names before entering the native API. Unknown or
        // invalid percent pairs stay literal; no environment is enumerated.
        if key.is_empty() || key.contains(['=', '\0']) {
            return Ok(None);
        }
        if key.len() > MAX_VALUE {
            return Err("QUICK_FIND_LIMIT".into());
        }
        for cached in &self.environment {
            budget.step(cached.key.len())?;
            if same_environment_key(&cached.key, key) {
                return Ok(cached
                    .value
                    .as_ref()
                    .map(|value| Zeroizing::new(value.as_str().to_owned())));
            }
        }
        if self.environment.len() >= MAX_ENVIRONMENT_KEYS {
            return Err("QUICK_FIND_LIMIT".into());
        }
        let value = if let Some(value) = std::env::var_os(key) {
            match value.into_string() {
                Ok(value) => {
                    let value = Zeroizing::new(value);
                    budget.step(value.len())?;
                    if value.len() > MAX_VALUE {
                        return Err("QUICK_FIND_LIMIT".into());
                    }
                    Some(value)
                }
                Err(value) => {
                    // Reclaim the original native allocation on UTF-8 refusal.
                    // Lossy conversion could make two distinct passwords equal.
                    let _value = Zeroizing::new(value.into_encoded_bytes());
                    return Err("QUICK_FIND_UNAVAILABLE".into());
                }
            }
        } else {
            None
        };
        budget.step(0)?;
        let result = value
            .as_ref()
            .map(|value| Zeroizing::new(value.as_str().to_owned()));
        self.environment.push(EnvironmentValue {
            key: Zeroizing::new(key.to_owned()),
            value,
        });
        Ok(result)
    }

    pub(super) fn resolve(
        &mut self,
        db: &Database,
        entry: &Entry,
        token: &str,
        budget: &mut Budget<'_>,
    ) -> Result<Option<Zeroizing<String>>, String> {
        budget.step(0)?;
        if token == "UUID" {
            return Ok(Some(Zeroizing::new(
                entry.id().uuid().simple().to_string().to_ascii_uppercase(),
            )));
        }
        // Password-report contexts have no URL override's parent string. The
        // official report constructor leaves Base null, so known BASE values
        // are empty; they must not silently borrow the entry's URL/password.
        if token == "BASE"
            || token.strip_prefix("BASE:").is_some_and(|part| {
                [
                    "RMVSCM", "SCM", "HOST", "PORT", "PATH", "QUERY", "USERINFO", "USERNAME",
                    "PASSWORD",
                ]
                .contains(&part)
            })
        {
            return Ok(Some(Zeroizing::new(String::new())));
        }
        if let Some(raw) = database_component(self.database_path, token) {
            budget.step(raw.len())?;
            if raw.len() > MAX_VALUE {
                return Err("QUICK_FIND_LIMIT".into());
            }
            return Ok(Some(Zeroizing::new(raw.to_owned())));
        }
        if matches!(token, "APPDIR" | "ENV_DIRSEP" | "ENV_PROGRAMFILES_X86") {
            let value = self
                .paths
                .resolve(token)
                .map_err(|_| "QUICK_FIND_UNAVAILABLE")?;
            if let Some(value) = value {
                let value = Zeroizing::new(value);
                budget.step(value.len())?;
                if value.len() > MAX_VALUE {
                    return Err("QUICK_FIND_LIMIT".into());
                }
                return Ok(Some(value));
            }
        }
        if matches!(
            token,
            "DT_YEAR"
                | "DT_MONTH"
                | "DT_DAY"
                | "DT_HOUR"
                | "DT_MINUTE"
                | "DT_SECOND"
                | "DT_SIMPLE"
                | "DT_UTC_YEAR"
                | "DT_UTC_MONTH"
                | "DT_UTC_DAY"
                | "DT_UTC_HOUR"
                | "DT_UTC_MINUTE"
                | "DT_UTC_SECOND"
                | "DT_UTC_SIMPLE"
        ) {
            let time = self.time.get_or_insert_with(SequenceTime::capture);
            let value = time.resolve(token).ok_or("QUICK_FIND_UNAVAILABLE")?;
            let value = Zeroizing::new(value);
            budget.step(value.len())?;
            return Ok(Some(value));
        }
        if !matches!(token, "GROUP" | "GROUP_PATH" | "GROUPPATH" | "GROUP_NOTES") {
            return Ok(None);
        }
        // Raw Entry exposes its ID; EntryRef owns access to parent topology.
        let parent = db
            .entry(entry.id())
            .ok_or("QUICK_FIND_UNAVAILABLE")?
            .parent_id();
        let group = db.group(parent).ok_or("QUICK_FIND_UNAVAILABLE")?;
        if token == "GROUP" || token == "GROUP_NOTES" {
            let value = if token == "GROUP" {
                group.name.as_str()
            } else {
                group.notes.as_deref().unwrap_or_default()
            };
            budget.step(value.len())?;
            if value.len() > MAX_VALUE {
                return Err("QUICK_FIND_LIMIT".into());
            }
            return Ok(Some(Zeroizing::new(value.to_owned())));
        }
        // Match raw-name dot paths: skip the topmost ancestor, except when the
        // entry itself belongs to that root. Dots and empty names stay literal.
        let mut seen = HashSet::new();
        let mut ids = Vec::new();
        let mut current = Some(group.id());
        while let Some(id) = current {
            budget.step(0)?;
            if id.uuid().is_nil() || !seen.insert(id) || ids.len() >= MAX_GROUPS {
                return Err("QUICK_FIND_LIMIT".into());
            }
            let group = db.group(id).ok_or("QUICK_FIND_UNAVAILABLE")?;
            let parent = group.parent_id();
            if parent.is_none() && !ids.is_empty() {
                break;
            }
            ids.push(id);
            current = parent;
        }
        let mut value = Zeroizing::new(String::new());
        for (index, id) in ids.into_iter().rev().enumerate() {
            let group = db.group(id).ok_or("QUICK_FIND_UNAVAILABLE")?;
            budget.step(group.name.len())?;
            if value
                .len()
                .saturating_add(group.name.len())
                .saturating_add(if index > 0 { 1 } else { 0 })
                > MAX_VALUE
            {
                return Err("QUICK_FIND_LIMIT".into());
            }
            if index > 0 {
                value.push('.');
            }
            value.push_str(&group.name);
        }
        Ok(Some(value))
    }
}

/// Pure lexical projection of the captured database locator. No path is opened,
/// normalized, percent-decoded or used as an I/O/launch target.
fn database_component<'a>(path: &'a str, token: &str) -> Option<&'a str> {
    if !matches!(
        token,
        "DB_PATH" | "DB_DIR" | "DOCDIR" | "DB_NAME" | "DB_BASENAME" | "DB_EXT"
    ) {
        return None;
    }
    let separator = path.rfind(|ch| ch == '/' || (cfg!(target_os = "windows") && ch == '\\'));
    let file = &path[separator.map_or(0, |index| index + 1)..];
    Some(match token {
        "DB_PATH" => path,
        "DB_DIR" | "DOCDIR" => &path[..separator.unwrap_or(0)],
        "DB_NAME" => file,
        "DB_BASENAME" => &file[..file.rfind('.').unwrap_or(file.len())],
        "DB_EXT" => file.rsplit_once('.').map_or("", |(_, extension)| extension),
        _ => unreachable!("known database path component"),
    })
}
