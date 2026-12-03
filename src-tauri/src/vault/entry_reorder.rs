//! Rearrange one captured selection in its native parent's saved entry order.
use super::helpers::{parse_entry_id, recycle_bin_id};
use super::{EntryQuickEditResult, VaultSession};
use keepass::db::Times;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use uuid::Uuid;

const MAX_OBJECTS: usize = 100_000;
const MAX_SELECTED: usize = 10_000;

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EntryReorder {
    Top,
    Up,
    Down,
    Bottom,
}

impl VaultSession {
    pub(crate) fn reorder_entries(
        &mut self,
        uuids: &[String],
        movement: EntryReorder,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<EntryQuickEditResult, String> {
        self.check_entry_quick_edit_origin(revision, lifetime)?;
        if uuids.is_empty() || uuids.len() > MAX_SELECTED {
            return Err("条目排序选择为空或处理量超限；未修改任何内容".into());
        }
        let db = self.require_db()?;
        if db.has_pending_history()
            || db.num_groups() > MAX_OBJECTS
            || db.num_entries() > MAX_OBJECTS
        {
            return Err("条目排序来源尚未就绪或对象过多；未修改任何内容".into());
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
                return Err("条目排序层级无效或分析超限；未修改任何内容".into());
            }
            let group = db.group(id).ok_or("条目排序分组不存在")?;
            if group.parent_id() != parent {
                return Err("条目排序父子关系无效；未修改任何内容".into());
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
                    return Err("条目排序成员无效或分析超限；未修改任何内容".into());
                }
                if db.entry(entry_id).ok_or("条目排序成员不存在")?.parent_id() != id {
                    return Err("条目排序所属分组无效；未修改任何内容".into());
                }
            }
            for child in group.group_ids() {
                if pending.len() >= MAX_OBJECTS {
                    return Err("条目排序处理量超限；未修改任何内容".into());
                }
                pending.push((child, Some(id), recycled));
            }
        }
        if groups.len() != db.num_groups() || entries.len() != db.num_entries() {
            return Err("条目排序包含不可达对象；未修改任何内容".into());
        }
        let mut selected = HashSet::new();
        let mut parent = None;
        for uuid in uuids {
            if uuid.is_empty() || uuid.len() > 36 || Instant::now() >= deadline {
                return Err("条目排序来源无效或分析超时；未修改任何内容".into());
            }
            let id = parse_entry_id(uuid)?;
            if !selected.insert(id) {
                continue;
            }
            let source_parent = *entries.get(&id).ok_or("条目排序来源不存在")?;
            if in_bin.contains(&source_parent) {
                return Err("请使用删除或恢复操作处理回收站条目".into());
            }
            if parent.is_some_and(|value| value != source_parent) {
                return Err("只能调整同一分组内条目的顺序；未修改任何内容".into());
            }
            parent = Some(source_parent);
        }
        let parent = parent.ok_or("条目排序选择为空")?;
        let before = db
            .group(parent)
            .ok_or("条目排序分组不存在")?
            .entry_ids()
            .collect::<Vec<_>>();
        let positions = before
            .iter()
            .enumerate()
            .filter_map(|(position, id)| selected.contains(id).then_some(position))
            .collect::<Vec<_>>();
        if positions.len() != selected.len() || positions.is_empty() {
            return Err("条目排序成员无效；未修改任何内容".into());
        }
        let mut order = before.clone();
        match movement {
            EntryReorder::Up if positions[0] > 0 => {
                for position in &positions {
                    order.swap(*position, *position - 1);
                }
            }
            EntryReorder::Down if positions[positions.len() - 1] + 1 < order.len() => {
                for position in positions.iter().rev() {
                    order.swap(*position, *position + 1);
                }
            }
            EntryReorder::Top | EntryReorder::Bottom => {
                let top = matches!(movement, EntryReorder::Top);
                order = before
                    .iter()
                    .filter(|id| selected.contains(*id) == top)
                    .chain(before.iter().filter(|id| selected.contains(*id) != top))
                    .copied()
                    .collect();
            }
            EntryReorder::Up | EntryReorder::Down => {}
        }
        if Instant::now() >= deadline {
            return Err("条目排序分析超时；未修改任何内容".into());
        }
        if order == before {
            return Ok(EntryQuickEditResult {
                changed: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        let mut candidate = db.clone();
        candidate
            .group_mut(parent)
            .ok_or("条目排序分组不存在")?
            .reorder_entries(&order)
            .map_err(|_| "条目排序成员无效；未修改任何内容")?;
        let now = Times::now();
        for id in selected.iter().copied() {
            candidate
                .entry_mut(id)
                .ok_or("条目排序来源不存在")?
                .times
                .location_changed = Some(now);
        }
        Ok(EntryQuickEditResult {
            changed: selected.len(),
            state: self.publish_entry_candidate(candidate)?,
        })
    }
}
