//! Read-only native history properties, explicitly addressed to one session.
use super::with_vault_session;
use crate::vault::{HistoryEntryPropertyPair, VaultSession, VaultSessions};
use serde::Deserialize;
use std::sync::Mutex;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct HistoryPropertiesRead {
    uuid: String,
    index: usize,
    selection_token: String,
}

#[tauri::command]
pub(crate) fn get_history_entry_properties(
    vaults: tauri::State<'_, VaultSessions>,
    session: tauri::State<'_, Mutex<VaultSession>>,
    session_id: String,
    request: HistoryPropertiesRead,
) -> Result<HistoryEntryPropertyPair, String> {
    get_for_session(vaults.inner(), session.inner(), &session_id, request)
}

fn get_for_session(
    vaults: &VaultSessions,
    session: &Mutex<VaultSession>,
    session_id: &str,
    request: HistoryPropertiesRead,
) -> Result<HistoryEntryPropertyPair, String> {
    with_vault_session(vaults, session, Some(session_id), |target| {
        target.get_history_entry_properties(&request.uuid, request.index, &request.selection_token)
    })
}

#[cfg(test)]
#[path = "history_properties_tests.rs"]
mod tests;
