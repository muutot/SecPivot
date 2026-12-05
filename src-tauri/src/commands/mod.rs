//! Tauri IPC command handlers, grouped by domain. Thin wrappers around the
//! backend services. Authentication accepts sensitive inputs; command results
//! never return master passwords or keys.

use crate::vault::{VaultSession, VaultSessions};
use std::sync::Mutex;

#[cfg(desktop)]
mod autotype_window;
#[cfg(desktop)]
pub(crate) use self::autotype_window::*;

#[cfg(desktop)]
mod char_picker;
#[cfg(desktop)]
pub(crate) use self::char_picker::*;

pub(crate) mod accessibility;
pub(crate) mod advanced_search;
#[cfg(desktop)]
mod autotype_otp;
#[cfg(desktop)]
pub(crate) mod bridge;
pub(crate) mod clipboard;
pub(crate) mod config;
#[cfg(desktop)]
pub(crate) mod credential;
mod credentials;
pub(crate) mod custom_icon_files;
pub(crate) mod custom_icon_previews;
pub(crate) mod custom_icons;
pub(crate) mod entries;
pub(crate) mod entry_list;
pub(crate) mod entry_move_group;
pub(crate) mod entry_previous_parent;
pub(crate) mod entry_quick_edit;
pub(crate) mod entry_reorder;
pub(crate) mod entry_save;
pub(crate) mod entry_tags;
#[cfg(desktop)]
pub(crate) mod export_kdbx;
pub(crate) mod favicon;
pub(crate) mod groups;
pub(crate) mod history_properties;
pub(crate) mod import;
pub(crate) mod import_group_paths;
pub(crate) mod import_bitwarden;
pub(crate) mod import_onepassword;
pub(crate) mod import_progress;
pub(crate) mod import_xml;
pub(crate) mod maintenance;
#[cfg(desktop)]
pub(crate) mod qrcode;
pub(crate) mod quick_find;
pub(crate) mod remote;
pub(crate) mod system_fonts;
#[cfg(desktop)]
pub(crate) mod tcato;
#[cfg(test)]
mod tests;
#[cfg(desktop)]
pub(crate) mod url_open;
pub(crate) mod vault;
pub(crate) mod vault_close;
pub(crate) mod vault_open;
pub(crate) mod website_rules;
#[cfg(desktop)]
pub(crate) mod window;
#[cfg(desktop)]
pub(crate) mod window_copy;

pub(crate) use self::accessibility::*;
pub(crate) use self::advanced_search::*;
#[cfg(desktop)]
pub(crate) use self::autotype_otp::*;
#[cfg(desktop)]
pub(crate) use self::bridge::*;
pub(crate) use self::clipboard::*;
pub(crate) use self::config::*;
#[cfg(desktop)]
pub(crate) use self::credential::*;
pub(crate) use self::custom_icon_files::*;
pub(crate) use self::custom_icon_previews::*;
pub(crate) use self::custom_icons::*;
pub(crate) use self::entries::*;
pub(crate) use self::entry_list::*;
pub(crate) use self::entry_move_group::*;
pub(crate) use self::entry_previous_parent::*;
pub(crate) use self::entry_quick_edit::*;
pub(crate) use self::entry_reorder::*;
pub(crate) use self::entry_save::*;
pub(crate) use self::entry_tags::*;
#[cfg(desktop)]
pub(crate) use self::export_kdbx::*;
pub(crate) use self::favicon::*;
pub(crate) use self::groups::*;
pub(crate) use self::history_properties::*;
pub(crate) use self::import::*;
pub(crate) use self::import_group_paths::*;
pub(crate) use self::import_bitwarden::*;
pub(crate) use self::import_onepassword::*;
pub(crate) use self::import_xml::*;
pub(crate) use self::maintenance::*;
#[cfg(desktop)]
pub(crate) use self::qrcode::*;
pub(crate) use self::quick_find::*;
pub(crate) use self::remote::*;
pub(crate) use self::system_fonts::*;
#[cfg(desktop)]
pub(crate) use self::tcato::*;
#[cfg(desktop)]
pub(crate) use self::url_open::*;
pub(crate) use self::vault::*;
pub(crate) use self::website_rules::*;
#[cfg(desktop)]
pub(crate) use self::window::*;
#[cfg(desktop)]
pub(crate) use self::window_copy::*;

/// Resolve one renderer-originated command against the session id captured by
/// the frontend. Omitting the id remains a compatibility fallback to the
/// backend-active session for non-renderer callers.
pub(crate) fn with_vault_session<T>(
    vaults: &VaultSessions,
    session: &Mutex<VaultSession>,
    session_id: Option<&str>,
    operation: impl FnOnce(&mut VaultSession) -> Result<T, String>,
) -> Result<T, String> {
    let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
    vaults.with_session_mut(&mut active, session_id, operation)
}

/// Variant that also returns the stable resolved id. Used when a command
/// creates a deferred capability (for example an extracted attachment) that
/// must stay bound to its originating session.
pub(crate) fn with_resolved_vault_session<T>(
    vaults: &VaultSessions,
    session: &Mutex<VaultSession>,
    session_id: Option<&str>,
    operation: impl FnOnce(&mut VaultSession) -> Result<T, String>,
) -> Result<(String, T), String> {
    let mut active = session.lock().map_err(|_| "数据库锁已损坏".to_owned())?;
    vaults.with_resolved_session_mut(&mut active, session_id, operation)
}
