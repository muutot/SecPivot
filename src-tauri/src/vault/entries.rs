//! Entry and group CRUD on the open `VaultSession`, including history and the
//! recycle bin (extracted from mod.rs).

use super::helpers::{
    ensure_recycle_bin, entry_has_otp, group_contains, parse_entry_id, parse_group_id,
    recycle_bin_id, resolve_group_id, touch_access, touch_group_access,
};
use super::serialize::{
    add_attachment_payloads, apply_patch_fields, attachment_size, custom_data_entries,
    decode_attachments, delete_history_entry, entry_size, format_iso, history_cap,
    resolve_entry_icon_update, resolve_entry_patch_icon, sync_attachments, sync_custom_fields,
    trim_entry_history, trim_entry_history_by_size, write_fields, AttachmentPayload,
};
use super::*;
use keepass::db::{
    AutoType, AutoTypeAssociation, EntryId, EntryMut, EntryRef, GroupId, Icon, Meta, Times, Value,
};
use std::collections::{HashMap, HashSet};

fn normalize_optional_sequence(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// Replace exposed settings while retaining native options absent from the editor DTO.
pub(super) fn build_entry_autotype(
    input: &EntryAutoTypeInput,
    previous: Option<&AutoType>,
) -> AutoType {
    AutoType {
        enabled: input.enabled,
        default_sequence: normalize_optional_sequence(input.default_sequence.as_deref()),
        data_transfer_obfuscation: previous
            .map(|config| config.data_transfer_obfuscation.clone())
            .unwrap_or_default(),
        associations: input
            .associations
            .iter()
            .map(|a| AutoTypeAssociation {
                window: a.window.trim().to_owned(),
                sequence: a.sequence.clone(),
            })
            .collect(),
    }
}

/// KeePass's per-entry history byte budget when the metadata omits it.
const DEFAULT_HISTORY_SIZE: isize = 6 * 1024 * 1024;

/// Both retention limits from the database meta: the snapshot-count cap and
/// cumulative byte budget (absent = KeePass default, negative = unlimited).
pub(crate) fn history_limits(meta: &Meta) -> (usize, i64) {
    (
        history_cap(meta),
        meta.history_max_size.unwrap_or(DEFAULT_HISTORY_SIZE) as i64,
    )
}

/// Per-snapshot recursive totals in stored order (newest first), used by
/// `trim_entry_history_by_size`. `entry_ref` must view the entry *after* the
/// tracking scope dropped, so index 0 is the just-appended pre-change
/// snapshot and every size lines up with the list being trimmed.
pub(crate) fn snapshot_sizes(entry_ref: &EntryRef<'_>) -> Vec<u64> {
    let Some(history) = entry_ref.history.as_ref() else {
        return Vec::new();
    };
    let count = history.get_entries().len();
    (0..count)
        .map(|index| {
            entry_ref
                .historical(index)
                .map(|snapshot| entry_size(&snapshot).total())
                .unwrap_or(0)
        })
        .collect()
}

/// All user-visible custom fields of an entry (reserved and KPRPC config
/// fields excluded), with full values — backend-internal only.
fn visible_custom_fields(entry: &EntryRef<'_>) -> Vec<CustomField> {
    let mut fields: Vec<CustomField> = entry
        .fields
        .iter()
        .filter(|(name, _)| {
            !name.is_empty()
                && !RESERVED_FIELDS.contains(&name.as_str())
                && name.as_str() != FIELD_KPRPC_CONFIG
        })
        .map(|(name, value)| CustomField {
            name: name.clone(),
            value: value.get().clone(),
            protected: value.is_protected(),
        })
        .collect();
    fields.sort_by(|a, b| a.name.cmp(&b.name));
    fields
}

/// Union-by-name diff of two custom-field lists (values compared including
/// protection flags; the backend holds the real protected values).
fn diff_custom_fields(
    historical: &[CustomField],
    current: &[CustomField],
) -> Vec<HistoryItemChange> {
    let current_by_name: HashMap<&str, &CustomField> =
        current.iter().map(|f| (f.name.as_str(), f)).collect();
    let mut changes: Vec<HistoryItemChange> = Vec::new();
    for vf in historical {
        match current_by_name.get(vf.name.as_str()) {
            None => changes.push(HistoryItemChange {
                name: vf.name.clone(),
                change: "removed".to_owned(),
            }),
            Some(cf) => {
                if cf.protected != vf.protected || cf.value != vf.value {
                    changes.push(HistoryItemChange {
                        name: vf.name.clone(),
                        change: "modified".to_owned(),
                    });
                }
            }
        }
    }
    for cf in current {
        if !historical.iter().any(|vf| vf.name == cf.name) {
            changes.push(HistoryItemChange {
                name: cf.name.clone(),
                change: "added".to_owned(),
            });
        }
    }
    changes.sort_by(|a, b| a.name.cmp(&b.name));
    changes
}

/// Union-by-key diff of two `CustomData` projections.
fn diff_custom_data(
    historical: &[CustomDataEntry],
    current: &[CustomDataEntry],
) -> Vec<HistoryItemChange> {
    let current_by_key: HashMap<&str, &CustomDataEntry> = current
        .iter()
        .map(|item| (item.key.as_str(), item))
        .collect();
    let mut changes: Vec<HistoryItemChange> = Vec::new();
    for vf in historical {
        match current_by_key.get(vf.key.as_str()) {
            None => changes.push(HistoryItemChange {
                name: vf.key.clone(),
                change: "removed".to_owned(),
            }),
            Some(item) => {
                if item.value != vf.value || item.binary != vf.binary {
                    changes.push(HistoryItemChange {
                        name: vf.key.clone(),
                        change: "modified".to_owned(),
                    });
                }
            }
        }
    }
    for item in current {
        if !historical.iter().any(|vf| vf.key == item.key) {
            changes.push(HistoryItemChange {
                name: item.key.clone(),
                change: "added".to_owned(),
            });
        }
    }
    changes.sort_by(|a, b| a.name.cmp(&b.name));
    changes
}

/// Compare native bytes and protection by name, without copying payloads or
/// treating database-local IDs as content. Dangling references stay omitted.
fn diff_attachments(historical: &EntryRef<'_>, current: &EntryRef<'_>) -> Vec<HistoryItemChange> {
    let historical: HashMap<_, _> = historical
        .attachments_named()
        .filter(|(_, data)| attachment_size(data).is_some())
        .collect();
    let current_by_name: HashMap<_, _> = current
        .attachments_named()
        .filter(|(_, data)| attachment_size(data).is_some())
        .collect();
    let mut changes: Vec<HistoryItemChange> = Vec::new();
    for (name, va) in &historical {
        match current_by_name.get(name) {
            None => changes.push(HistoryItemChange {
                name: (*name).to_owned(),
                change: "removed".to_owned(),
            }),
            Some(ca) => {
                if ca.data != va.data {
                    changes.push(HistoryItemChange {
                        name: (*name).to_owned(),
                        change: "modified".to_owned(),
                    });
                }
            }
        }
    }
    for name in current_by_name.keys() {
        if !historical.contains_key(name) {
            changes.push(HistoryItemChange {
                name: (*name).to_owned(),
                change: "added".to_owned(),
            });
        }
    }
    changes.sort_by(|a, b| a.name.cmp(&b.name));
    changes
}

/// Full editor content identity uses native optional values and protection,
/// including raw expiry and creation. Movement and access/use bookkeeping are
/// independent; database-local binary IDs never identify content.
fn full_entry_content_changed(before: &EntryRef<'_>, current: &EntryRef<'_>) -> bool {
    before.fields != current.fields
        || before.autotype != current.autotype
        || before.tags != current.tags
        || before.custom_data != current.custom_data
        || before.icon() != current.icon()
        || before.icon_builtin() != current.icon_builtin()
        || before.foreground_color != current.foreground_color
        || before.background_color != current.background_color
        || before.override_url != current.override_url
        || before.quality_check != current.quality_check
        || before.times.creation != current.times.creation
        || before.times.expiry != current.times.expiry
        || before.times.expires != current.times.expires
        || !diff_attachments(before, current).is_empty()
}

/// Compare two entry states field by field. Runs in the backend so the
/// password and protected custom-field values (which are never serialized to
/// the renderer) still take part in the comparison. Shared by the per-entry
/// history view (snapshot vs current) and the vault-wide change timeline
/// (consecutive snapshots).
pub(crate) fn history_diff(historical: &EntryRef<'_>, current: &EntryRef<'_>) -> HistoryDiff {
    // Standard fields compare value and protection flag together, like custom
    // fields below. A missing field still equals an empty one by value.
    let field_of = |entry: &EntryRef<'_>, field: &str| {
        entry
            .fields
            .get(field)
            .map(|value| (value.get().to_owned(), value.is_protected()))
            .unwrap_or_default()
    };
    let icon_ids = |entry: &EntryRef<'_>| match entry.icon() {
        Some(Icon::BuiltIn(id)) => (Some(*id as u32), None::<String>),
        Some(Icon::Custom(id)) => (None, Some(id.uuid().to_string())),
        _ => (None, None),
    };
    let tags_of = |entry: &EntryRef<'_>| {
        if entry.tags.is_empty() {
            None
        } else {
            Some(entry.tags.join(", "))
        }
    };
    let (historical_icon, historical_custom_icon) = icon_ids(historical);
    let (current_icon, current_custom_icon) = icon_ids(current);
    let historical_fields = visible_custom_fields(historical);
    let current_fields = visible_custom_fields(current);

    HistoryDiff {
        auto_type: historical.autotype != current.autotype,
        override_url: historical.override_url != current.override_url,
        created: historical.times.creation != current.times.creation,
        title: field_of(historical, FIELD_TITLE) != field_of(current, FIELD_TITLE),
        username: field_of(historical, FIELD_USERNAME) != field_of(current, FIELD_USERNAME),
        password: field_of(historical, FIELD_PASSWORD) != field_of(current, FIELD_PASSWORD),
        url: field_of(historical, FIELD_URL) != field_of(current, FIELD_URL),
        notes: field_of(historical, FIELD_NOTES) != field_of(current, FIELD_NOTES),
        expires: historical.times.expiry != current.times.expiry
            || historical.times.expires != current.times.expires,
        has_totp: entry_has_otp(historical) != entry_has_otp(current),
        icon: historical_icon != current_icon
            || historical_custom_icon != current_custom_icon
            || historical.icon_builtin() != current.icon_builtin(),
        color: historical.background_color != current.background_color,
        foreground_color: historical.foreground_color != current.foreground_color,
        tags: tags_of(historical) != tags_of(current),
        favorite: (historical.get(FIELD_FAVORITE) == Some(FIELD_FAVORITE_TRUE))
            != (current.get(FIELD_FAVORITE) == Some(FIELD_FAVORITE_TRUE)),
        quality_check: historical.quality_check != current.quality_check,
        website_rules: historical.fields.get(FIELD_WEBSITE_RULES)
            != current.fields.get(FIELD_WEBSITE_RULES),
        linked_fields: historical.fields.get(FIELD_LINKED_FIELDS)
            != current.fields.get(FIELD_LINKED_FIELDS),
        custom_fields: diff_custom_fields(&historical_fields, &current_fields),
        custom_data: diff_custom_data(
            &custom_data_entries(&historical.custom_data),
            &custom_data_entries(&current.custom_data),
        ),
        attachments: diff_attachments(historical, current),
    }
}

/// Project optional values literally. Do not invent defaults for missing dates,
/// disabled expiry, or usage counts; both compared entries stay native-owned.
fn history_times(times: &Times) -> HistoryTimes {
    HistoryTimes {
        created: times.creation.map(format_iso),
        modified: times.last_modification.map(format_iso),
        accessed: times.last_access.map(format_iso),
        expiry: times.expiry.map(format_iso),
        expires_enabled: times.expires,
        usage_count: times.usage_count.map(|count| count.to_string()),
        location_changed: times.location_changed.map(format_iso),
    }
}

/// Apply the same three saved preferences to a current entry copy.
/// History identity/removal and current timestamps remain with the native clone.
pub(super) fn apply_duplication_options(
    entry: &mut EntryMut<'_>,
    source_id: EntryId,
    options: &crate::config::EntryDuplicationSettings,
    copy_suffix: &str,
    protection: &keepass::db::MemoryProtection,
) {
    if options.extend_title {
        let title = format!(
            "{} - {}",
            entry.get_title().unwrap_or_default(),
            copy_suffix
        );
        entry.set(
            FIELD_TITLE,
            if protection.protect_title {
                Value::protected(title)
            } else {
                Value::unprotected(title)
            },
        );
    }
    if options.create_field_references {
        let uuid = source_id.uuid().simple().to_string().to_uppercase();
        for (field, code, protected) in [
            (FIELD_USERNAME, "U", protection.protect_username),
            (FIELD_PASSWORD, "P", protection.protect_password),
        ] {
            let reference = format!("{{REF:{code}@I:{uuid}}}");
            entry.set(
                field,
                if protected {
                    Value::protected(reference)
                } else {
                    Value::unprotected(reference)
                },
            );
        }
    }
}

impl VaultSession {
    /// Clone native objects on a candidate, then publish the whole batch once.
    /// Only the ordinary masked state and newly generated IDs cross IPC.
    pub fn duplicate_entries(
        &mut self,
        uuids: &[String],
        options: &crate::config::EntryDuplicationSettings,
        copy_suffix: &str,
    ) -> Result<EntryDuplicationResult, String> {
        self.ensure_writable()?;
        let db = self.require_db()?;
        let mut ids = Vec::new();
        let mut seen = HashSet::new();
        for uuid in uuids {
            let id = parse_entry_id(uuid)?;
            db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
            if seen.insert(id) {
                ids.push(id);
            }
        }
        if ids.is_empty() {
            return Ok(EntryDuplicationResult {
                uuids: Vec::new(),
                state: self.snapshot_without_icons()?,
            });
        }
        let mut candidate = db.clone();
        let protection = candidate.meta.memory_protection.clone().unwrap_or_default();
        let mut created = Vec::with_capacity(ids.len());
        for source_id in ids {
            let id = candidate
                .duplicate_entry(source_id, options.copy_history)
                .map_err(str::to_owned)?;
            let mut entry = candidate
                .entry_mut(id)
                .ok_or_else(|| "条目不存在".to_owned())?;
            apply_duplication_options(&mut entry, source_id, options, copy_suffix, &protection);
            created.push(id.uuid().to_string());
        }
        Ok(EntryDuplicationResult {
            uuids: created,
            state: self.publish_entry_candidate(candidate)?,
        })
    }

    pub fn add_entry(&mut self, input: &EntryInput) -> Result<VaultState, String> {
        let rules = super::website_rules::input_rules(&input.custom_fields)?;
        let links = super::linked_fields::input(&input.custom_fields)?;
        // Decode all attachment payloads before touching the database so a
        // bad payload aborts the whole mutation (no half-applied entry).
        let payloads = decode_attachments(&input.attachments)?;
        let db = self.require_db()?;
        let group_id = resolve_group_id(db, &input.group_uuid)?;
        let icon = resolve_entry_icon_update(db, input)?;
        let mut candidate = db.clone();
        {
            let mut group = candidate.group_mut(group_id).ok_or("目标分组不存在")?;
            let mut entry = group.add_entry();
            write_fields(&mut entry, input, icon)?;
            sync_custom_fields(&mut entry, &input.custom_fields);
            if let Some(links) = &links {
                super::linked_fields::set(&mut entry, Some(links));
            }
            if let Some(rules) = &rules {
                entry.set(
                    FIELD_WEBSITE_RULES,
                    Value::protected(rules.as_json().to_owned()),
                );
            }
            sync_attachments(&mut entry, &input.attachments, &payloads);
        }
        self.publish_entry_candidate(candidate)
    }

    /// Add many entries in one transaction. Every attachment payload is
    /// decoded up-front so a bad payload aborts the whole batch (no partial
    /// import), then all entries are inserted under a single database borrow,
    /// dirty flag and snapshot — the CSV/XML importer calls this once instead
    /// of round-tripping one IPC per row.
    pub fn add_entries(&mut self, inputs: &[EntryInput]) -> Result<VaultState, String> {
        let inputs: Vec<_> = inputs.iter().map(|input| (input, None, None)).collect();
        self.add_entries_with_metadata(&inputs)
    }

    pub fn import_entries(&mut self, inputs: &[ImportEntryInput]) -> Result<VaultState, String> {
        let inputs: Vec<_> = inputs
            .iter()
            .map(|row| (&row.input, row.quality_check, row.favorite))
            .collect();
        self.add_entries_with_metadata(&inputs)
    }

    fn add_entries_with_metadata(
        &mut self,
        inputs: &[(&EntryInput, Option<bool>, Option<bool>)],
    ) -> Result<VaultState, String> {
        self.add_entries_with_metadata_and_paths(inputs, None)
    }

    pub(super) fn add_entries_with_metadata_and_paths(
        &mut self,
        inputs: &[(&EntryInput, Option<bool>, Option<bool>)],
        group_paths: Option<&[&[String]]>,
    ) -> Result<VaultState, String> {
        if inputs.is_empty() {
            return self.snapshot_without_icons();
        }
        let rules: Vec<_> = inputs
            .iter()
            .map(|(input, _, _)| super::website_rules::input_rules(&input.custom_fields))
            .collect::<Result<_, _>>()?;
        let payloads: Vec<Vec<AttachmentPayload>> = inputs
            .iter()
            .map(|(input, _, _)| decode_attachments(&input.attachments))
            .collect::<Result<_, _>>()?;
        let links: Vec<_> = inputs
            .iter()
            .map(|(input, _, _)| super::linked_fields::input(&input.custom_fields))
            .collect::<Result<_, _>>()?;
        // Validate every target group up-front so a bad group aborts the
        // whole batch before any entry is inserted (no partial import).
        let db = self.require_db()?;
        let mut targets: Vec<_> = inputs
            .iter()
            .map(|(input, _, _)| {
                Ok((
                    resolve_group_id(db, &input.group_uuid)?,
                    resolve_entry_icon_update(db, input)?,
                ))
            })
            .collect::<Result<_, String>>()?;
        let mut candidate = db.clone();
        if let Some(paths) = group_paths {
            let bases: Vec<_> = targets.iter().map(|(group, _)| *group).collect();
            let resolved =
                super::import_group_paths::resolve_group_paths(&mut candidate, &bases, paths)?;
            for ((group, _), resolved) in targets.iter_mut().zip(resolved) {
                *group = resolved;
            }
        }
        {
            for (((((input, quality_check, favorite), payload), rules), links), (group_id, icon)) in
                inputs
                    .iter()
                    .zip(&payloads)
                    .zip(&rules)
                    .zip(&links)
                    .zip(&targets)
            {
                let mut group = candidate.group_mut(*group_id).ok_or("目标分组不存在")?;
                let mut entry = group.add_entry();
                if let Some(check) = quality_check {
                    entry.quality_check = *check;
                }
                write_fields(&mut entry, input, *icon)?;
                sync_custom_fields(&mut entry, &input.custom_fields);
                if let Some(links) = links {
                    super::linked_fields::set(&mut entry, Some(links));
                }
                if let Some(rules) = rules {
                    entry.set(
                        FIELD_WEBSITE_RULES,
                        Value::protected(rules.as_json().to_owned()),
                    );
                }
                if favorite == &Some(true) {
                    entry.fields.insert(
                        FIELD_FAVORITE.to_owned(),
                        Value::Unprotected(FIELD_FAVORITE_TRUE.to_owned()),
                    );
                }
                sync_attachments(&mut entry, &input.attachments, payload);
            }
        }
        self.publish_entry_candidate(candidate)
    }

    pub fn update_entry(&mut self, uuid: &str, input: &EntryInput) -> Result<VaultState, String> {
        let id = parse_entry_id(uuid)?;
        let target_group = resolve_group_id(self.require_db()?, &input.group_uuid)?;
        let icon = resolve_entry_icon_update(self.require_db()?, input)?;
        // Decode attachment payloads up-front; a decode failure must not
        // leave a half-applied update (fields written, history snapshotted).
        let payloads = decode_attachments(&input.attachments)?;
        self.edit_full_entry(id, target_group, |entry| {
            write_fields(entry, input, icon)?;
            sync_custom_fields(entry, &input.custom_fields);
            sync_attachments(entry, &input.attachments, &payloads);
            Ok(())
        })
    }

    /// Apply one validated full edit. Content changes back up the original
    /// before movement; pure moves preserve content history and modification
    /// time. Equal submissions discard all candidate normalization/IDs.
    pub(super) fn edit_full_entry(
        &mut self,
        id: EntryId,
        target_group: GroupId,
        edit: impl FnOnce(&mut EntryMut<'_>) -> Result<(), String>,
    ) -> Result<VaultState, String> {
        let db = self.require_db()?;
        let before = db.entry(id).ok_or("条目不存在")?;
        let moved = before.parent().id() != target_group;
        let (cap, max_size) = history_limits(&db.meta);
        let mut candidate = db.clone();
        let changed;
        {
            let mut entry = candidate.entry_mut(id).ok_or("条目不存在")?;
            {
                let mut tracked = entry.track_changes();
                let mut current = tracked.as_mut();
                edit(&mut current)?;
                changed = full_entry_content_changed(&before, &current.as_ref());
                if changed {
                    current.times.last_modification = Some(Times::now());
                }
            }
            if changed {
                trim_entry_history(&mut entry, cap);
                let sizes = snapshot_sizes(&entry.as_ref());
                trim_entry_history_by_size(&mut entry, max_size, &sizes);
            }
        }
        if !changed {
            if !moved {
                return self.snapshot_without_icons();
            }
            // A pure move must not retain the discarded tracking backup or
            // fresh binary IDs allocated by a byte-identical full submission.
            candidate = db.clone();
        }
        if moved {
            let mut entry = candidate.entry_mut(id).ok_or("条目不存在")?;
            entry
                .move_to(target_group)
                .map_err(|e| format!("移动条目失败: {e}"))?;
            entry.times.location_changed = Some(Times::now());
        }
        self.publish_entry_candidate(candidate)
    }

    /// Update the entry's matching/quality flags without touching its stored
    /// fields (same pattern as `update_entry_autotype`). `override_url` is
    /// tri-state: absent keeps the current value, an empty string clears it,
    /// a non-empty string sets it (trimmed). `quality_check` sets the KDBX
    /// per-entry password-quality flag when present. Actual changes back up the
    /// old version and refresh modification time; normalized no-ops are inert.
    pub fn update_entry_flags(
        &mut self,
        uuid: &str,
        override_url: Option<String>,
        quality_check: Option<bool>,
        foreground_color: Option<String>,
    ) -> Result<VaultState, String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or("条目不存在")?;
        // Validate before any write: an Err must not mutate matching flags
        // while leaving the cached snapshot and dirty revision unchanged.
        if entry.fields.contains_key(FIELD_WEBSITE_RULES)
            && override_url
                .as_deref()
                .is_some_and(|u| !u.trim().is_empty())
        {
            return Err("逐网址规则与覆盖网址不能同时启用".into());
        }
        let parsed_color = match foreground_color.as_deref().map(str::trim) {
            None => None,
            Some("") => Some(None),
            Some(color) => Some(Some(
                super::serialize::parse_color(Some(color))
                    .ok_or_else(|| "前景色无效，应为 #RRGGBB".to_owned())?,
            )),
        };
        let override_write = override_url.map(|value| {
            let value = value.trim();
            (!value.is_empty()).then(|| value.to_owned())
        });
        let changed = override_write
            .as_ref()
            .is_some_and(|value| &entry.override_url != value)
            || quality_check.is_some_and(|value| entry.quality_check != value)
            || parsed_color
                .as_ref()
                .is_some_and(|value| &entry.foreground_color != value);
        if !changed {
            return self.snapshot_without_icons();
        }
        self.edit_entry_metadata(id, move |entry, _| {
            if let Some(value) = override_write {
                entry.override_url = value;
            }
            if let Some(value) = quality_check {
                entry.quality_check = value;
            }
            if let Some(value) = parsed_color {
                entry.foreground_color = value;
            }
            Ok(true)
        })
    }

    /// Commit a validated, effective entry change with one complete backup.
    /// The callback reports effective changes after any dependent-field refresh.
    /// Failed and unchanged candidates never alter the session.
    fn edit_entry_metadata(
        &mut self,
        id: EntryId,
        edit: impl FnOnce(&mut EntryMut<'_>, &EntryRef<'_>) -> Result<bool, String>,
    ) -> Result<VaultState, String> {
        let db = self.require_db()?;
        let before = db.entry(id).ok_or("条目不存在")?;
        let (cap, max_size) = history_limits(&db.meta);
        let mut candidate = db.clone();
        let changed;
        {
            let mut entry = candidate.entry_mut(id).ok_or("条目不存在")?;
            {
                let mut tracked = entry.track_changes();
                let mut current = tracked.as_mut();
                changed = edit(&mut current, &before)?;
                if changed {
                    current.times.last_modification = Some(Times::now());
                }
            }
            if changed {
                trim_entry_history(&mut entry, cap);
                let sizes = snapshot_sizes(&entry.as_ref());
                trim_entry_history_by_size(&mut entry, max_size, &sizes);
            }
        }
        if !changed {
            return self.snapshot_without_icons();
        }
        self.publish_entry_candidate(candidate)
    }

    /// Adopt one prepared entry-edit transaction, restoring the whole session
    /// if its authoritative snapshot cannot be published.
    pub(super) fn publish_entry_candidate(
        &mut self,
        candidate: Database,
    ) -> Result<VaultState, String> {
        self.publish_entry_candidate_snapshot(candidate, false)
    }

    pub(super) fn publish_entry_candidate_snapshot(
        &mut self,
        candidate: Database,
        include_icons: bool,
    ) -> Result<VaultState, String> {
        let original = self.db.replace(candidate);
        self.journal_before = original.as_ref().map(|db| std::sync::Arc::new(db.clone()));
        let dirty = self.dirty;
        let revision = self.revision;
        let modified = self.modified_at.clone();
        let cache = self.cached_snapshot.take();
        let pending_reload = self.pending_file_reload.take();
        self.mark_dirty();
        let published = if include_icons {
            self.snapshot()
        } else {
            self.snapshot_without_icons()
        };
        match published {
            Ok(state) => Ok(state),
            Err(error) => {
                self.db = original;
                self.dirty = dirty;
                self.revision = revision;
                self.modified_at = modified;
                self.cached_snapshot = cache;
                self.pending_file_reload = pending_reload;
                Err(error)
            }
        }
    }

    /// Apply one partial patch to several entries in a single transaction.
    /// Only the fields present in the patch are written; the rest of each
    /// entry (including the password) is left untouched. All uuids are
    /// validated up-front so a bad id aborts the whole batch before any
    /// entry is modified. Parsed targets are deduplicated, only effective edits
    /// gain a backup, and one candidate is published atomically afterwards.
    pub fn update_entries(
        &mut self,
        uuids: &[String],
        patch: &EntryPatch,
    ) -> Result<VaultState, String> {
        if uuids.is_empty() {
            return self.snapshot_without_icons();
        }
        let mut seen = HashSet::new();
        let ids: Vec<EntryId> = uuids
            .iter()
            .map(|uuid| parse_entry_id(uuid))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .filter(|id| seen.insert(*id))
            .collect();
        let db = self.require_db()?;
        for id in &ids {
            db.entry(*id).ok_or("条目不存在")?;
        }
        let icon = resolve_entry_patch_icon(db, patch)?;
        let (cap, max_history_size) = history_limits(&db.meta);
        let mut candidate = db.clone();
        let mut changed = false;
        for id in ids {
            let before = db.entry(id).ok_or("条目不存在")?;
            let mut entry = candidate.entry_mut(id).ok_or("条目不存在")?;
            // Probe the canonical patch before tracking: unchanged targets in
            // a mixed batch must keep even absent history and raw timestamps.
            // This patch cannot write attachments or alter their ownership.
            apply_patch_fields(&mut entry, patch, icon)?;
            let effective = entry.fields != before.fields
                || entry.times.expiry != before.times.expiry
                || entry.times.expires != before.times.expires
                || entry.icon() != before.icon()
                || entry.icon_builtin() != before.icon_builtin()
                || entry.background_color != before.background_color
                || entry.tags != before.tags;
            if !effective {
                continue;
            }
            // Restore before tracking so the backup contains the full prior
            // entry, then apply the same deterministic patch under EntryTrack.
            *entry = before.clone();
            {
                let mut tracked = entry.track_changes();
                apply_patch_fields(&mut tracked.as_mut(), patch, icon)?;
                tracked.times.last_modification = Some(Times::now());
            }
            trim_entry_history(&mut entry, cap);
            let sizes = snapshot_sizes(&entry.as_ref());
            trim_entry_history_by_size(&mut entry, max_history_size, &sizes);
            changed = true;
        }
        if !changed {
            return self.snapshot_without_icons();
        }
        self.publish_entry_candidate(candidate)
    }

    /// Update a single custom field's value in place, leaving every other field
    /// (and every other custom field) untouched. `protected` keeps or drops the
    /// KDBX protected flag for this field; reserved/standard column names are
    /// rejected so this never clobbers Title/UserName/… . A history snapshot is
    /// recorded for effective changes; normalized no-ops preserve publication.
    pub fn update_custom_field(
        &mut self,
        uuid: &str,
        name: &str,
        value: &str,
        protected: bool,
    ) -> Result<VaultState, String> {
        let field_name = name.trim().to_owned();
        if field_name.is_empty() || RESERVED_FIELDS.contains(&field_name.as_str()) {
            return Err("自定义字段名称无效".to_owned());
        }
        let id = parse_entry_id(uuid)?;
        self.edit_entry_metadata(id, move |entry, before| {
            super::linked_fields::detach(entry, &field_name)?;
            entry.set(
                field_name,
                if protected {
                    Value::protected(value.to_owned())
                } else {
                    Value::unprotected(value.to_owned())
                },
            );
            super::linked_fields::refresh(entry);
            super::rpc_owned_fields::forget_changed(entry);
            // A same-value alias detachment or stale dependent repair is still
            // a change. Value equality also distinguishes protection flags.
            Ok(entry.fields != before.fields)
        })
    }

    /// Move an entry into another group (used by drag-and-drop).
    pub fn move_entry(&mut self, uuid: &str, group_uuid: &str) -> Result<VaultState, String> {
        let id = parse_entry_id(uuid)?;
        let db = self.require_db()?;
        let target = resolve_group_id(db, group_uuid)?;
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        if entry.parent().id() == target {
            return self.snapshot_without_icons();
        }
        let mut candidate = db.clone();
        {
            let mut entry = candidate
                .entry_mut(id)
                .ok_or_else(|| "条目不存在".to_owned())?;
            entry
                .move_to(target)
                .map_err(|e| format!("移动条目失败: {e}"))?;
            entry.times.location_changed = Some(Times::now());
        }
        self.publish_entry_candidate(candidate)
    }

    /// Move several entries into the recycle bin — or permanently delete them
    /// when they are already recycled or the database disabled its recycle
    /// bin (`Meta.recyclebin_enabled == Some(false)`; no bin group is created
    /// in that case).
    pub fn delete_entries(&mut self, uuids: &[String]) -> Result<VaultState, String> {
        self.delete_entries_with_policy(uuids, false, false)
    }

    /// Explicit permanent deletion bypasses recycling, without creating a bin.
    /// Collapse is a creation default; existing bin settings are preserved.
    pub fn delete_entries_with_policy(
        &mut self,
        uuids: &[String],
        permanent: bool,
        recycle_bin_collapse: bool,
    ) -> Result<VaultState, String> {
        // Validate every identity before mutation and process it only once.
        // Otherwise a duplicate can recycle and then permanently delete it.
        let ids = {
            let db = self.require_db()?;
            let mut ids = Vec::new();
            let mut seen = HashSet::new();
            for uuid in uuids {
                let id = parse_entry_id(uuid)?;
                db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
                if seen.insert(id) {
                    ids.push(id);
                }
            }
            ids
        };
        if ids.is_empty() {
            return self.snapshot_without_icons();
        }
        let mut candidate = self.require_db()?.clone();
        {
            let db = &mut candidate;
            let recycle_disabled = permanent || db.meta.recyclebin_enabled == Some(false);
            // Only materialize the bin when it is actually needed.
            let bin_id = if recycle_disabled {
                None
            } else {
                Some(ensure_recycle_bin(db, recycle_bin_collapse)?)
            };
            for id in ids {
                let in_bin = match bin_id {
                    Some(bin_id) => {
                        // Recursive containment: an entry inside a subgroup of
                        // the bin counts as recycled, like the group path.
                        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
                        let parent = entry.parent().id();
                        group_contains(db, bin_id, parent)
                    }
                    None => false,
                };
                if recycle_disabled || in_bin {
                    let mut entry = db.entry_mut(id).ok_or_else(|| "条目不存在".to_owned())?;
                    entry.track_changes().remove();
                } else {
                    let bin_id = bin_id.expect("bin exists unless recycling is disabled");
                    let mut entry = db.entry_mut(id).ok_or_else(|| "条目不存在".to_owned())?;
                    if entry.get(FIELD_ORIGINAL_GROUP).is_none() {
                        let original = entry.parent_mut().id().uuid().to_string();
                        entry.set(FIELD_ORIGINAL_GROUP, Value::unprotected(original));
                    }
                    entry
                        .move_to(bin_id)
                        .map_err(|e| format!("移入回收站失败: {e}"))?;
                    // The move-to-bin timestamp lets the remote merge tell
                    // "deleted locally" apart from "edited remotely".
                    let now = Times::now();
                    entry.times.location_changed = Some(now);
                    touch_access(&mut entry.times, now);
                    touch_group_access(db, bin_id, now);
                }
            }
        }
        self.publish_entry_candidate(candidate)
    }

    /// Move an entry to the recycle bin — or permanently delete it when it is
    /// already recycled or the database disabled its recycle bin (no bin group
    /// is created in that case).
    pub fn delete_entry(&mut self, uuid: &str) -> Result<VaultState, String> {
        self.delete_entries(&[uuid.to_owned()])
    }

    /// List the historical snapshots of an entry, newest first. Passwords are
    /// intentionally excluded from the payload — the renderer restores by
    /// index plus selection token, and plaintext must not leave the backend.
    pub fn get_entry_history(&self, uuid: &str) -> Result<Vec<HistoryVersion>, String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        let Some(history) = entry.history.as_ref() else {
            return Ok(Vec::new());
        };
        let count = history.get_entries().len();
        Ok((0..count)
            .filter_map(|index| entry.historical(index).map(|h| (index, h)))
            .map(|(index, historical)| HistoryVersion {
                has_auto_type: historical.autotype.is_some(),
                has_override_url: historical.override_url.is_some(),
                times: history_times(&historical.times),
                current_times: history_times(&entry.times),
                current_color: entry.background_color.as_ref().map(ToString::to_string),
                foreground_color: historical
                    .foreground_color
                    .as_ref()
                    .map(ToString::to_string),
                current_foreground_color: entry.foreground_color.as_ref().map(ToString::to_string),
                index,
                selection_token: self.history_selection_token(id, index),
                diff: history_diff(&historical, &entry),
                modified: historical.times.last_modification.map(format_iso),
                title: historical.get_title().unwrap_or_default().to_owned(),
                username: historical
                    .get(FIELD_USERNAME)
                    .unwrap_or_default()
                    .to_owned(),
                url: historical.get(FIELD_URL).unwrap_or_default().to_owned(),
                notes: historical.get(FIELD_NOTES).unwrap_or_default().to_owned(),
                expires: match historical.times.expires {
                    Some(true) => historical.times.expiry.map(format_iso),
                    _ => None,
                },
                has_totp: entry_has_otp(&historical),
                has_password: !historical
                    .get(FIELD_PASSWORD)
                    .unwrap_or_default()
                    .is_empty(),
                has_website_rules: historical.fields.contains_key(FIELD_WEBSITE_RULES),
                linked_fields: super::linked_fields::read(&historical).ok().flatten(),
                icon: historical.icon_builtin().map(|id| id as u32),
                custom_icon: match historical.icon() {
                    Some(Icon::Custom(id)) => Some(id.uuid().to_string()),
                    _ => None,
                },
                tags: if historical.tags.is_empty() {
                    None
                } else {
                    Some(historical.tags.join(", "))
                },
                color: historical
                    .background_color
                    .as_ref()
                    .map(ToString::to_string),
                favorite: historical.get(FIELD_FAVORITE) == Some(FIELD_FAVORITE_TRUE),
                quality_check: historical.quality_check,
                custom_data: custom_data_entries(&historical.custom_data),
                custom_fields: {
                    let links = super::linked_fields::read(&historical);
                    let mut fields: Vec<CustomField> = historical
                        .fields
                        .iter()
                        .filter(|(name, _)| {
                            !name.is_empty() && !RESERVED_FIELDS.contains(&name.as_str())
                        })
                        .map(|(name, value)| {
                            let protected = value.is_protected()
                                || super::otp_fields::is_otp_secret_field(name)
                                || links.is_err()
                                || links
                                    .as_ref()
                                    .ok()
                                    .and_then(|s| s.as_ref())
                                    .is_some_and(|s| s.links.iter().any(|l| l.name == *name));
                            CustomField {
                                name: name.clone(),
                                // Protected values never leave the session —
                                // the history view shows a masked marker and
                                // restoring a version happens server-side by
                                // index, so the plaintext is not needed here.
                                value: if protected {
                                    String::new()
                                } else {
                                    value.get().clone()
                                },
                                protected,
                            }
                        })
                        .collect();
                    fields.sort_by(|a, b| a.name.cmp(&b.name));
                    fields
                },
                attachments: historical
                    .attachments_named()
                    .filter_map(|(name, attachment)| {
                        attachment_size(&attachment).map(|size| AttachmentInfo {
                            name: name.to_owned(),
                            size,
                        })
                    })
                    .collect(),
            })
            .collect())
    }

    /// Selection expectations expose only random lifetime and public metadata,
    /// never a hash/fingerprint of a protected snapshot. Any revision change
    /// conservatively requires reselection, even if this entry stayed unchanged.
    pub(super) fn history_selection_token(&self, id: EntryId, index: usize) -> String {
        format!(
            "{}:{}:{}:{}",
            self.history_lifetime, self.revision, id, index
        )
    }

    pub(super) fn validate_history_selection(
        &self,
        id: EntryId,
        index: usize,
        selection_token: &str,
    ) -> Result<(), String> {
        self.require_db()?;
        if selection_token != self.history_selection_token(id, index) {
            return Err("HISTORY_SELECTION_STALE: 历史列表已变化，请刷新后重新选择".to_owned());
        }
        Ok(())
    }

    /// Byte-size breakdown of everything the entry stores: its own field text,
    /// attachment data, and all historical snapshots (fields + attachments).
    /// Uses in-memory sizes, so protected values count like any other field.
    pub fn get_entry_storage(&self, uuid: &str) -> Result<EntryStorage, String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
        let breakdown = entry_size(&entry);
        Ok(EntryStorage {
            fields: breakdown.fields,
            attachments: breakdown.attachments,
            history: breakdown.history,
            total: breakdown.total(),
        })
    }

    /// Overwrite an entry with a historical snapshot. The current state is
    /// itself pushed into the history first, so the restore can be undone.
    pub fn restore_entry_version(
        &mut self,
        uuid: &str,
        index: usize,
        selection_token: &str,
    ) -> Result<VaultState, String> {
        let id = parse_entry_id(uuid)?;
        self.validate_history_selection(id, index, selection_token)?;
        let (version, attachments) = {
            let db = self.require_db()?;
            let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
            entry
                .history
                .as_ref()
                .ok_or_else(|| "该条目没有历史版本".to_owned())?;
            let historical = entry
                .historical(index)
                .ok_or_else(|| "历史版本不存在".to_owned())?;
            // Resolve binary values before changing the record or trimming its
            // history. Keep their protection flags and never send bytes via IPC.
            let attachments: Vec<_> = historical
                .attachments_named()
                .map(|(name, attachment)| (name.to_owned(), attachment.data.clone()))
                .collect();
            (historical.clone(), attachments)
        };
        let mut candidate = self.require_db()?.clone();
        {
            let (cap, max_history_size) = history_limits(&candidate.meta);
            let mut entry = candidate
                .entry_mut(id)
                .ok_or_else(|| "条目不存在".to_owned())?;
            {
                let mut tracked = entry.track_changes();
                {
                    let mut current = tracked.as_mut();
                    // KeePass restore replaces the whole record: every stored
                    // field plus all record-level attributes, so "restoring"
                    // never silently keeps newer values.
                    current.fields.clear();
                    for (name, value) in &version.fields {
                        current.fields.insert(name.clone(), value.clone());
                    }
                    current.tags = version.tags.clone();
                    // Restore the snapshot's metadata, while keeping the
                    // current location. The restore action touches access and
                    // modification below, matching KeePass's restore + Touch.
                    let location_changed = current.times.location_changed;
                    current.times.clone_from(&version.times);
                    current.times.location_changed = location_changed;
                    match version.icon() {
                        Some(Icon::BuiltIn(icon_id)) => {
                            current.set_icon_builtin(*icon_id);
                        }
                        Some(Icon::Custom(custom_icon_id)) => {
                            // Restore both raw IDs. Missing legacy custom icons
                            // reveal the snapshot's own built-in fallback.
                            if current
                                .set_icon_custom_with_builtin(
                                    *custom_icon_id,
                                    version.icon_builtin(),
                                )
                                .is_err()
                            {
                                match version.icon_builtin() {
                                    Some(index) => current.set_icon_builtin(index),
                                    None => current.set_icon_none(),
                                }
                            }
                        }
                        None => current.set_icon_none(),
                    }
                    current.background_color = version.background_color.clone();
                    current.foreground_color = version.foreground_color.clone();
                    current.override_url = version.override_url.clone();
                    current.quality_check = version.quality_check;
                    current.autotype = version.autotype.clone();
                    current.custom_data = version.custom_data.clone();
                    current.copy_preserved_xml_from(&version);
                    let old_names: Vec<_> = current
                        .as_ref()
                        .attachments_named()
                        .map(|(name, _)| name.to_owned())
                        .collect();
                    for name in old_names {
                        current.remove_attachment_by_name(&name);
                    }
                    for (name, data) in attachments {
                        current.add_attachment(name, data);
                    }
                }
                let restored_at = Times::now();
                tracked.times.last_modification = Some(restored_at);
                tracked.times.last_access = Some(restored_at);
                tracked.times.usage_count = tracked
                    .times
                    .usage_count
                    .map(|count| count.saturating_add(1));
            }
            trim_entry_history(&mut entry, cap);
            let sizes = snapshot_sizes(&entry.as_ref());
            trim_entry_history_by_size(&mut entry, max_history_size, &sizes);
        }
        self.publish_entry_candidate(candidate)
    }

    /// Permanently delete one historical snapshot from an entry's history.
    /// The current state is untouched and no new snapshot is created.
    pub fn delete_entry_history(
        &mut self,
        uuid: &str,
        index: usize,
        selection_token: &str,
    ) -> Result<VaultState, String> {
        let id = parse_entry_id(uuid)?;
        self.validate_history_selection(id, index, selection_token)?;
        let mut candidate = self.require_db()?.clone();
        {
            let mut entry = candidate
                .entry_mut(id)
                .ok_or_else(|| "条目不存在".to_owned())?;
            if !delete_history_entry(&mut entry, index) {
                return Err("历史版本不存在".to_owned());
            }
        }
        self.publish_entry_candidate(candidate)
    }

    /// Clear the stored history of every entry in the database. The current
    /// entry state is kept; only the snapshot history is removed.
    pub fn clear_all_history(&mut self) -> Result<HistoryCleanResult, String> {
        let mut ids: Vec<EntryId> = Vec::new();
        {
            let db = self.require_db()?;
            fn collect(group: &keepass::db::GroupRef<'_>, ids: &mut Vec<EntryId>) {
                for entry in group.entries() {
                    if entry
                        .history
                        .as_ref()
                        .is_some_and(|history| !history.get_entries().is_empty())
                    {
                        ids.push(entry.id());
                    }
                }
                for child in group.groups() {
                    collect(&child, ids);
                }
            }
            collect(&db.root(), &mut ids);
        }
        if ids.is_empty() {
            return Ok(HistoryCleanResult {
                cleared: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        let cleared = ids.len();
        let mut candidate = self.require_db()?.clone();
        {
            for id in ids {
                let mut entry = candidate
                    .entry_mut(id)
                    .ok_or_else(|| "条目不存在".to_owned())?;
                entry.history = None;
                entry.reindex_attachment_history();
            }
        }
        let state = self.publish_entry_candidate(candidate)?;
        Ok(HistoryCleanResult { cleared, state })
    }

    /// Restore an entry from anywhere inside the recycle bin to a valid
    /// original/previous group outside the bin, falling back to the root.
    pub fn restore_entry(&mut self, uuid: &str) -> Result<VaultState, String> {
        let id = parse_entry_id(uuid)?;
        let (mut candidate, target) = {
            let db = self.require_db()?;
            let bin_id = recycle_bin_id(db).ok_or_else(|| "回收站不存在".to_owned())?;
            let entry = db.entry(id).ok_or_else(|| "条目不存在".to_owned())?;
            if bin_id == db.root().id() || !group_contains(db, bin_id, entry.parent().id()) {
                return Err("只有回收站中的条目可以恢复".to_owned());
            }
            let original = entry
                .get(FIELD_ORIGINAL_GROUP)
                .and_then(|uuid| parse_group_id(uuid).ok());
            let previous = entry.previous_parent().map(|group| group.id());
            let target = [original, previous]
                .into_iter()
                .flatten()
                .find(|group_id| {
                    db.group(*group_id).is_some() && !group_contains(db, bin_id, *group_id)
                })
                .unwrap_or_else(|| db.root().id());
            (db.clone(), target)
        };
        {
            let mut entry = candidate
                .entry_mut(id)
                .ok_or_else(|| "条目不存在".to_owned())?;
            entry
                .move_to(target)
                .map_err(|e| format!("恢复条目失败: {e}"))?;
            entry.times.location_changed = Some(Times::now());
            entry.fields.remove(FIELD_ORIGINAL_GROUP);
        }
        self.publish_entry_candidate(candidate)
    }

    /// Delete a group: move the whole subtree to the recycle bin — or
    /// permanently delete it when it is already recycled or the database
    /// disabled its recycle bin (no bin group is created in that case).
    pub fn delete_group(&mut self, uuid: &str) -> Result<VaultState, String> {
        self.delete_group_with_policy(uuid, false, false)
    }

    /// Bin/ancestor removal requires an explicitly confirmed permanent policy.
    pub fn delete_group_with_policy(
        &mut self,
        uuid: &str,
        permanent: bool,
        recycle_bin_collapse: bool,
    ) -> Result<VaultState, String> {
        if uuid == ROOT_GROUP_UUID {
            return Err("不能删除根分组".to_owned());
        }
        let id = parse_group_id(uuid)?;
        let mut candidate = {
            let db = self.require_db()?;
            db.group(id).ok_or_else(|| "分组不存在".to_owned())?;
            if id == db.root().id() {
                return Err("不能删除根分组".to_owned());
            }
            if !permanent && db.meta.recyclebin_enabled != Some(false) {
                if let Some(bin_id) = recycle_bin_id(db) {
                    if bin_id == db.root().id() {
                        return Err("回收站配置无效".to_owned());
                    }
                    if db.group(bin_id).is_some() {
                        if id == bin_id {
                            return Err("请先清空或移动回收站内容,再删除回收站".to_owned());
                        }
                        if group_contains(db, id, bin_id) {
                            return Err("不能将包含回收站的分组移入回收站".to_owned());
                        }
                    }
                }
            }
            db.clone()
        };
        {
            let db = &mut candidate;
            let recycle_disabled = permanent || db.meta.recyclebin_enabled == Some(false);
            let bin_id = if recycle_disabled {
                None
            } else {
                let bin_id = ensure_recycle_bin(db, recycle_bin_collapse)?;
                if id == bin_id {
                    return Err("请先清空或移动回收站内容,再删除回收站".to_owned());
                }
                Some(bin_id)
            };
            // Permanent removal: recycling is disabled, or the group already
            // sits inside the recycle bin.
            let permanent = recycle_disabled
                || bin_id
                    .map(|bin_id| group_contains(db, bin_id, id))
                    .unwrap_or(false);
            let mut group = db.group_mut(id).ok_or_else(|| "分组不存在".to_owned())?;
            if permanent {
                group
                    .track_changes()
                    .remove()
                    .map_err(|e| format!("删除分组失败: {e}"))?;
            } else {
                let bin_id = bin_id.expect("bin exists unless recycling is disabled");
                group
                    .move_to(bin_id)
                    .map_err(|e| format!("移入回收站失败: {e}"))?;
                let now = Times::now();
                group.times.location_changed = Some(now);
                touch_group_access(db, id, now);
            }
        }
        self.publish_entry_candidate(candidate)
    }

    /// Restore a recycled subtree to its valid previous group outside the bin,
    /// falling back to the root when that destination is no longer usable.
    pub fn restore_group(&mut self, uuid: &str) -> Result<VaultState, String> {
        let id = parse_group_id(uuid)?;
        let (mut candidate, target) = {
            let db = self.require_db()?;
            let bin_id = recycle_bin_id(db).ok_or_else(|| "回收站不存在".to_owned())?;
            if db.group(bin_id).is_none() {
                return Err("回收站不存在".to_owned());
            }
            let group = db.group(id).ok_or_else(|| "分组不存在".to_owned())?;
            if id == bin_id {
                return Err("回收站本身不能恢复".to_owned());
            }
            if bin_id == db.root().id() || id == db.root().id() || !group_contains(db, bin_id, id) {
                return Err("只有回收站中的分组可以恢复".to_owned());
            }
            let target = group
                .previous_parent()
                .map(|previous| previous.id())
                .filter(|previous| {
                    !group_contains(db, bin_id, *previous) && !group_contains(db, id, *previous)
                })
                .unwrap_or_else(|| db.root().id());
            (db.clone(), target)
        };
        {
            let mut group = candidate
                .group_mut(id)
                .ok_or_else(|| "分组不存在".to_owned())?;
            group
                .move_to(target)
                .map_err(|e| format!("恢复分组失败: {e}"))?;
            group.times.location_changed = Some(Times::now());
        }
        self.publish_entry_candidate(candidate)
    }

    /// Permanently delete every entry and group inside the recycle bin,
    /// keeping the empty recycle bin group itself.
    pub fn empty_recycle_bin(&mut self) -> Result<VaultState, String> {
        let (mut candidate, entries, children) = {
            let db = self.require_db()?;
            let bin_id = recycle_bin_id(db).ok_or_else(|| "回收站不存在".to_owned())?;
            if bin_id == db.root().id() {
                return Err("回收站配置无效".to_owned());
            }
            let (entries, children) = {
                let bin = db.group(bin_id).ok_or_else(|| "回收站不存在".to_owned())?;
                (
                    bin.entries().map(|e| e.id()).collect::<Vec<EntryId>>(),
                    bin.groups().map(|g| g.id()).collect::<Vec<GroupId>>(),
                )
            };
            if entries.is_empty() && children.is_empty() {
                return self.snapshot_without_icons();
            }
            (db.clone(), entries, children)
        };
        for entry_id in entries {
            if let Some(mut entry) = candidate.entry_mut(entry_id) {
                entry.track_changes().remove();
            }
        }
        for child_id in children {
            if let Some(mut group) = candidate.group_mut(child_id) {
                group
                    .track_changes()
                    .remove()
                    .map_err(|e| format!("删除分组失败: {e}"))?;
            }
        }
        self.publish_entry_candidate(candidate)
    }
}

impl VaultSession {
    pub fn add_group(&mut self, input: &GroupInput) -> Result<VaultState, String> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err("分组名称不能为空".to_owned());
        }
        {
            let db = self.require_db_mut()?;
            let mut parent = match input.parent_uuid.as_deref() {
                None | Some(ROOT_GROUP_UUID) => db.root_mut(),
                Some(parent) => {
                    let parent_id = parse_group_id(parent)?;
                    db.group_mut(parent_id)
                        .ok_or_else(|| "父分组不存在".to_owned())?
                }
            };
            let mut group = parent.add_group();
            group.name = name.to_owned();
            match input.icon {
                Some(icon_id) => group.set_icon_builtin(icon_id as usize),
                None => group.set_icon_none(),
            }
        }
        self.mark_dirty();
        self.snapshot_without_icons()
    }

    /// Move a complete subtree, optionally inserting before a destination sibling.
    pub fn move_group(
        &mut self,
        uuid: &str,
        parent_uuid: &str,
        before_uuid: Option<&str>,
    ) -> Result<VaultState, String> {
        self.ensure_writable()?;
        let db = self.require_db()?;
        let id = resolve_group_id(db, uuid)?;
        let target = resolve_group_id(db, parent_uuid)?;
        if id == db.root().id() || group_contains(db, id, target) {
            return Err("不能将分组移入自身或后代".into());
        }
        if let Some(bin) = recycle_bin_id(db) {
            if group_contains(db, bin, id) || group_contains(db, bin, target) {
                return Err("请使用删除或恢复操作处理回收站分组".into());
            }
        }
        let old_parent = db
            .group(id)
            .ok_or("分组不存在")?
            .parent()
            .ok_or("不能移动根分组")?
            .id();
        let original_order = db
            .group(target)
            .ok_or("目标分组不存在")?
            .groups()
            .map(|g| g.id())
            .collect::<Vec<_>>();
        let mut order = original_order
            .iter()
            .copied()
            .filter(|g| *g != id)
            .collect::<Vec<_>>();
        let at = match before_uuid {
            Some(before) => {
                let before = resolve_group_id(db, before)?;
                order
                    .iter()
                    .position(|g| *g == before)
                    .ok_or("插入位置不属于目标分组")?
            }
            None => order.len(),
        };
        order.insert(at, id);
        if old_parent == target && order == original_order {
            return self.snapshot_without_icons();
        }
        let mut candidate = db.clone();
        if old_parent != target {
            candidate
                .group_mut(id)
                .ok_or("分组不存在")?
                .move_to(target)
                .map_err(|_| "移动分组失败")?;
        }
        candidate
            .reorder_groups(target, &order)
            .map_err(str::to_owned)?;
        candidate
            .group_mut(id)
            .ok_or("分组不存在")?
            .times
            .location_changed = Some(Times::now());
        let original = self.db.replace(candidate);
        let dirty = self.dirty;
        let revision = self.revision;
        let modified = self.modified_at.clone();
        let cache = self.cached_snapshot.take();
        let pending_reload = self.pending_file_reload.take();
        self.mark_dirty();
        match self.snapshot_without_icons() {
            Ok(state) => Ok(state),
            Err(error) => {
                self.db = original;
                self.dirty = dirty;
                self.revision = revision;
                self.modified_at = modified;
                self.cached_snapshot = cache;
                self.pending_file_reload = pending_reload;
                Err(error)
            }
        }
    }

    pub fn rename_group(&mut self, uuid: &str, name: &str) -> Result<VaultState, String> {
        if uuid == ROOT_GROUP_UUID {
            return Err("不能重命名根分组".to_owned());
        }
        let name = name.trim();
        if name.is_empty() {
            return Err("分组名称不能为空".to_owned());
        }
        {
            let db = self.require_db_mut()?;
            let id = parse_group_id(uuid)?;
            let mut group = db.group_mut(id).ok_or_else(|| "分组不存在".to_owned())?;
            if group.name != name {
                group.name = name.to_owned();
                group.times.last_modification = Some(Times::now());
            }
        }
        self.mark_dirty();
        self.snapshot_without_icons()
    }

    /// Set a group's built-in KeePass icon index (`Some(i)`) or reset it to
    /// the default icon (`None`). The icon does not touch the group name.
    pub fn set_group_icon(&mut self, uuid: &str, icon: Option<u32>) -> Result<VaultState, String> {
        let id = parse_group_id(uuid)?;
        {
            let db = self.require_db_mut()?;
            let mut group = db.group_mut(id).ok_or_else(|| "分组不存在".to_owned())?;
            let previous_icon = group.icon().cloned();
            match icon {
                Some(index) => group.set_icon_builtin(index as usize),
                None => group.set_icon_none(),
            }
            if group.icon() != previous_icon.as_ref() {
                group.times.last_modification = Some(Times::now());
            }
        }
        self.mark_dirty();
        self.snapshot_without_icons()
    }

    /// Update group metadata (notes, tags, search participation) without
    /// touching the name or icon. `notes`: a present value sets it (empty
    /// string clears), absent keeps. `tags`: a delimiter-separated string sets
    /// them (empty clears), absent keeps. `enable_searching`: a present bool
    /// sets the KDBX group flag, absent keeps.
    pub fn update_group_meta(
        &mut self,
        uuid: &str,
        notes: Option<String>,
        tags: Option<String>,
        enable_searching: Option<bool>,
    ) -> Result<VaultState, String> {
        {
            let db = self.require_db_mut()?;
            let mut group = if uuid == ROOT_GROUP_UUID {
                db.root_mut()
            } else {
                let id = parse_group_id(uuid)?;
                db.group_mut(id).ok_or_else(|| "分组不存在".to_owned())?
            };
            let mut changed = false;
            if let Some(notes) = notes {
                let notes = notes.trim();
                let notes = if notes.is_empty() {
                    None
                } else {
                    Some(notes.to_owned())
                };
                changed |= group.notes != notes;
                group.notes = notes;
            }
            if let Some(tags) = tags {
                let tags = super::serialize::parse_tags(&tags);
                changed |= group.tags != tags;
                group.tags = tags;
            }
            if let Some(flag) = enable_searching {
                changed |= group.enable_searching != Some(flag);
                group.enable_searching = Some(flag);
            }
            if changed {
                group.times.last_modification = Some(Times::now());
            }
        }
        self.mark_dirty();
        self.snapshot_without_icons()
    }

    /// Replace an attachment with bytes already read from a session-bound
    /// registered temp file. The command layer performs filesystem I/O before
    /// acquiring this vault-session lock.
    pub fn import_attachment_bytes(
        &mut self,
        uuid: &str,
        name: &str,
        data: Vec<u8>,
    ) -> Result<VaultState, String> {
        let id = parse_entry_id(uuid)?;
        let (cap, max_history_size) = {
            let db = self.require_db()?;
            history_limits(&db.meta)
        };
        {
            let db = self.require_db_mut()?;
            let mut entry = db.entry_mut(id).ok_or_else(|| "条目不存在".to_owned())?;
            {
                let mut tracked = entry.track_changes();
                tracked
                    .as_mut()
                    .add_attachment(name.to_owned(), Value::protected(data));
                tracked.times.last_modification = Some(Times::now());
            }
            trim_entry_history(&mut entry, cap);
            let sizes = snapshot_sizes(&entry.as_ref());
            trim_entry_history_by_size(&mut entry, max_history_size, &sizes);
        }
        self.mark_dirty();
        self.snapshot_without_icons()
    }

    /// Add (or replace by name) new attachment payloads to an existing entry
    /// without rewriting its fields. Decodes all payloads up-front so a bad
    /// base64 payload aborts the whole mutation; existing attachments that are
    /// not named by a payload are kept untouched. Final name/byte/protection
    /// equality is inert; effective edits back up and publish atomically.
    pub fn add_attachments(
        &mut self,
        uuid: &str,
        attachments: &[AttachmentInput],
    ) -> Result<VaultState, String> {
        let payloads = decode_attachments(attachments)?;
        if payloads.is_empty() {
            return self.snapshot_without_icons();
        }
        let id = parse_entry_id(uuid)?;
        self.edit_entry_metadata(id, move |entry, before| {
            add_attachment_payloads(entry, &payloads);
            // Replacement allocates database-local IDs even for identical
            // payloads. Compare resolved values, retaining empty protection.
            Ok(!diff_attachments(&entry.as_ref(), before).is_empty())
        })
    }

    /// Persist a group's expanded state to the KDBX `Group.is_expanded` flag so
    /// the tree reopens the same groups after a save + reopen.
    pub fn set_group_expanded(&mut self, uuid: &str, expanded: bool) -> Result<VaultState, String> {
        self.set_groups_expanded_delta(&[uuid.to_owned()], expanded)?;
        self.snapshot_without_icons()
    }

    /// Persist several group expansion flags in one transaction. All ids are
    /// validated before the first write so an unknown uuid cannot leave a
    /// partially expanded/collapsed tree; the snapshot is built only once.
    pub fn set_groups_expanded(
        &mut self,
        uuids: &[String],
        expanded: bool,
    ) -> Result<VaultState, String> {
        self.set_groups_expanded_delta(uuids, expanded)?;
        self.snapshot_without_icons()
    }

    /// Same batch mutation as `set_groups_expanded`, but returns only the
    /// delta (new revision + uuid→expanded map) instead of rebuilding and
    /// serializing the whole tree; the renderer applies it locally.
    pub fn set_groups_expanded_delta(
        &mut self,
        uuids: &[String],
        expanded: bool,
    ) -> Result<MutationDelta, String> {
        if uuids.is_empty() {
            return Ok(MutationDelta::GroupsExpanded {
                revision: self.revision,
                status: self.mutation_status(),
                groups: HashMap::new(),
            });
        }
        let ids: Vec<GroupId> = uuids
            .iter()
            .map(|uuid| parse_group_id(uuid))
            .collect::<Result<_, _>>()?;
        {
            let db = self.require_db_mut()?;
            for id in &ids {
                db.group(*id).ok_or_else(|| "分组不存在".to_owned())?;
            }
            for id in ids {
                let mut group = db.group_mut(id).expect("validated group must exist");
                group.is_expanded = expanded;
            }
        }
        self.bump_revision();
        let groups = uuids.iter().cloned().map(|uuid| (uuid, expanded)).collect();
        Ok(MutationDelta::GroupsExpanded {
            revision: self.revision,
            status: self.mutation_status(),
            groups,
        })
    }

    /// Update the database-level `Meta` display fields. `name`/`description`
    /// are tri-state strings: an empty string clears the field, an absent
    /// value leaves it untouched.
    pub fn update_db_meta(
        &mut self,
        name: Option<String>,
        description: Option<String>,
    ) -> Result<VaultState, String> {
        {
            let db = self.require_db_mut()?;
            if let Some(name) = &name {
                db.meta.database_name = (!name.is_empty()).then(|| name.clone());
                db.meta.database_name_changed = Some(chrono::Utc::now().naive_utc());
            }
            if let Some(description) = &description {
                db.meta.database_description =
                    (!description.is_empty()).then(|| description.clone());
                db.meta.database_description_changed = Some(chrono::Utc::now().naive_utc());
            }
        }
        self.mark_dirty();
        self.snapshot_without_icons()
    }

    /// Replace an entry's Auto-Type configuration (enabled flag, default
    /// sequence, and window associations) in one historical transaction.
    /// Normalized no-ops preserve history, time, dirty state and revision.
    pub fn update_entry_autotype(
        &mut self,
        uuid: &str,
        input: &EntryAutoTypeInput,
    ) -> Result<VaultState, String> {
        let db = self.require_db()?;
        let id = parse_entry_id(uuid)?;
        let entry = db.entry(id).ok_or("条目不存在")?;
        let autotype = Some(build_entry_autotype(input, entry.autotype.as_ref()));
        if entry.autotype == autotype {
            return self.snapshot_without_icons();
        }
        self.edit_entry_metadata(id, move |entry, _| {
            entry.autotype = autotype;
            Ok(true)
        })
    }

    /// Update a group's Auto-Type settings. A missing/null enabled flag
    /// restores inheritance; an omitted sequence keeps the current value,
    /// while an empty sequence clears the group default.
    pub fn update_group_autotype(
        &mut self,
        uuid: &str,
        input: &GroupAutoTypeInput,
    ) -> Result<VaultState, String> {
        {
            let db = self.require_db_mut()?;
            let mut group = if uuid == ROOT_GROUP_UUID {
                db.root_mut()
            } else {
                let id = parse_group_id(uuid)?;
                db.group_mut(id).ok_or_else(|| "分组不存在".to_owned())?
            };
            let mut changed = group.enable_autotype != input.enabled;
            group.enable_autotype = input.enabled;
            if let Some(sequence) = &input.default_sequence {
                let sequence = normalize_optional_sequence(Some(sequence));
                changed |= group.default_autotype_sequence != sequence;
                group.default_autotype_sequence = sequence;
            }
            if changed {
                group.times.last_modification = Some(Times::now());
            }
        }
        self.mark_dirty();
        self.snapshot_without_icons()
    }
}
