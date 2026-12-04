//! Read-only quality ranking returns current UUIDs and estimates, never values.
use super::helpers::group_searching_enabled;
use super::password_quality::estimate_quality;
use super::quick_find::{Budget, Dereferencer, Row};
use super::{helpers, VaultSession, FIELD_PASSWORD, FIELD_TITLE};
use std::collections::HashSet;
use std::time::{Duration, Instant};

const MAX_OBJECTS: usize = 100_000;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PasswordQualityFindRow {
    pub entry_id: String,
    pub quality: u32,
}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PasswordQualityFindResult {
    pub revision: u64,
    pub model: &'static str,
    pub rows: Vec<PasswordQualityFindRow>,
}

impl VaultSession {
    pub(crate) fn find_password_quality(
        &self,
        revision: u64,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<PasswordQualityFindResult, String> {
        self.advanced_search_origin(revision)?;
        let db = self.require_db()?;
        if db.has_pending_history() || db.num_groups() > MAX_OBJECTS || db.num_entries() > MAX_OBJECTS {
            return Err("PASSWORD_QUALITY_FIND_LIMIT".into());
        }
        let mut budget = Budget {
            deadline: Instant::now() + Duration::from_secs(2),
            steps: 0,
            bytes: 0,
            cancelled,
        };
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
                return Err("PASSWORD_QUALITY_FIND_LIMIT".into());
            }
            let group = db.group(id).ok_or("PASSWORD_QUALITY_FIND_UNAVAILABLE")?;
            if group.parent_id() != parent {
                return Err("PASSWORD_QUALITY_FIND_UNAVAILABLE".into());
            }
            let searchable = group_searching_enabled(group.enable_searching, inherited);
            let recycled = recycled || bin == Some(id);
            for entry_id in group.entry_ids() {
                budget.step(0)?;
                if entry_id.uuid().is_nil() || !entries.insert(entry_id) || entries.len() > MAX_OBJECTS {
                    return Err("PASSWORD_QUALITY_FIND_LIMIT".into());
                }
                let entry = db.entry(entry_id).ok_or("PASSWORD_QUALITY_FIND_UNAVAILABLE")?;
                if entry.parent_id() != id {
                    return Err("PASSWORD_QUALITY_FIND_UNAVAILABLE".into());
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
                    return Err("PASSWORD_QUALITY_FIND_LIMIT".into());
                }
                children.push(child);
            }
            for child in children.into_iter().rev() {
                pending.push((child, Some(id), searchable, recycled));
            }
        }
        if groups.len() != db.num_groups() || entries.len() != db.num_entries() {
            return Err("PASSWORD_QUALITY_FIND_UNAVAILABLE".into());
        }
        let mut resolver = Dereferencer {
            db,
            rows: &rows,
            budget: &mut budget,
            stack: Vec::new(),
            passive_values: Some(super::password_find_values::PasswordFindValues::new(
                self.path.as_deref().unwrap_or_default(),
            )),
        };
        let mut ordered = Vec::new();
        for (position, row) in rows.iter().enumerate() {
            resolver.budget.step(0)?;
            if !row.searchable { continue; }
            let entry = db.entry(row.id).ok_or("PASSWORD_QUALITY_FIND_UNAVAILABLE")?;
            // Unlike duplicate reports, official quality-list membership opts
            // out disabled quality checking and exact current TAN entries.
            if !entry.quality_check || entry.get(FIELD_TITLE) == Some("<TAN>") { continue; }
            let password = resolver.compile_entry(
                &entry, entry.get(FIELD_PASSWORD).unwrap_or_default(), 0,
            )?;
            if password.is_empty() { continue; }
            let quality = estimate_quality(&password, resolver.budget)?;
            ordered.push((quality, position));
        }
        resolver.budget.step(0)?;
        ordered.sort_unstable();
        let mut result = Vec::new();
        for (quality, position) in ordered {
            resolver.budget.step(0)?;
            result.push(PasswordQualityFindRow {
                entry_id: rows[position].id.uuid().to_string(), quality,
            });
        }
        resolver.budget.step(0)?;
        Ok(PasswordQualityFindResult {
            revision: self.revision, model: "secpivot-pattern-v1", rows: result,
        })
    }
}
