//! Explicit, revision-bound read of complete native entry properties.
use super::helpers::parse_entry_id;
use super::{
    HistoryAutoType, HistoryAutoTypeAssociation, HistoryEntryProperties, HistoryEntryPropertyPair,
    VaultSession,
};
use keepass::db::{DataTransferObfuscation, EntryRef};

fn properties(entry: &EntryRef<'_>) -> HistoryEntryProperties {
    HistoryEntryProperties {
        auto_type: entry.autotype.as_ref().map(|value| HistoryAutoType {
            enabled: value.enabled,
            default_sequence: value.default_sequence.clone(),
            data_transfer_obfuscation: match value.data_transfer_obfuscation {
                DataTransferObfuscation::None => 0,
                DataTransferObfuscation::UseClipboard => 1,
            },
            associations: value
                .associations
                .iter()
                .map(|row| HistoryAutoTypeAssociation {
                    window: row.window.clone(),
                    sequence: row.sequence.clone(),
                })
                .collect(),
        }),
        override_url: entry.override_url.clone(),
    }
}

impl VaultSession {
    pub fn get_history_entry_properties(
        &self,
        uuid: &str,
        index: usize,
        selection_token: &str,
    ) -> Result<HistoryEntryPropertyPair, String> {
        let id = parse_entry_id(uuid)?;
        self.validate_history_selection(id, index, selection_token)?;
        let entry = self.require_db()?.entry(id).ok_or("条目不存在")?;
        let historical = entry.historical(index).ok_or("历史版本不存在")?;
        Ok(HistoryEntryPropertyPair {
            version: properties(&historical),
            current: properties(&entry),
        })
    }
}

#[cfg(test)]
#[path = "history_properties_tests.rs"]
mod tests;
