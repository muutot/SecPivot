export interface EntryListDerefOptions {
  enabled: boolean;
  asynchronous: boolean;
  andRefs: boolean;
}

export interface EntryListValuesResult {
  revision: number;
  options: EntryListDerefOptions;
  cells: { entryId: string; columnId: string; value: string }[];
}

export interface EntryDuplicationResult {
  uuids: string[];
  state: VaultState;
}

export type SimilarPasswordFindMode = "pairs" | "clusters";

export interface SimilarPasswordFindResult {
  revision: number;
  mode: SimilarPasswordFindMode;
  pairs: { entryA: string; entryB: string; similarity: number }[];
  clusters: {
    centerId: string;
    centrality: number;
    members: { entryId: string; similarity: number }[];
    above90: number;
    above70: number;
    above50: number;
  }[];
}

/** Native quality scores are metadata from the explicitly identified model. */
export interface PasswordQualityFindResult {
  revision: number;
  model: "secpivot-pattern-v1";
  rows: { entryId: string; quality: number }[];
}

/** Native read-only duplicate groups contain no password values or hashes. */
export interface DuplicatePasswordFindResult {
  revision: number;
  groups: string[][];
}

export interface GroupDuplicationResult {
  uuid: string;
  entryCount: number;
  state: VaultState;
}

export type DatabaseMaintenanceKind =
  "duplicateEntries" | "emptyGroups" | "unusedIcons" | "repairTags" | "oldHistory";

export interface DatabaseMaintenanceOffer {
  token: string;
  revision: number;
  historyDays?: number;
}
export interface DatabaseMaintenanceResult {
  kind: DatabaseMaintenanceKind;
  deleted: number;
  /** Native tag lists repaired; absent only for legacy maintenance replies. */
  changed?: number;
  state: VaultState;
}

export interface BitwardenCounts {
  folders: number;
  collections: number;
  items: number;
  unresolvedMemberships: number;
}

export type BitwardenUriMatch = 0 | 1 | 2 | 3 | 4 | 5;
export interface BitwardenUriSettings {
  defaultMatch: BitwardenUriMatch;
  equivalentDomains: string[][];
}

export interface BitwardenImportResult {
  state: VaultState;
  counts: BitwardenCounts;
}

export interface OnePifCounts {
  items: number;
}

export interface OnePifImportResult {
  state: VaultState;
  counts: OnePifCounts;
}

export interface KeePassXmlCounts {
  groups: number;
  items: number;
  history: number;
  binaries: number;
}

export interface KeePassXmlImportResult {
  state: VaultState;
  counts: KeePassXmlCounts;
}

export interface OnePuxCounts {
  accounts: number;
  vaults: number;
  items: number;
  archived: number;
  attachments: number;
  unreferencedFiles: number;
}

export interface FileReloadResult {
  status: "disabled" | "busy" | "unchanged" | "versionDeclined" | "ready" | "reloaded" | "merged";
  token: string | null;
  state: VaultState | null;
}

export interface OnePuxImportResult {
  state: VaultState;
  counts: OnePuxCounts;
}

export type WebsiteMode = "site" | "host" | "exact" | "prefix" | "regex" | "never";

export interface WebsiteRule {
  url: string;
  mode: WebsiteMode;
}

export interface WebsiteRuleSet {
  version: 1 | 2;
  rules: WebsiteRule[];
  bitwarden?: BitwardenUriSettings;
}

export type AutoTypeOtpKind = "hotp" | "totp";

/** All native Auto-Type replies use this shape. Codes remain native; HOTP
 * consumption returns masked state even after input failure/cancellation. */
export interface AutoTypeOtpResult {
  state: VaultState | null;
  status: "completed" | "cancelled" | "failed";
}

export interface VaultEntry {
  uuid: string;
  groupUuid: string;
  /** Existing native provenance; the actual database root maps to "root". */
  previousParentUuid?: string;
  title: string;
  username: string;
  /** Absent in the Tauri runtime (fetched on demand via `get_entry_password`);
   * present only in the browser demo fallback. */
  password?: string;
  /** Whether the entry carries a non-empty password (always present in the
   * Tauri runtime; drives the masked placeholder in the entry list). */
  hasPassword?: boolean;
  /** Names of directly empty custom values only. No protected text travels
   * with this optional hint; linked/invalid fields are excluded. */
  emptyCustomFields?: string[];
  /** Native present standard/visible custom field names only, including empty
   * values. Authoritative when present; never contains field values. */
  stringFieldNames?: string[];
  url: string;
  notes: string;
  /** Whether the entry carries a TOTP seed. The seed itself is never part of
   * the snapshot: fetch codes via `vault.totpCode` or the seed on demand via
   * `vault.getEntryTotp`; present only in the browser demo fallback. */
  hasTotp: boolean;
  /** Native policy presence only; fetch current rules explicitly.
   * Absent in browser preview snapshots. */
  hasWebsiteRules?: boolean;
  totp?: string;
  icon?: number;
  /** UUID of the database custom icon (favicon stored in the KDBX Meta
   * section); the image data sits in `VaultState.customIcons`. */
  customIcon?: string;
  /** `#RRGGBB` background color tag. */
  color?: string;
  /** KeePass `OverrideURL`: honored for matching only (bridge/RPC/auto-type),
   * never shown as the display URL. */
  overrideUrl?: string;
  /** KeePass `ForegroundColor` (`#RRGGBB`). */
  foregroundColor?: string;
  created?: string;
  modified?: string;
  /** KeePass `LastAccessTime` column. */
  lastAccess?: string;
  /** KeePass `Last Password Modification Time (Based on History)` column. */
  lastPasswordMod?: string;
  expires?: string;
  expired?: boolean;
  tags?: string;
  /** Literal native entry tags; authoritative even when empty. */
  tagNames?: string[];
  favorite?: boolean;
  /** KeePass per-entry password-quality check flag. When false, the entry is
   * excluded from the security report's weak-password findings. */
  qualityCheck?: boolean;
  /** KDBX `CustomData` map items (plugin metadata from other KeePass clients),
   * sorted by key. Read-only — SecPivot never writes these. */
  customData?: CustomDataEntry[];
  customFields?: CustomField[];
  /** Names/relations only; linked values stay protected and are read on demand. */
  linkedFields?: LinkedFieldSet;
  attachments?: AttachmentInfo[];
  /** Number of historical snapshots (KeePass `HistoryCount` column). */
  historyCount?: number;
  /** Total byte size of the entry per the KeePass official client's
   *  `PwEntry.GetSize()` accounting (fields + attachments + history);
   *  displayed via `formatKeePassSize` so both clients read identically.
   *  Absent in the browser demo fallback. */
  size?: number;
  /** Entry-level Auto-Type configuration, if stored. */
  autoType?: EntryAutoTypeConfig;
}

export interface CustomDataEntry {
  key: string;
  /** String value; absent when the item holds binary data. */
  value?: string;
  /** Base64-encoded binary value; present only for binary items. */
  binary?: string;
  modified?: string;
}

export interface CustomField {
  name: string;
  value: string;
  /** KDBX protected string. In the Tauri runtime the value is absent from
   * `VaultEntry` snapshots (resolved on demand via `vault.getCustomFieldValue`);
   * the browser demo fallback keeps it inline. */
  protected?: boolean;
}

export type LinkedFieldTarget =
  | { kind: "field"; name: string }
  | { kind: "bitwardenFullName"; fields: [string, string, string, string] };
export interface LinkedField {
  name: string;
  target: LinkedFieldTarget;
}
export interface LinkedFieldSet {
  version: 1;
  links: LinkedField[];
}
export type LinkedFieldsChange = { mode: "clear" } | { mode: "set"; fields: LinkedFieldSet };

export interface AttachmentInfo {
  name: string;
  size: number;
}

/** In-memory attachment preview: `kind` text/image/binary; `data` holds utf8
 *  text or a `data:` image URL; `truncated` marks the 2 MiB preview cap. */
export interface AttachmentPreview {
  kind: "text" | "image" | "binary";
  data: string;
  size: number;
  truncated: boolean;
}

/** Reference to an attachment extracted into the controlled temp directory
 *  for external viewing; `sessionId` binds import-back to the originating
 *  vault, and `token` removes the file on discard/close. */
export interface TempAttachmentRef {
  token: string;
  path: string;
  name: string;
  sessionId: string;
}

/** One Auto-Type window association (`*` wildcards allowed). */
export interface AutoTypeAssociation {
  window: string;
  sequence: string;
}

/** Entry-level Auto-Type configuration. */
export interface EntryAutoTypeConfig {
  enabled: boolean;
  defaultSequence?: string;
  associations: AutoTypeAssociation[];
}

/** Group-level Auto-Type configuration; absent fields inherit. */
export interface GroupAutoTypeConfig {
  enabled?: boolean;
  defaultSequence?: string;
}

/** Attachment payload sent when saving an entry. `data` (base64) is present
 * only for new or replaced attachments; existing ones are kept by name. */
export interface AttachmentInput {
  name: string;
  data?: string;
}

export interface VaultGroup {
  uuid: string;
  parentUuid: string | null;
  /** Existing KDBX previous parent; the actual root maps to the virtual root ID. */
  previousParentUuid?: string;
  name: string;
  icon?: number;
  /** UUID of the database custom icon used by this group, if any. */
  customIcon?: string;
  isRecycleBin: boolean;
  /** Effective search participation, resolved over the complete native tree. */
  enableSearching: boolean;
  /** Original KDBX setting: null inherits; absent only on legacy demo snapshots. */
  searchingSetting?: boolean | null;
  /** KeePass group notes; raw edits use the source-bound properties transaction. */
  notes?: string;
  /** KeePass group tags, comma-separated for display; edits use own-tag arrays. */
  tags?: string;
  /** Literal native group tags, without ancestor tags; empty is authoritative. */
  tagNames?: string[];
  /** KeePass group expand flag — persisted via `set_group_expanded` or the
   * batch `set_groups_expanded` command so the tree restores its open state. */
  isExpanded: boolean;
  /** KDBX `CustomData` map items (plugin metadata from other KeePass clients),
   * sorted by key. Read-only — SecPivot never writes these. */
  customData?: CustomDataEntry[];
  /** Group-level Auto-Type configuration, if stored. */
  autoType?: GroupAutoTypeConfig;
  children: VaultGroup[];
  entries: VaultEntry[];
}

export interface VaultState {
  path: string;
  fileName: string;
  root: VaultGroup;
  dirty: boolean;
  /** True after repeated save failures: the write path is disabled until a
   *  save-as to a writable location resets it. */
  readOnly: boolean;
  /** Remote commit succeeded, optional local mirror failed. */
  mirrorWarning?: string | null;
  modifiedAt: string;
  /** Monotonic session edit revision; every mutation bumps it. */
  revision: number;
  /** Orders persistence status changes within the same edit revision. */
  statusRevision: number;
  /** Database custom icons (favicons) keyed by custom-icon UUID; values are
   * `data:` URLs ready for `<img>`. Present only when the DB carries icons. */
  customIcons?: Record<string, string>;
  /** Database-meta-level KDBX `CustomData` map items, sorted by key.
   * Read-only — SecPivot never writes these. */
  metaCustomData?: CustomDataEntry[];
  /** KDBX `Meta.DatabaseName`. Editable via `vault.updateDbMeta`. */
  databaseName?: string;
  /** KDBX `Meta.DatabaseDescription`. Editable via `vault.updateDbMeta`. */
  databaseDescription?: string;
  /** KDBX `Meta.EntryTemplatesGroup` uuid; the group whose direct entries
   *  act as new-entry templates. Absent when unset (browser demo fallback). */
  entryTemplatesGroup?: string;
}

/** Native Quick Find returns identifiers, never passwords or expanded fields. */
export interface NativeAdvancedSearchResult {
  revision: number;
  entryIds: string[];
}

export interface QuickFindResult {
  revision: number;
  options: {
    searchInPasswords: boolean;
    derefData: boolean;
    excludeExpired: boolean;
  };
  entryIds: string[];
}

/** Result of an open/create command: the registry id of the newly active
 *  session plus its authoritative state. The renderer keeps `sessionId` so
 *  later commands can address this session (tabs). Renderer commands capture
 *  and pass it; omission is only a compatibility fallback to backend active. */
export interface VaultOpenResult {
  sessionId: string;
  state: VaultState;
}

/** One open session shown by the tab bar (active first, then parked). */
export interface SessionInfo {
  sessionId: string;
  fileName: string;
  path: string;
  dirty: boolean;
}

/** Lightweight mutation result for small state changes: the renderer applies
 *  the delta against its cached `VaultState` instead of receiving a rebuilt
 *  tree. `revision` matches the backend session revision after the mutation.
 * Native replies include all persistence status fields; legacy replies omit
 * those additive fields and retain the original delta contract. */
export type MutationDelta = Partial<
  Pick<VaultState, "statusRevision" | "dirty" | "readOnly" | "mirrorWarning" | "modifiedAt">
> &
  (
    | {
        kind: "favorite";
        revision: number;
        uuid: string;
        favorite: boolean;
        modified: string;
        size: number;
      }
    | { kind: "groupsExpanded"; revision: number; groups: Record<string, boolean> }
  );

/** Complete nonsecret display delta for one captured group subtree. */
export interface GroupExpansionResult {
  changed: number;
  delta: MutationDelta & { kind: "groupsExpanded"; groups: Record<string, boolean> };
}

/** One entry offered by the global-hotkey auto-type picker. */
export interface AutotypeCandidate {
  sessionId: string;
  uuid: string;
  title: string;
  username: string;
  /** Bounded raw display text supplied only for enabled picker columns. */
  url?: string;
  notes?: string;
  sequence?: string;
  comments?: string;
}

/** Origin remains explicit when the forced picker has no candidates. */
export interface AutoTypePickRequest {
  sessionId: string;
  requestId: string;
  candidates: AutotypeCandidate[];
}

export interface SelectedAutoTypeRequest {
  sessionId: string;
  requestId: string;
}

/** Cipher value reported for an open database. */
export type DatabaseCipher = "Aes256" | "Twofish" | "ChaCha20";

/** Ciphers SecPivot offers when rewriting a database. */
export type WritableDatabaseCipher = Exclude<DatabaseCipher, "Twofish">;

export type DatabaseKdf = "Aes" | "Argon2" | "Argon2id";
/** Exact KDBX u64 costs; strings preserve values beyond JS safe integers. */
export type KdfParameters =
  | { algorithm: "Aes"; rounds: string }
  | {
      algorithm: "Argon2" | "Argon2id";
      iterations: string;
      memoryBytes: string;
      parallelism: number;
      version: number;
    };

export interface KdfBenchmarkResult {
  parameters: KdfParameters;
  elapsedMs: number;
  targetMs: number;
  samples: number;
  targetReached: boolean;
}

/** Nonsecret, native lifetime-bound proposal; approval stages an unsaved edit. */
export interface KdfUpgradeOffer {
  token: string;
  fileName: string;
  parameters: KdfParameters;
  recommended: KdfParameters | null;
  readOnly: boolean;
}

/** Read-only native key-age assessment; no master password/keyfile content. */
export interface MasterKeyExpiryOffer {
  token: string;
  fileName: string;
  changedAt: string | null;
  recommended: boolean;
  required: boolean;
  forceOnce: boolean;
  readOnly: boolean;
  invalidRules: ("recommended" | "required")[];
}

/** Read-only storage settings of the open database. */
export interface DatabaseSettings {
  kdf: "Aes" | "Argon2" | "Argon2id";
  kdfParameters: KdfParameters;
  cipher: DatabaseCipher;
  compression: "None" | "Gzip";
  historyMaxItems: number | null;
  historyMaxSize: number | null;
  recycleBinEnabled: boolean;
  entryTemplatesGroup: string | null;
}

/** Partial database-settings write; omitted fields are kept, `null` resets. */
export interface DatabaseSettingsPatch {
  kdf?: "Aes" | "Argon2" | "Argon2id";
  kdfParameters?: KdfParameters;
  cipher?: WritableDatabaseCipher;
  compression?: "None" | "Gzip";
  historyMaxItems?: number | null;
  historyMaxSize?: number | null;
  recycleBinEnabled?: boolean | null;
  entryTemplatesGroup?: string | null;
}

/** Server-side security analysis; passwords never cross into the report. */
export interface SecurityReport {
  total: number;
  empty: string[];
  weak: WeakEntry[];
  duplicates: DuplicatePasswords[];
}

export interface WeakEntry {
  uuid: string;
  bits: number;
}

export interface DuplicatePasswords {
  count: number;
  uuids: string[];
}

/** One entry in a similar-password group (passwords never leave the session). */
export interface SimilarEntry {
  uuid: string;
  title: string;
  username: string;
}

/** A cluster of entries whose passwords are similar (at most two edits). */
export interface SimilarPasswordGroup {
  entries: SimilarEntry[];
}

/** Result of clearing every entry's stored history. */
export interface HistoryCleanResult {
  cleared: number;
  state: VaultState;
}

/** One expired entry for the maintenance view (no secrets). */
export interface ExpiredEntry {
  uuid: string;
  title: string;
  username: string;
  url: string;
  expires: string;
}

/** One password found in known breach data (HIBP k-anonymity check). */
export interface BreachFinding {
  uuid: string;
  title: string;
  username: string;
  count: number;
}

/** Result of `download_favicons` (KeePass "Download Favicons"). */
export interface FaviconReport {
  attempted: number;
  downloaded: number;
}

/** `favicon-progress` event payload emitted during a favicon download run. */
export interface FaviconProgress {
  /** Stable id of the vault whose download emitted this event. */
  sessionId: string;
  done: number;
  total: number;
}

export interface HibpProgress {
  sessionId: string;
  done: number;
  total: number;
}

export interface EntryInput {
  groupUuid: string;
  title: string;
  username: string;
  password: string;
  url: string;
  notes: string;
  totp?: string;
  /** ISO-8601 expiry datetime; empty/absent disables expiry. */
  expires?: string;
  /** Built-in KeePass icon index (0-68); `null` resets to the default icon,
   * and an absent value keeps the entry's current icon (custom favicons
   * survive content-only edits). */
  icon?: number | null;
  /** Existing database custom-icon UUID; mutually exclusive with `icon`.
   * Absent preserves the icon. Custom selection retains the built-in fallback. */
  customIcon?: string;
  /** Only with customIcon: absent preserves fallback; null clears it. */
  customIconFallback?: number | null;
  /** `#RRGGBB` background color; empty/absent clears it. */
  color?: string;
  /** Comma-separated tags; absent keeps the current tags, empty clears them. */
  tags?: string;
  customFields?: CustomField[];
  attachments?: AttachmentInput[];
}

/** Bulk import may supply quality metadata without changing ordinary edits. */
export interface ImportEntryInput extends EntryInput {
  /** Absent retains the KeePass default; non-password imports disable evaluation. */
  qualityCheck?: boolean;
  /** Creation-only metadata; ordinary entry edits preserve the stored flag. */
  favorite?: boolean;
}

/** Import-only relative names; entry.groupUuid is the captured destination base. */
export interface GroupPathImportInput {
  groupParts: string[];
  entry: ImportEntryInput;
}

/** Partial entry update applied to several entries at once (batch editing).
 * An absent field leaves every target entry untouched — passwords of
 * unchanged fields are never fetched or re-sent. */
export interface EntryPatch {
  title?: string;
  username?: string;
  password?: string;
  url?: string;
  notes?: string;
  /** TOTP seed to set; empty string clears the existing seed. */
  totp?: string;
  /** New ISO-8601 expiry; set `clearExpires` instead to remove it. */
  expires?: string;
  clearExpires?: boolean;
  /** Built-in KeePass icon index; set `clearIcon` instead to reset it. */
  icon?: number;
  /** Existing database custom icon; mutually exclusive with icon/clearIcon.
   * Each target keeps its independent built-in fallback. */
  customIcon?: string;
  clearIcon?: boolean;
  /** `#RRGGBB` background color; set `clearColor` instead to remove it. */
  color?: string;
  clearColor?: boolean;
  /** Comma-separated tags to set; an empty string clears all tags. */
  tags?: string;
}

export type EntryTagOperation = "add" | "remove";
export type EntryExpiryAction = "now" | "never";
export type EntryIconSelection =
  { kind: "builtIn"; index: number } | { kind: "custom"; uuid: string };
export interface EntryQuickEditResult {
  changed: number;
  state: VaultState;
}
export interface CustomIconOrigin {
  token: string;
  revision: number;
}
export interface CustomIconCatalogRow {
  uuid: string;
  name: string | null;
  lastModificationTime: string | null;
  currentReferences: number;
  historicalReferences: number;
  groupReferences: number;
}
export interface CustomIconCatalog extends CustomIconOrigin {
  icons: CustomIconCatalogRow[];
}
export interface CustomIconPreviews extends CustomIconOrigin {
  icons: Record<string, string>;
  unavailable: string[];
}
export interface CustomIconFile {
  path: string;
  name: string | null;
}
export interface CustomIconImportResult {
  uuids: string[];
  state: VaultState;
}
export type CustomIconExportDestination =
  | { kind: "file"; path: string }
  | { kind: "folder"; path: string; fallbackName: string }
  | { kind: "archive"; path: string; fallbackName: string };
export interface CustomIconExportResult {
  exported: number;
  failed: number;
}
export interface EntryTagResult {
  changed: number;
  state: VaultState;
}

/** Flags updated separately from stored fields (see `update_entry_flags`):
 *  `overrideUrl` absent = keep, empty string = clear, non-empty = set;
 *  `qualityCheck` absent = keep, present = set. */
export interface EntryFlags {
  overrideUrl?: string;
  qualityCheck?: boolean;
  /** `#RRGGBB` foreground color; absent = keep, empty string = clear. */
  foregroundColor?: string;
}

/** One logical editor submission. Edit requires an explicit UUID; optional
 * Auto-Type/flags preserve their values when omitted or null. */
export interface EntrySaveRequest {
  target: { mode: "create" } | { mode: "edit"; uuid: string };
  input: EntryInput;
  autoType?: EntryAutoTypeConfig | null;
  flags?: EntryFlags | null;
  websiteRules?: WebsiteRulesChange | null;
  linkedFields?: LinkedFieldsChange | null;
}

/** Omitted/null keeps policy; an explicit clear restores legacy matching. */
export type WebsiteRulesChange = { mode: "clear" } | { mode: "set"; rules: WebsiteRuleSet };

export interface EntrySaveResult {
  uuid: string;
  state: VaultState;
}

/** Reorder one group among its ordinary siblings, preserving its parent. */
export type GroupReorder = "top" | "up" | "down" | "bottom";
/** Rearrange a captured entry batch in one parent's saved collection order. */
export type EntryReorder = "top" | "up" | "down" | "bottom";
export type GroupSort = "children" | "recursive";

export interface GroupInput {
  parentUuid: string | null;
  name: string;
  /** Built-in KeePass icon index; absent = default icon. */
  icon?: number;
}

/** Group metadata patch: `notes`/`tags` absent = keep, empty string = clear;
 *  `enableSearching` absent = keep, present = set. */
export interface GroupMeta {
  notes?: string;
  tags?: string;
  enableSearching?: boolean;
}

export type GroupSearchingChoice = "inherit" | "enabled" | "disabled";
export type GroupExpiryChange = { kind: "never" } | { kind: "at"; value: string };
export type GroupAutoTypeSequenceChange = { kind: "inherit" } | { kind: "override"; value: string };
export interface GroupAutoTypePropertiesPatch {
  enabled?: GroupSearchingChoice;
  sequence?: GroupAutoTypeSequenceChange;
}
export type GroupPropertyIconChange = { kind: "default" } | EntryIconSelection;

/** Tagged ancestors in root-to-parent order, preserving exact own-tag boundaries. */
export interface GroupInheritedTagSource {
  uuid: string;
  name: string;
  tags: string[];
}

/** Raw originating group properties, separate from navigation display fields. */
export interface GroupPropertyValues {
  uuid: string;
  name: string;
  notes: string | null;
  tags: string[];
  inheritedTags: GroupInheritedTagSource[];
  searchingSetting: boolean | null;
  expiryEnabled: boolean | null;
  expiry: string | null;
  autoTypeSetting: boolean | null;
  autoTypeSequence: string | null;
  searchingInherited: boolean;
  autoTypeInherited: boolean;
  autoTypeInheritedSequence: string;
  iconIndex: number | null;
  customIcon: string | null;
  customData: CustomDataEntry[];
}

export interface GroupPropertiesOffer extends CustomIconOrigin {
  group: GroupPropertyValues;
}

/** Literal configuration suggestions and effective sequence for the originating group. */
export interface AutoTypeSequenceSuggestions {
  revision: number;
  groupUuid: string;
  groupSequence: string;
  sequences: string[];
}

/** Omitted fields keep their native values, including dormant expiry dates. */
export interface GroupPropertiesPatch {
  name?: string;
  notes?: string;
  tags?: string[];
  searching?: GroupSearchingChoice;
  expiry?: GroupExpiryChange;
  autoType?: GroupAutoTypePropertiesPatch;
  icon?: GroupPropertyIconChange;
  /** Exact existing custom-data keys to remove; other items retain their raw values. */
  customDataRemove?: string[];
}

/** One normalized import row produced by the backend import parsers. */
export interface ImportRow {
  qualityCheck?: boolean;
  favorite?: boolean;
  group: string;
  title: string;
  username: string;
  password: string;
  url: string;
  notes: string;
  totp?: string;
  customFields: CustomField[];
}

export interface TotpCode {
  code: string;
  /** `"totp"` (RFC 6238), `"hotp"` (RFC 4226 counter), or `"steam"` guard. */
  kind: "totp" | "hotp" | "steam";
  /** Seconds until this code expires (1..=period; 0 for HOTP). */
  validFor: number;
  /** Total period in seconds (usually 30; 0 for HOTP). */
  period: number;
  /** The moving factor that produced this code (HOTP only). */
  counter?: number;
}

export interface OtpCodeResult {
  code: TotpCode;
  state: VaultState | null;
}

/** One changed item (custom field / custom data key / attachment) in a
 * backend-computed history diff. */
export interface HistoryItemChange {
  name: string;
  change: "added" | "removed" | "modified";
}

/** Backend-computed per-field difference between one historical snapshot and
 * the entry's current state. Computed backend-side so the password and
 * protected custom-field values (never serialized to the renderer) still
 * take part; only change flags cross the wire. */
export interface HistoryDiff {
  autoType: boolean;
  overrideUrl: boolean;
  created: boolean;
  title: boolean;
  username: boolean;
  /** Whether the password text differs; values never leave the backend. */
  password: boolean;
  url: boolean;
  notes: boolean;
  expires: boolean;
  hasTotp: boolean;
  icon: boolean;
  color: boolean;
  foregroundColor: boolean;
  tags: boolean;
  favorite: boolean;
  qualityCheck: boolean;
  customFields: HistoryItemChange[];
  /** Native rule presence/content/protection changed; no rule values here. */
  websiteRules: boolean;
  linkedFields: boolean;
  customData: HistoryItemChange[];
  attachments: HistoryItemChange[];
}

/** Required native expectation; never reconstruct it from an index. */
export interface HistorySelection {
  index: number;
  selectionToken: string;
}

export type HistoryRuleSource = "version" | "current";

/** Exact optional native time metadata. Counts use decimal text to preserve
 * every representable native integer across the JSON/JavaScript boundary. */
export interface HistoryTimes {
  created: string | null;
  modified: string | null;
  accessed: string | null;
  expiry: string | null;
  expiresEnabled: boolean | null;
  usageCount: string | null;
  locationChanged: string | null;
}

export interface HistoryVersion extends HistorySelection {
  hasAutoType: boolean;
  hasOverrideUrl: boolean;
  times: HistoryTimes;
  /** Current counterpart captured by the same native history read. */
  currentTimes: HistoryTimes;
  /** Exact nullable colors retained from the same native comparison read. */
  foregroundColor: string | null;
  currentForegroundColor: string | null;
  currentColor: string | null;
  linkedFields?: LinkedFieldSet;
  modified: string | null;
  title: string;
  username: string;
  url: string;
  notes: string;
  expires: string | null;
  /** Whether this snapshot carried a TOTP seed. */
  hasTotp: boolean;
  /** The snapshot has a non-empty password; the value never reaches the renderer. */
  hasPassword: boolean;
  /** Managed policy presence only; policy values remain native. */
  hasWebsiteRules?: boolean;
  /** Raw built-in index, including the independent fallback below a custom UUID. */
  icon?: number;
  /** UUID of the database custom icon the snapshot used, if any. */
  customIcon?: string;
  tags?: string;
  /** `#RRGGBB` background color the snapshot carried, if any. */
  color?: string;
  favorite: boolean;
  qualityCheck: boolean;
  customData?: CustomDataEntry[];
  customFields: CustomField[];
  attachments: AttachmentInfo[];
  diff: HistoryDiff;
}

/** Exact native properties: null, empty strings and association order survive.
 * Literal values are read only after an explicit view action. */
export interface HistoryEntryProperties {
  autoType: {
    enabled: boolean;
    defaultSequence: string | null;
    dataTransferObfuscation: 0 | 1;
    associations: { window: string; sequence: string }[];
  } | null;
  overrideUrl: string | null;
}

export interface HistoryEntryPropertyPair {
  version: HistoryEntryProperties;
  current: HistoryEntryProperties;
}

/** One vault-wide change event on the change timeline: a transition between
 * two consecutive snapshots of an entry (or the newest snapshot → current).
 * `title`/`username` are the values as of after the change; `diff` compares
 * the older side with the newer side. No secrets cross the wire. */
export interface ChangeTimelineEvent {
  uuid: string;
  title: string;
  username: string;
  /** ISO timestamp of the change (last modification of the newer side). */
  time: string;
  diff: HistoryDiff;
}

/** Names-only native history events; current entry metadata stays in the snapshot. */
export interface HistoryEventChange {
  kind:
    | "title"
    | "username"
    | "password"
    | "url"
    | "notes"
    | "icon"
    | "qualityCheck"
    | "expires"
    | "foregroundColor"
    | "backgroundColor"
    | "tags"
    | "overrideUrl"
    | "uuid"
    | "autoType"
    | "customField"
    | "attachment"
    | "customData"
    | "organization";
  name: string | null;
  change: "added" | "removed" | "modified";
}
export interface HistoryEventFindEvent {
  entryId: string;
  /** Earliest retained version is zero; repeated timestamps remain distinct. */
  ordinal: number;
  /** Exact UTC date with nine fractional digits; display may format to seconds. */
  time: string;
  created: boolean;
  changes: HistoryEventChange[];
}
export interface HistoryEventFindResult {
  revision: number;
  events: HistoryEventFindEvent[];
}

/** Byte-size breakdown of everything an entry stores, following the KeePass
 *  official client's `PwEntry.GetSize()` accounting. */
export interface EntryStorage {
  /** Field values plus entry metadata (Auto-Type, OverrideURL, tags,
   *  custom data) and the fixed object overhead. */
  fields: number;
  /** Attachment names (UTF-16) + payload bytes + per-item overhead. */
  attachments: number;
  /** All historical snapshots, recursively sized like KeePass. */
  history: number;
  /** `fields + attachments + history` — identical to `VaultEntry.size`. */
  total: number;
}

export interface OpenVaultRequest {
  path: string;
  password: string;
  /** Optional keyfile path; only meaningful in the Tauri runtime. */
  keyfile?: string;
}

export interface CreateVaultRequest {
  path: string;
  password: string;
  kdf: string;
  cipher: string;
  compression: string;
  /** Optional keyfile path; only meaningful in the Tauri runtime. */
  keyfile?: string;
}

/** S3 object listed by the remote browser (`s3_list_objects`). */
export interface RemoteObject {
  key: string;
  size: number;
  modified?: string;
}

/** Remote save semantics: `memory` uploads back through the configured
 * transport; `local` also mirrors the file under
 * `Storage/remote/<kind>/<sanitized profile name>` with rotated backups. */
export type RemoteMode = "memory" | "local";

export const ROOT_GROUP_NAME = "Root";
/** Explicit native XML scope; IDs are captured when the export dialog opens. */
export type XmlExportScope =
  { kind: "all" } | { kind: "group"; uuid: string } | { kind: "entries"; uuids: string[] };

/** Metadata-only transaction journal stored inside the encrypted database. */
export interface DatabaseChangeRecord {
  id: string;
  batchId: string;
  time: string;
  objectType: "entry" | "group" | "database" | "icon";
  objectId: string | null;
  name: string;
  action: "created" | "modified" | "moved" | "deleted" | "restored";
  changes: string[];
}
export interface DatabaseChangeLog {
  revision: number;
  records: DatabaseChangeRecord[];
}
export type DatabaseChangeDisplayRow = DatabaseChangeRecord & { locatable: boolean };
