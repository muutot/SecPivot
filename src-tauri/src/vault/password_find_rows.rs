//! Shared complete raw topology capture before password-report value reads.
use super::helpers::{self, group_searching_enabled};
use super::quick_find::{Budget, Row};
use keepass::Database;
use std::collections::HashSet;

const MAX_OBJECTS: usize = 100_000;

pub(super) fn collect_rows(
    db: &Database,
    budget: &mut Budget<'_>,
    limit: &str,
    unavailable: &str,
) -> Result<Vec<Row>, String> {
    if db.has_pending_history() || db.num_groups() > MAX_OBJECTS || db.num_entries() > MAX_OBJECTS {
        return Err(limit.into());
    }
    let bin = helpers::recycle_bin_id(db);
    let mut groups = HashSet::new();
    let mut entries = HashSet::new();
    let mut rows = Vec::new();
    let mut pending = vec![(db.root().id(), None, true, false)];
    // Validate the complete raw topology before reading any password.
    // Preorder is iterative, including disabled groups whose children can
    // explicitly enable searching again. Bin admission follows searching.
    while let Some((id, parent, inherited, recycled)) = pending.pop() {
        budget.step(0)?;
        if id.uuid().is_nil() || !groups.insert(id) || groups.len() > MAX_OBJECTS {
            return Err(limit.into());
        }
        let group = db.group(id).ok_or(unavailable)?;
        if group.parent_id() != parent {
            return Err(unavailable.into());
        }
        let searchable = group_searching_enabled(group.enable_searching, inherited);
        let recycled = recycled || bin == Some(id);
        for entry_id in group.entry_ids() {
            budget.step(0)?;
            if entry_id.uuid().is_nil() || !entries.insert(entry_id) || entries.len() > MAX_OBJECTS
            {
                return Err(limit.into());
            }
            let entry = db.entry(entry_id).ok_or(unavailable)?;
            if entry.parent_id() != id {
                return Err(unavailable.into());
            }
            // The shared pure resolver needs only identity and bin policy.
            // Do not copy titles, paths, tags, history or unrelated fields.
            rows.push(Row {
                id: entry_id,
                searchable,
                recycled,
                path: String::new(),
                group_name: String::new(),
                tags: Vec::new(),
            });
        }
        let mut children = Vec::new();
        for child in group.group_ids() {
            budget.step(0)?;
            if pending.len().saturating_add(children.len()) >= MAX_OBJECTS {
                return Err(limit.into());
            }
            children.push(child);
        }
        for child in children.into_iter().rev() {
            pending.push((child, Some(id), searchable, recycled));
        }
    }
    if groups.len() != db.num_groups() || entries.len() != db.num_entries() {
        return Err(unavailable.into());
    }
    Ok(rows)
}
