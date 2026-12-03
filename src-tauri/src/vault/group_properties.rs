//! Source-bound group property edits publish one complete metadata candidate.
use super::group_icons::resolve_group_icon_selection;
use super::helpers::{resolve_group_id, touch_access};
use super::serialize::custom_data_entries;
use super::{CustomDataEntry, EntryIconSelection, EntryQuickEditResult, VaultSession};
use chrono::{Datelike, NaiveDateTime, Timelike};
use keepass::db::{CustomDataValue, Icon, Times};
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GroupSearchingChoice {
    Inherit,
    Enabled,
    Disabled,
}

impl GroupSearchingChoice {
    fn flag(self) -> Option<bool> {
        match self {
            Self::Inherit => None,
            Self::Enabled => Some(true),
            Self::Disabled => Some(false),
        }
    }
}

// Fieldless tagged choices must be struct variants so unknown payload fields
// are rejected rather than discarded by Serde's unit-variant deserializer.
#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum GroupExpiryChange {
    Never {},
    At { value: String },
}

#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum GroupAutoTypeSequenceChange {
    Inherit {},
    Override { value: String },
}

#[derive(Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GroupAutoTypePropertiesPatch {
    pub enabled: Option<GroupSearchingChoice>,
    pub sequence: Option<GroupAutoTypeSequenceChange>,
}

#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum GroupPropertyIconChange {
    Default {},
    BuiltIn { index: u32 },
    Custom { uuid: String },
}

#[derive(Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GroupPropertiesPatch {
    pub name: Option<String>,
    pub notes: Option<String>,
    pub tags: Option<Vec<String>>,
    pub searching: Option<GroupSearchingChoice>,
    pub expiry: Option<GroupExpiryChange>,
    pub auto_type: Option<GroupAutoTypePropertiesPatch>,
    pub icon: Option<GroupPropertyIconChange>,
    /// Exact keys selected for deletion; unselected values are never replaced.
    pub custom_data_remove: Option<Vec<String>>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupInheritedTagSource {
    pub uuid: String,
    pub name: String,
    pub tags: Vec<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupPropertyValues {
    /// Actual KDBX identity and name, including the root's stored name.
    pub uuid: String,
    pub name: String,
    pub notes: Option<String>,
    pub tags: Vec<String>,
    /// Raw tagged ancestors in root-to-parent order; never merged into own tags.
    pub inherited_tags: Vec<GroupInheritedTagSource>,
    pub searching_setting: Option<bool>,
    pub expiry_enabled: Option<bool>,
    /// Raw dormant dates stay visible and are preserved when expiry is omitted.
    pub expiry: Option<String>,
    pub auto_type_setting: Option<bool>,
    pub auto_type_sequence: Option<String>,
    /// Parent inheritance values; root defaults are enabled and no own sequence.
    pub searching_inherited: bool,
    pub auto_type_inherited: bool,
    pub auto_type_inherited_sequence: String,
    pub icon_index: Option<u32>,
    pub custom_icon: Option<String>,
    pub custom_data: Vec<CustomDataEntry>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupPropertiesOffer {
    pub token: String,
    pub revision: u64,
    pub group: GroupPropertyValues,
}

fn bounded_text(value: &str, maximum: usize) -> bool {
    value.len() <= maximum && !value.contains('\0')
}

pub(crate) fn validate_group_properties_patch(input: &GroupPropertiesPatch) -> Result<(), String> {
    if let Some(keys) = &input.custom_data_remove {
        if keys.len() > 4096
            || keys.iter().any(|key| key.len() > 4096)
            || keys.iter().map(String::len).sum::<usize>() > 1_048_576
            || keys.iter().collect::<HashSet<_>>().len() != keys.len()
        {
            return Err("自定义数据删除选择无效或过大；未修改任何内容".into());
        }
    }
    if input.icon.as_ref().is_some_and(|icon| match icon {
        GroupPropertyIconChange::Default {} => false,
        GroupPropertyIconChange::BuiltIn { index } => *index > 68,
        GroupPropertyIconChange::Custom { uuid } => {
            uuid.len() != 36 || Uuid::parse_str(uuid).is_err()
        }
    }) {
        return Err("分组图标无效；未修改任何内容".into());
    }
    if input
        .name
        .as_ref()
        .is_some_and(|value| !bounded_text(value, 4096))
        || input
            .notes
            .as_ref()
            .is_some_and(|value| !bounded_text(value, 1_048_576))
    {
        return Err("分组属性文本无效或过长；未修改任何内容".into());
    }
    if let Some(tags) = &input.tags {
        if tags.len() > 4096
            || tags.iter().any(|value| !bounded_text(value, 4096))
            || tags.iter().map(String::len).sum::<usize>() > 1_048_576
        {
            return Err("分组标签无效或过多；未修改任何内容".into());
        }
    }
    if let Some(GroupExpiryChange::At { value }) = &input.expiry {
        parse_group_expiry(value)?;
    }
    if input
        .auto_type
        .as_ref()
        .and_then(|patch| patch.sequence.as_ref())
        .is_some_and(|sequence| {
            matches!(sequence, GroupAutoTypeSequenceChange::Override { value }
            if !bounded_text(value, 65_536))
        })
    {
        return Err("分组自动填充序列无效或过长；未修改任何内容".into());
    }
    Ok(())
}

fn parse_group_expiry(value: &str) -> Result<NaiveDateTime, String> {
    if !bounded_text(value, 64) {
        return Err("分组到期时间无效；未修改任何内容".into());
    }
    let date = chrono::DateTime::parse_from_rfc3339(value)
        .map_err(|_| "分组到期时间无效；未修改任何内容")?
        .naive_utc();
    if !(1..=9999).contains(&date.year()) || date.nanosecond() >= 1_000_000_000 {
        return Err("分组到期时间超出保存范围；未修改任何内容".into());
    }
    Ok(date)
}

impl VaultSession {
    pub(crate) fn group_properties_offer(
        &self,
        uuid: &str,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<GroupPropertiesOffer, String> {
        if uuid.len() > 36 || self.custom_icon_catalog_origin(revision)? != lifetime {
            return Err("分组来源已改变，请重新打开属性".into());
        }
        let db = self.require_db()?;
        let id = resolve_group_id(db, uuid)?;
        let group = db.group(id).ok_or("分组不存在")?;
        if !bounded_text(&group.name, 4096)
            || group
                .notes
                .as_ref()
                .is_some_and(|value| !bounded_text(value, 1_048_576))
            || group.tags.len() > 4096
            || group.tags.iter().any(|value| !bounded_text(value, 4096))
            || group.tags.iter().map(String::len).sum::<usize>() > 1_048_576
            || group
                .default_autotype_sequence
                .as_ref()
                .is_some_and(|value| !bounded_text(value, 65_536))
        {
            return Err("分组属性过大或无效，无法打开编辑器".into());
        }
        if group.custom_data.len() > 4096 {
            return Err("分组自定义数据过多，无法打开编辑器".into());
        }
        let mut custom_data_size = 0usize;
        for (key, item) in &group.custom_data {
            let size = match &item.value {
                Some(CustomDataValue::String(value)) => value.len(),
                Some(CustomDataValue::Binary(bytes)) => bytes.len(),
                None => 0,
            };
            if key.len() > 4096 || size > 1_048_576 {
                return Err("分组自定义数据过大，无法打开编辑器".into());
            }
            custom_data_size += key.len() + size;
            if custom_data_size > 4_194_304 {
                return Err("分组自定义数据过大，无法打开编辑器".into());
            }
        }
        let mut custom_data = custom_data_entries(&group.custom_data);
        for item in &mut custom_data {
            item.modified = group
                .custom_data
                .get(&item.key)
                .and_then(|value| value.last_modification_time)
                .map(|date| {
                    date.and_utc()
                        .to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)
                });
        }
        let mut searching_inherited = None;
        let mut auto_type_inherited = None;
        let mut inherited_sequence = None;
        let mut inherited_tags = Vec::new();
        let mut inherited_tag_count = 0usize;
        let mut inherited_tag_bytes = 0usize;
        let mut parent = group.parent().map(|parent| parent.id());
        let mut visited = HashSet::from([id]);
        while let Some(parent_id) = parent {
            if visited.len() >= 100_000 || !visited.insert(parent_id) {
                return Err("分组继承结构无效或过深，无法打开编辑器".into());
            }
            let ancestor = db.group(parent_id).ok_or("分组继承来源不存在")?;
            if !ancestor.tags.is_empty() {
                if !bounded_text(&ancestor.name, 4096)
                    || ancestor.tags.len() > 4096
                    || ancestor.tags.iter().any(|tag| !bounded_text(tag, 4096))
                {
                    return Err("继承的分组标签过大或无效，无法打开属性".into());
                }
                inherited_tag_count += ancestor.tags.len();
                inherited_tag_bytes +=
                    ancestor.name.len() + 36 + ancestor.tags.iter().map(String::len).sum::<usize>();
                if inherited_tag_count > 4096 || inherited_tag_bytes > 1_048_576 {
                    return Err("继承的分组标签过多或过大，无法打开属性".into());
                }
                inherited_tags.push(GroupInheritedTagSource {
                    uuid: parent_id.uuid().to_string(),
                    name: ancestor.name.clone(),
                    tags: ancestor.tags.clone(),
                });
            }
            searching_inherited = searching_inherited.or(ancestor.enable_searching);
            auto_type_inherited = auto_type_inherited.or(ancestor.enable_autotype);
            if inherited_sequence.is_none() {
                if let Some(sequence) = ancestor
                    .default_autotype_sequence
                    .as_ref()
                    .filter(|value| !value.is_empty())
                {
                    if !bounded_text(sequence, 65_536) {
                        return Err("继承的分组自动填充序列无效或过长".into());
                    }
                    inherited_sequence = Some(sequence.clone());
                }
            }
            parent = ancestor.parent().map(|parent| parent.id());
        }
        inherited_tags.reverse();
        Ok(GroupPropertiesOffer {
            token: lifetime.to_string(),
            revision,
            group: GroupPropertyValues {
                uuid: id.uuid().to_string(),
                name: group.name.clone(),
                notes: group.notes.clone(),
                tags: group.tags.clone(),
                inherited_tags,
                searching_setting: group.enable_searching,
                expiry_enabled: group.times.expires,
                expiry: group.times.expiry.map(|date| {
                    date.and_utc()
                        .to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)
                }),
                auto_type_setting: group.enable_autotype,
                auto_type_sequence: group.default_autotype_sequence.clone(),
                searching_inherited: searching_inherited.unwrap_or(true),
                auto_type_inherited: auto_type_inherited.unwrap_or(true),
                auto_type_inherited_sequence: inherited_sequence.unwrap_or_default(),
                icon_index: group
                    .icon_builtin()
                    .map(u32::try_from)
                    .transpose()
                    .map_err(|_| "原始分组图标编号超出读取范围")?,
                custom_icon: match group.icon() {
                    Some(Icon::Custom(id)) => Some(id.uuid().to_string()),
                    _ => None,
                },
                custom_data,
            },
        })
    }

    pub(crate) fn update_group_properties(
        &mut self,
        uuid: &str,
        input: &GroupPropertiesPatch,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<EntryQuickEditResult, String> {
        self.check_entry_quick_edit_origin(revision, lifetime)?;
        validate_group_properties_patch(input)?;
        if uuid.len() > 36 {
            return Err("分组来源无效；未修改任何内容".into());
        }
        let db = self.require_db()?;
        if db.has_pending_history() || db.num_groups() > 100_000 || db.num_entries() > 100_000 {
            return Err("数据库操作尚未结束或对象过多；未修改任何内容".into());
        }
        let id = resolve_group_id(db, uuid)?;
        let current = db.group(id).ok_or("分组不存在")?;
        if input.custom_data_remove.as_ref().is_some_and(|keys| {
            keys.iter()
                .any(|key| !current.custom_data.contains_key(key))
        }) {
            return Err("自定义数据选择已改变；未修改任何内容".into());
        }
        let icon = input
            .icon
            .as_ref()
            .map(|change| {
                let selection = match change {
                    GroupPropertyIconChange::Default {} => None,
                    GroupPropertyIconChange::BuiltIn { index } => {
                        Some(EntryIconSelection::BuiltIn { index: *index })
                    }
                    GroupPropertyIconChange::Custom { uuid } => {
                        Some(EntryIconSelection::Custom { uuid: uuid.clone() })
                    }
                };
                resolve_group_icon_selection(db, selection.as_ref())
            })
            .transpose()?;
        let icon_changed = icon.as_ref().is_some_and(|value| {
            current.icon() != value.as_ref()
                && !(current.icon().is_none() && matches!(value, Some(Icon::BuiltIn(48))))
        });
        let notes = input
            .notes
            .as_ref()
            .map(|value| (!value.is_empty()).then(|| value.clone()));
        let searching = input.searching.map(GroupSearchingChoice::flag);
        let auto_type_enabled = input
            .auto_type
            .as_ref()
            .and_then(|patch| patch.enabled)
            .map(GroupSearchingChoice::flag);
        let auto_type_sequence = input
            .auto_type
            .as_ref()
            .and_then(|patch| patch.sequence.as_ref())
            .map(|sequence| {
                let value = match sequence {
                    GroupAutoTypeSequenceChange::Inherit {} => "",
                    GroupAutoTypeSequenceChange::Override { value } => value.as_str(),
                };
                if value.is_empty() {
                    current
                        .default_autotype_sequence
                        .as_ref()
                        .filter(|value| value.is_empty())
                        .cloned()
                } else {
                    Some(value.to_owned())
                }
            });
        let expiry = match &input.expiry {
            None => None,
            Some(GroupExpiryChange::Never {}) if current.times.expires == Some(true) => {
                Some((Some(false), current.times.expiry))
            }
            Some(GroupExpiryChange::Never {}) => None,
            Some(GroupExpiryChange::At { value }) => {
                Some((Some(true), Some(parse_group_expiry(value)?)))
            }
        };
        if let Some(tags) = &input.tags {
            if *tags != current.tags
                && tags.iter().any(|tag| {
                    tag.is_empty() || tag.trim() != tag || tag.contains([',', ';', '\t'])
                })
            {
                return Err("分组标签无法无损保存；请先修复或输入普通名称".into());
            }
        }
        let changed = input
            .custom_data_remove
            .as_ref()
            .is_some_and(|keys| !keys.is_empty())
            || icon_changed
            || input
                .name
                .as_ref()
                .is_some_and(|value| *value != current.name)
            || notes.as_ref().is_some_and(|value| *value != current.notes)
            || input
                .tags
                .as_ref()
                .is_some_and(|value| *value != current.tags)
            || searching.is_some_and(|value| value != current.enable_searching)
            || auto_type_enabled.is_some_and(|value| value != current.enable_autotype)
            || auto_type_sequence
                .as_ref()
                .is_some_and(|value| *value != current.default_autotype_sequence)
            || expiry.is_some_and(|(enabled, date)| {
                enabled != current.times.expires || date != current.times.expiry
            });
        if !changed {
            return Ok(EntryQuickEditResult {
                changed: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        let mut candidate = db.clone();
        {
            let mut group = candidate.group_mut(id).ok_or("分组不存在")?;
            if icon_changed {
                match icon.flatten() {
                    None => group.set_icon_none(),
                    Some(Icon::BuiltIn(index)) => group.set_icon_builtin(index),
                    Some(Icon::Custom(id)) => group
                        .set_icon_custom(id)
                        .map_err(|_| "自定义图标不存在；未修改任何内容")?,
                }
            }
            if let Some(name) = &input.name {
                group.name = name.clone();
            }
            if let Some(notes) = notes {
                group.notes = notes;
            }
            if let Some(tags) = &input.tags {
                group.tags = tags.clone();
            }
            if let Some(keys) = &input.custom_data_remove {
                for key in keys {
                    group.custom_data.remove(key);
                }
            }
            if let Some(searching) = searching {
                group.enable_searching = searching;
            }
            if let Some(enabled) = auto_type_enabled {
                group.enable_autotype = enabled;
            }
            if let Some(sequence) = auto_type_sequence {
                group.default_autotype_sequence = sequence;
            }
            if let Some((enabled, date)) = expiry {
                group.times.expires = enabled;
                group.times.expiry = date;
            }
            let now = Times::now();
            group.times.last_modification = Some(now);
            touch_access(&mut group.times, now);
        }
        Ok(EntryQuickEditResult {
            changed: 1,
            state: self.publish_entry_candidate(candidate)?,
        })
    }
}
