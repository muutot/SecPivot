//! Encrypted, names-only database transaction journal, separate from entry history.
use super::helpers::recycle_bin_id;
use super::quick_find::Budget;
use super::{VaultSession, FIELD_TITLE};
use chrono::{NaiveDateTime, Utc};
use keepass::db::{CustomDataItem, CustomDataValue, EntryRef, GroupId, GroupRef};
use keepass::Database;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::time::{Duration, Instant};
use uuid::Uuid;

pub(crate) const PREFIX: &str = "SecPivot.ChangeJournal.v1.";
const MAX_RECORDS: usize = 100_000;
const MAX_BYTES: usize = 64 * 1024 * 1024;
const INVALID: &str = "DATABASE_CHANGE_LOG_INVALID";
const LIMIT: &str = "DATABASE_CHANGE_LOG_LIMIT";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum DatabaseChangeObject {
    Entry,
    Group,
    Database,
    Icon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum DatabaseChangeAction {
    Created,
    Modified,
    Moved,
    Deleted,
    Restored,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DatabaseChangeRecord {
    pub id: String,
    pub batch_id: String,
    pub time: String,
    pub object_type: DatabaseChangeObject,
    pub object_id: Option<String>,
    /// Only a bounded, unprotected object label; never other field values.
    pub name: String,
    pub action: DatabaseChangeAction,
    pub changes: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct JournalBatch {
    version: u32,
    batch_id: String,
    time: String,
    records: Vec<DatabaseChangeRecord>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DatabaseChangeLog {
    pub revision: u64,
    pub records: Vec<DatabaseChangeRecord>,
}

const CHANGE_KINDS: &[&str] = &[
    "title",
    "username",
    "password",
    "url",
    "notes",
    "customFields",
    "attachments",
    "icon",
    "tags",
    "autoType",
    "overrideUrl",
    "qualityCheck",
    "expires",
    "dates",
    "history",
    "location",
    "customData",
    "name",
    "searching",
    "entryOrder",
    "groupOrder",
    "kdf",
    "cipher",
    "compression",
    "format",
    "memoryProtection",
    "defaultUsername",
    "historySettings",
    "recycleBin",
    "templates",
    "masterKey",
    "databaseColor",
    "deletedObjects",
    "favorite",
    "websiteRules",
    "linkedFields",
];

fn valid_id(value: &str) -> bool {
    Uuid::parse_str(value).is_ok_and(|id| !id.is_nil() && id.to_string() == value)
}

fn label(value: &str) -> String {
    if value.len() <= 4096 && !value.chars().any(char::is_control) {
        value.to_owned()
    } else {
        String::new()
    }
}

fn utc_time(value: &str) -> bool {
    // Fixed-width `YYYY-MM-DDThh:mm:ss.nnnnnnnnnZ`: nine digits keep lexical
    // order equal to chronological order.
    NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.9fZ")
        .is_ok_and(|date| format_time(date).is_ok_and(|s| s == value))
}

/// Parse all owned batches without truncating, mutating, or interpreting values.
pub(crate) fn read_records(db: &Database) -> Result<Vec<DatabaseChangeRecord>, String> {
    let mut records = Vec::new();
    let mut seen = HashSet::new();
    let mut bytes = 0usize;
    for (key, item) in &db.meta.custom_data {
        let Some(id) = key.strip_prefix(PREFIX) else {
            continue;
        };
        let Some(CustomDataValue::String(value)) = &item.value else {
            return Err(INVALID.into());
        };
        bytes = bytes.checked_add(value.len()).ok_or(LIMIT)?;
        if bytes > MAX_BYTES || !valid_id(id) {
            return Err(LIMIT.into());
        }
        let batch: JournalBatch = serde_json::from_str(value).map_err(|_| INVALID)?;
        if batch.version != 1
            || batch.batch_id != id
            || !utc_time(&batch.time)
            || batch.records.is_empty()
            || batch.records.len() > MAX_RECORDS.saturating_sub(records.len())
        {
            return Err(INVALID.into());
        }
        for record in batch.records {
            if !valid_id(&record.id)
                || !seen.insert(record.id.clone())
                || record.batch_id != id
                || record.time != batch.time
                || record.name.len() > 4096
                || record.name.chars().any(char::is_control)
                || (record.object_type == DatabaseChangeObject::Database)
                    != record.object_id.is_none()
                || record.object_id.as_deref().is_some_and(|id| !valid_id(id))
                || record.changes.len() > CHANGE_KINDS.len()
                || record
                    .changes
                    .iter()
                    .any(|kind| !CHANGE_KINDS.contains(&kind.as_str()))
                || record.changes.iter().collect::<HashSet<_>>().len() != record.changes.len()
            {
                return Err(INVALID.into());
            }
            records.push(record);
        }
    }
    // Batches are newest first; inside one batch the stored record order is
    // the mutation's own order, and a serialized batch is never reordered.
    records.sort_by(|a, b| b.time.cmp(&a.time));
    Ok(records)
}

struct Topology {
    groups: BTreeMap<String, (GroupId, bool)>,
    entries: BTreeMap<String, (keepass::db::EntryId, bool)>,
}

fn topology(db: &Database, budget: &mut Budget<'_>) -> Result<Topology, String> {
    let rows = super::password_find_rows::collect_rows(db, budget, LIMIT, INVALID)?;
    let mut entries = BTreeMap::new();
    for row in rows {
        entries.insert(row.id.uuid().to_string(), (row.id, row.recycled));
    }
    let bin = recycle_bin_id(db);
    let mut groups = BTreeMap::new();
    let mut pending = vec![(db.root().id(), false)];
    while let Some((id, recycled)) = pending.pop() {
        budget.step(0)?;
        let group = db.group(id).ok_or(INVALID)?;
        let recycled = recycled || bin == Some(id);
        groups.insert(id.uuid().to_string(), (id, recycled));
        for child in group.group_ids() {
            pending.push((child, recycled));
        }
    }
    Ok(Topology { groups, entries })
}

fn add(out: &mut Vec<String>, name: &str, changed: bool) {
    if changed && !out.iter().any(|value| value == name) {
        out.push(name.to_owned());
    }
}

fn entry_changes(
    a: &EntryRef<'_>,
    b: &EntryRef<'_>,
    budget: &mut Budget<'_>,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let names: BTreeSet<_> = a.fields.keys().chain(b.fields.keys()).collect();
    for name in names {
        let old = a.fields.get(name);
        let new = b.fields.get(name);
        budget.step(
            name.len()
                .saturating_add(old.map_or(0, |v| v.get().len()))
                .saturating_add(new.map_or(0, |v| v.get().len())),
        )?;
        let kind = match name.as_str() {
            "Title" => "title",
            "UserName" => "username",
            "Password" => "password",
            "URL" => "url",
            "Notes" => "notes",
            "SecPivot.Favorite" => "favorite",
            "SecPivot.OriginalGroup" => "location",
            "SecPivot.WebsiteRules" => "websiteRules",
            "SecPivot.LinkedFields" => "linkedFields",
            _ => "customFields",
        };
        add(&mut out, kind, old != new);
    }
    let names: BTreeSet<_> = a
        .attachments_named()
        .map(|(n, _)| n)
        .chain(b.attachments_named().map(|(n, _)| n))
        .collect();
    for name in names {
        let old = a.attachment_by_name(name);
        let new = b.attachment_by_name(name);
        budget.step(
            name.len()
                .saturating_add(old.as_ref().map_or(0, |v| v.data.get().len()))
                .saturating_add(new.as_ref().map_or(0, |v| v.data.get().len())),
        )?;
        add(
            &mut out,
            "attachments",
            old.as_ref().map(|v| &v.data) != new.as_ref().map(|v| &v.data),
        );
    }
    add(
        &mut out,
        "icon",
        a.icon() != b.icon() || a.icon_builtin() != b.icon_builtin(),
    );
    add(&mut out, "tags", a.tags != b.tags);
    add(&mut out, "autoType", a.autotype != b.autotype);
    add(&mut out, "overrideUrl", a.override_url != b.override_url);
    add(&mut out, "qualityCheck", a.quality_check != b.quality_check);
    add(
        &mut out,
        "expires",
        a.times.expires != b.times.expires || a.times.expiry != b.times.expiry,
    );
    add(&mut out, "dates", a.times.creation != b.times.creation);
    add(
        &mut out,
        "history",
        a.history.as_ref().map(|h| h.get_entries().len())
            != b.history.as_ref().map(|h| h.get_entries().len()),
    );
    add(
        &mut out,
        "location",
        a.parent_id() != b.parent_id() || a.times.location_changed != b.times.location_changed,
    );
    add(&mut out, "customData", a.custom_data != b.custom_data);
    budget.step(0)?;
    Ok(out)
}

fn group_changes(a: &GroupRef<'_>, b: &GroupRef<'_>) -> Vec<String> {
    let mut out = Vec::new();
    add(&mut out, "name", a.name != b.name);
    add(&mut out, "notes", a.notes != b.notes);
    add(&mut out, "tags", a.tags != b.tags);
    add(
        &mut out,
        "icon",
        a.icon() != b.icon() || a.icon_builtin() != b.icon_builtin(),
    );
    add(
        &mut out,
        "searching",
        a.enable_searching != b.enable_searching,
    );
    add(
        &mut out,
        "autoType",
        a.enable_autotype != b.enable_autotype
            || a.default_autotype_sequence != b.default_autotype_sequence,
    );
    add(
        &mut out,
        "expires",
        a.times.expires != b.times.expires || a.times.expiry != b.times.expiry,
    );
    add(&mut out, "dates", a.times.creation != b.times.creation);
    add(
        &mut out,
        "location",
        a.parent_id() != b.parent_id() || a.times.location_changed != b.times.location_changed,
    );
    add(&mut out, "customData", a.custom_data != b.custom_data);
    add(&mut out, "entryOrder", !a.entry_ids().eq(b.entry_ids()));
    add(&mut out, "groupOrder", !a.group_ids().eq(b.group_ids()));
    out
}

fn database_changes(a: &Database, b: &Database) -> Vec<String> {
    let mut out = Vec::new();
    add(&mut out, "kdf", a.config.kdf_config != b.config.kdf_config);
    add(
        &mut out,
        "cipher",
        a.config.outer_cipher_config != b.config.outer_cipher_config
            || a.config.inner_cipher_config != b.config.inner_cipher_config,
    );
    add(
        &mut out,
        "compression",
        a.config.compression_config != b.config.compression_config,
    );
    add(&mut out, "format", a.config.version != b.config.version);
    add(
        &mut out,
        "name",
        a.meta.database_name != b.meta.database_name,
    );
    add(
        &mut out,
        "notes",
        a.meta.database_description != b.meta.database_description,
    );
    add(
        &mut out,
        "defaultUsername",
        a.meta.default_username != b.meta.default_username,
    );
    add(
        &mut out,
        "memoryProtection",
        a.meta.memory_protection != b.meta.memory_protection,
    );
    add(
        &mut out,
        "historySettings",
        a.meta.history_max_items != b.meta.history_max_items
            || a.meta.history_max_size != b.meta.history_max_size
            || a.meta.maintenance_history_days != b.meta.maintenance_history_days,
    );
    add(
        &mut out,
        "recycleBin",
        a.meta.recyclebin_enabled != b.meta.recyclebin_enabled
            || a.meta.recyclebin_uuid != b.meta.recyclebin_uuid,
    );
    add(
        &mut out,
        "templates",
        a.meta.entry_templates_group != b.meta.entry_templates_group,
    );
    add(
        &mut out,
        "masterKey",
        a.meta.master_key_changed != b.meta.master_key_changed
            || a.meta.master_key_change_rec != b.meta.master_key_change_rec
            || a.meta.master_key_change_force != b.meta.master_key_change_force
            || a.meta.master_key_change_force_once != b.meta.master_key_change_force_once,
    );
    add(&mut out, "databaseColor", a.meta.color != b.meta.color);
    let keys: BTreeSet<_> = a
        .meta
        .custom_data
        .keys()
        .chain(b.meta.custom_data.keys())
        .filter(|k| !k.starts_with(PREFIX))
        .collect();
    add(
        &mut out,
        "customData",
        keys.into_iter()
            .any(|key| a.meta.custom_data.get(key) != b.meta.custom_data.get(key))
            || a.config.public_custom_data != b.config.public_custom_data,
    );
    add(
        &mut out,
        "deletedObjects",
        a.deleted_objects != b.deleted_objects,
    );
    out
}

/// Newest retained batch time, or None for an empty journal.
fn newest_time(records: &[DatabaseChangeRecord]) -> Option<NaiveDateTime> {
    records.first().and_then(|record| {
        NaiveDateTime::parse_from_str(&record.time, "%Y-%m-%dT%H:%M:%S%.9fZ").ok()
    })
}

/// Batches are ordered by time, so a new batch must sort after every retained
/// one even when the wall clock repeats or moves backwards.
fn next_batch_time(records: &[DatabaseChangeRecord], now: NaiveDateTime) -> Result<String, String> {
    let time = match newest_time(records) {
        Some(newest) if newest >= now => newest
            .checked_add_signed(chrono::Duration::nanoseconds(1))
            .ok_or(INVALID)?,
        _ => now,
    };
    format_time(time)
}

/// `%.9f` pads to at least nine digits but drops trailing zeros, which breaks
/// lexical ordering; emit the fixed-width form explicitly.
pub(super) fn format_time(time: NaiveDateTime) -> Result<String, String> {
    super::history_event_find::event_time(time)?;
    use chrono::{Datelike, Timelike};
    Ok(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:09}Z",
        time.year(),
        time.month(),
        time.day(),
        time.hour(),
        time.minute(),
        time.second(),
        time.nanosecond()
    ))
}

fn action(before: bool, after: bool, changes: &[String]) -> DatabaseChangeAction {
    if !before && after {
        DatabaseChangeAction::Deleted
    } else if before && !after {
        DatabaseChangeAction::Restored
    } else if changes.iter().any(|kind| kind == "location") {
        DatabaseChangeAction::Moved
    } else {
        DatabaseChangeAction::Modified
    }
}

/// Prepare a complete immutable batch on the candidate before session publication.
/// Failure leaves both the live database and candidate journal untouched.
pub(super) fn append_changes(before: &Database, after: &mut Database) -> Result<(), String> {
    let retained = read_records(after)?;
    let cancelled = || false;
    let mut budget = Budget {
        deadline: Instant::now() + Duration::from_secs(2),
        steps: 0,
        bytes: 0,
        cancelled: &cancelled,
    };
    let old = topology(before, &mut budget)?;
    let new = topology(after, &mut budget)?;
    let batch_id = Uuid::new_v4().to_string();
    let time = next_batch_time(&retained, Utc::now().naive_utc())?;
    let mut records = Vec::new();
    let mut push = |kind, id: Option<String>, name: String, action, changes: Vec<String>| {
        records.push(DatabaseChangeRecord {
            id: Uuid::new_v4().to_string(),
            batch_id: batch_id.clone(),
            time: time.clone(),
            object_type: kind,
            object_id: id,
            name,
            action,
            changes,
        });
    };
    let ids: BTreeSet<_> = old.entries.keys().chain(new.entries.keys()).collect();
    for id in ids {
        budget.step(0)?;
        match (old.entries.get(id), new.entries.get(id)) {
            (Some((a, recycled_a)), Some((b, recycled_b))) => {
                let a = before.entry(*a).ok_or(INVALID)?;
                let b = after.entry(*b).ok_or(INVALID)?;
                let changes = entry_changes(&a, &b, &mut budget)?;
                if !changes.is_empty() {
                    let name = b
                        .fields
                        .get(FIELD_TITLE)
                        .filter(|v| !v.is_protected())
                        .map_or_else(String::new, |v| label(v.get()));
                    push(
                        DatabaseChangeObject::Entry,
                        Some(id.clone()),
                        name,
                        action(*recycled_a, *recycled_b, &changes),
                        changes,
                    );
                }
            }
            (old_entry, new_entry) => {
                let entry = new_entry
                    .and_then(|(id, _)| after.entry(*id))
                    .or_else(|| old_entry.and_then(|(id, _)| before.entry(*id)))
                    .ok_or(INVALID)?;
                let name = entry
                    .fields
                    .get(FIELD_TITLE)
                    .filter(|v| !v.is_protected())
                    .map_or_else(String::new, |v| label(v.get()));
                push(
                    DatabaseChangeObject::Entry,
                    Some(id.clone()),
                    name,
                    if new_entry.is_some() {
                        DatabaseChangeAction::Created
                    } else {
                        DatabaseChangeAction::Deleted
                    },
                    Vec::new(),
                );
            }
        }
    }
    let ids: BTreeSet<_> = old.groups.keys().chain(new.groups.keys()).collect();
    for id in ids {
        budget.step(0)?;
        match (old.groups.get(id), new.groups.get(id)) {
            (Some((a, recycled_a)), Some((b, recycled_b))) => {
                let a = before.group(*a).ok_or(INVALID)?;
                let b = after.group(*b).ok_or(INVALID)?;
                let changes = group_changes(&a, &b);
                if !changes.is_empty() {
                    push(
                        DatabaseChangeObject::Group,
                        Some(id.clone()),
                        label(&b.name),
                        action(*recycled_a, *recycled_b, &changes),
                        changes,
                    );
                }
            }
            (old_group, new_group) => {
                let group = new_group
                    .and_then(|(id, _)| after.group(*id))
                    .or_else(|| old_group.and_then(|(id, _)| before.group(*id)))
                    .ok_or(INVALID)?;
                push(
                    DatabaseChangeObject::Group,
                    Some(id.clone()),
                    label(&group.name),
                    if new_group.is_some() {
                        DatabaseChangeAction::Created
                    } else {
                        DatabaseChangeAction::Deleted
                    },
                    Vec::new(),
                );
            }
        }
    }
    let changes = database_changes(before, after);
    if !changes.is_empty() {
        push(
            DatabaseChangeObject::Database,
            None,
            label(after.meta.database_name.as_deref().unwrap_or_default()),
            DatabaseChangeAction::Modified,
            changes,
        );
    }
    let old_icons: BTreeMap<_, _> = before
        .iter_all_custom_icons()
        .map(|icon| (icon.id().uuid().to_string(), icon))
        .collect();
    let new_icons: BTreeMap<_, _> = after
        .iter_all_custom_icons()
        .map(|icon| (icon.id().uuid().to_string(), icon))
        .collect();
    for id in old_icons
        .keys()
        .chain(new_icons.keys())
        .collect::<BTreeSet<_>>()
    {
        budget.step(0)?;
        match (old_icons.get(id), new_icons.get(id)) {
            (Some(a), Some(b)) if a.data != b.data || a.name != b.name => push(
                DatabaseChangeObject::Icon,
                Some(id.clone()),
                label(b.name.as_deref().unwrap_or_default()),
                DatabaseChangeAction::Modified,
                vec!["icon".into()],
            ),
            (None, Some(b)) => push(
                DatabaseChangeObject::Icon,
                Some(id.clone()),
                label(b.name.as_deref().unwrap_or_default()),
                DatabaseChangeAction::Created,
                Vec::new(),
            ),
            (Some(a), None) => push(
                DatabaseChangeObject::Icon,
                Some(id.clone()),
                label(a.name.as_deref().unwrap_or_default()),
                DatabaseChangeAction::Deleted,
                Vec::new(),
            ),
            _ => {}
        }
    }
    if records.is_empty() {
        return Ok(());
    }
    if records.len() > MAX_RECORDS.saturating_sub(retained.len()) {
        return Err(LIMIT.into());
    }
    let batch = JournalBatch {
        version: 1,
        batch_id: batch_id.clone(),
        time,
        records,
    };
    let value = serde_json::to_string(&batch).map_err(|_| INVALID)?;
    let used = after
        .meta
        .custom_data
        .iter()
        .filter(|(key, _)| key.starts_with(PREFIX))
        .try_fold(0usize, |total, (_, item)| {
            if let Some(CustomDataValue::String(value)) = &item.value {
                total.checked_add(value.len()).ok_or(LIMIT)
            } else {
                Err(INVALID)
            }
        })?;
    if value.len() > MAX_BYTES.saturating_sub(used) {
        return Err(LIMIT.into());
    }
    let key = format!("{PREFIX}{batch_id}");
    if after.meta.custom_data.contains_key(&key) {
        return Err(INVALID.into());
    }
    after.meta.custom_data.insert(
        key,
        CustomDataItem {
            value: Some(CustomDataValue::String(value)),
            last_modification_time: Some(Utc::now().naive_utc()),
        },
    );
    Ok(())
}

/// Test oracle: databases are equal once the journal batches are removed.
#[cfg(test)]
pub(crate) fn equal_without_journal(a: &Database, b: &Database) -> bool {
    let strip = |db: &Database| {
        let mut db = db.clone();
        db.meta
            .custom_data
            .retain(|key, _| !key.starts_with(PREFIX));
        db
    };
    strip(a) == strip(b)
}

/// Test oracle for callers that captured only `Meta` before the mutation.
#[cfg(test)]
pub(crate) fn meta_equal_without_journal(a: &keepass::db::Meta, b: &keepass::db::Meta) -> bool {
    let strip = |meta: &keepass::db::Meta| {
        let mut meta = meta.clone();
        meta.custom_data.retain(|key, _| !key.starts_with(PREFIX));
        meta
    };
    strip(a) == strip(b)
}

impl VaultSession {
    pub(crate) fn database_change_log(&self, revision: u64) -> Result<DatabaseChangeLog, String> {
        self.advanced_search_origin(revision)?;
        Ok(DatabaseChangeLog {
            revision,
            records: read_records(self.require_db()?)?,
        })
    }

    /// The session journal must be readable before bytes are persisted.
    pub(crate) fn ensure_journal_intact(&self) -> Result<(), String> {
        read_records(self.require_db()?)?;
        Ok(())
    }
}
