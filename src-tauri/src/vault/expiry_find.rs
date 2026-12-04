//! Fixed expiry searches return current-entry identities without field values.
use super::helpers::group_searching_enabled;
use super::quick_find::Budget;
use super::{NativeAdvancedSearchResult, VaultSession, FIELD_TITLE};
use chrono::{
    DateTime, Datelike, Duration as DateDuration, Local, Months, NaiveDateTime, TimeZone, Utc,
};
use std::collections::HashSet;
use std::time::{Duration, Instant};

const MAX_OBJECTS: usize = 100_000;

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum ExpiryFindRange {
    Expired,
    Day1,
    Day2,
    Day3,
    Week1,
    Week2,
    Month1,
    Month2,
    Future,
}

pub(crate) struct ExpiryFindWindow {
    now: NaiveDateTime,
    limit: Option<NaiveDateTime>,
    expired: bool,
}

impl ExpiryFindWindow {
    /// Match official UTC AddDays/AddMonths, then local target-day 23:59:59.
    pub(crate) fn capture(range: ExpiryFindRange) -> Result<Self, String> {
        Self::at(range, Utc::now(), &|target| {
            let local = target.with_timezone(&Local);
            let end = local.date_naive().and_hms_opt(23, 59, 59)?;
            Local
                .from_local_datetime(&end)
                .single()
                .map(|time| time.naive_utc())
        })
    }

    pub(super) fn at(
        range: ExpiryFindRange,
        now: DateTime<Utc>,
        end_of_local_day: &dyn Fn(DateTime<Utc>) -> Option<NaiveDateTime>,
    ) -> Result<Self, String> {
        if !(1..=9999).contains(&now.year()) {
            return Err("EXPIRY_FIND_TIME_UNAVAILABLE".into());
        }
        let target = match range {
            ExpiryFindRange::Expired | ExpiryFindRange::Future => None,
            ExpiryFindRange::Month1 => Some(now.checked_add_months(Months::new(1))),
            ExpiryFindRange::Month2 => Some(now.checked_add_months(Months::new(2))),
            other => {
                let days = match other {
                    ExpiryFindRange::Day1 => 1,
                    ExpiryFindRange::Day2 => 2,
                    ExpiryFindRange::Day3 => 3,
                    ExpiryFindRange::Week1 => 7,
                    ExpiryFindRange::Week2 => 14,
                    _ => unreachable!(),
                };
                Some(now.checked_add_signed(DateDuration::days(days)))
            }
        };
        let limit = match target {
            Some(target) => Some(
                target
                    .filter(|time| (1..=9999).contains(&time.year()))
                    .and_then(end_of_local_day)
                    .filter(|time| (1..=9999).contains(&time.year()))
                    .ok_or("EXPIRY_FIND_TIME_UNAVAILABLE")?,
            ),
            None => None,
        };
        Ok(Self {
            now: now.naive_utc(),
            limit,
            expired: matches!(range, ExpiryFindRange::Expired),
        })
    }

    pub(super) fn matches(&self, expiry: NaiveDateTime) -> bool {
        if self.expired {
            expiry <= self.now
        } else {
            expiry > self.now && self.limit.is_none_or(|limit| expiry <= limit)
        }
    }
}

impl VaultSession {
    pub(crate) fn find_expiry_entries(
        &self,
        window: &ExpiryFindWindow,
        revision: u64,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<NativeAdvancedSearchResult, String> {
        self.advanced_search_origin(revision)?;
        let db = self.require_db()?;
        if db.has_pending_history()
            || db.num_groups() > MAX_OBJECTS
            || db.num_entries() > MAX_OBJECTS
        {
            return Err("EXPIRY_FIND_LIMIT".into());
        }
        let mut budget = Budget {
            deadline: Instant::now() + Duration::from_secs(2),
            steps: 0,
            bytes: 0,
            cancelled,
        };
        let mut groups = HashSet::new();
        let mut entries = HashSet::new();
        let mut entry_ids = Vec::new();
        let mut pending = vec![(db.root().id(), None, true)];
        while let Some((id, parent, inherited)) = pending.pop() {
            budget.step(0)?;
            if id.uuid().is_nil() || !groups.insert(id) || groups.len() > MAX_OBJECTS {
                return Err("EXPIRY_FIND_LIMIT".into());
            }
            let group = db.group(id).ok_or("EXPIRY_FIND_UNAVAILABLE")?;
            if group.parent_id() != parent {
                return Err("EXPIRY_FIND_UNAVAILABLE".into());
            }
            let searchable = group_searching_enabled(group.enable_searching, inherited);
            for entry_id in group.entry_ids() {
                budget.step(0)?;
                if entry_id.uuid().is_nil()
                    || !entries.insert(entry_id)
                    || entries.len() > MAX_OBJECTS
                {
                    return Err("EXPIRY_FIND_LIMIT".into());
                }
                let entry = db.entry(entry_id).ok_or("EXPIRY_FIND_UNAVAILABLE")?;
                if entry.parent_id() != id {
                    return Err("EXPIRY_FIND_UNAVAILABLE".into());
                }
                if !searchable || entry.times.expires != Some(true) {
                    continue;
                }
                let Some(expiry) = entry.times.expiry else {
                    continue;
                };
                if !window.matches(expiry) {
                    continue;
                }
                // Borrow only Title for the official exact TAN exclusion.
                // Passwords, references, history and other fields are never resolved.
                if entry.get(FIELD_TITLE) != Some("<TAN>") {
                    entry_ids.push(entry_id.uuid().to_string());
                }
            }
            let children = group.group_ids().collect::<Vec<_>>();
            if pending.len().saturating_add(children.len()) > MAX_OBJECTS {
                return Err("EXPIRY_FIND_LIMIT".into());
            }
            for child in children.into_iter().rev() {
                pending.push((child, Some(id), searchable));
            }
        }
        budget.step(0)?;
        if groups.len() != db.num_groups() || entries.len() != db.num_entries() {
            return Err("EXPIRY_FIND_UNAVAILABLE".into());
        }
        Ok(NativeAdvancedSearchResult {
            revision: self.revision,
            entry_ids,
        })
    }
}
