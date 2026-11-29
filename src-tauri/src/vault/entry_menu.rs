//! Bounded, metadata-only projection for the workspace entry menu.
//! Secrets are resolved only after a native action checks its owning lifetime.

use super::{helpers::entry_autotype_enabled, VaultSession, FIELD_TITLE, FIELD_USERNAME};
use keepass::db::{EntryId, GroupRef};

pub(crate) const MAX_MENU_NODES: usize = 4096;
const MAX_MENU_DEPTH: usize = 64;

pub(crate) struct EntryMenuEntry {
    pub uuid: String,
    pub label: String,
    pub auto_type_enabled: bool,
}

pub(crate) struct EntryMenuGroup {
    pub label: String,
    pub groups: Vec<EntryMenuGroup>,
    pub entries: Vec<EntryMenuEntry>,
}

pub(crate) struct EntryMenuDatabase {
    pub session_id: String,
    pub origin: (uuid::Uuid, u64),
    pub label: String,
    pub root: EntryMenuGroup,
}

/// Sanitized menu labels retain literal ampersands (the native adapter escapes
/// its mnemonic syntax). Controls and excessive lengths cannot reshape menus.
pub(crate) fn menu_label(value: &str) -> String {
    value
        .chars()
        .take(200)
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect()
}

fn project_group(
    group: GroupRef<'_>,
    remaining: &mut usize,
    depth: usize,
) -> Result<EntryMenuGroup, String> {
    if depth > MAX_MENU_DEPTH || *remaining == 0 {
        return Err("ENTRY_MENU_TOO_LARGE".into());
    }
    *remaining -= 1;
    let groups = group
        .groups()
        .map(|child| project_group(child, remaining, depth + 1))
        .collect::<Result<Vec<_>, _>>()?;
    let mut entries = Vec::new();
    for entry in group.entries() {
        if *remaining == 0 {
            return Err("ENTRY_MENU_TOO_LARGE".into());
        }
        *remaining -= 1;
        let title = entry.get(FIELD_TITLE).unwrap_or_default();
        let username = entry.get(FIELD_USERNAME).unwrap_or_default();
        let label = match (title.is_empty(), username.is_empty()) {
            (false, false) => format!("{}: {}", menu_label(title), menu_label(username)),
            (false, true) => menu_label(title),
            (true, false) => menu_label(username),
            (true, true) => String::new(),
        };
        entries.push(EntryMenuEntry {
            uuid: entry.id().to_string(),
            label: menu_label(&label),
            auto_type_enabled: entry_autotype_enabled(&entry),
        });
    }
    Ok(EntryMenuGroup {
        label: menu_label(&group.name),
        groups,
        entries,
    })
}

impl VaultSession {
    pub(crate) fn entry_menu_database(
        &self,
        session_id: &str,
        remaining: &mut usize,
    ) -> Result<EntryMenuDatabase, String> {
        let db = self.require_db()?;
        let (_, file_name, _) = self
            .tab_summary()
            .ok_or_else(|| "没有打开的数据库".to_owned())?;
        Ok(EntryMenuDatabase {
            session_id: session_id.to_owned(),
            origin: (self.history_lifetime, self.revision),
            label: menu_label(&file_name),
            root: project_group(db.root(), remaining, 1)?,
        })
    }

    pub(crate) fn entry_menu_origin_matches(&self, origin: (uuid::Uuid, u64)) -> bool {
        self.is_open() && (self.history_lifetime, self.revision) == origin
    }

    pub(crate) fn entry_menu_entry_exists(&self, uuid: &str) -> bool {
        uuid::Uuid::parse_str(uuid)
            .ok()
            .map(EntryId::from_uuid)
            .is_some_and(|id| self.db.as_ref().is_some_and(|db| db.entry(id).is_some()))
    }
}
