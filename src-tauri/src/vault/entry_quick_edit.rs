//! Source-bound quick edits preserve raw properties the renderer does not own.
use super::entries::{history_limits, snapshot_sizes};
use super::helpers::{parse_entry_id, touch_access};
use super::serialize::{trim_entry_history, trim_entry_history_by_size};
use super::{VaultSession, VaultState};
use keepass::db::Times;
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EntryExpiryAction {
    Now,
    Never,
}

#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum EntryIconSelection {
    BuiltIn { index: u32 },
    Custom { uuid: String },
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryQuickEditOffer {
    pub token: String,
    pub revision: u64,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryQuickEditResult {
    pub changed: usize,
    pub state: VaultState,
}

impl VaultSession {
    pub(crate) fn set_entries_icon(
        &mut self,
        uuids: &[String],
        selection: &EntryIconSelection,
        revision: u64,
        token: Uuid,
    ) -> Result<EntryQuickEditResult, String> {
        self.check_entry_quick_edit_origin(revision, token)?;
        if uuids.len() > 10_000 {
            return Err("条目处理量超限；未修改任何内容".into());
        }
        let db = self.require_db()?;
        let icon = match selection {
            EntryIconSelection::BuiltIn { index } if *index <= 68 => {
                keepass::db::Icon::BuiltIn(*index as usize)
            }
            EntryIconSelection::BuiltIn { .. } => {
                return Err("内置图标编号无效；未修改任何内容".into())
            }
            EntryIconSelection::Custom { uuid } => {
                if uuid.len() > 36 {
                    return Err("自定义图标无效；未修改任何内容".into());
                }
                let uuid = Uuid::parse_str(uuid).map_err(|_| "自定义图标无效")?;
                let id = db
                    .iter_all_custom_icons()
                    .find(|icon| icon.id().uuid() == uuid)
                    .map(|icon| icon.id())
                    .ok_or("自定义图标不存在；未修改任何内容")?;
                keepass::db::Icon::Custom(id)
            }
        };
        if db.num_groups() > 100_000 || db.num_entries() > 100_000 {
            return Err("数据库对象过多；未修改任何内容".into());
        }
        let mut seen = HashSet::new();
        let mut plan = Vec::new();
        for uuid in uuids {
            let id = parse_entry_id(uuid)?;
            if !seen.insert(id) {
                continue;
            }
            let entry = db.entry(id).ok_or("条目不存在")?;
            // An absent native icon already displays KeePass's default key.
            if entry.icon() != Some(&icon)
                && !(entry.icon().is_none() && matches!(&icon, keepass::db::Icon::BuiltIn(0)))
            {
                plan.push(id);
            }
        }
        if plan.is_empty() {
            return Ok(EntryQuickEditResult {
                changed: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        let changed = plan.len();
        let (cap, max_size) = history_limits(&db.meta);
        let mut candidate = db.clone();
        let now = Times::now();
        for id in plan {
            let mut entry = candidate.entry_mut(id).ok_or("条目不存在")?;
            {
                let mut tracked = entry.track_changes();
                match &icon {
                    keepass::db::Icon::BuiltIn(index) => tracked.set_icon_builtin(*index),
                    keepass::db::Icon::Custom(id) => tracked
                        .set_icon_custom(*id)
                        .map_err(|_| "自定义图标不存在；未修改任何内容")?,
                }
                tracked.times.last_modification = Some(now);
                touch_access(&mut tracked.times, now);
            }
            trim_entry_history(&mut entry, cap);
            let sizes = snapshot_sizes(&entry.as_ref());
            trim_entry_history_by_size(&mut entry, max_size, &sizes);
        }
        Ok(EntryQuickEditResult {
            changed,
            state: self.publish_entry_candidate(candidate)?,
        })
    }

    pub(crate) fn set_entries_color(
        &mut self,
        uuids: &[String],
        color: Option<&str>,
        revision: u64,
        token: Uuid,
    ) -> Result<EntryQuickEditResult, String> {
        self.check_entry_quick_edit_origin(revision, token)?;
        if uuids.len() > 10_000 {
            return Err("条目处理量超限；未修改任何内容".into());
        }
        let color = match color {
            None => None,
            Some(value)
                if value.len() == 7
                    && value.starts_with('#')
                    && value[1..].bytes().all(|ch| ch.is_ascii_hexdigit()) =>
            {
                Some(
                    value
                        .parse::<keepass::db::Color>()
                        .map_err(|_| "条目背景色无效")?,
                )
            }
            Some(_) => return Err("条目背景色无效，应为 #RRGGBB；未修改任何内容".into()),
        };
        let db = self.require_db()?;
        if db.num_groups() > 100_000 || db.num_entries() > 100_000 {
            return Err("数据库对象过多；未修改任何内容".into());
        }
        let mut seen = HashSet::new();
        let mut plan = Vec::new();
        for uuid in uuids {
            let id = parse_entry_id(uuid)?;
            if !seen.insert(id) {
                continue;
            }
            let entry = db.entry(id).ok_or("条目不存在")?;
            if entry.background_color != color {
                plan.push(id);
            }
        }
        if plan.is_empty() {
            return Ok(EntryQuickEditResult {
                changed: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        let changed = plan.len();
        let (cap, max_size) = history_limits(&db.meta);
        let mut candidate = db.clone();
        let now = Times::now();
        for id in plan {
            let mut entry = candidate.entry_mut(id).ok_or("条目不存在")?;
            {
                let mut tracked = entry.track_changes();
                tracked.background_color = color.clone();
                tracked.times.last_modification = Some(now);
                touch_access(&mut tracked.times, now);
            }
            trim_entry_history(&mut entry, cap);
            let sizes = snapshot_sizes(&entry.as_ref());
            trim_entry_history_by_size(&mut entry, max_size, &sizes);
        }
        Ok(EntryQuickEditResult {
            changed,
            state: self.publish_entry_candidate(candidate)?,
        })
    }

    pub(crate) fn entry_quick_edit_offer(
        &self,
        revision: u64,
    ) -> Result<EntryQuickEditOffer, String> {
        self.ensure_writable()?;
        self.require_db()?;
        if self.revision != revision || self.history_lifetime.is_nil() {
            return Err("数据库已改变，请重新选择条目".into());
        }
        Ok(EntryQuickEditOffer {
            token: self.history_lifetime.to_string(),
            revision,
        })
    }

    pub(crate) fn check_entry_quick_edit_origin(
        &self,
        revision: u64,
        token: Uuid,
    ) -> Result<(), String> {
        self.entry_quick_edit_offer(revision)?;
        if self.history_lifetime != token {
            return Err("数据库已改变，请重新选择条目".into());
        }
        Ok(())
    }

    pub(crate) fn set_entries_expiry(
        &mut self,
        uuids: &[String],
        action: EntryExpiryAction,
        revision: u64,
        token: Uuid,
    ) -> Result<EntryQuickEditResult, String> {
        self.check_entry_quick_edit_origin(revision, token)?;
        if uuids.len() > 10_000 {
            return Err("条目处理量超限；未修改任何内容".into());
        }
        let db = self.require_db()?;
        if db.num_groups() > 100_000 || db.num_entries() > 100_000 {
            return Err("数据库对象过多；未修改任何内容".into());
        }
        let mut seen = HashSet::new();
        let mut plan = Vec::new();
        for uuid in uuids {
            let id = parse_entry_id(uuid)?;
            if !seen.insert(id) {
                continue;
            }
            let entry = db.entry(id).ok_or("条目不存在")?;
            // Official Never skips already-disabled records, retaining even
            // absent flags and dormant expiry dates. Now is an explicit touch.
            if matches!(action, EntryExpiryAction::Now) || entry.times.expires == Some(true) {
                plan.push(id);
            }
        }
        if plan.is_empty() {
            return Ok(EntryQuickEditResult {
                changed: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        let changed = plan.len();
        let (cap, max_size) = history_limits(&db.meta);
        let now = Times::now();
        let expiry = now
            .checked_sub_signed(chrono::Duration::seconds(1))
            .ok_or("当前日期无效；未修改任何内容")?;
        let mut candidate = db.clone();
        for id in plan {
            let mut entry = candidate.entry_mut(id).ok_or("条目不存在")?;
            {
                let mut tracked = entry.track_changes();
                tracked.times.expires = Some(matches!(action, EntryExpiryAction::Now));
                if matches!(action, EntryExpiryAction::Now) {
                    tracked.times.expiry = Some(expiry);
                }
                tracked.times.last_modification = Some(now);
                touch_access(&mut tracked.times, now);
            }
            trim_entry_history(&mut entry, cap);
            let sizes = snapshot_sizes(&entry.as_ref());
            trim_entry_history_by_size(&mut entry, max_size, &sizes);
        }
        Ok(EntryQuickEditResult {
            changed,
            state: self.publish_entry_candidate(candidate)?,
        })
    }
}
