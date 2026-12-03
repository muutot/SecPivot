//! Atomically move a captured selection to one admitted native group.
use super::helpers::{parse_entry_id, recycle_bin_id, resolve_group_id};
use super::{EntryQuickEditResult, VaultSession};
use keepass::db::Times;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use uuid::Uuid;

const MAX_OBJECTS: usize = 100_000;
const MAX_SELECTED: usize = 10_000;

impl VaultSession {
    pub(crate) fn move_entries_to_group(
        &mut self,
        uuids: &[String],
        group_uuid: &str,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<EntryQuickEditResult, String> {
        self.check_entry_quick_edit_origin(revision, lifetime)?;
        if uuids.is_empty() || uuids.len() > MAX_SELECTED {
            return Err("条目移动选择为空或处理量超限；未修改任何内容".into());
        }
        let db = self.require_db()?;
        if db.has_pending_history()
            || db.num_groups() > MAX_OBJECTS
            || db.num_entries() > MAX_OBJECTS
        {
            return Err("条目移动来源尚未就绪或对象过多；未修改任何内容".into());
        }
        let deadline = Instant::now() + Duration::from_secs(5);
        let root = db.root().id();
        // KeePass writes the nil UUID when no recycle-bin group is assigned.
        let bin = recycle_bin_id(db).filter(|id| !id.uuid().is_nil());
        if bin == Some(root) || bin.is_some_and(|id| db.group(id).is_none()) {
            return Err("回收站配置无效；未修改任何内容".into());
        }
        let mut groups = HashSet::new();
        let mut entries = HashMap::new();
        let mut in_bin = HashSet::new();
        let mut pending = vec![(root, None, false)];
        while let Some((id, parent, inherited_bin)) = pending.pop() {
            if id.uuid().is_nil()
                || !groups.insert(id)
                || groups.len() > MAX_OBJECTS
                || Instant::now() >= deadline
            {
                return Err("条目移动层级无效或分析超限；未修改任何内容".into());
            }
            let group = db.group(id).ok_or("条目移动分组不存在")?;
            if group.parent_id() != parent {
                return Err("条目移动父子关系无效；未修改任何内容".into());
            }
            let recycled = inherited_bin || bin == Some(id);
            if recycled {
                in_bin.insert(id);
            }
            for entry_id in group.entry_ids() {
                if entry_id.uuid().is_nil()
                    || entries.len() >= MAX_OBJECTS
                    || entries.insert(entry_id, id).is_some()
                    || Instant::now() >= deadline
                {
                    return Err("条目移动成员无效或分析超限；未修改任何内容".into());
                }
                if db.entry(entry_id).ok_or("条目移动成员不存在")?.parent_id() != id {
                    return Err("条目移动所属分组无效；未修改任何内容".into());
                }
            }
            for child in group.group_ids() {
                if pending.len() >= MAX_OBJECTS {
                    return Err("条目移动处理量超限；未修改任何内容".into());
                }
                pending.push((child, Some(id), recycled));
            }
        }
        if groups.len() != db.num_groups() || entries.len() != db.num_entries() {
            return Err("条目移动包含不可达对象；未修改任何内容".into());
        }
        if group_uuid.is_empty() || group_uuid.len() > 36 {
            return Err("条目移动目标无效；未修改任何内容".into());
        }
        let target = resolve_group_id(db, group_uuid)?;
        if !groups.contains(&target) || in_bin.contains(&target) {
            return Err("请使用删除或恢复操作处理回收站条目".into());
        }
        let mut selected = HashSet::new();
        let mut plan = Vec::new();
        // Preserve the caller's captured row order, skipping same-parent members.
        for uuid in uuids {
            if uuid.is_empty() || uuid.len() > 36 || Instant::now() >= deadline {
                return Err("条目移动来源无效或分析超时；未修改任何内容".into());
            }
            let id = parse_entry_id(uuid)?;
            if !selected.insert(id) {
                continue;
            }
            let parent = *entries.get(&id).ok_or("条目移动来源不存在")?;
            if in_bin.contains(&parent) {
                return Err("请使用删除或恢复操作处理回收站条目".into());
            }
            if parent != target {
                plan.push(id);
            }
        }
        if Instant::now() >= deadline {
            return Err("条目移动分析超时；未修改任何内容".into());
        }
        if plan.is_empty() {
            return Ok(EntryQuickEditResult {
                changed: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        let changed = plan.len();
        let mut candidate = db.clone();
        let now = Times::now();
        for id in plan {
            if Instant::now() >= deadline {
                return Err("条目移动候选处理超时；未修改任何内容".into());
            }
            let mut entry = candidate.entry_mut(id).ok_or("条目移动来源不存在")?;
            // EntryMut records the old parent without creating content history.
            entry.move_to(target).map_err(|_| "条目移动目标不存在")?;
            entry.times.location_changed = Some(now);
        }
        if Instant::now() >= deadline {
            return Err("条目移动候选处理超时；未修改任何内容".into());
        }
        Ok(EntryQuickEditResult {
            changed,
            state: self.publish_entry_candidate(candidate)?,
        })
    }
}
