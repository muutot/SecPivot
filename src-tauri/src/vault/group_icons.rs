//! Source-bound group icon edits retain the independent built-in fallback.
use super::helpers::{resolve_group_id, touch_access};
use super::{EntryIconSelection, EntryQuickEditResult, VaultSession};
use keepass::db::{Icon, Times};
use keepass::Database;
use uuid::Uuid;

pub(super) fn resolve_group_icon_selection(
    db: &Database,
    selection: Option<&EntryIconSelection>,
) -> Result<Option<Icon>, String> {
    match selection {
        None => Ok(None),
        Some(EntryIconSelection::BuiltIn { index }) if *index <= 68 => {
            Ok(Some(Icon::BuiltIn(*index as usize)))
        }
        Some(EntryIconSelection::BuiltIn { .. }) => Err("内置图标编号无效；未修改任何内容".into()),
        Some(EntryIconSelection::Custom { uuid }) => {
            if uuid.len() > 36 {
                return Err("自定义图标无效；未修改任何内容".into());
            }
            let uuid = Uuid::parse_str(uuid).map_err(|_| "自定义图标无效")?;
            let id = db
                .iter_all_custom_icons()
                .find(|icon| icon.id().uuid() == uuid)
                .map(|icon| icon.id())
                .ok_or("自定义图标不存在；未修改任何内容")?;
            Ok(Some(Icon::Custom(id)))
        }
    }
}

impl VaultSession {
    pub(crate) fn set_group_icon_selection(
        &mut self,
        uuid: &str,
        selection: Option<&EntryIconSelection>,
        revision: u64,
        lifetime: Uuid,
    ) -> Result<EntryQuickEditResult, String> {
        self.check_entry_quick_edit_origin(revision, lifetime)?;
        if uuid.len() > 36 {
            return Err("分组来源无效；未修改任何内容".into());
        }
        let db = self.require_db()?;
        let id = resolve_group_id(db, uuid)?;
        if db.num_groups() > 100_000 || db.num_entries() > 100_000 {
            return Err("数据库对象过多；未修改任何内容".into());
        }
        let icon = resolve_group_icon_selection(db, selection)?;
        let group = db.group(id).ok_or("分组不存在")?;
        // An absent group IconID already displays the default folder (48).
        if group.icon() == icon.as_ref()
            || (group.icon().is_none() && matches!(icon.as_ref(), Some(Icon::BuiltIn(48))))
        {
            return Ok(EntryQuickEditResult {
                changed: 0,
                state: self.snapshot_without_icons()?,
            });
        }
        let mut candidate = db.clone();
        {
            let mut group = candidate.group_mut(id).ok_or("分组不存在")?;
            match icon {
                None => group.set_icon_none(),
                Some(Icon::BuiltIn(index)) => group.set_icon_builtin(index),
                Some(Icon::Custom(id)) => group
                    .set_icon_custom(id)
                    .map_err(|_| "自定义图标不存在；未修改任何内容")?,
            }
            let now = Times::now();
            group.times.last_modification = Some(now);
            touch_access(&mut group.times, now);
        }
        Ok(EntryQuickEditResult {
            changed: 1,
            state: self.publish_entry_candidate(candidate)?,
        })
    }
}
