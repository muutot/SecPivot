//! Duplicate one ordinary subtree on a private candidate and publish once.
use super::entries::apply_duplication_options;
use super::helpers::{recycle_bin_id, resolve_group_id};
use super::{GroupDuplicationResult, VaultSession};
use crate::config::EntryDuplicationSettings;
use std::collections::HashSet;
use uuid::Uuid;

const MAX_OBJECTS: usize = 100_000;

impl VaultSession {
    pub(crate) fn duplicate_group(
        &mut self,
        uuid: &str,
        options: &EntryDuplicationSettings,
        copy_suffix: &str,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<GroupDuplicationResult, String> {
        self.check_entry_quick_edit_origin(revision, lifetime)?;
        let db = self.require_db()?;
        if db.has_pending_history()
            || db.num_groups() > MAX_OBJECTS
            || db.num_entries() > MAX_OBJECTS
        {
            return Err("分组复制来源尚未就绪或对象过多；未修改任何内容".into());
        }
        let id = resolve_group_id(db, uuid)?;
        let root = db.root().id();
        if id == root {
            return Err("不能复制根分组".into());
        }
        let bin = recycle_bin_id(db);
        // Walk actual child links using raw IDs: malformed references must
        // return an error before any handle can dereference a missing parent.
        let mut pending = vec![(root, false)];
        let mut reachable = HashSet::new();
        while let Some((current, inherited_bin)) = pending.pop() {
            if !reachable.insert(current) || reachable.len() > MAX_OBJECTS {
                return Err("分组层级无效；未修改任何内容".into());
            }
            let group = db.group(current).ok_or("分组来源不存在")?;
            if current == root && group.parent().is_some() {
                return Err("根分组层级无效；未修改任何内容".into());
            }
            let in_bin = inherited_bin || Some(current) == bin;
            if current == id && in_bin {
                return Err("请使用恢复操作处理回收站分组".into());
            }
            pending.extend(group.group_ids().map(|child| (child, in_bin)));
        }
        if !reachable.contains(&id) {
            return Err("分组不属于当前数据库；未修改任何内容".into());
        }
        let mut pending = vec![id];
        let mut groups = HashSet::new();
        let mut entries = HashSet::new();
        while let Some(current) = pending.pop() {
            if !groups.insert(current) || current == root {
                return Err("分组层级无效；未修改任何内容".into());
            }
            if Some(current) == bin {
                return Err("不能复制包含回收站的分组".into());
            }
            if db
                .num_groups()
                .checked_add(groups.len())
                .is_none_or(|n| n > MAX_OBJECTS)
            {
                return Err("复制后的分组数量超限；未修改任何内容".into());
            }
            let group = db.group(current).ok_or("分组来源不存在")?;
            for entry in group.entry_ids() {
                if db.entry(entry).is_none() || !entries.insert(entry) {
                    return Err("条目归属无效；未修改任何内容".into());
                }
            }
            if db
                .num_entries()
                .checked_add(entries.len())
                .is_none_or(|n| n > MAX_OBJECTS)
            {
                return Err("复制后的条目数量超限；未修改任何内容".into());
            }
            pending.extend(group.group_ids());
        }
        let mut candidate = db.clone();
        let protection = candidate.meta.memory_protection.clone().unwrap_or_default();
        let copy = candidate
            .duplicate_group(id, options.copy_history)
            .map_err(str::to_owned)?;
        for (source, destination) in &copy.entries {
            let mut entry = candidate.entry_mut(*destination).ok_or("复制条目不存在")?;
            apply_duplication_options(&mut entry, *source, options, copy_suffix, &protection);
        }
        Ok(GroupDuplicationResult {
            uuid: copy.group.to_string(),
            entry_count: copy.entries.len(),
            state: self.publish_entry_candidate(candidate)?,
        })
    }
}
