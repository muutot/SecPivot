//! Read-only quality ranking returns current UUIDs and estimates, never values.
use super::password_quality::estimate_quality;
use super::quick_find::{Budget, Dereferencer};
use super::{VaultSession, FIELD_PASSWORD, FIELD_TITLE};
use std::time::{Duration, Instant};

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
        let mut budget = Budget {
            deadline: Instant::now() + Duration::from_secs(2),
            steps: 0,
            bytes: 0,
            cancelled,
        };
        let rows = super::password_find_rows::collect_rows(
            db,
            &mut budget,
            "PASSWORD_QUALITY_FIND_LIMIT",
            "PASSWORD_QUALITY_FIND_UNAVAILABLE",
        )?;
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
            if !row.searchable {
                continue;
            }
            let entry = db
                .entry(row.id)
                .ok_or("PASSWORD_QUALITY_FIND_UNAVAILABLE")?;
            // Unlike duplicate reports, official quality-list membership opts
            // out disabled quality checking and exact current TAN entries.
            if !entry.quality_check || entry.get(FIELD_TITLE) == Some("<TAN>") {
                continue;
            }
            let password =
                resolver.compile_entry(&entry, entry.get(FIELD_PASSWORD).unwrap_or_default(), 0)?;
            if password.is_empty() {
                continue;
            }
            let quality = estimate_quality(&password, resolver.budget)?;
            ordered.push((quality, position));
        }
        resolver.budget.step(0)?;
        ordered.sort_unstable();
        let mut result = Vec::new();
        for (quality, position) in ordered {
            resolver.budget.step(0)?;
            result.push(PasswordQualityFindRow {
                entry_id: rows[position].id.uuid().to_string(),
                quality,
            });
        }
        resolver.budget.step(0)?;
        Ok(PasswordQualityFindResult {
            revision: self.revision,
            model: "secpivot-pattern-v1",
            rows: result,
        })
    }
}
