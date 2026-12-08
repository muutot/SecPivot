//! Vault session: keep the decrypted `keepass::Database` in memory and expose
//! the IPC-facing commands as testable methods. Serialized shapes mirror
//! `src/lib/types/vault.ts`.

#[cfg(test)]
mod attachment_edit_history_tests;
pub(crate) mod autotype_matching;
#[cfg(desktop)]
mod autotype_otp;
mod autotype_sequences;
#[cfg(test)]
mod autotype_snapshot_tests;
#[cfg(test)]
mod autotype_transform_tests;
mod autotype_values;
pub use autotype_sequences::AutoTypeSequenceSuggestions;
#[cfg(all(test, desktop))]
mod autotype_values_tests;
#[cfg(test)]
mod batch_history_tests;
mod bitwarden_uri;
mod breach;
pub(crate) mod close;
#[cfg(test)]
mod custom_field_history_tests;
pub(crate) mod custom_icons;
pub mod dto;
mod ecma_regex;
mod entries;
pub(crate) mod import_group_paths;
pub use import_group_paths::GroupPathImportInput;
mod entry_move_group;
mod entry_previous_parent;
mod entry_reorder;
#[cfg(test)]
mod lastpass_note_tests;
pub use entry_reorder::EntryReorder;
mod group_expansion;
mod group_icons;
pub use group_expansion::GroupExpansionResult;
mod group_previous_parent;
mod group_reorder;
pub use group_reorder::GroupReorder;
mod group_duplication;
mod group_sorting;
pub use group_sorting::GroupSort;
pub(crate) mod group_properties;
pub use custom_icons::{CustomIconCatalog, CustomIconCatalogRow, CustomIconImportResult};
pub use group_properties::{GroupPropertiesOffer, GroupPropertiesPatch};
mod entry_quick_edit;
pub use entry_quick_edit::{
    EntryExpiryAction, EntryIconSelection, EntryQuickEditOffer, EntryQuickEditResult,
};
pub(crate) mod entry_tags;
pub use entry_tags::{EntryTagOffer, EntryTagOperation, EntryTagResult};
mod otp_code;
mod otp_fields;
#[cfg(all(test, desktop))]
mod otp_integration_tests;
#[cfg(test)]
mod password_hiding_tests;
pub(crate) use autotype_matching::{AutoTypeAction, AutoTypeMode};
#[cfg(test)]
mod autotype_dispatch_tests;
#[cfg(test)]
mod autotype_matching_tests;
#[cfg(all(test, desktop))]
mod autotype_origin_tests;
pub(crate) mod entry_menu;
#[cfg(test)]
mod entry_menu_tests;
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryDuplicationResult {
    pub uuids: Vec<String>,
    pub state: VaultState,
}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupDuplicationResult {
    pub uuid: String,
    pub entry_count: usize,
    pub state: VaultState,
}
mod database_journal;
#[cfg(test)]
mod database_journal_tests;
#[cfg(test)]
mod entry_autotype_retention_tests;
#[cfg(test)]
mod entry_duplication_tests;
mod entry_save;
#[cfg(test)]
mod entry_save_tests;
pub mod exchange;
#[cfg(test)]
mod exchange_plain_xml_tests;
pub(crate) mod file_io;
pub(crate) mod file_reload;
#[cfg(test)]
mod full_editor_history_tests;
#[cfg(test)]
mod group_move_tests;
#[cfg(test)]
mod group_search_tests;
pub(crate) mod helpers;
mod history_event_find;
mod history_properties;
pub(crate) use database_journal::DatabaseChangeLog;
#[cfg(test)]
pub(crate) use database_journal::{equal_without_journal, meta_equal_without_journal};
pub(crate) use history_event_find::HistoryEventFindResult;
#[cfg(test)]
mod history_event_find_tests;
#[cfg(test)]
mod history_selection_tests;
#[cfg(desktop)]
mod hosts;
mod import;
mod rpc_owned_fields;
#[cfg(test)]
pub(crate) use bitwarden_uri::domain_worker_test_guard;
pub use bitwarden_uri::BitwardenUriSettings;
mod kdf;
mod kdf_upgrade;
mod linked_fields;
pub use linked_fields::{LinkedField, LinkedFieldSet, LinkedFieldTarget};
pub(crate) mod local_backup;
pub(crate) use self::kdf_upgrade::stage_weak_kdf;
pub use self::kdf_upgrade::KdfUpgradeOffer;
#[cfg(test)]
mod kdf_storage_tests;
pub(crate) use self::kdf::benchmark_kdf;
pub use self::kdf::{KdfBenchmarkResult, KdfParameters};
mod maintenance;
mod master_key_expiry;
pub use maintenance::{
    DatabaseMaintenanceKind, DatabaseMaintenanceOffer, DatabaseMaintenanceResult,
};
#[cfg(test)]
mod master_key_force_once_tests;
pub(crate) use self::master_key_expiry::validate_expiry_rule;
pub use self::master_key_expiry::MasterKeyExpiryOffer;
mod expiry_find;
#[cfg(test)]
mod expiry_find_tests;
pub(crate) use expiry_find::{ExpiryFindRange, ExpiryFindWindow};
mod password_find_rows;
mod password_find_values;
mod password_quality;
mod password_quality_find;
#[cfg(test)]
mod password_report_batch_tests;
pub(crate) use password_quality_find::PasswordQualityFindResult;
mod duplicate_password_find;
pub(crate) use duplicate_password_find::DuplicatePasswordFindResult;
mod similar_password_find;
pub(crate) use similar_password_find::{SimilarPasswordFindMode, SimilarPasswordFindResult};
mod advanced_search;
#[cfg(test)]
mod advanced_search_tests;
mod entry_list;
#[cfg(test)]
mod entry_list_tests;
#[cfg(test)]
mod master_key_time_tests;
mod merge;
#[cfg(test)]
mod metadata_history_tests;
pub(crate) mod open_file;
#[cfg(test)]
mod options_integration_tests;
mod persist;
mod quick_find;
pub(crate) use advanced_search::{
    validate_native_advanced_search, AdvancedSearchRequest, NativeAdvancedSearchResult,
};
pub(crate) use entry_list::{EntryListDerefOptions, EntryListValuesResult};
pub(crate) use quick_find::{QuickFindOptions, QuickFindResult};
mod encrypted_export;
#[cfg(test)]
mod encrypted_export_tests;
pub(crate) mod export_destination;
#[cfg(test)]
mod save_as_snapshot_tests;
#[cfg(test)]
mod save_status_snapshot_tests;
mod scoped_export;
mod security;
pub use scoped_export::XmlExportScope;
#[cfg(test)]
mod scoped_export_tests;
mod serialize;
mod session;
mod session_end;
mod sessions;
#[cfg(test)]
mod system_lock_origin_tests;
mod temp_attachments;
#[cfg(test)]
mod tests;
mod website_rules;

use keepass::Database;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

pub(crate) use self::session_end::SessionEndSignal;
use crate::remote::RemoteStorage;

pub(crate) use self::helpers::{entry_has_otp, recycle_bin_id};
// Desktop-only consumers: URL matching feeds the browser bridges, and the
// cross-platform modules that need `parse_entry_id` import it from
// `helpers` directly — so these re-exports are unused on mobile targets.
#[cfg(desktop)]
pub(crate) use self::helpers::{entry_match_urls, kprpc_matches_url, parse_entry_id};
#[cfg(desktop)]
pub(crate) use self::hosts::{persist_rpc_write, RpcWriteJob};
pub(crate) use self::persist::{
    persist_change, persist_remote_merge_captured, persist_remote_refresh_captured, persist_save,
    persist_save_with_db, prepare_local_create, prepare_local_open_captured, prepare_remote_create,
    prepare_remote_open_captured, read_keyfile, read_remote_file, write_attachment_file,
    write_csv_file, RemoteMergeError,
};
#[cfg(test)]
pub(crate) use self::persist::{persist_remote_merge, persist_remote_refresh, prepare_local_open};

/// Virtual root group id used by the frontend; maps to the DB root group.
pub const ROOT_GROUP_UUID: &str = "root";
pub const ROOT_GROUP_NAME: &str = "Root";
/// Shared browser-integration write notification. Both KeePassHttp and
/// KeePassRPC emit this after a successful mutation response.
pub(crate) const BROWSER_VAULT_CHANGED_EVENT: &str = "browser-vault-changed";

/// Default backup file name template. `{name}` = file stem, `{timestamp}` =
/// `YYYYMMDDHHmmssSSS`, `{ext}` = original extension. Single source lives in
/// `config`; re-exported here for callers that reference it via `vault::`.
pub(crate) use crate::config::DEFAULT_BACKUP_TEMPLATE;

/// How a save failure feeds read-only degradation. Single source of truth
/// for all 11 counting sites (session/hosts/commands/rpc): previously each
/// site re-spelled the `REMOTE_CHANGED`-prefix check inline, so editing one
/// Chinese sentence could silently misroute conflicts into the failure
/// counter. This is the first typed-error installment (see TYP-01); the
/// payload stays a `String`, only the classification is centralized.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SaveErrorClass {
    /// Remote moved under us: user decision required, never a degradation.
    Conflict,
    /// Transient transport hiccup (timeouts, refused/reset connections,
    /// DNS): the data path is fine, only the network flapped.
    Transient,
    /// Everything else (auth, disk IO, serialization): counts toward the
    /// consecutive-failure limit.
    Persistent,
}

pub(crate) fn classify_save_error(err: &str) -> SaveErrorClass {
    if err == local_backup::BUSY {
        return SaveErrorClass::Transient;
    }
    if err.starts_with(persist::REMOTE_CHANGED_MARKER) {
        return SaveErrorClass::Conflict;
    }
    // Markers mirror the Chinese/English timeout texts produced by the
    // S3/WebDAV transports.
    const TRANSIENT_MARKERS: &[&str] = &[
        "超时",
        "timeout",
        "timed out",
        "connection refused",
        "connection reset",
        "connection aborted",
        "dns",
        "network unreachable",
        "网络",
    ];
    let lower = err.to_lowercase();
    if TRANSIENT_MARKERS
        .iter()
        .any(|m| lower.contains(&m.to_lowercase()))
    {
        return SaveErrorClass::Transient;
    }
    SaveErrorClass::Persistent
}

/// Standard KeePass field names shared with `vault_serialize`.
pub(crate) const FIELD_TITLE: &str = "Title";
pub(crate) const FIELD_USERNAME: &str = "UserName";
pub(crate) const FIELD_PASSWORD: &str = "Password";
pub(crate) const FIELD_URL: &str = "URL";
pub(crate) const FIELD_NOTES: &str = "Notes";
pub(crate) const FIELD_OTP: &str = "otp";
/// KeeOtp-compatible OTP custom-field names, checked in priority order by the
/// OTP resolver (HOTP and Steam have dedicated fields; `otp`/`TimeOtp` are the
/// TOTP forms KeePassXC / KeeWeb understand).
const FIELD_TIME_OTP: &str = "TimeOtp";
const FIELD_HMAC_OTP: &str = "HmacOtp";
const FIELD_STEAM_OTP: &str = "SteamOtp";
const FIELD_STEAM_OTP_ALT: &str = "steam";
/// Custom field used to mark an entry as pinned/favorite.
pub(crate) const FIELD_FAVORITE: &str = "SecPivot.Favorite";
pub(crate) const FIELD_FAVORITE_TRUE: &str = "true";
/// Custom field recording the group an entry lived in before being recycled,
/// so it can be restored to its original location.
const FIELD_ORIGINAL_GROUP: &str = "SecPivot.OriginalGroup";
/// KeePassRPC per-entry configuration (JSON: `altURLs`, `blockedURLs`,
/// `regExURLs`, `regExBlockedURLs`, `blockHostnameOnlyMatch`, …), written by
/// the Kee browser extension. SecPivot reads the full config so entries
/// edited in Kee match against their extra/custom URLs, regex rules and block
/// lists at the configured accuracy (see `helpers::kprpc_matches_url`).
pub(crate) const FIELD_KPRPC_CONFIG: &str = "KPRPC JSON";
/// Protected, managed per-website policy. Generic field edits cannot replace it.
pub(crate) const FIELD_WEBSITE_RULES: &str = "SecPivot.WebsiteRules";
/// Protected same-entry binding metadata; no macro or cross-entry evaluation.
pub(crate) const FIELD_LINKED_FIELDS: &str = "SecPivot.LinkedFields";
/// Protected fingerprints of additional fields created by this RPC write path.
pub(crate) const FIELD_RPC_OWNED_FIELDS: &str = "SecPivot.RpcOwnedFields";

/// Standard columns and managed fields excluded from generic custom-field edits
/// and snapshots. Native exports must preserve managed fields explicitly.
pub(crate) const RESERVED_FIELDS: [&str; 11] = [
    FIELD_TITLE,
    FIELD_USERNAME,
    FIELD_PASSWORD,
    FIELD_URL,
    FIELD_NOTES,
    FIELD_OTP,
    FIELD_FAVORITE,
    FIELD_ORIGINAL_GROUP,
    FIELD_WEBSITE_RULES,
    FIELD_LINKED_FIELDS,
    FIELD_RPC_OWNED_FIELDS,
];

// Argon2 parameters for newly created vaults (OWASP-recommended).
const ARGON2_ITERATIONS: u64 = 3;
const ARGON2_MEMORY_KIB: u32 = 65536; // 64 MiB
const ARGON2_PARALLELISM: u32 = 4;
// KeePass default for the legacy AES-KDF.
const AES_KDF_ROUNDS: u64 = 600_000;

// ---------------------------------------------------------------------------
// Serde DTOs (camelCase on the wire)
// ---------------------------------------------------------------------------
// Type definitions live in `vault::dto`; re-exported here so the session
// code and `lib.rs` keep referencing them via `vault::*`.

pub use self::dto::{
    AttachmentInfo, AttachmentInput, AttachmentPreview, AutoTypeAssociationDto, AutotypeCandidate,
    ChangeTimelineEvent, CustomDataEntry, CustomField, DatabaseSettings, DatabaseSettingsPatch,
    DuplicatePasswords, EntryAutoTypeConfig, EntryAutoTypeInput, EntryInput, EntryPatch,
    EntryStorage, ExpiredEntry, FaviconFetch, FaviconJob, FaviconProgress, FaviconReport,
    GroupAutoTypeConfig, GroupAutoTypeInput, GroupInput, HibpProgress, HistoryAutoType,
    HistoryAutoTypeAssociation, HistoryCleanResult, HistoryDiff, HistoryEntryProperties,
    HistoryEntryPropertyPair, HistoryItemChange, HistoryTimes, HistoryVersion, ImportEntryInput,
    MutationDelta, MutationStatus, OtpCodeResult, SecurityReport, SessionInfo, SimilarEntry,
    SimilarPasswordGroup, TempAttachmentRef, TotpCode, VaultEntry, VaultGroup, VaultOpenResult,
    VaultState, WeakEntry, WritableDatabaseCipher,
};
#[cfg(desktop)]
pub use self::dto::{AutoTypeOtpKind, AutoTypeOtpResult, AutoTypeOtpStatus};

pub use self::breach::BreachFinding;
pub(crate) use self::breach::HIBP_RANGE_URL;
pub use self::entry_save::{EntrySaveRequest, EntrySaveResult};
pub use self::import::{
    parse_1pif, parse_1pux_archive, parse_bitwarden_json, prepare_1pif_import, prepare_1pux_import,
    prepare_bitwarden_import, prepare_keepass_xml_import, BitwardenCounts, BitwardenImport,
    ImportCustomField, ImportRow, KeePassXmlCounts, KeePassXmlImport, OnePifCounts, OnePifImport,
    OnePuxArchive, OnePuxCounts, OnePuxImport,
};
pub use self::sessions::VaultSessions;
pub use self::temp_attachments::{sweep_stale_temp_attachments, AttachmentTempStore};
pub use self::website_rules::{
    HistoryRuleSource, ValidatedWebsiteRules, WebsiteMode, WebsiteRule, WebsiteRuleSet,
};

// ---------------------------------------------------------------------------
// Session
// ---------------------------------------------------------------------------

/// How a remote vault is persisted. `InMemory` uploads through the configured
/// remote transport only; `SaveLocal` also mirrors the file under
/// `<app_data>/Storage/remote/<kind>/<profile_name>/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteMode {
    InMemory,
    SaveLocal,
}

impl RemoteMode {
    pub fn parse(mode: &str) -> Result<Self, String> {
        match mode {
            "memory" => Ok(RemoteMode::InMemory),
            "local" => Ok(RemoteMode::SaveLocal),
            other => Err(format!(
                "远程保存模式 {other:?} 不受支持 (可用: memory / local)"
            )),
        }
    }
}

/// Where a remote vault lives: the transport, its object key, and how saves
/// should behave. Dropped on `close` so S3 credentials leave memory.
#[derive(Clone)]
pub struct RemoteTarget {
    pub storage: Arc<dyn RemoteStorage>,
    pub key: String,
    pub mode: RemoteMode,
    pub local_dir: PathBuf,
    pub backup_count: usize,
    pub backup_template: String,
    /// SHA-256 of the remote file bytes at open/last successful save, used to
    /// detect changes made by other devices before overwriting.
    pub base_hash: [u8; 32],
}

/// The currently open vault. `db` holds the decrypted database; `password`
/// and `keyfile` are kept only for save and cleared on close. `remote`
/// is set when the vault came from S3. `revision` orders edits and save-target
/// changes; a save completing after a concurrent edit preserves the dirty
/// flag, and unchanged snapshots can reuse the cached tree.
#[derive(Default)]
pub struct VaultSession {
    pub(crate) local_base_hash: Option<[u8; 32]>,
    pub(crate) pending_file_reload: Option<file_reload::PendingReload>,
    pub(crate) local_backup: crate::config::LocalBackupSettings,
    pub(crate) path: Option<String>,
    password: Option<String>,
    keyfile: Option<Vec<u8>>,
    db: Option<Database>,
    dirty: bool,
    /// Consecutive failed save attempts; reaching the read-only limit disables
    /// the write path until a successful save/save-as resets it.
    save_failures: u32,
    mirror_warning: Option<String>,
    modified_at: String,
    remote: Option<RemoteTarget>,
    revision: u64,
    /// Orders persistence-status changes without invalidating edit/history
    /// identities. Snapshot ordering compares revision first, then this value.
    status_revision: u64,
    /// Random identity for history selections in this database lifetime.
    /// Independent of decrypted contents; renewed even on same-path reopen.
    history_lifetime: uuid::Uuid,
    /// Pre-publication database for the next `mark_dirty`: set by candidate
    /// publishers (the live database they replace) and consumed there, so the
    /// journal records one batch per mutation instead of per dirty span.
    journal_before: Option<std::sync::Arc<Database>>,
    /// Set when a journal append was refused (limit or invalid stored batch).
    /// Saving stays possible; the dialog reports the incomplete journal.
    journal_failed: bool,
    cached_snapshot: Option<(u64, VaultState)>,
    /// Browser-bridge client keys (KeePassHttp `Id` → AES key). Session-held
    /// only, never persisted: `close()` wipes them so the loopback server
    /// cannot serve credentials while the vault is locked.
    pub(crate) bridge_keys: HashMap<String, Vec<u8>>,
    /// KeePassRPC session keys (client username → 32-byte SRP-derived key).
    /// Same lifecycle as `bridge_keys`: in-memory only, wiped on close.
    pub(crate) rpc_keys: HashMap<String, Vec<u8>>,
    /// URL matching mode for the bridge/RPC Domain tier, driven by the config
    /// `rpc.matchByRegistrableDomain` (applied via `set_config`): `false`
    /// matches strict host/subdomain, `true` matches registrable domain (PSL,
    /// so `account.aliyun.com` and `passport.aliyun.com` both match under
    /// `aliyun.com`, mirroring KeePassRPC).
    pub(crate) match_registrable_domain: bool,
    /// KeePassRPC SRP session-key lifetime in seconds (config
    /// `rpc.sessionTimeoutSecs`); `0` means no expiry. The countdown restarts
    /// on every vault unlock; when it lapses the keys are wiped so the Kee
    /// extension must re-authorize with a fresh side-channel password.
    pub(crate) rpc_session_timeout_secs: u64,
    /// When the SRP session keys expire (`None` = never). Reset on unlock.
    pub(crate) rpc_keys_expiry: Option<std::time::Instant>,
    /// Owner-local one-time matching/selected request; mode and title never
    /// come from the renderer. Cleared on replacement, consumption and close.
    pub(crate) pending_autotype: Option<autotype_matching::PendingAutoTypeRequest>,
    /// Last foreground window each entry was TCATO-injected into
    /// (entry uuid → window title). In-memory only, wiped on close with the
    /// session; shown in the overlay so repeat fills need no guessing.
    pub(crate) tcato_last_window: HashMap<String, String>,
}
