//! Source-bound group property edits publish one complete metadata candidate.
use super::helpers::{resolve_group_id, touch_access};
use super::{EntryQuickEditResult, VaultSession};
use chrono::{Datelike, NaiveDateTime, Timelike};
use keepass::db::Times;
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

#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum GroupExpiryChange {
    Never,
    At { value: String },
}

#[derive(Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GroupPropertiesPatch {
    pub name: Option<String>,
    pub notes: Option<String>,
    pub tags: Option<Vec<String>>,
    pub searching: Option<GroupSearchingChoice>,
    pub expiry: Option<GroupExpiryChange>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupPropertyValues {
    /// Actual KDBX identity and name, including the root's stored name.
    pub uuid: String,
    pub name: String,
    pub notes: Option<String>,
    pub tags: Vec<String>,
    pub searching_setting: Option<bool>,
    pub expiry_enabled: Option<bool>,
    /// Raw dormant dates stay visible and are preserved when expiry is omitted.
    pub expiry: Option<String>,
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
    if input.name.as_ref().is_some_and(|value| !bounded_text(value, 4096))
        || input.notes.as_ref().is_some_and(|value| !bounded_text(value, 1_048_576))
    {
        return Err("分组属性文本无效或过长；未修改任何内容".into());
    }
    if let Some(tags) = &input.tags {
        if tags.len() > 4096 || tags.iter().any(|value| !bounded_text(value, 4096))
            || tags.iter().map(String::len).sum::<usize>() > 1_048_576
        {
            return Err("分组标签无效或过多；未修改任何内容".into());
        }
    }
    if let Some(GroupExpiryChange::At { value }) = &input.expiry {
        parse_group_expiry(value)?;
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
        &self, uuid: &str, revision: u64, lifetime: Uuid,
    ) -> Result<GroupPropertiesOffer, String> {
        if uuid.len() > 36 || self.custom_icon_catalog_origin(revision)? != lifetime {
            return Err("分组来源已改变，请重新打开属性".into());
        }
        let db = self.require_db()?;
        let id = resolve_group_id(db, uuid)?;
        let group = db.group(id).ok_or("分组不存在")?;
        if !bounded_text(&group.name, 4096)
            || group.notes.as_ref().is_some_and(|value| !bounded_text(value, 1_048_576))
            || group.tags.len() > 4096
            || group.tags.iter().any(|value| !bounded_text(value, 4096))
            || group.tags.iter().map(String::len).sum::<usize>() > 1_048_576
        {
            return Err("分组属性过大或无效，无法打开编辑器".into());
        }
        Ok(GroupPropertiesOffer {
            token: lifetime.to_string(),
            revision,
            group: GroupPropertyValues {
                uuid: id.uuid().to_string(),
                name: group.name.clone(),
                notes: group.notes.clone(),
                tags: group.tags.clone(),
                searching_setting: group.enable_searching,
                expiry_enabled: group.times.expires,
                expiry: group.times.expiry.map(|date| {
                    date.and_utc().to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)
                }),
            },
        })
    }

    pub(crate) fn update_group_properties(
        &mut self, uuid: &str, input: &GroupPropertiesPatch, revision: u64, lifetime: Uuid,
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
        let notes = input.notes.as_ref().map(|value| {
            (!value.is_empty()).then(|| value.clone())
        });
        let searching = input.searching.map(GroupSearchingChoice::flag);
        let expiry = match &input.expiry {
            None => None,
            Some(GroupExpiryChange::Never) if current.times.expires == Some(true) => {
                Some((Some(false), current.times.expiry))
            }
            Some(GroupExpiryChange::Never) => None,
            Some(GroupExpiryChange::At { value }) => Some((Some(true), Some(parse_group_expiry(value)?))),
        };
        if let Some(tags) = &input.tags {
            if *tags != current.tags && tags.iter().any(|tag| {
                tag.is_empty() || tag.trim() != tag || tag.contains([',', ';', '\t'])
            }) {
                return Err("分组标签无法无损保存；请先修复或输入普通名称".into());
            }
        }
        let changed = input.name.as_ref().is_some_and(|value| *value != current.name)
            || notes.as_ref().is_some_and(|value| *value != current.notes)
            || input.tags.as_ref().is_some_and(|value| *value != current.tags)
            || searching.is_some_and(|value| value != current.enable_searching)
            || expiry.is_some_and(|(enabled, date)| enabled != current.times.expires || date != current.times.expiry);
        if !changed {
            return Ok(EntryQuickEditResult { changed: 0, state: self.snapshot_without_icons()? });
        }
        let mut candidate = db.clone();
        {
            let mut group = candidate.group_mut(id).ok_or("分组不存在")?;
            if let Some(name) = &input.name { group.name = name.clone(); }
            if let Some(notes) = notes { group.notes = notes; }
            if let Some(tags) = &input.tags { group.tags = tags.clone(); }
            if let Some(searching) = searching { group.enable_searching = searching; }
            if let Some((enabled, date)) = expiry {
                group.times.expires = enabled;
                group.times.expiry = date;
            }
            let now = Times::now();
            group.times.last_modification = Some(now);
            touch_access(&mut group.times, now);
        }
        Ok(EntryQuickEditResult { changed: 1, state: self.publish_entry_candidate(candidate)? })
    }
}
