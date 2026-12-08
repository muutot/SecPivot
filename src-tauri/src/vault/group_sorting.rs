//! Sort ordinary sibling names without touching object content or timestamps.
use super::helpers::{recycle_bin_id, resolve_group_id};
use super::{EntryQuickEditResult, VaultSession};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use uuid::Uuid;

const MAX_OBJECTS: usize = 100_000;
const MAX_NAME_BYTES: usize = 4096;
const MAX_KEY_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GroupSort {
    Children,
    Recursive,
}

pub(super) struct SortName {
    #[cfg(target_os = "windows")]
    wide: Vec<u16>,
    #[cfg(not(target_os = "windows"))]
    folded: String,
}

impl SortName {
    pub(super) fn new(name: &str) -> Self {
        Self {
            #[cfg(target_os = "windows")]
            wide: name.encode_utf16().chain(std::iter::once(0)).collect(),
            #[cfg(not(target_os = "windows"))]
            folded: name.to_lowercase(),
        }
    }

    pub(super) fn compare(&self, other: &Self) -> Ordering {
        #[cfg(target_os = "windows")]
        {
            // Owned, NUL-terminated UTF-16 keys are validated before sorting.
            // This is the same Windows comparator used by KeePass.
            unsafe {
                windows_sys::Win32::UI::Shell::StrCmpLogicalW(
                    self.wide.as_ptr(),
                    other.wide.as_ptr(),
                )
                .cmp(&0)
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            compare_natural_fallback(&self.folded, &other.folded)
        }
    }
}

/// Deterministic portable numeric runs; no floating-point rounding or overflow.
/// Unicode text uses lowercase scalar order, not the full .NET culture table.
#[cfg(not(target_os = "windows"))]
fn compare_natural_fallback(mut left: &str, mut right: &str) -> Ordering {
    while !left.is_empty() && !right.is_empty() {
        let numeric = left.as_bytes()[0].is_ascii_digit();
        if numeric != right.as_bytes()[0].is_ascii_digit() {
            return left.cmp(right);
        }
        let length = |text: &str| {
            text.bytes()
                .take_while(|byte| byte.is_ascii_digit() == numeric)
                .count()
        };
        let (left_run, left_rest) = left.split_at(length(left));
        let (right_run, right_rest) = right.split_at(length(right));
        let order = if numeric {
            let a = left_run.trim_start_matches('0');
            let b = right_run.trim_start_matches('0');
            a.len().cmp(&b.len()).then_with(|| a.cmp(b))
        } else {
            left_run.cmp(right_run)
        };
        if order != Ordering::Equal {
            return order;
        }
        left = left_rest;
        right = right_rest;
    }
    left.len().cmp(&right.len())
}

impl VaultSession {
    pub(crate) fn sort_groups(
        &mut self,
        uuid: &str,
        scope: GroupSort,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<EntryQuickEditResult, String> {
        self.check_entry_quick_edit_origin(revision, lifetime)?;
        let db = self.require_db()?;
        if db.has_pending_history()
            || db.num_groups() > MAX_OBJECTS
            || db.num_entries() > MAX_OBJECTS
        {
            return Err("分组排序来源尚未就绪或对象过多；未修改任何内容".into());
        }
        let source = resolve_group_id(db, uuid)?;
        let bin = recycle_bin_id(db);
        let root = db.root().id();
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut reachable = HashSet::new();
        let mut pending = vec![(root, false)];
        while let Some((id, inherited_bin)) = pending.pop() {
            if !reachable.insert(id) || reachable.len() > MAX_OBJECTS || Instant::now() >= deadline
            {
                return Err("分组排序层级无效或分析超限；未修改任何内容".into());
            }
            let group = db.group(id).ok_or("分组来源不存在")?;
            if id == root && group.parent().is_some() {
                return Err("根分组层级无效；未修改任何内容".into());
            }
            let in_bin = inherited_bin || Some(id) == bin;
            if id == source && in_bin {
                return Err("不能排序回收站内的分组".into());
            }
            pending.extend(group.group_ids().map(|child| (child, in_bin)));
        }
        if !reachable.contains(&source) {
            return Err("分组不属于当前数据库；未修改任何内容".into());
        }
        let mut pending = vec![source];
        let mut visited = HashSet::new();
        let mut names = HashMap::new();
        let mut key_bytes = 0usize;
        let mut plan = Vec::new();
        while let Some(id) = pending.pop() {
            if !visited.insert(id) || visited.len() > MAX_OBJECTS || Instant::now() >= deadline {
                return Err("分组排序处理量超限；未修改任何内容".into());
            }
            let group = db.group(id).ok_or("分组来源不存在")?;
            let current = group.group_ids().collect::<Vec<_>>();
            let mut ordinary = current
                .iter()
                .copied()
                .filter(|child| Some(*child) != bin)
                .collect::<Vec<_>>();
            if scope == GroupSort::Recursive {
                pending.extend(ordinary.iter().copied());
            }
            if ordinary.len() < 2 {
                continue;
            }
            for child in &ordinary {
                let child_group = db.group(*child).ok_or("子分组不存在")?;
                if child_group.name.len() > MAX_NAME_BYTES || child_group.name.contains('\0') {
                    return Err("分组名称无法安全排序；未修改任何内容".into());
                }
                key_bytes = key_bytes
                    .checked_add(child_group.name.len())
                    .ok_or("排序名称处理量超限")?;
                if key_bytes > MAX_KEY_BYTES {
                    return Err("排序名称处理量超限；未修改任何内容".into());
                }
                names.insert(*child, SortName::new(&child_group.name));
            }
            // Stable ties preserve the source order for equivalent names.
            ordinary.sort_by(|a, b| names[a].compare(&names[b]));
            if Instant::now() >= deadline {
                return Err("分组排序分析超时；未修改任何内容".into());
            }
            let mut ordinary = ordinary.into_iter();
            let order = current
                .iter()
                .map(|child| {
                    if Some(*child) == bin {
                        *child
                    } else {
                        ordinary.next().expect("exact siblings")
                    }
                })
                .collect::<Vec<_>>();
            if order != current {
                plan.push((id, order));
            }
        }
        if plan.is_empty() {
            return Ok(EntryQuickEditResult {
                changed: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        let changed = plan.len();
        let mut candidate = db.clone();
        for (parent, order) in plan {
            candidate
                .reorder_groups(parent, &order)
                .map_err(str::to_owned)?;
        }
        if Instant::now() >= deadline {
            return Err("分组排序候选准备超时；未修改任何内容".into());
        }
        Ok(EntryQuickEditResult {
            changed,
            state: self.publish_entry_candidate(candidate)?,
        })
    }
}
