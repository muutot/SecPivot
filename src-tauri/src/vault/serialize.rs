//! Snapshot building + entry-field mutation for the vault session, extracted
//! from `vault.rs`. Reads `keepass::Database`/`EntryRef` into the IPC DTOs and
//! applies `EntryInput`/`EntryPatch` mutations back onto `EntryMut`.

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use chrono::NaiveDateTime;
use keepass::db::{
    AttachmentRef, Color, CustomDataItem, CustomDataValue, CustomIconId, Entry, EntryMut, EntryRef,
    GroupRef, Icon, Meta, Value,
};
use keepass::Database;
use std::collections::{BTreeMap, HashMap};
use uuid::Uuid;

use crate::vault::dto::{
    AttachmentInfo, AttachmentInput, AutoTypeAssociationDto, CustomDataEntry, CustomField,
    EntryAutoTypeConfig, EntryInput, EntryPatch, GroupAutoTypeConfig, VaultEntry, VaultGroup,
};
use crate::vault::{
    entry_has_otp, FIELD_FAVORITE, FIELD_FAVORITE_TRUE, FIELD_NOTES, FIELD_OTP, FIELD_PASSWORD,
    FIELD_TITLE, FIELD_URL, FIELD_USERNAME, RESERVED_FIELDS, ROOT_GROUP_NAME, ROOT_GROUP_UUID,
};

/// Collect every entry URL host under `group` into `map`, keyed by host.
pub(crate) fn collect_favicon_hosts(group: &GroupRef<'_>, map: &mut BTreeMap<String, Vec<String>>) {
    for entry in group.entries() {
        if let Some(host) = extract_host(entry.get(FIELD_URL).unwrap_or_default()) {
            map.entry(host)
                .or_default()
                .push(entry.id().uuid().to_string());
        }
    }
    for child in group.groups() {
        collect_favicon_hosts(&child, map);
    }
}

/// Best-effort host extraction for favicon downloads: accepts `http(s)://`
/// URLs and scheme-less domains, returning `host[:port]`; `None` otherwise.
pub(crate) fn extract_host(url: &str) -> Option<String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return None;
    }
    let candidate = if trimmed.contains("://") {
        trimmed.to_owned()
    } else {
        format!("https://{trimmed}")
    };
    let parsed = url::Url::parse(&candidate).ok()?;
    match parsed.scheme() {
        "http" | "https" => parsed.host_str().map(str::to_owned),
        _ => None,
    }
}

/// Encode a custom-icon's raw image bytes as a `data:` URL with a guessed
/// media type, so the renderer can drop it straight into an `<img>`.
pub(crate) fn icon_to_data_url(bytes: &[u8]) -> String {
    let mime = if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
        "image/png"
    } else if bytes.starts_with(&[0x00, 0x00, 0x01, 0x00])
        || bytes.starts_with(&[0x00, 0x00, 0x02, 0x00])
    {
        "image/x-icon"
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        "image/jpeg"
    } else if bytes.starts_with(b"GIF8") {
        "image/gif"
    } else if bytes.starts_with(b"BM") {
        "image/bmp"
    } else if bytes.starts_with(b"<svg") || bytes.starts_with(b"<?xml") {
        "image/svg+xml"
    } else {
        "image/png"
    };
    format!("data:{mime};base64,{}", BASE64.encode(bytes))
}

pub(crate) fn build_group_tree(db: &Database) -> VaultGroup {
    let root_ref = db.root();
    let searchable = super::helpers::group_searching_enabled(root_ref.enable_searching, true);
    VaultGroup {
        uuid: ROOT_GROUP_UUID.to_owned(),
        parent_uuid: None,
        previous_parent_uuid: None,
        name: ROOT_GROUP_NAME.to_owned(),
        icon: match root_ref.icon() {
            Some(Icon::BuiltIn(id)) => Some(*id as u32),
            _ => None,
        },
        custom_icon: match root_ref.icon() {
            Some(Icon::Custom(id)) => Some(id.uuid().to_string()),
            _ => None,
        },
        is_recycle_bin: false,
        enable_searching: searchable,
        searching_setting: root_ref.enable_searching,
        notes: root_ref.notes.clone(),
        tags: (!root_ref.tags.is_empty()).then(|| root_ref.tags.join(", ")),
        tag_names: root_ref.tags.clone(),
        is_expanded: root_ref.is_expanded,
        custom_data: custom_data_entries(&root_ref.custom_data),
        autotype: group_autotype_config(&root_ref),
        children: root_ref
            .groups()
            .filter_map(|g| {
                build_group(
                    &g,
                    ROOT_GROUP_UUID,
                    db.meta.recyclebin_uuid,
                    searchable,
                    root_ref.id().uuid(),
                )
            })
            .collect(),
        entries: root_ref
            .entries()
            .map(|e| build_entry(&e, ROOT_GROUP_UUID))
            .collect(),
    }
}

/// Build a single group's visible tree node. Every group stays visible —
/// empty or not — so the user can navigate to it and populate it. The one
/// exception is the recycle bin, which is hidden while it holds nothing.
fn build_group(
    group: &GroupRef<'_>,
    parent_uuid: &str,
    recyclebin_uuid: Option<Uuid>,
    inherited_searchable: bool,
    root_uuid: Uuid,
) -> Option<VaultGroup> {
    let uuid = group.id().uuid().to_string();
    let is_bin = Some(group.id().uuid()) == recyclebin_uuid;
    let searchable =
        super::helpers::group_searching_enabled(group.enable_searching, inherited_searchable);
    let children = group
        .groups()
        .filter_map(|g| build_group(&g, &uuid, recyclebin_uuid, searchable, root_uuid))
        .collect::<Vec<_>>();
    let entries = group
        .entries()
        .map(|e| build_entry(&e, &uuid))
        .collect::<Vec<_>>();
    if entries.is_empty() && children.is_empty() && is_bin {
        return None;
    }
    Some(VaultGroup {
        uuid: uuid.clone(),
        parent_uuid: Some(parent_uuid.to_owned()),
        previous_parent_uuid: group.previous_parent().map(|previous| {
            if previous.id().uuid() == root_uuid {
                ROOT_GROUP_UUID.to_owned()
            } else {
                previous.id().to_string()
            }
        }),
        name: group.name.clone(),
        icon: match group.icon() {
            Some(Icon::BuiltIn(id)) => Some(*id as u32),
            _ => None,
        },
        custom_icon: match group.icon() {
            Some(Icon::Custom(id)) => Some(id.uuid().to_string()),
            _ => None,
        },
        is_recycle_bin: is_bin,
        enable_searching: searchable,
        searching_setting: group.enable_searching,
        notes: group.notes.clone(),
        tags: (!group.tags.is_empty()).then(|| group.tags.join(", ")),
        tag_names: group.tags.clone(),
        is_expanded: group.is_expanded,
        custom_data: custom_data_entries(&group.custom_data),
        autotype: group_autotype_config(group),
        children,
        entries,
    })
}

fn group_autotype_config(group: &GroupRef<'_>) -> Option<GroupAutoTypeConfig> {
    let enabled = group.enable_autotype;
    let default_sequence = group.default_autotype_sequence.clone();
    (enabled.is_some() || default_sequence.is_some()).then_some(GroupAutoTypeConfig {
        enabled,
        default_sequence,
    })
}

/// KeePass `EntryUtil.GetLastPasswordModTime` (official source): sort the
/// history oldest→newest, start from the current entry's last modification,
/// then walk history backwards while its password equals the current one,
/// taking each snapshot's modification time. The first differing password
/// marks the change; with no difference the value is the oldest snapshot's
/// time (or the entry's own modification time when history is empty).
fn last_password_mod_time(entry: &EntryRef<'_>) -> Option<chrono::NaiveDateTime> {
    let current = entry.get(crate::vault::FIELD_PASSWORD).unwrap_or_default();
    let mut dt = entry.times.last_modification;
    let Some(history) = entry.history.as_ref() else {
        return dt;
    };
    let mut snapshots: Vec<&Entry> = history.get_entries().iter().collect();
    snapshots.sort_by_key(|h| h.times.last_modification);
    for hist in snapshots.iter().rev() {
        if hist.get(crate::vault::FIELD_PASSWORD).unwrap_or_default() != current {
            break;
        }
        dt = hist.times.last_modification;
    }
    dt
}

pub(crate) fn build_entry(entry: &EntryRef<'_>, group_uuid: &str) -> VaultEntry {
    let invalid_links = super::linked_fields::read(entry).is_err();
    let linked_fields = super::linked_fields::read(entry)
        .ok()
        .flatten()
        .map(|mut set| {
            set.links
                .retain(|link| entry.fields.contains_key(&link.name));
            set
        });
    VaultEntry {
        linked_fields: linked_fields.clone(),
        uuid: entry.id().uuid().to_string(),
        group_uuid: group_uuid.to_owned(),
        previous_parent_uuid: entry.previous_parent().map(|previous| {
            if previous.id() == entry.database().root().id() {
                ROOT_GROUP_UUID.to_owned()
            } else {
                previous.id().to_string()
            }
        }),
        title: entry.get_title().unwrap_or_default().to_owned(),
        username: entry.get(FIELD_USERNAME).unwrap_or_default().to_owned(),
        url: entry.get(FIELD_URL).unwrap_or_default().to_owned(),
        notes: entry.get(FIELD_NOTES).unwrap_or_default().to_owned(),
        has_password: !entry.get(FIELD_PASSWORD).unwrap_or_default().is_empty(),
        string_field_names: {
            let standard = [
                FIELD_TITLE,
                FIELD_USERNAME,
                FIELD_PASSWORD,
                FIELD_URL,
                FIELD_NOTES,
            ];
            let mut names: Vec<String> = entry
                .fields
                .keys()
                .filter(|name| {
                    standard.contains(&name.as_str())
                        || (!name.is_empty() && !RESERVED_FIELDS.contains(&name.as_str()))
                })
                .cloned()
                .collect();
            names.sort();
            names
        },
        empty_custom_fields: {
            let mut names: Vec<String> = entry
                .fields
                .iter()
                .filter(|(name, value)| {
                    !invalid_links
                        && !name.is_empty()
                        && !RESERVED_FIELDS.contains(&name.as_str())
                        && !linked_fields.as_ref().is_some_and(|set| {
                            set.links
                                .iter()
                                .any(|link| link.name.as_str() == name.as_str())
                        })
                        && value.get().is_empty()
                })
                .map(|(name, _)| name.clone())
                .collect();
            names.sort();
            names
        },
        has_totp: entry_has_otp(entry),
        icon: match entry.icon() {
            Some(Icon::BuiltIn(id)) => Some(*id as u32),
            _ => None,
        },
        custom_icon: match entry.icon() {
            Some(Icon::Custom(id)) => Some(id.uuid().to_string()),
            _ => None,
        },
        created: entry.times.creation.map(format_iso),
        modified: entry.times.last_modification.map(format_iso),
        last_access: entry.times.last_access.map(format_iso),
        last_password_mod: last_password_mod_time(entry).map(format_iso),
        tags: if entry.tags.is_empty() {
            None
        } else {
            Some(entry.tags.join(", "))
        },
        tag_names: entry.tags.clone(),
        favorite: entry.get(FIELD_FAVORITE) == Some(FIELD_FAVORITE_TRUE),
        has_website_rules: entry.fields.contains_key(super::FIELD_WEBSITE_RULES),
        color: entry.background_color.as_ref().map(ToString::to_string),
        override_url: entry.override_url.clone(),
        foreground_color: entry.foreground_color.as_ref().map(ToString::to_string),
        quality_check: entry.quality_check,
        custom_data: custom_data_entries(&entry.custom_data),
        expires: match entry.times.expires {
            Some(true) => entry.times.expiry.map(format_iso),
            _ => None,
        },
        expired: entry.times.expires == Some(true)
            && entry
                .times
                .expiry
                .is_some_and(|expiry| expiry < chrono::Utc::now().naive_utc()),
        custom_fields: {
            let mut fields: Vec<CustomField> = entry
                .fields
                .iter()
                .filter(|(name, _)| !name.is_empty() && !RESERVED_FIELDS.contains(&name.as_str()))
                .map(|(name, value)| {
                    let protected = value.is_protected()
                        || super::otp_fields::is_otp_secret_field(name)
                        || invalid_links
                        || linked_fields
                            .as_ref()
                            .is_some_and(|set| set.links.iter().any(|link| link.name == *name));
                    CustomField {
                        name: name.clone(),
                        // Protected values never leave the session in the
                        // snapshot; they are resolved on demand.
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
        attachments: entry
            .attachments_named()
            .map(|(name, attachment)| AttachmentInfo {
                name: name.to_owned(),
                size: attachment.data.get().len(),
            })
            .collect(),
        size: entry_size(entry).total(),
        // KeePass `HistoryCount` column: number of historical snapshots.
        history_count: entry
            .history
            .as_ref()
            .map(|h| h.get_entries().len() as u32)
            .unwrap_or(0),
        autotype: entry.autotype.as_ref().map(|at| EntryAutoTypeConfig {
            enabled: at.enabled,
            default_sequence: at.default_sequence.clone(),
            associations: at
                .associations
                .iter()
                .map(|a| AutoTypeAssociationDto {
                    window: a.window.clone(),
                    sequence: a.sequence.clone(),
                })
                .collect(),
        }),
    }
}

pub(crate) fn format_iso(time: NaiveDateTime) -> String {
    time.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Fixed per-entry byte overhead assumed by KeePass's `PwEntry.GetSize`
/// (.NET object overhead, 64-bit references).
const KEEPASS_ENTRY_BASE_BYTES: u64 = 248;

/// UTF-16 code-unit count — KeePass measures .NET string lengths
/// (2 bytes per character).
fn utf16_len(value: &str) -> u64 {
    value.encode_utf16().count() as u64
}

/// In-memory byte-size breakdown of an entry: a faithful port of the KeePass
/// official client's `PwEntry.GetSize()` (KeePass 2.39+) so the Size column
/// reports exactly what KeePass shows for the same record. The fixed object
/// overhead plus the Auto-Type / OverrideURL / tags / custom-data
/// contributions are folded into `fields`; history snapshots recurse exactly
/// like KeePass (`cb += peHistory.GetSize()`).
pub(crate) struct EntrySizeBreakdown {
    pub fields: u64,
    pub attachments: u64,
    pub history: u64,
}

impl EntrySizeBreakdown {
    pub const fn total(&self) -> u64 {
        self.fields + self.attachments + self.history
    }
}

pub(crate) fn entry_size(entry: &EntryRef<'_>) -> EntrySizeBreakdown {
    // Fields bucket: fixed base + strings + Auto-Type + OverrideURL + tags +
    // custom data. Strings cost 40 bytes of dictionary overhead per item and
    // both key and value characters count double (UTF-16).
    let mut fields_cb = KEEPASS_ENTRY_BASE_BYTES + entry.fields.len() as u64 * 40;
    let mut fields_cc: u64 = entry
        .fields
        .iter()
        .map(|(name, value)| utf16_len(name) + utf16_len(value.get()))
        .sum();
    if let Some(at) = &entry.autotype {
        fields_cc += utf16_len(at.default_sequence.as_deref().unwrap_or(""));
        fields_cb += at.associations.len() as u64 * 24;
        for association in &at.associations {
            fields_cc += utf16_len(&association.window) + utf16_len(&association.sequence);
        }
    }
    fields_cc += utf16_len(entry.override_url.as_deref().unwrap_or(""));
    fields_cb += entry.tags.len() as u64 * 8;
    for tag in &entry.tags {
        fields_cc += utf16_len(tag);
    }
    fields_cb += entry.custom_data.len() as u64 * 16;
    for (key, item) in entry.custom_data.iter() {
        match &item.value {
            Some(CustomDataValue::String(value)) => fields_cc += utf16_len(key) + utf16_len(value),
            // Binary custom data has no string counterpart in KeePass's
            // `GetSize`; count the payload once like attachment data.
            Some(CustomDataValue::Binary(bytes)) => {
                fields_cb += bytes.len() as u64;
                fields_cc += utf16_len(key);
            }
            None => {}
        }
    }

    // Attachments bucket: 65 bytes of dictionary overhead per item, name
    // characters count double, payload bytes count once. Dangling references
    // (possible on historical snapshots, see `attachment_size`) count as 0.
    let mut attachments_cb = 0u64;
    let mut attachments_cc = 0u64;
    for (name, attachment) in entry.attachments_named() {
        attachments_cc += utf16_len(name);
        attachments_cb += attachment_size(&attachment).unwrap_or(0) as u64;
    }
    attachments_cb += entry.attachments_named().count() as u64 * 65;

    // History bucket: 8 bytes of list overhead per snapshot, each snapshot's
    // full recursive size added to the byte pool (not doubled).
    let history = match &entry.history {
        None => 0,
        Some(h) => {
            let count = h.get_entries().len();
            let mut size = count as u64 * 8;
            for index in 0..count {
                if let Some(historical) = entry.historical(index) {
                    size += entry_size(&historical).total();
                }
            }
            size
        }
    };

    EntrySizeBreakdown {
        fields: fields_cb + fields_cc * 2,
        attachments: attachments_cb + attachments_cc * 2,
        history,
    }
}

/// Project a KDBX `CustomData` map into the read-only DTO list, sorted by key.
/// Binary items are base64-encoded; string items carry a plaintext `value`.
pub(crate) fn custom_data_entries(map: &HashMap<String, CustomDataItem>) -> Vec<CustomDataEntry> {
    let mut entries: Vec<CustomDataEntry> = map
        .iter()
        .map(|(key, item)| CustomDataEntry {
            key: key.clone(),
            value: match &item.value {
                Some(CustomDataValue::String(value)) => Some(value.clone()),
                _ => None,
            },
            binary: match &item.value {
                Some(CustomDataValue::Binary(bytes)) => Some(BASE64.encode(bytes)),
                _ => None,
            },
            modified: item.last_modification_time.map(format_iso),
        })
        .collect();
    entries.sort_by(|a, b| a.key.cmp(&b.key));
    entries
}

/// Read an attachment's byte size, tolerating a dangling reference.
///
/// The `keepass` crate stores attachments in a database-level store shared by
/// an entry and its history snapshots. Removing an attachment from the current
/// entry drops it from the store, so older snapshots can still carry the
/// name→ID mapping while the data is gone; deref panics in that case. Callers
/// that read historical snapshots use this to skip such attachments.
pub(crate) fn attachment_size(attachment: &AttachmentRef<'_>) -> Option<usize> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| attachment.data.get().len())).ok()
}

/// Default maximum number of historical snapshots kept per entry when the
/// database meta does not specify one (KeePass default).
const DEFAULT_HISTORY_VERSIONS: usize = 10;

/// Resolve the per-entry history cap from the database meta. KeePass stores
/// the limit in `Meta.history_max_items`: a positive value caps the number of
/// snapshots, `0` disables history, a negative value means unlimited, and absence
/// falls back to the KeePass default of 10.
pub(crate) fn history_cap(meta: &Meta) -> usize {
    match meta.history_max_items {
        Some(n) if n >= 0 => n as usize,
        Some(_) => usize::MAX,
        None => DEFAULT_HISTORY_VERSIONS,
    }
}

/// Drop the oldest snapshots until the history fits within the cap. The
/// index-only retention API preserves the newest `cap` snapshots in their
/// original order, including their complete nested bodies.
pub(crate) fn trim_entry_history(entry: &mut EntryMut<'_>, cap: usize) {
    if let Some(history) = entry.history.as_mut() {
        let current = history.get_entries();
        if current.len() <= cap {
            return;
        }
        history.retain_indices(|index| index < cap);
        entry.reindex_attachment_history();
    }
}

/// Drop the oldest snapshots until their cumulative recursive size fits
/// `max_size` bytes (KeePass `Meta.historyMaxSize`; negative = unlimited).
/// `snapshot_sizes` carries each stored snapshot's own total (newest first),
/// captured before the mutable entry borrow was taken. Snapshots are dropped
/// from the tail (oldest first), matching KeePass's retention order.
pub(crate) fn trim_entry_history_by_size(
    entry: &mut EntryMut<'_>,
    max_size: i64,
    snapshot_sizes: &[u64],
) {
    if max_size < 0 || snapshot_sizes.is_empty() {
        return;
    }
    let budget = max_size as u64;
    let total: u64 = snapshot_sizes.iter().sum();
    if total <= budget {
        return;
    }
    // Newest-first index list; pop the oldest until within budget.
    let mut kept = snapshot_sizes.len();
    let mut running = total;
    while running > budget && kept > 0 {
        kept -= 1;
        running -= snapshot_sizes[kept];
    }
    // An individual snapshot may exceed the whole budget. KeePass removes it
    // too; a zero budget must never retain old secret values.
    if let Some(history) = entry.history.as_mut() {
        history.retain_indices(|index| index < kept);
        entry.reindex_attachment_history();
    }
}

/// Remove one historical snapshot from an entry's history, keeping the order
/// of the remaining snapshots. Returns `false` when the index is out of range
/// or the entry has no history.
pub(crate) fn delete_history_entry(entry: &mut EntryMut<'_>, index: usize) -> bool {
    let Some(history) = entry.history.as_mut() else {
        return false;
    };
    if index >= history.get_entries().len() {
        return false;
    }
    history.retain_indices(|original_index| original_index != index);
    entry.reindex_attachment_history();
    true
}

/// RFC 4180 cell escaping: quote when the value contains separators or quotes.
/// A leading `=`, `+`, `-`, `@`, tab or CR would execute as a spreadsheet
/// formula when the export is opened in Excel/LibreOffice, so a leading
/// apostrophe forces text interpretation (formula-injection guard).
pub(crate) fn escape_csv(value: &str) -> String {
    let mut cell = value.to_owned();
    // The guard is part of the value, inside any RFC quotes.
    if value.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        cell.insert(0, '\'');
    }
    if cell.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", cell.replace('"', "\"\""))
    } else {
        cell
    }
}

/// Mirror of the frontend `estimateEntropy` (`src/lib/utils/password.ts`).
pub(crate) fn estimate_entropy(password: &str) -> u32 {
    let mut pool = 0u32;
    if password.chars().any(|c| c.is_ascii_uppercase()) {
        pool += 26;
    }
    if password.chars().any(|c| c.is_ascii_lowercase()) {
        pool += 26;
    }
    if password.chars().any(|c| c.is_ascii_digit()) {
        pool += 10;
    }
    if password.chars().any(|c| !c.is_ascii_alphanumeric()) {
        pool += 32;
    }
    if pool == 0 {
        return 0;
    }
    let length = password.chars().count() as f64;
    (length * (pool as f64).log2()).round() as u32
}

pub(crate) fn now_iso() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// A catalog-owned icon ID is resolved before any entry creation or mutation.
#[derive(Clone, Copy)]
pub(crate) enum EntryIconUpdate {
    Keep,
    Default,
    BuiltIn(usize),
    Custom(CustomIconId, Option<Option<usize>>),
}

pub(crate) fn resolve_entry_icon_update(
    db: &Database,
    input: &EntryInput,
) -> Result<EntryIconUpdate, String> {
    resolve_entry_icon_parts(
        db,
        input.icon,
        input.custom_icon.as_deref(),
        input.custom_icon_fallback,
    )
}

pub(crate) fn resolve_entry_patch_icon(
    db: &Database,
    patch: &EntryPatch,
) -> Result<EntryIconUpdate, String> {
    let icon = if patch.clear_icon {
        Some(None)
    } else {
        patch.icon.map(Some)
    };
    resolve_entry_icon_parts(db, icon, patch.custom_icon.as_deref(), None)
}

fn resolve_entry_icon_parts(
    db: &Database,
    icon: Option<Option<u32>>,
    custom_icon: Option<&str>,
    custom_icon_fallback: Option<Option<u32>>,
) -> Result<EntryIconUpdate, String> {
    if let Some(uuid) = custom_icon {
        if icon.is_some() {
            return Err("图标来源重复；未修改任何内容".into());
        }
        if uuid.len() > 36 {
            return Err("自定义图标无效；未修改任何内容".into());
        }
        let uuid = Uuid::parse_str(uuid).map_err(|_| "自定义图标无效；未修改任何内容")?;
        let id = db
            .iter_all_custom_icons()
            .find(|icon| icon.id().uuid() == uuid)
            .map(|icon| icon.id())
            .ok_or("自定义图标不存在；未修改任何内容")?;
        let fallback = match custom_icon_fallback {
            None => None,
            Some(None) => Some(None),
            Some(Some(index)) if index <= 68 => Some(Some(index as usize)),
            Some(Some(_)) => return Err("内置图标编号无效；未修改任何内容".into()),
        };
        return Ok(EntryIconUpdate::Custom(id, fallback));
    }
    if custom_icon_fallback.is_some() {
        return Err("自定义图标回退缺少图标来源；未修改任何内容".into());
    }
    match icon {
        None => Ok(EntryIconUpdate::Keep),
        Some(None) => Ok(EntryIconUpdate::Default),
        Some(Some(index)) if index <= 68 => Ok(EntryIconUpdate::BuiltIn(index as usize)),
        Some(Some(_)) => Err("内置图标编号无效；未修改任何内容".into()),
    }
}

fn write_entry_icon(entry: &mut EntryMut<'_>, icon: EntryIconUpdate) -> Result<(), String> {
    match icon {
        EntryIconUpdate::Keep => {}
        EntryIconUpdate::Default => entry.set_icon_none(),
        EntryIconUpdate::BuiltIn(index) => entry.set_icon_builtin(index),
        EntryIconUpdate::Custom(id, fallback) => {
            if let Some(fallback) = fallback {
                match fallback {
                    Some(index) => entry.set_icon_builtin(index),
                    None => entry.set_icon_none(),
                }
            }
            entry
                .set_icon_custom(id)
                .map_err(|_| "自定义图标不存在；未修改任何内容")?;
        }
    }
    Ok(())
}

pub(crate) fn write_fields(
    entry: &mut EntryMut<'_>,
    input: &EntryInput,
    icon: EntryIconUpdate,
) -> Result<(), String> {
    write_entry_icon(entry, icon)?;
    entry.set(FIELD_TITLE, Value::unprotected(input.title.clone()));
    entry.set(FIELD_USERNAME, Value::unprotected(input.username.clone()));
    // The password is sensitive; protect it in memory.
    entry.set(FIELD_PASSWORD, Value::protected(input.password.clone()));
    entry.set(FIELD_URL, Value::unprotected(input.url.clone()));
    entry.set(FIELD_NOTES, Value::unprotected(input.notes.clone()));
    // TOTP seed: a raw Base32 key or an otpauth:// URI; absent = remove.
    match input.totp.as_deref() {
        Some(seed) if !seed.trim().is_empty() => {
            entry.set(FIELD_OTP, Value::unprotected(seed.trim().to_owned()));
        }
        _ => {
            entry.fields.remove(FIELD_OTP);
        }
    }
    // Expiry: an ISO datetime enables expiry; an empty/absent value clears it.
    match parse_expiry(input.expires.as_deref()) {
        Some(expiry) => {
            entry.times.expiry = Some(expiry);
            entry.times.expires = Some(true);
        }
        None => {
            entry.times.expiry = None;
            entry.times.expires = Some(false);
        }
    }
    // Background color tags the entry row; the foreground color is a
    // separate KDBX attribute SecPivot does not manage, so it is preserved
    // (never cleared) when an entry created in another KeePass client is edited.
    entry.background_color = parse_color(input.color.as_deref());
    // Tags: shared delimiter parsing; `None` (absent) keeps current tags.
    if let Some(tags) = &input.tags {
        entry.tags = parse_tags(tags);
    }
    Ok(())
}

/// Apply a partial batch-edit patch to an entry. Absent fields are skipped;
/// the `clear_*` flags and empty-string values clear optional attributes.
pub(crate) fn apply_patch_fields(
    entry: &mut EntryMut<'_>,
    patch: &EntryPatch,
    icon: EntryIconUpdate,
) -> Result<(), String> {
    if let Some(title) = &patch.title {
        entry.set(FIELD_TITLE, Value::unprotected(title.clone()));
    }
    if let Some(username) = &patch.username {
        entry.set(FIELD_USERNAME, Value::unprotected(username.clone()));
    }
    if let Some(password) = &patch.password {
        entry.set(FIELD_PASSWORD, Value::protected(password.clone()));
    }
    if let Some(url) = &patch.url {
        entry.set(FIELD_URL, Value::unprotected(url.clone()));
    }
    if let Some(notes) = &patch.notes {
        entry.set(FIELD_NOTES, Value::unprotected(notes.clone()));
    }
    if let Some(seed) = &patch.totp {
        if seed.trim().is_empty() {
            entry.fields.remove(FIELD_OTP);
        } else {
            entry.set(FIELD_OTP, Value::unprotected(seed.trim().to_owned()));
        }
    }
    if patch.clear_expires {
        entry.times.expiry = None;
        entry.times.expires = Some(false);
    } else if let Some(expires) = &patch.expires {
        match parse_expiry(Some(expires)) {
            Some(expiry) => {
                entry.times.expiry = Some(expiry);
                entry.times.expires = Some(true);
            }
            None => {
                entry.times.expiry = None;
                entry.times.expires = Some(false);
            }
        }
    }
    write_entry_icon(entry, icon)?;
    if patch.clear_color {
        entry.background_color = None;
    } else if let Some(color) = &patch.color {
        entry.background_color = parse_color(Some(color));
    }
    if let Some(tags) = &patch.tags {
        entry.tags = parse_tags(tags);
    }
    super::linked_fields::refresh(entry);
    Ok(())
}

/// Parse editable tags into trimmed, non-empty values without writer delimiters.
/// Semicolon/comma are KeePass separators; Tab and fullwidth comma are supported
/// input conveniences. Preserve order and duplicates rather than rewriting history.
pub(crate) fn parse_tags(value: &str) -> Vec<String> {
    value
        .split([',', ';', '\t', '，'])
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Parse a `#RRGGBB` color string; `None` for empty/absent or invalid input.
pub(crate) fn parse_color(value: Option<&str>) -> Option<Color> {
    value?.trim().parse().ok()
}

/// Parse an ISO-8601 expiry string into a UTC `NaiveDateTime`. Accepts the
/// frontend's `toISOString()` output (with milliseconds and `Z` suffix) as
/// well as legacy `%Y-%m-%dT%H:%M:%S` values. Returns `None` for empty input;
/// rejects invalid formats.
pub(crate) fn parse_expiry(value: Option<&str>) -> Option<NaiveDateTime> {
    let raw = value?.trim();
    if raw.is_empty() {
        return None;
    }
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(raw) {
        return Some(dt.naive_utc());
    }
    let normalized = raw.strip_suffix('Z').unwrap_or(raw);
    NaiveDateTime::parse_from_str(normalized, "%Y-%m-%dT%H:%M:%S").ok()
}

/// Replace the entry's custom fields with the given list, keeping standard
/// columns (Title, UserName, …) untouched and dropping empty or reserved names.
pub(crate) fn sync_custom_fields(entry: &mut EntryMut<'_>, fields: &[CustomField]) {
    let bindings = super::linked_fields::retain_for_fields(&entry.as_ref(), fields);
    let mut desired = HashMap::new();
    for field in fields {
        let name = field.name.trim().to_owned();
        if name.is_empty() || RESERVED_FIELDS.contains(&name.as_str()) {
            continue;
        }
        desired.insert(name, (field.value.clone(), field.protected));
    }
    let current: Vec<String> = entry.fields.keys().cloned().collect();
    for name in current {
        if !RESERVED_FIELDS.contains(&name.as_str()) && !desired.contains_key(&name) {
            entry.fields.remove(&name);
        }
    }
    for (name, (value, protected)) in desired {
        entry.set(
            name,
            if protected {
                Value::protected(value)
            } else {
                Value::unprotected(value)
            },
        );
    }
    if let Some(bindings) = bindings {
        super::linked_fields::set(entry, Some(&bindings));
    }
    super::rpc_owned_fields::forget_changed(entry);
}

/// A pre-decoded attachment payload, ready to write.
pub(crate) struct AttachmentPayload {
    name: String,
    data: Vec<u8>,
}

/// Decode all attachment payloads up-front so a bad base64 payload aborts the
/// whole entry mutation before anything is written (no partial commit, no
/// history snapshot pollution, dirty flag stays untouched).
pub(crate) fn decode_attachments(
    input: &[AttachmentInput],
) -> Result<Vec<AttachmentPayload>, String> {
    // Mirror the 64 MiB temp-import ceiling: one oversized IPC batch must be
    // rejected atomically instead of ballooning backend memory (OOM).
    const MAX_TOTAL_BYTES: usize = 64 * 1024 * 1024;
    let mut total = 0usize;
    let mut payloads = Vec::new();
    for attachment in input {
        if attachment.name.trim().is_empty() {
            continue;
        }
        if let Some(data) = &attachment.data {
            let bytes = BASE64
                .decode(data.trim())
                .map_err(|e| format!("附件数据解码失败: {e}"))?;
            total = total
                .checked_add(bytes.len())
                .filter(|&t| t <= MAX_TOTAL_BYTES)
                .ok_or_else(|| "附件总大小超过 64 MiB 上限".to_owned())?;
            payloads.push(AttachmentPayload {
                name: attachment.name.clone(),
                data: bytes,
            });
        }
    }
    Ok(payloads)
}

/// Make the entry's attachment set match the given list. Names that no longer
/// appear are removed; entries carrying payloads are added or replaced. All
/// payloads are already decoded (see [`decode_attachments`]).
pub(crate) fn sync_attachments(
    entry: &mut EntryMut<'_>,
    attachments: &[AttachmentInput],
    payloads: &[AttachmentPayload],
) {
    let desired: Vec<&AttachmentInput> = attachments
        .iter()
        .filter(|a| !a.name.trim().is_empty())
        .collect();
    let current: Vec<String> = entry
        .as_ref()
        .attachments_named()
        .map(|(name, _)| name.to_owned())
        .collect();
    for name in current {
        if !desired.iter().any(|a| a.name == name) {
            entry.remove_attachment_by_name(&name);
        }
    }
    for payload in payloads {
        entry.add_attachment(payload.name.clone(), Value::protected(payload.data.clone()));
    }
}

/// Add or replace the given decoded payloads on the entry, keeping every
/// existing attachment that is not named by a payload (used by the
/// detail-pane drag-and-drop add flow).
pub(crate) fn add_attachment_payloads(entry: &mut EntryMut<'_>, payloads: &[AttachmentPayload]) {
    for payload in payloads {
        entry.remove_attachment_by_name(&payload.name);
        entry.add_attachment(payload.name.clone(), Value::protected(payload.data.clone()));
    }
}
