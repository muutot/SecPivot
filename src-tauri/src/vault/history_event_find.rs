//! Complete history events use borrowed native values and current entry IDs.
use super::quick_find::Budget;
use super::{VaultSession, FIELD_NOTES, FIELD_PASSWORD, FIELD_TITLE, FIELD_URL, FIELD_USERNAME};
use chrono::{Datelike, NaiveDateTime, Timelike};
use keepass::db::{CustomDataValue, EntryRef, Icon};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

const MAX_EVENTS: usize = 100_000;
const LIMIT: &str = "HISTORY_EVENT_FIND_LIMIT";
const UNAVAILABLE: &str = "HISTORY_EVENT_FIND_UNAVAILABLE";

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HistoryEventFindResult {
    pub revision: u64,
    pub events: Vec<HistoryEventFindEvent>,
}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HistoryEventFindEvent {
    pub entry_id: String,
    /// Zero is the earliest retained version, not the current history index.
    pub ordinal: u32,
    pub time: String,
    pub created: bool,
    pub changes: Vec<HistoryEventChange>,
}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HistoryEventChange {
    pub kind: &'static str,
    pub name: Option<String>,
    pub change: &'static str,
}

fn change(before: bool, after: bool) -> &'static str {
    match (before, after) {
        (false, true) => "added",
        (true, false) => "removed",
        _ => "modified",
    }
}
fn floor(time: Option<NaiveDateTime>) -> Option<i64> {
    time.map(|value| value.and_utc().timestamp())
}
/// KeePass 1.x unknown timestamps sort into the past, including timezone drift.
pub(super) fn time_key(time: NaiveDateTime) -> (bool, i64, u32) {
    if time.year() == 2999
        && time.month() == 12
        && (27..=29).contains(&time.day())
        && (
            time.day(),
            time.hour(),
            time.minute(),
            time.second(),
            time.nanosecond(),
        ) >= (27, 23, 59, 59, 0)
        && (
            time.day(),
            time.hour(),
            time.minute(),
            time.second(),
            time.nanosecond(),
        ) <= (29, 23, 59, 59, 0)
        && time.minute() == 59
        && time.second() == 59
    {
        (false, 0, 0)
    } else {
        (true, time.and_utc().timestamp(), time.nanosecond())
    }
}
pub(super) fn event_time(time: NaiveDateTime) -> Result<String, String> {
    if !(1..=9999).contains(&time.year()) {
        return Err(UNAVAILABLE.into());
    }
    Ok(time.format("%Y-%m-%dT%H:%M:%S%.9fZ").to_string())
}
fn add(changes: &mut Vec<HistoryEventChange>, kind: &'static str, different: bool) {
    if different {
        changes.push(HistoryEventChange {
            kind,
            name: None,
            change: "modified",
        });
    }
}

/// Charge the full borrowed content before a comparison. No resolver, execution,
/// plaintext DTO or value allocation is needed for a names-only report.
fn charge(entry: &EntryRef<'_>, budget: &mut Budget<'_>) -> Result<(), String> {
    for (name, value) in &entry.fields {
        budget.step(name.len().saturating_add(value.get().len()))?;
    }
    for (name, data) in &entry.custom_data {
        let len = match &data.value {
            Some(CustomDataValue::String(value)) => value.len(),
            Some(CustomDataValue::Binary(value)) => value.len(),
            None => 0,
        };
        budget.step(name.len().saturating_add(len))?;
    }
    for (name, data) in entry.attachments_named() {
        if entry.database().attachment(data.id()).is_none() {
            return Err(UNAVAILABLE.into());
        }
        budget.step(name.len().saturating_add(data.data.get().len()))?;
    }
    for tag in &entry.tags {
        budget.step(tag.len())?;
    }
    if let Some(auto) = &entry.autotype {
        budget.step(auto.default_sequence.as_ref().map_or(0, String::len))?;
        for association in &auto.associations {
            budget.step(
                association
                    .window
                    .len()
                    .saturating_add(association.sequence.len()),
            )?;
        }
    }
    budget.step(entry.override_url.as_ref().map_or(0, String::len))
}

/// KeePass DiffUtil's names-only comparisons. Protection changes count for
/// custom strings; standard-field missing/empty and protection are equivalent.
fn diff(
    before: &EntryRef<'_>,
    after: &EntryRef<'_>,
    budget: &mut Budget<'_>,
) -> Result<Vec<HistoryEventChange>, String> {
    charge(before, budget)?;
    charge(after, budget)?;
    let standard = [
        (FIELD_TITLE, "title"),
        (FIELD_USERNAME, "username"),
        (FIELD_PASSWORD, "password"),
        (FIELD_URL, "url"),
        (FIELD_NOTES, "notes"),
    ];
    let mut out = Vec::new();
    for (field, kind) in standard {
        let a = before.get(field).filter(|value| !value.is_empty());
        let b = after.get(field).filter(|value| !value.is_empty());
        if a != b {
            out.push(HistoryEventChange {
                kind,
                name: None,
                change: change(a.is_some(), b.is_some()),
            });
        }
    }
    // An underlying built-in fallback is ignored when both use a custom icon.
    let icon_equal = match (before.icon(), after.icon()) {
        (Some(Icon::Custom(a)), Some(Icon::Custom(b))) => a == b,
        _ => before.icon() == after.icon() && before.icon_builtin() == after.icon_builtin(),
    };
    add(&mut out, "icon", !icon_equal);
    add(
        &mut out,
        "qualityCheck",
        before.quality_check != after.quality_check,
    );
    let a = before.times.expires == Some(true);
    let b = after.times.expires == Some(true);
    if a != b || (a && floor(before.times.expiry) != floor(after.times.expiry)) {
        out.push(HistoryEventChange {
            kind: "expires",
            name: None,
            change: change(a, b),
        });
    }
    let names: BTreeSet<_> = before
        .fields
        .keys()
        .chain(after.fields.keys())
        .filter(|name| !name.is_empty())
        .filter(|name| !standard.iter().any(|(field, _)| *field == name.as_str()))
        .collect();
    for name in names {
        budget.step(0)?;
        let a = before.fields.get(name);
        let b = after.fields.get(name);
        if a != b {
            out.push(HistoryEventChange {
                kind: "customField",
                name: Some(name.clone()),
                change: change(a.is_some(), b.is_some()),
            });
        }
    }
    // The charge above validates every reference before any payload borrow.
    let names: BTreeSet<_> = before
        .attachments_named()
        .map(|(name, _)| name)
        .chain(after.attachments_named().map(|(name, _)| name))
        .filter(|name| !name.is_empty())
        .collect();
    for name in names {
        budget.step(0)?;
        let a = before.attachment_by_name(name);
        let b = after.attachment_by_name(name);
        if a.as_ref().map(|v| v.data.get()) != b.as_ref().map(|v| v.data.get()) {
            out.push(HistoryEventChange {
                kind: "attachment",
                name: Some(name.to_owned()),
                change: change(a.is_some(), b.is_some()),
            });
        }
    }
    add(
        &mut out,
        "foregroundColor",
        before.foreground_color != after.foreground_color,
    );
    add(
        &mut out,
        "backgroundColor",
        before.background_color != after.background_color,
    );
    add(&mut out, "tags", before.tags != after.tags);
    add(
        &mut out,
        "overrideUrl",
        before.override_url.as_deref().filter(|v| !v.is_empty())
            != after.override_url.as_deref().filter(|v| !v.is_empty()),
    );
    add(&mut out, "uuid", before.id() != after.id());
    let names: BTreeSet<_> = before
        .custom_data
        .keys()
        .chain(after.custom_data.keys())
        .filter(|name| !name.is_empty())
        .collect();
    for name in names {
        budget.step(0)?;
        let a = before.custom_data.get(name);
        let b = after.custom_data.get(name);
        if a.and_then(|v| v.value.as_ref()) != b.and_then(|v| v.value.as_ref())
            || floor(a.and_then(|v| v.last_modification_time))
                != floor(b.and_then(|v| v.last_modification_time))
        {
            out.push(HistoryEventChange {
                kind: "customData",
                name: Some(name.clone()),
                change: change(
                    a.and_then(|v| v.value.as_ref()).is_some(),
                    b.and_then(|v| v.value.as_ref()).is_some(),
                ),
            });
        }
    }
    add(&mut out, "autoType", before.autotype != after.autotype);
    // DiffUtil emits an organizational fallback when no named change explains
    // other entry metadata. Access timestamps and nested history are ignored.
    if out.is_empty()
        && (floor(before.times.creation) != floor(after.times.creation)
            || floor(before.times.last_modification) != floor(after.times.last_modification)
            || floor(before.times.expiry) != floor(after.times.expiry)
            || before.times.expires != after.times.expires
            || before.icon_builtin() != after.icon_builtin()
            || before.override_url != after.override_url
            || before.custom_data != after.custom_data
            || before.fields.iter().any(|(name, value)| {
                !standard.iter().any(|(field, _)| *field == name.as_str())
                    && after.fields.get(name) != Some(value)
            })
            || after.fields.keys().any(|name| {
                !standard.iter().any(|(field, _)| *field == name.as_str())
                    && !before.fields.contains_key(name)
            })
            || before.attachments_named().any(|(name, a)| {
                after
                    .attachment_by_name(name)
                    .is_some_and(|b| a.data != b.data)
            }))
    {
        add(&mut out, "organization", true);
    }
    budget.step(0)?;
    Ok(out)
}

impl VaultSession {
    pub(crate) fn find_history_events(
        &self,
        revision: u64,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<HistoryEventFindResult, String> {
        self.advanced_search_origin(revision)?;
        let db = self.require_db()?;
        let mut budget = Budget {
            deadline: Instant::now() + Duration::from_secs(2),
            steps: 0,
            bytes: 0,
            cancelled,
        };
        let rows = super::password_find_rows::collect_rows(db, &mut budget, LIMIT, UNAVAILABLE)?;
        let mut events = Vec::new();
        // Every current entry, including the bin and disabled-search groups.
        for row in rows {
            budget.step(0)?;
            let entry = db.entry(row.id).ok_or(UNAVAILABLE)?;
            let count = entry.history.as_ref().map_or(0, |h| h.get_entries().len());
            if count.saturating_add(1) > MAX_EVENTS.saturating_sub(events.len()) {
                return Err(LIMIT.into());
            }
            let mut versions = Vec::with_capacity(count + 1);
            for index in 0..count {
                budget.step(0)?;
                let version = entry.historical(index).ok_or(UNAVAILABLE)?;
                let time = version
                    .times
                    .last_modification
                    .ok_or("HISTORY_EVENT_FIND_DATE_UNAVAILABLE")?;
                versions.push((time, version));
            }
            let time = entry
                .times
                .last_modification
                .ok_or("HISTORY_EVENT_FIND_DATE_UNAVAILABLE")?;
            versions.push((time, db.entry(row.id).ok_or(UNAVAILABLE)?));
            // Stable equal-time order retains native top-level history then current.
            versions.sort_by_key(|(time, _)| time_key(*time));
            for ordinal in (0..versions.len()).rev() {
                budget.step(0)?;
                let (time, version) = &versions[ordinal];
                let changes = if ordinal == 0 {
                    Vec::new()
                } else {
                    diff(&versions[ordinal - 1].1, version, &mut budget)?
                };
                events.push((
                    *time,
                    HistoryEventFindEvent {
                        entry_id: row.id.uuid().to_string(),
                        ordinal: ordinal as u32,
                        time: event_time(*time)?,
                        created: ordinal == 0,
                        changes,
                    },
                ));
            }
        }
        // Stable ties preserve current-entry preorder then reverse version order.
        events.sort_by_key(|(time, _)| std::cmp::Reverse(time_key(*time)));
        budget.step(0)?;
        Ok(HistoryEventFindResult {
            revision: self.revision,
            events: events.into_iter().map(|(_, event)| event).collect(),
        })
    }
}
