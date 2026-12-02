//! Literal own-tag changes; no renderer field/password round trip.
use super::entries::{history_limits, snapshot_sizes};
use super::helpers::{parse_entry_id, touch_access};
use super::serialize::{trim_entry_history, trim_entry_history_by_size};
use super::{VaultSession, VaultState};
use keepass::db::Times;
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EntryTagOperation {
    Add,
    Remove,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryTagOffer {
    pub token: String,
    pub revision: u64,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryTagResult {
    pub changed: usize,
    pub state: VaultState,
}

pub(crate) fn validate_tag_request(uuids: &[String], tags: &[String]) -> Result<(), String> {
    if uuids.len() > 10_000 || tags.len() > 128 {
        return Err("标签修改处理量超限；未修改任何内容".into());
    }
    for uuid in uuids {
        parse_entry_id(uuid)?;
    }
    for tag in tags {
        if tag.is_empty() || tag.encode_utf16().count() > 4096 || tag.contains('\0') {
            return Err("标签名称无效；未修改任何内容".into());
        }
    }
    Ok(())
}

impl VaultSession {
    pub(crate) fn entry_tag_offer(&self, revision: u64) -> Result<EntryTagOffer, String> {
        self.ensure_writable()?;
        self.require_db()?;
        if self.revision != revision || self.history_lifetime.is_nil() {
            return Err("数据库已改变，请重新选择条目".into());
        }
        Ok(EntryTagOffer {
            token: self.history_lifetime.to_string(),
            revision,
        })
    }

    pub(crate) fn check_entry_tag_origin(&self, revision: u64, token: Uuid) -> Result<(), String> {
        self.entry_tag_offer(revision)?;
        if token != self.history_lifetime {
            return Err("数据库已改变，请重新选择条目".into());
        }
        Ok(())
    }

    pub(crate) fn mutate_entry_tags(
        &mut self,
        uuids: &[String],
        tags: &[String],
        operation: EntryTagOperation,
        revision: u64,
        token: Uuid,
    ) -> Result<EntryTagResult, String> {
        self.check_entry_tag_origin(revision, token)?;
        validate_tag_request(uuids, tags)?;
        if matches!(operation, EntryTagOperation::Add)
            && tags
                .iter()
                .any(|tag| tag.trim() != tag || tag.contains([',', ';', '\t']))
        {
            return Err("标签无法无损保存；请先使用标签修复或输入普通名称".into());
        }
        let db = self.require_db()?;
        if db.num_groups() > 100_000 || db.num_entries() > 100_000 {
            return Err("数据库对象过多；未修改任何内容".into());
        }
        let requested: HashSet<&str> = tags.iter().map(String::as_str).collect();
        let mut seen = HashSet::new();
        let mut plan = Vec::new();
        let mut units = 0usize;
        for uuid in uuids {
            let id = parse_entry_id(uuid)?;
            if !seen.insert(id) {
                continue;
            }
            let entry = db.entry(id).ok_or("条目不存在")?;
            if entry.tags.len() > 4096 {
                return Err("条目标签过多；未修改任何内容".into());
            }
            for tag in &entry.tags {
                let length = tag.encode_utf16().count();
                units = units.saturating_add(length);
                if length > 4096 || units > 1_048_576 {
                    return Err("条目标签处理量超限；未修改任何内容".into());
                }
            }
            let mut next = entry.tags.clone();
            match operation {
                EntryTagOperation::Add => {
                    let mut own: HashSet<String> = next.iter().cloned().collect();
                    for tag in tags {
                        if own.insert(tag.clone()) {
                            next.push(tag.clone());
                        }
                    }
                }
                EntryTagOperation::Remove => next.retain(|tag| !requested.contains(tag.as_str())),
            }
            if next.len() > 4096 {
                return Err("条目标签过多；未修改任何内容".into());
            }
            if next != entry.tags {
                plan.push((id, next));
            }
        }
        if plan.is_empty() {
            return Ok(EntryTagResult {
                changed: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        let changed = plan.len();
        let (cap, max_size) = history_limits(&db.meta);
        let mut candidate = db.clone();
        let now = Times::now();
        for (id, tags) in plan {
            {
                let mut entry = candidate.entry_mut(id).ok_or("条目不存在")?;
                {
                    let mut tracked = entry.track_changes();
                    tracked.tags = tags;
                    tracked.times.last_modification = Some(now);
                    touch_access(&mut tracked.times, now);
                }
                trim_entry_history(&mut entry, cap);
                let sizes = snapshot_sizes(&entry.as_ref());
                trim_entry_history_by_size(&mut entry, max_size, &sizes);
            }
        }
        Ok(EntryTagResult {
            changed,
            state: self.publish_entry_candidate(candidate)?,
        })
    }
}
