//! Source-bound sibling rearrangement reuses the transactional subtree mover.
use super::helpers::{group_contains, recycle_bin_id, resolve_group_id};
use super::{EntryQuickEditResult, VaultSession};
use uuid::Uuid;

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GroupReorder {
    Top,
    Up,
    Down,
    Bottom,
}

impl VaultSession {
    pub(crate) fn reorder_group(
        &mut self,
        uuid: &str,
        movement: GroupReorder,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<EntryQuickEditResult, String> {
        self.check_entry_quick_edit_origin(revision, lifetime)?;
        let db = self.require_db()?;
        let id = resolve_group_id(db, uuid)?;
        let parent = db
            .group(id)
            .ok_or("分组不存在")?
            .parent()
            .ok_or("不能移动根分组")?
            .id();
        let bin = recycle_bin_id(db);
        if bin.is_some_and(|bin| group_contains(db, bin, id) || group_contains(db, bin, parent)) {
            return Err("请使用删除或恢复操作处理回收站分组".into());
        }
        let siblings = db
            .group(parent)
            .ok_or("父分组不存在")?
            .groups()
            .map(|group| group.id())
            .filter(|sibling| Some(*sibling) != bin)
            .collect::<Vec<_>>();
        let position = siblings
            .iter()
            .position(|sibling| *sibling == id)
            .ok_or("分组位置无效")?;
        let destination = match movement {
            GroupReorder::Top => 0,
            GroupReorder::Up => position.saturating_sub(1),
            GroupReorder::Down => (position + 1).min(siblings.len() - 1),
            GroupReorder::Bottom => siblings.len() - 1,
        };
        if destination == position {
            return Ok(EntryQuickEditResult {
                changed: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        let remaining = siblings
            .into_iter()
            .filter(|sibling| *sibling != id)
            .collect::<Vec<_>>();
        let before = remaining.get(destination).map(ToString::to_string);
        let state = self.move_group(uuid, &parent.to_string(), before.as_deref())?;
        Ok(EntryQuickEditResult { changed: 1, state })
    }
}
