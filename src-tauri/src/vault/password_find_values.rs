//! Read-only metadata available to password-report expansion, separate from Deref.
use super::quick_find::Budget;
use crate::platform::autotype::{metadata::SequenceTime, paths::SequencePaths};
use keepass::db::Entry;
use keepass::Database;
use std::collections::HashSet;
use zeroize::Zeroizing;

const MAX_GROUPS: usize = 100_000;
const MAX_VALUE: usize = 64 * 1024;

pub(super) struct PasswordFindValues<'path> {
    database_path: &'path str,
    time: Option<SequenceTime>,
    paths: SequencePaths,
}

impl<'path> PasswordFindValues<'path> {
    pub(super) fn new(database_path: &'path str) -> Self {
        Self { database_path, time: None, paths: SequencePaths::default() }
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
            return Ok(Some(Zeroizing::new(entry.id().uuid().simple().to_string().to_ascii_uppercase())));
        }
        if let Some(raw) = database_component(self.database_path, token) {
            budget.step(raw.len())?;
            if raw.len() > MAX_VALUE { return Err("QUICK_FIND_LIMIT".into()); }
            return Ok(Some(Zeroizing::new(raw.to_owned())));
        }
        if matches!(token, "APPDIR" | "ENV_DIRSEP" | "ENV_PROGRAMFILES_X86") {
            let value = self.paths.resolve(token).map_err(|_| "QUICK_FIND_UNAVAILABLE")?;
            if let Some(value) = value {
                let value = Zeroizing::new(value);
                budget.step(value.len())?;
                if value.len() > MAX_VALUE { return Err("QUICK_FIND_LIMIT".into()); }
                return Ok(Some(value));
            }
        }
        if matches!(token,
            "DT_YEAR" | "DT_MONTH" | "DT_DAY" | "DT_HOUR" | "DT_MINUTE" | "DT_SECOND" | "DT_SIMPLE"
            | "DT_UTC_YEAR" | "DT_UTC_MONTH" | "DT_UTC_DAY" | "DT_UTC_HOUR" | "DT_UTC_MINUTE" | "DT_UTC_SECOND" | "DT_UTC_SIMPLE"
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
        let group = db.group(entry.parent_id()).ok_or("QUICK_FIND_UNAVAILABLE")?;
        if token == "GROUP" || token == "GROUP_NOTES" {
            let value = if token == "GROUP" { group.name.as_str() }
                else { group.notes.as_deref().unwrap_or_default() };
            budget.step(value.len())?;
            if value.len() > MAX_VALUE { return Err("QUICK_FIND_LIMIT".into()); }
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
            if parent.is_none() && !ids.is_empty() { break; }
            ids.push(id);
            current = parent;
        }
        let mut value = Zeroizing::new(String::new());
        for (index, id) in ids.into_iter().rev().enumerate() {
            let group = db.group(id).ok_or("QUICK_FIND_UNAVAILABLE")?;
            budget.step(group.name.len())?;
            if value.len().saturating_add(group.name.len()).saturating_add(if index > 0 { 1 } else { 0 }) > MAX_VALUE {
                return Err("QUICK_FIND_LIMIT".into());
            }
            if index > 0 { value.push('.'); }
            value.push_str(&group.name);
        }
        Ok(Some(value))
    }
}

/// Pure lexical projection of the captured database locator. No path is opened,
/// normalized, percent-decoded or used as an I/O/launch target.
fn database_component<'a>(path: &'a str, token: &str) -> Option<&'a str> {
    if !matches!(token, "DB_PATH" | "DB_DIR" | "DOCDIR" | "DB_NAME" | "DB_BASENAME" | "DB_EXT") {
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
