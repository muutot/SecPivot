//! Move selected entries to their own recorded parents on one complete candidate.
use super::helpers::{parse_entry_id, recycle_bin_id};
use super::{EntryQuickEditResult, VaultSession};
use keepass::db::Times;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use uuid::Uuid;

const MAX_OBJECTS: usize = 100_000;
const MAX_SELECTED: usize = 10_000;

impl VaultSession {
    pub(crate) fn move_entries_previous_parent(
        &mut self,
        uuids: &[String],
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
        let bin = recycle_bin_id(db);
        if bin == Some(root) {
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
            if group.parent().map(|value| value.id()) != parent {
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
                let entry = db.entry(entry_id).ok_or("条目移动成员不存在")?;
                // Raw identity remains safe even if the recorded parent is missing.
                if entry.parent_id() != id {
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
        let mut selected = HashSet::new();
        let mut plan = Vec::new();
        for uuid in uuids {
            if uuid.is_empty() || uuid.len() > 36 || Instant::now() >= deadline {
                return Err("条目移动来源无效或分析超时；未修改任何内容".into());
            }
            let id = parse_entry_id(uuid)?;
            if !selected.insert(id) {
                continue;
            }
            let parent = *entries.get(&id).ok_or("条目移动来源不存在")?;
            let entry = db.entry(id).ok_or("条目移动来源不存在")?;
            let previous = entry.previous_parent().ok_or("条目原父分组不存在")?.id();
            if previous.uuid().is_nil() || previous == parent || !groups.contains(&previous) {
                return Err("条目原父分组不可用；未修改任何内容".into());
            }
            if in_bin.contains(&parent) || in_bin.contains(&previous) {
                return Err("请使用删除或恢复操作处理回收站条目".into());
            }
            plan.push((id, previous));
        }
        if Instant::now() >= deadline {
            return Err("条目移动分析超时；未修改任何内容".into());
        }
        let changed = plan.len();
        let mut candidate = db.clone();
        let now = Times::now();
        for (id, previous) in plan {
            let mut entry = candidate.entry_mut(id).ok_or("条目移动来源不存在")?;
            entry.move_to(previous).map_err(|_| "条目移动目标不存在")?;
            entry.times.location_changed = Some(now);
        }
        Ok(EntryQuickEditResult {
            changed,
            state: self.publish_entry_candidate(candidate)?,
        })
    }
}
