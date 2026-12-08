//! Serde DTOs that cross the Tauri IPC boundary (camelCase on the wire),
//! extracted from `vault.rs`. Pure type definitions plus nullable-patch and
//! tri-state icon deserializers; no vault-session logic.

use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;

/// Ciphers accepted when a database-settings patch rewrites storage.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
pub enum WritableDatabaseCipher {
    Aes256,
    ChaCha20,
}

impl WritableDatabaseCipher {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Aes256 => "Aes256",
            Self::ChaCha20 => "ChaCha20",
        }
    }
}

/// One Auto-Type window association (KeePass `Association`): when the focused
/// window matches `window` (with `*` wildcards), `sequence` is used.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoTypeAssociationDto {
    pub window: String,
    pub sequence: String,
}

/// Entry-level Auto-Type settings, mirrored from KDBX `Entry/AutoType`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryAutoTypeConfig {
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_sequence: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub associations: Vec<AutoTypeAssociationDto>,
}

/// Group-level Auto-Type settings (inherited by descendants).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupAutoTypeConfig {
    /// `None` = inherit (KeePass group default).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_sequence: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultEntry {
    pub uuid: String,
    pub group_uuid: String,
    /// Existing KDBX provenance; never a renderer-selected move destination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_parent_uuid: Option<String>,
    pub title: String,
    pub username: String,
    pub url: String,
    pub notes: String,
    /// Whether the entry carries a non-empty password. The value itself never
    /// leaves the session; the list shows a masked placeholder and resolves
    /// the secret on demand (`get_entry_password`) for in-place reveal.
    pub has_password: bool,
    /// Directly empty visible custom fields only; never includes values or
    /// invalid/linked fields whose effective emptiness is not established.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub empty_custom_fields: Vec<String>,
    /// Present standard/visible custom names only; values are never projected.
    /// Always serialized so an empty native field set is authoritative.
    pub string_field_names: Vec<String>,
    /// Whether the entry carries a TOTP seed. The seed itself is never part
    /// of the snapshot: the renderer fetches codes via `totp_code` or the
    /// seed on demand via `get_entry_totp`.
    pub has_totp: bool,
    /// Presence only, including malformed foreign policies. Rules are fetched
    /// explicitly; managed content never enters ordinary or history snapshots.
    pub has_website_rules: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<u32>,
    /// UUID of the referenced database custom icon (a favicon stored in the
    /// KDBX `Meta/CustomIcons` section); the image bytes travel once in
    /// `VaultState::custom_icons`. Mutually exclusive with `icon`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
    /// KeePass `LastAccessTime` column (`Times.LastAccess`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_access: Option<String>,
    /// KeePass `Last Password Modification Time (Based on History)` column:
    /// computed from history snapshots, falling back to the entry's last
    /// modification time when no password change is recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_password_mod: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires: Option<String>,
    pub expired: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<String>,
    /// Literal entry tags for search; serialized even when empty.
    pub tag_names: Vec<String>,
    /// Built-in KeePass icon index (0-68); absent = default icon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// KeePass `OverrideURL`: honored for matching only (bridge/RPC/auto-type),
    /// never surfaced as the display URL. Editable via `update_entry_flags`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub override_url: Option<String>,
    /// KeePass `ForegroundColor` (`#RRGGBB`); editable via `update_entry_flags`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreground_color: Option<String>,
    pub favorite: bool,
    /// KeePass per-entry password-quality check flag. When false, the entry is
    /// excluded from the security report's weak-password findings.
    pub quality_check: bool,
    /// KDBX `CustomData` map items, sorted by key. Read-only — SecPivot never
    /// writes these, they must survive edits and saves untouched.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub custom_data: Vec<CustomDataEntry>,
    pub custom_fields: Vec<CustomField>,
    /// Nonsecret same-entry field names only. Values remain protected/on-demand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_fields: Option<super::LinkedFieldSet>,
    pub attachments: Vec<AttachmentInfo>,
    /// Total byte size of the entry per the KeePass official client's
    /// `PwEntry.GetSize()` accounting (fields + attachments + history),
    /// identical to `get_entry_storage.total`. Backs the KeePass-style
    /// "Size" list column.
    pub size: u64,
    /// Number of historical snapshots (KeePass `HistoryCount` column).
    pub history_count: u32,
    /// Entry-level Auto-Type config; absent when the entry has none stored.
    #[serde(rename = "autoType", skip_serializing_if = "Option::is_none")]
    pub autotype: Option<EntryAutoTypeConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomField {
    pub name: String,
    pub value: String,
    /// Whether the value is a KDBX protected string (masked in the UI,
    /// never part of the `VaultEntry` snapshot value — it is resolved on
    /// demand via `get_custom_field_value`).
    #[serde(default)]
    pub protected: bool,
}

/// One item of a KDBX `CustomData` map (entry, group, or database-meta
/// level). Values are read-only plugin metadata. Group properties can explicitly
/// remove selected keys; all unselected items retain their original values.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomDataEntry {
    pub key: String,
    /// String value; absent when the item holds binary data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Base64-encoded binary value; present only for binary items.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub binary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentInfo {
    pub name: String,
    pub size: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentInput {
    pub name: String,
    /// Base64-encoded content. Absent when the attachment already exists and
    /// should be kept as-is.
    #[serde(default)]
    pub data: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultGroup {
    pub uuid: String,
    pub parent_uuid: Option<String>,
    /// Existing KDBX previous-parent identity, never a renderer-selected destination.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_parent_uuid: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<u32>,
    /// UUID of the database custom icon used by this group, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_icon: Option<String>,
    pub is_recycle_bin: bool,
    /// Effective search participation, resolved from the nearest explicit
    /// KDBX setting. Only an unset setting inherits; the root defaults to true.
    pub enable_searching: bool,
    /// Original KDBX setting; null means inherit rather than explicit true.
    pub searching_setting: Option<bool>,
    /// KeePass group notes (`Group.notes`); raw property edits use the
    /// source-bound group-properties transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// KeePass group tags (`Group.tags`), comma-separated for display parity
    /// with entry tags. Property edits carry literal own-tag arrays.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<String>,
    /// Literal own tags for search; ancestor tags are resolved over the snapshot.
    pub tag_names: Vec<String>,
    /// KeePass group expand flag (`Group.is_expanded`). Persisted by
    /// `set_group_expanded` / `set_groups_expanded` so the tree restores its
    /// open state across sessions.
    pub is_expanded: bool,
    /// KDBX `CustomData` map items, sorted by key. Read-only — SecPivot never
    /// writes these, they must survive edits and saves untouched.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub custom_data: Vec<CustomDataEntry>,
    /// Group-level Auto-Type config; absent when the group stores none
    /// (inherits from ancestors / global default).
    #[serde(rename = "autoType", skip_serializing_if = "Option::is_none")]
    pub autotype: Option<GroupAutoTypeConfig>,
    pub children: Vec<VaultGroup>,
    pub entries: Vec<VaultEntry>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultState {
    pub path: String,
    pub file_name: String,
    pub root: VaultGroup,
    pub dirty: bool,
    /// True after several consecutive save failures: the write path is
    /// disabled until the user saves-as to a writable location.
    pub read_only: bool,
    /// Authoritative remote commit succeeded, but its optional mirror failed.
    pub mirror_warning: Option<String>,
    pub modified_at: String,
    /// Monotonic session edit revision; incremented by every mutation and
    /// exposed so the renderer can order/merge snapshots and later apply
    /// delta results.
    pub revision: u64,
    /// Orders save/recovery status changes within the same edit revision.
    pub status_revision: u64,
    /// Database custom icons (favicons) that live in the KDBX Meta section,
    /// keyed by custom-icon UUID; values are `data:` URLs for direct display.
    /// `Some(map)` is authoritative (open/create/full refresh, including an
    /// empty map); `None` means "unchanged" so mutation snapshots can omit
    /// the image payload while the renderer keeps its icon cache.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_icons: Option<HashMap<String, String>>,
    /// Database-meta-level KDBX `CustomData` map items, sorted by key.
    /// Read-only — SecPivot never writes these, they must survive saves
    /// untouched.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub meta_custom_data: Vec<CustomDataEntry>,
    /// KDBX `Meta.DatabaseName`. Editable via `update_db_meta`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub database_name: Option<String>,
    /// KDBX `Meta.DatabaseDescription`. Editable via `update_db_meta`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub database_description: Option<String>,
    /// KDBX `Meta.EntryTemplatesGroup` uuid; the group whose direct entries
    /// act as new-entry templates. Absent when unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry_templates_group: Option<String>,
}

/// Result of an open/create command: the registry id of the newly active
/// session plus its authoritative `VaultState`. The renderer keeps the id so
/// later commands can address this session (tabs); commands that omit the id
/// default to the active session.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultOpenResult {
    pub session_id: String,
    pub state: VaultState,
}

/// One open session shown by the tab bar (active first, then parked in park
/// order). `dirty` is the server-side flag, so parked tabs keep their marker
/// after switching.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub session_id: String,
    pub file_name: String,
    pub path: String,
    pub dirty: bool,
}

/// In-memory attachment preview: `kind` is `"text"` (utf8 content in `data`),
/// `"image"` (`data:` URL) or `"binary"` (no content). `truncated` marks
/// previews capped at the 2 MiB preview limit; the attachment itself is never
/// written to disk by previewing.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentPreview {
    pub kind: String,
    pub data: String,
    pub size: usize,
    pub truncated: bool,
}

/// Reference to an attachment extracted into the controlled temp directory
/// for external viewing; `session_id` binds a later import to the same vault
/// even if the user switches tabs, and `token` removes the file on discard.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TempAttachmentRef {
    pub token: String,
    pub path: String,
    pub name: String,
    pub session_id: String,
}

/// Lightweight mutation result for small state changes that do not need a
/// rebuilt tree. The renderer applies the delta locally against its cached
/// `VaultState`; `revision` lets it order/merge results and detect stale
/// responses.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum MutationDelta {
    Favorite {
        revision: u64,
        #[serde(flatten)]
        status: MutationStatus,
        uuid: String,
        favorite: bool,
        modified: String,
        size: u64,
    },
    GroupsExpanded {
        revision: u64,
        #[serde(flatten)]
        status: MutationStatus,
        groups: HashMap<String, bool>,
    },
}

/// Persistence status carried with every delta, so a newer edit cannot reuse
/// status from a renderer snapshot captured before the latest save completed.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MutationStatus {
    pub status_revision: u64,
    pub dirty: bool,
    pub read_only: bool,
    pub mirror_warning: Option<String>,
    pub modified_at: String,
}

/// One entry offered by the global-hotkey picker when several entries match
/// the focused window.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutotypeCandidate {
    pub session_id: String,
    pub uuid: String,
    pub title: String,
    pub username: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sequence: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<String>,
}

#[cfg(desktop)]
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AutoTypeOtpKind {
    Hotp,
    Totp,
}

#[cfg(desktop)]
#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AutoTypeOtpStatus {
    Completed,
    Cancelled,
    Failed,
}

/// The state is masked, and present only when an HOTP counter was consumed.
#[cfg(desktop)]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoTypeOtpResult {
    pub state: Option<VaultState>,
    pub status: AutoTypeOtpStatus,
}

/// Read-only view of the open database's storage settings.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseSettings {
    /// `"Aes"` / `"Argon2"` / `"Argon2id"`.
    pub kdf: String,
    pub kdf_parameters: super::KdfParameters,
    /// `"Aes256"` / `"Twofish"` / `"ChaCha20"`.
    pub cipher: String,
    /// `"None"` / `"Gzip"`.
    pub compression: String,
    /// KeePass `Meta.history_max_items`; None = default, zero = none, negative = unlimited.
    pub history_max_items: Option<i64>,
    /// KeePass `Meta.history_max_size`; None = 6 MiB default, negative = unlimited, zero = none.
    pub history_max_size: Option<i64>,
    /// KeePass recycle-bin flag; `None` in KDBX reads as enabled.
    pub recycle_bin_enabled: bool,
    /// UUID of the KDBX entry-templates group; `None` = not configured.
    pub entry_templates_group: Option<String>,
}

/// Partial write for database-level settings. An absent field keeps the
/// current value; an explicit `null` resets it to the KeePass default
/// (`historyMaxItems` cleared = default cap, `recycleBinEnabled` cleared =
/// enabled).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseSettingsPatch {
    /// `"Aes"` / `"Argon2"` / `"Argon2id"`; present value re-encrypts.
    #[serde(default)]
    pub kdf: Option<String>,
    #[serde(default)]
    pub kdf_parameters: Option<super::KdfParameters>,
    /// `"Aes256"` / `"ChaCha20"`; present value re-encrypts.
    #[serde(default)]
    pub cipher: Option<WritableDatabaseCipher>,
    /// `"None"` / `"Gzip"`; present value re-encrypts.
    #[serde(default)]
    pub compression: Option<String>,
    #[serde(default, deserialize_with = "de_nullable_patch")]
    pub history_max_items: Option<Option<i64>>,
    #[serde(default, deserialize_with = "de_nullable_patch")]
    pub history_max_size: Option<Option<i64>>,
    #[serde(default, deserialize_with = "de_nullable_patch")]
    pub recycle_bin_enabled: Option<Option<bool>>,
    /// Present string sets the templates-group UUID; `null` clears it.
    #[serde(default, deserialize_with = "de_nullable_patch")]
    pub entry_templates_group: Option<Option<String>>,
}

/// A missing patch field uses serde's default None. A present field must
/// retain its outer Some even when JSON null clears the stored value.
pub(crate) fn de_nullable_patch<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

impl DatabaseSettingsPatch {
    pub(crate) const fn is_empty(&self) -> bool {
        self.kdf.is_none()
            && self.kdf_parameters.is_none()
            && self.cipher.is_none()
            && self.compression.is_none()
            && self.history_max_items.is_none()
            && self.history_max_size.is_none()
            && self.recycle_bin_enabled.is_none()
            && self.entry_templates_group.is_none()
    }

    pub(crate) const fn changes_storage(&self) -> bool {
        self.kdf.is_some()
            || self.kdf_parameters.is_some()
            || self.cipher.is_some()
            || self.compression.is_some()
    }
}

/// Deserialize `EntryInput.icon` tri-state: a number sets the built-in
/// index, JSON `null` explicitly resets to the default icon, and an absent
/// field keeps the entry's current icon. Plain `Option<Option<u32>>` serde
/// would collapse `null` into "absent", silently wiping favicon icons on
/// content-only edits.
pub(crate) fn de_entry_icon<'de, D>(deserializer: D) -> Result<Option<Option<u32>>, D::Error>
where
    D: Deserializer<'de>,
{
    // `serde_json::Value` (not `Option<Value>`) so a present JSON `null`
    // stays distinct from an absent field: `Option<Value>` collapses `null`
    // into `None`, silently turning an explicit "reset to default" into
    // "keep the current icon".
    let value = serde_json::Value::deserialize(deserializer)?;
    match value {
        serde_json::Value::Null => Ok(Some(None)),
        serde_json::Value::Number(n) => {
            let icon = n
                .as_u64()
                .and_then(|v| u32::try_from(v).ok())
                .ok_or_else(|| serde::de::Error::custom("icon must be a u32 index"))?;
            Ok(Some(Some(icon)))
        }
        _ => Err(serde::de::Error::custom("icon must be a number or null")),
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryInput {
    pub group_uuid: String,
    pub title: String,
    pub username: String,
    pub password: String,
    pub url: String,
    pub notes: String,
    #[serde(default)]
    pub totp: Option<String>,
    /// ISO-8601 expiry datetime; empty/absent disables expiry.
    #[serde(default)]
    pub expires: Option<String>,
    /// Built-in KeePass icon index; `null` resets to the default icon, and an
    /// absent value keeps the entry's current icon (custom favicons survive
    /// content-only edits).
    #[serde(default, deserialize_with = "de_entry_icon")]
    pub icon: Option<Option<u32>>,
    /// Existing database custom-icon UUID; mutually exclusive with `icon`.
    /// Custom selection retains the independent built-in fallback.
    #[serde(default)]
    pub custom_icon: Option<String>,
    /// Only with custom_icon: absent keeps fallback, null clears it.
    #[serde(default, deserialize_with = "de_entry_icon")]
    pub custom_icon_fallback: Option<Option<u32>>,
    /// `#RRGGBB` background color; empty/absent clears it.
    #[serde(default)]
    pub color: Option<String>,
    /// Comma/semicolon/Tab/fullwidth-comma separated tags; absent keeps current tags, an empty string
    /// clears them.
    #[serde(default)]
    pub tags: Option<String>,
    #[serde(default)]
    pub custom_fields: Vec<CustomField>,
    #[serde(default)]
    pub attachments: Vec<AttachmentInput>,
}

/// Import-only metadata stays out of ordinary full-field rewrites.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportEntryInput {
    #[serde(flatten)]
    pub input: EntryInput,
    pub quality_check: Option<bool>,
    pub favorite: Option<bool>,
}

/// Partial entry update applied to several entries at once (batch editing).
/// An absent field leaves the entry untouched; the `clear_*` flags explicitly
/// clear optional values. Passwords never enter the log or config.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryPatch {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    /// TOTP seed to set; an empty string clears the existing seed.
    #[serde(default)]
    pub totp: Option<String>,
    /// New ISO-8601 expiry; an empty string clears the existing expiry.
    #[serde(default)]
    pub expires: Option<String>,
    #[serde(default)]
    pub clear_expires: bool,
    /// Built-in KeePass icon index.
    #[serde(default)]
    pub icon: Option<u32>,
    /// Existing database custom icon; each target retains its raw fallback.
    #[serde(default)]
    pub custom_icon: Option<String>,
    #[serde(default)]
    pub clear_icon: bool,
    /// `#RRGGBB` background color; an empty string clears the existing color.
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub clear_color: bool,
    /// Comma/semicolon/Tab/fullwidth-comma separated tags; an empty string clears all tags.
    #[serde(default)]
    pub tags: Option<String>,
}

/// Replace an entry's exposed Auto-Type settings; native obfuscation is retained.
/// `enabled` defaults to true (KeePass default); an empty `defaultSequence` clears it; `associations`
/// replaces the stored window-association list.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryAutoTypeInput {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub default_sequence: Option<String>,
    #[serde(default)]
    pub associations: Vec<AutoTypeAssociationDto>,
}

/// Group Auto-Type config: missing/null `enabled` restores inheritance.
/// An omitted `defaultSequence` keeps it; an empty string clears the default.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupAutoTypeInput {
    #[serde(default)]
    pub enabled: Option<bool>,
    #[serde(default)]
    pub default_sequence: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupInput {
    pub parent_uuid: Option<String>,
    pub name: String,
    /// Built-in KeePass icon index; absent = default icon.
    #[serde(default)]
    pub icon: Option<u32>,
}

fn default_true() -> bool {
    true
}

/// A computed one-time password for display. `kind` is `"totp"` / `"hotp"` /
/// `"steam"`. Time-based kinds carry a live `valid_for`/`period` countdown;
/// HOTP has neither (0/0) and instead reports the current `counter`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TotpCode {
    pub code: String,
    pub kind: String,
    /// Seconds until this code expires (1..=period; 0 for HOTP).
    pub valid_for: u64,
    /// Total period in seconds (usually 30; 0 for HOTP).
    pub period: u64,
    /// The moving factor that produced this code (HOTP only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counter: Option<u64>,
}

/// Explicit OTP display/copy still returns its code; HOTP also publishes the
/// consumed counter through an ordinary masked snapshot in the same reply.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OtpCodeResult {
    pub code: TotpCode,
    pub state: Option<VaultState>,
}

/// Exact optional time metadata; no defaults or lossy JavaScript numbers.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryTimes {
    pub created: Option<String>,
    pub modified: Option<String>,
    pub accessed: Option<String>,
    pub expiry: Option<String>,
    pub expires_enabled: Option<bool>,
    /// Decimal text preserves every native count through JavaScript/JSON.
    pub usage_count: Option<String>,
    pub location_changed: Option<String>,
}

/// Historical content with both sides of its read-only time comparison.
/// Passwords are never serialized; restoration validates the selection token.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryVersion {
    /// Presence only; literal sequences and overrides require explicit viewing.
    pub has_auto_type: bool,
    pub has_override_url: bool,
    pub times: HistoryTimes,
    pub current_times: HistoryTimes,
    /// Native foreground colors from this same historical/current read.
    /// Explicit null means unset, distinct from an explicit black color.
    pub foreground_color: Option<String>,
    pub current_foreground_color: Option<String>,
    pub current_color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_fields: Option<super::LinkedFieldSet>,
    /// Position in the history list (0 = most recent snapshot).
    pub index: usize,
    /// Database lifetime/revision/entry/index expectation, unrelated to secrets.
    pub selection_token: String,
    pub modified: Option<String>,
    pub title: String,
    pub username: String,
    pub url: String,
    pub notes: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires: Option<String>,
    /// Whether the snapshot carried a TOTP seed. The seed itself never leaves
    /// the backend, mirroring `VaultEntry.has_totp`.
    pub has_totp: bool,
    /// The snapshot has a non-empty password; the value itself never leaves
    /// the backend, mirroring `VaultEntry.has_password`.
    pub has_password: bool,
    /// Managed policy presence for this version; rules stay out of the snapshot.
    pub has_website_rules: bool,
    /// Raw built-in icon; also retained beneath an independent custom UUID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<u32>,
    /// UUID of the referenced database custom icon, if the snapshot used one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<String>,
    /// `#RRGGBB` background color the snapshot carried, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    pub favorite: bool,
    pub quality_check: bool,
    /// KDBX `CustomData` map items of the snapshot, sorted by key. Read-only.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub custom_data: Vec<CustomDataEntry>,
    pub custom_fields: Vec<CustomField>,
    pub attachments: Vec<AttachmentInfo>,
    /// Backend-computed difference between this snapshot and the entry's
    /// current state (see `HistoryDiff`).
    pub diff: HistoryDiff,
}

/// One changed item (custom field / custom data key / attachment) inside a
/// `HistoryDiff`. `change` is `"added"`, `"removed"` or `"modified"`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItemChange {
    pub name: String,
    pub change: String,
}

/// Authoritative per-field difference between one historical snapshot and the
/// entry's current state. Computed in the backend so the password and the
/// protected custom-field values (which are never serialized to the renderer)
/// still take part in the comparison; only the change flags cross the wire.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryDiff {
    pub auto_type: bool,
    pub override_url: bool,
    pub created: bool,
    pub title: bool,
    pub username: bool,
    /// Whether the password text differs; the values themselves never leave
    /// the backend.
    pub password: bool,
    pub url: bool,
    pub notes: bool,
    pub expires: bool,
    pub has_totp: bool,
    /// Built-in icon or custom-icon reference changed.
    pub icon: bool,
    pub color: bool,
    pub foreground_color: bool,
    pub tags: bool,
    pub favorite: bool,
    pub quality_check: bool,
    /// Managed rule presence/content/protection changed; values stay native.
    pub website_rules: bool,
    pub linked_fields: bool,
    pub custom_fields: Vec<HistoryItemChange>,
    pub custom_data: Vec<HistoryItemChange>,
    pub attachments: Vec<HistoryItemChange>,
}

/// Exact native properties, disclosed only by an explicit selected-history read.
/// Keep optional/empty values and association order; never resolve or execute.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntryProperties {
    pub auto_type: Option<HistoryAutoType>,
    pub override_url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryAutoType {
    pub enabled: bool,
    pub default_sequence: Option<String>,
    /// The supported native values: 0 = none, 1 = clipboard obfuscation.
    pub data_transfer_obfuscation: u8,
    pub associations: Vec<HistoryAutoTypeAssociation>,
}

#[derive(Serialize)]
pub struct HistoryAutoTypeAssociation {
    pub window: String,
    pub sequence: String,
}

#[derive(Serialize)]
pub struct HistoryEntryPropertyPair {
    pub version: HistoryEntryProperties,
    pub current: HistoryEntryProperties,
}

/// One vault-wide change event on the change timeline: a transition between
/// two consecutive snapshots of an entry (or the newest snapshot → current).
/// `title`/`username` are the values as of *after* the change; `diff` compares
/// the older side with the newer side. No secrets cross the wire.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeTimelineEvent {
    pub uuid: String,
    pub title: String,
    pub username: String,
    /// ISO timestamp of the change (last modification of the newer side).
    pub time: String,
    pub diff: HistoryDiff,
}

/// Byte-size breakdown of everything an entry holds, following the KeePass
/// official client's `PwEntry.GetSize()` accounting (see `entry_size`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryStorage {
    /// Field values plus entry metadata (Auto-Type, OverrideURL, tags,
    /// custom data) and the fixed object overhead.
    pub fields: u64,
    /// Attachment names (UTF-16) + payload bytes + per-item overhead.
    pub attachments: u64,
    /// All historical snapshots, recursively sized like KeePass.
    pub history: u64,
    /// `fields + attachments + history` — identical to `VaultEntry.size`.
    pub total: u64,
}

/// Server-side security analysis. Passwords never cross into the report.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityReport {
    pub total: usize,
    pub empty: Vec<String>,
    pub weak: Vec<WeakEntry>,
    pub duplicates: Vec<DuplicatePasswords>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeakEntry {
    pub uuid: String,
    pub bits: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicatePasswords {
    pub count: usize,
    pub uuids: Vec<String>,
}

/// One entry in a similar-password group (uuid/title/username only — the
/// passwords themselves never leave the session).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimilarEntry {
    pub uuid: String,
    pub title: String,
    pub username: String,
}

/// A cluster of entries whose passwords are similar (at most two edits apart).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimilarPasswordGroup {
    pub entries: Vec<SimilarEntry>,
}

/// Result of clearing every entry's stored history: how many entries had
/// history removed plus the refreshed authoritative state.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryCleanResult {
    pub cleared: usize,
    pub state: VaultState,
}

/// One expired entry for the maintenance view (uuid/title/username/url plus
/// the expiry timestamp; no secrets).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpiredEntry {
    pub uuid: String,
    pub title: String,
    pub username: String,
    pub url: String,
    pub expires: String,
}

/// One favicon job: a URL host plus every entry UUID that references it.
#[derive(Debug, Clone)]
pub struct FaviconJob {
    pub host: String,
    pub entry_uuids: Vec<String>,
}

/// A successfully fetched favicon for one host, ready to be written back.
#[derive(Debug, Clone)]
pub struct FaviconFetch {
    pub host: String,
    pub bytes: Vec<u8>,
}

/// Result of a "Download Favicons" run, surfaced to the renderer.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FaviconReport {
    /// Number of distinct hosts whose entries were examined.
    pub attempted: usize,
    /// Number of favicons actually fetched and stored.
    pub downloaded: usize,
}

/// Result of a "Paste Entry" run: the freshly inserted UUIDs (always new, never
/// the copied ones) plus the state that owns them.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PasteEntriesResult {
    pub uuids: Vec<String>,
    pub state: crate::vault::dto::VaultState,
}

/// Progress of a "Download Favicons" run, emitted after each host finishes.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FaviconProgress {
    /// Stable id of the vault whose download emitted this event.
    pub session_id: String,
    /// Hosts finished so far.
    pub done: usize,
    /// Distinct hosts to process.
    pub total: usize,
}

/// Progress of a HIBP breach check, emitted after each distinct prefix finishes.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HibpProgress {
    pub session_id: String,
    pub done: usize,
    pub total: usize,
}
