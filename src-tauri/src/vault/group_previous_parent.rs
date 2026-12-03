//! Move a complete group to its recorded previous parent under source ownership.
use super::helpers::{group_contains, recycle_bin_id, resolve_group_id};
use super::{EntryQuickEditResult, VaultSession};
use std::collections::HashSet;
use std::time::{Duration, Instant};
use uuid::Uuid;

const MAX_OBJECTS: usize = 100_000;

impl VaultSession {
    pub(crate) fn move_group_previous_parent(
        &mut self,
        uuid: &str,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<EntryQuickEditResult, String> {
        self.check_entry_quick_edit_origin(revision, lifetime)?;
        let db = self.require_db()?;
        if db.has_pending_history()
            || db.num_groups() > MAX_OBJECTS
            || db.num_entries() > MAX_OBJECTS
        {
            return Err("分组移动来源尚未就绪或对象过多；未修改任何内容".into());
        }
        let source = resolve_group_id(db, uuid)?;
        let group = db.group(source).ok_or("分组不存在")?;
        let parent = group.parent().ok_or("不能移动根分组")?.id();
        let previous = group.previous_parent().ok_or("原父分组不存在")?.id();
        let root = db.root().id();
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut pending = vec![(root, None)];
        let mut seen = HashSet::new();
        while let Some((id, expected_parent)) = pending.pop() {
            if !seen.insert(id) || seen.len() > MAX_OBJECTS || Instant::now() >= deadline {
                return Err("分组移动层级无效或分析超限；未修改任何内容".into());
            }
            let group = db.group(id).ok_or("分组移动层级无效")?;
            if group.parent().map(|parent| parent.id()) != expected_parent {
                return Err("分组移动父子关系无效；未修改任何内容".into());
            }
            for child in group.group_ids() {
                if pending.len() >= MAX_OBJECTS {
                    return Err("分组移动处理量超限；未修改任何内容".into());
                }
                pending.push((child, Some(id)));
            }
        }
        if previous.uuid().is_nil()
            || seen.len() != db.num_groups()
            || !seen.contains(&source)
            || !seen.contains(&previous)
            || previous == parent
            || group_contains(db, source, previous)
        {
            return Err("原父分组不可用于本次移动；未修改任何内容".into());
        }
        if recycle_bin_id(db)
            .is_some_and(|bin| group_contains(db, bin, source) || group_contains(db, bin, previous))
        {
            return Err("请使用删除或恢复操作处理回收站分组".into());
        }
        if Instant::now() >= deadline {
            return Err("分组移动分析超时；未修改任何内容".into());
        }
        // Appending the complete subtree also records its old parent.
        let state = self.move_group(uuid, &previous.to_string(), None)?;
        Ok(EntryQuickEditResult { changed: 1, state })
    }
}
