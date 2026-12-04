//! Read-only metadata available to password-report expansion, separate from Deref.
use super::quick_find::Budget;
use keepass::db::Entry;
use keepass::Database;
use std::collections::HashSet;
use zeroize::Zeroizing;

const MAX_GROUPS: usize = 100_000;
const MAX_VALUE: usize = 64 * 1024;

#[derive(Default)]
pub(super) struct PasswordFindValues;

impl PasswordFindValues {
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
