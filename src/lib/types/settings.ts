import type { ThemeColors } from "./theme";
import type { AdvancedSearchQuery } from "$lib/utils/entry-search";
import type { LastUsedSearchOptions } from "$lib/utils/advanced-search-options";

export type ThemeMode = "dark" | "light" | "liquid-dark" | "liquid-light" | "custom";
export type WindowEffect = "off" | "acrylic" | "mica";
export type Language = "en" | "zh-CN";
export type Kdf = "Argon2id" | "Argon2" | "Aes";
export type Cipher = "Aes256" | "ChaCha20";
export type Compression = "None" | "Gzip";
export type RemoteKind = "s3" | "webdav";
export type SecuritySettingsSection = "lock" | "clipboard" | "masterKey" | "saving";
export type RemoteProfilePath = `${RemoteKind}/${string}`;

export interface SavedSearch {
  name: string;
  query: AdvancedSearchQuery;
}

export interface PasswordGeneratorSettings {
  /** Profile name; absent on the built-in default. */
  name?: string;
  length: number;
  includeUpper: boolean;
  includeLower: boolean;
  includeDigits: boolean;
  includeSymbols: boolean;
  excludeSimilar: boolean;
  excludeAmbiguous: boolean;
  /** Replaces the built-in character classes entirely when non-empty. */
  customCharset?: string;
  /** Characters removed from every pool. */
  excludeChars?: string;
  /** Each character must appear at least once in the result. */
  requiredChars?: string;
  /** KeePass-style pattern (`u`/`l`/`d`/`s`/`a`, other chars literal). */
  pattern?: string;
}

export interface EntryDuplicationSettings {
  extendTitle: boolean;
  createFieldReferences: boolean;
  copyHistory: boolean;
}

export interface DatabaseDefaults {
  /** KeePass Defaults.Duplication; also used as the next dialog's defaults. */
  duplication: EntryDuplicationSettings;
  /** KeePass Defaults.RecycleBinCollapse; applies only to newly created bins. */
  recycleBinCollapse: boolean;
  kdf: Kdf;
  cipher: Cipher;
  compression: Compression;
  generator: PasswordGeneratorSettings;
  /** Named generator profiles selectable for new entries. */
  generatorProfiles: PasswordGeneratorSettings[];
  /** Default file extension (no leading dot) for "另存为" and as the backup fallback. */
  fileExtension: string;
  /** KeePass Defaults.FileSaveAsDirectory; desktop database picker hints only. */
  fileSaveAsDirectory: string;
  /** KeePass Defaults.ExportPostOpen; local desktop exports only. */
  exportPostOpen: boolean;
  /** KeePass Defaults.ExportPostShow; reveal a completed local desktop export. */
  exportPostShow: boolean;
  /** KeePass Defaults.ExportParentGroups; preserve ancestors of scoped XML exports. */
  exportParentGroups: boolean;
  /** KeePass Defaults.ExportMasterKeySpec; only applies to encrypted KDBX exports. */
  exportMasterKeySpec: boolean;
}

export interface LocalBackupSettings {
  enabled: boolean;
  count: number;
  /** One portable filename; requires {timestamp}, supports {name}/{ext}. */
  template: string;
}

interface RemoteCommonSettings {
  /** Optional key prefix (folder) used by the remote file browser. */
  prefix: string;
  /** Number of timestamped `.bak` backups kept beside the local file/remote; 0 disables. */
  backupCount: number;
  /** Backup file name template. Placeholders: `{name}` (file stem),
   * `{timestamp}` (`YYYYMMDDHHmmssSSS`), `{ext}` (original extension). */
  backupTemplate: string;
}

/** One S3-compatible object-storage configuration. */
export interface RemoteS3Settings extends RemoteCommonSettings {
  kind: "s3";
  endpoint: string;
  region: string;
  bucket: string;
  accessKey: string;
  secretKey: string;
}

/** One WebDAV configuration. `endpoint` is the WebDAV base URL; access
 * credentials are sent as HTTP Basic auth. */
export interface RemoteWebDavSettings extends RemoteCommonSettings {
  kind: "webdav";
  endpoint: string;
  accessKey: string;
  secretKey: string;
}

/** A profile stores exactly one transport shape; the `kind` discriminant
 * prevents one configuration from carrying both S3 and WebDAV fields. */
export type RemoteSettings = RemoteS3Settings | RemoteWebDavSettings;

/** One named remote configuration. Names are unique within their transport,
 * producing canonical paths such as `s3/config_1` and `webdav/config_1`. */
export interface RemoteProfile {
  name: string;
  settings: RemoteSettings;
}

export interface SecuritySettings {
  autoLockMinutes: number;
  /** Session-wide input inactivity; Windows only, seconds, 0 disables. */
  lockAfterGlobalSeconds: number;
  exitInsteadOfLockingAfterTime: boolean;
  alwaysExitInsteadOfLocking: boolean;
  clipboardClearSeconds: number;
  /** Ask Windows to exclude copies from clipboard history and cloud sync. */
  clipboardNoPersist: boolean;
  /** Attach KeePass' ignore marker for cooperating clipboard viewers. */
  useClipboardViewerIgnoreFormat: boolean;
  minimizeToTray: boolean;
  /** Lock the vault when the main window is hidden to the system tray
   *  (KeePass Security → "Lock workspace when minimizing to tray"). Only
   *  meaningful while `minimizeToTray` is enabled. */
  lockOnMinimizeToTray: boolean;
  clearOnLock: boolean;
  /** Clear only our copied content after an approved desktop exit; default on. */
  clipboardClearOnExit: boolean;
  lockAfterAction: boolean;
  lockOnFocusLoss: boolean;
  /** KeePass LockOnWindowMinimize; independent of focus loss and tray hiding. */
  lockOnWindowMinimize: boolean;
  lockOnSessionSwitch: boolean;
  lockOnSuspend: boolean;
  lockOnRemoteControlChange: boolean;
  /** Default expiry for newly created entries, in days. `0` = never expire,
   *  matching KeePass "By default, new entries expire in the following number
   *  of days". Applied by the editor when opening create mode. */
  defaultExpireDays: number;
  /** Persist the database immediately after an entry edit/create is saved
   *  (KeePass Options → Advanced → Start and Exit). Default off: edits stay
   *  in the session as a manual save. */
  autoSaveAfterEdit: boolean;
  /** KeePass AceCloseDb.AutoSave: save before close/lock/exit, default off. */
  autoSaveOnClose: boolean;
  /** KeePass: skip manual repetition while the master password is visible. */
  repeatPasswordOnlyWhenHidden: boolean;
  /** KeePass AceHiding; visibility booleans contain no password data. */
  rememberHidingPasswordsMain: boolean;
  hidePasswordsMain: boolean;
  separateHidingSettings: boolean;
  hideInEntryWindow: boolean;
  unhideEmptyData: boolean;
  unhideButtonAlsoUnhidesSource: boolean;
  /** KeePass AceSecurity.KeyTransformWeakWarning, default on. */
  keyTransformWeakWarning: boolean;
  /** KeePass AceSecurity.MasterKeyTries: attempts per credential prompt, default 3. */
  masterKeyTries: number;
  /** KeePass XML duration or UTC cutoff; empty disables the global rule. */
  masterKeyExpiryRec: string;
  masterKeyExpiryForce: string;
  /** Minimize the main window after the workspace locks (KeePass
   * `MinimizeAfterLocking`, default on). */
  minimizeAfterLocking: boolean;
  /** Flash the expired-entries reminder after opening a vault (KeePass
   * `AceOpenDb.ShowExpiredEntries`, default on). */
  showExpiredOnOpen: boolean;
  /** Entries expiring within this many days count as "soon" in the
   * open-reminder (KeePass `ExpirySoonDays`, default 7). */
  expirySoonDays: number;
  /** Keep the master password in the OS credential store for Windows Hello unlock. */
  rememberPassword: boolean;
  /** Exclude the main window from screenshots/recordings while a vault is open (Windows WDA_EXCLUDEFROMCAPTURE). Default off — opt-in from the welcome page. */
  screenCaptureGuard: boolean;
}

export interface DensitySettings {
  /** Entry-table row height in px; applied via `--entry-row-height` so CSS
   *  renders exactly the set value (narrow rows floor at 36px). */
  entryRowHeight: number;
  groupGap: number;
  groupPaddingY: number;
  groupIndent: number;
  groupRadius: number;
  showGroupIcon: boolean;
  showGroupChevron: boolean;
}

/** One entry-table column's persisted state (KeePass-style list). `id` is a
 *  built-in column id ("title", "username", "password", "url", "totp",
 *  "notes", "tags", "created", "modified", "expires", "size", "historyCount",
 *  "attachmentCount", "autoTypeEnabled", "overrideUrl", "uuid") or
 *  `custom:<field name>` for entry custom fields. `width` is px; the "title"
 *  column uses `0` as an auto sentinel (frontend resolves it to the default
 *  column width). Mirrors `EntryColumnState` in `src-tauri/src/config.rs`. */
export interface EntryColumnState {
  id: string;
  visible: boolean;
  width: number;
}

/** User-resizable pane widths of the main view, remembered across restarts. */
export interface PanelWidths {
  group: number;
  detail: number;
  /** URL column; floor is header chars × 10px + 10px ("网址" → 30).
   *  Kept in sync with the "url" entry column's width for legacy configs. */
  urlCol: number;
}

/** Per-item visibility for secondary toolbar/window actions.
 *  `true` = show directly on the main toolbar (or window chrome);
 *  `false` = collect inside the More menu (or hidden for window buttons). */
export interface ToolbarItemVisibility {
  newEntry: boolean;
  save: boolean;
  saveAs: boolean;
  lock: boolean;
  toggleDetail: boolean;
  securityReport: boolean;
  similarPasswords: boolean;
  hibpCheck: boolean;
  importMenu: boolean;
  exportMenu: boolean;
  expiredEntries: boolean;
  clearHistory: boolean;
  dbSettings: boolean;
  appSettings: boolean;
  windowMinimize: boolean;
  windowMaximize: boolean;
  windowClose: boolean;
}

/** All toolbar button ids that participate in global ordering (moreMenu is always visible, not in visibility map). */
export type ToolbarButtonId =
  | "newEntry"
  | "save"
  | "saveAs"
  | "lock"
  | "toggleDetail"
  | "securityReport"
  | "similarPasswords"
  | "hibpCheck"
  | "expiredEntries"
  | "clearHistory"
  | "importMenu"
  | "exportMenu"
  | "dbSettings"
  | "appSettings"
  | "moreMenu"
  | "windowMinimize"
  | "windowMaximize"
  | "windowClose";

/** Ordered toolbar ids for the configurable right side (legacy alias). */
export type ToolbarRightId =
  | "toggleDetail"
  | "securityReport"
  | "similarPasswords"
  | "hibpCheck"
  | "expiredEntries"
  | "clearHistory"
  | "importMenu"
  | "exportMenu"
  | "dbSettings"
  | "appSettings";

export interface CustomTheme {
  name: string;
  colors: ThemeColors;
}

/** KeePass MainWindow.EscAction; desktop window actions are explicit. */
export type EscapeAction = "none" | "lock" | "minimize" | "minimizeToTray" | "exit";
export type ListGroupingMode = "auto" | "on" | "off";
export type DetailPanePosition = "right" | "bottom";

/** Remember main-window sorting by stable column ID, independently of column order. */
export interface EntryListSorting {
  column: string;
  direction: "asc" | "desc";
  databaseOrder: boolean;
}

export type FontSizeUnit = "px" | "pt";

/** Optional compact UI/password presentation using local fonts. */
export interface DisplayFont {
  enabled: boolean;
  family: "default" | "mono" | "sans" | "serif" | "custom";
  /** A bounded local family name, used only when family is custom. */
  customFamily: string;
  /** Zero follows the existing UI base size; units preserve compact CSS size. */
  size: number;
  sizeUnit: FontSizeUnit;
  bold: boolean;
  italic: boolean;
  underline: boolean;
  strikeout: boolean;
}

/** Local text-attachment presentation; zero size inherits the UI text size. */
export interface DataEditorFont {
  family: "default" | "mono" | "sans" | "serif" | "custom";
  customFamily: string;
  size: number;
  sizeUnit: FontSizeUnit;
  bold: boolean;
  italic: boolean;
  underline: boolean;
  strikeout: boolean;
}

export interface GeneralSettings {
  language: Language;
  theme: ThemeMode;
  themeColors: ThemeColors;
  customPresets: ThemeColors[];
  customThemes: CustomTheme[];
  density: DensitySettings;
  showDescriptions: boolean;
  /** Native list-only public-field projection; password values remain masked. */
  entryListShowDerefData: boolean;
  entryListShowDerefDataAsync: boolean;
  entryListShowDerefDataAndRefs: boolean;
  /** KeePass UI.OptimizeForScreenReader; system detection is an independent OR. */
  optimizeForScreenReader: boolean;
  /** Confirm newer current-major KDBX versions; never enables unsupported formats. */
  showDbOpenUnkVerDialog: boolean;
  /** KeePass UI.ShowCmdUriConfirmDialog; confirm an explicit URL command override. */
  showCmdUriConfirmDialog: boolean;
  showRefPPlhConfirmDialog: boolean;
  dataEditorWordWrap: boolean;
  dataEditorFont: DataEditorFont;
  standardFont: DisplayFont;
  passwordFont: DisplayFont;
  fontSizes: {
    base: number;
    secondary: number;
    cardTitle: number;
    cardPreview: number;
  };
  windowEffect: WindowEffect;
  windowOpacity: number;
  /** Keep the main window above other windows (KeePass Interface option).
   *  Applied live through the Tauri `set_always_on_top` command. */
  alwaysOnTop: boolean;
  /** KeePass MainWindow.MinimizeAfterAutoType; after completed replay, Windows only. */
  minimizeAfterAutoType: boolean;
  /** Unhandled plain Escape in the main window; KeePass default is lock. */
  escapeAction: EscapeAction;
  /** KeePass MainWindow.DropToBackAfterClipboardCopy; Windows, default off. */
  dropToBackAfterClipboardCopy: boolean;
  /** Windows copy follow-up, preferred over dropping behind other windows. */
  minimizeAfterClipboardCopy: boolean;
  /** KeePass AceTrayIcon; Windows live tray, all default off. */
  traySingleClickDefault: boolean;
  trayGrayIcon: boolean;
  trayShowOnlyIfTrayed: boolean;
  rememberLastDatabase: boolean;
  /** Automatically reload external changes, merging unsaved edits in memory. */
  autoReloadChangedFiles: boolean;
  /** KeePass UI.ShowDbMntncResultsDialog; status feedback remains enabled. */
  showDbMaintenanceResultsDialog: boolean;
  /** KeePass UI.ShowImportStatusDialog; indeterminate status during import. */
  showImportStatusDialog: boolean;
  /** KeePass UI.ShowAdvAutoTypeCommands; fixed advanced credential recipes. */
  showAdvAutoTypeCommands: boolean;
  /** Supported AceAutoTypeCtxFlags; title mandatory, password column excluded. */
  autoTypeCtxFlags: number;
  /** Recent database capacity; zero disables recording. */
  recentFilesMax: number;
  recentFiles: string[];
  /** Readable display names for recent-file paths without a usable file name (Android content URIs). */
  recentFileNames: Record<string, string>;
  /** Main-window size remembered from the user's resize; the welcome screen uses a smaller fixed size. */
  windowWidth: number;
  windowHeight: number;
  panelWidths: PanelWidths;
  /** KeePass SideBySide/Default layouts; preserve SecPivot's right-side default. */
  detailPanePosition: DetailPanePosition;
  /** Independent bottom-pane height; resizing never changes the right-pane width. */
  detailPaneHeight: number;
  /** Toolbar control buttons show icons only; button names appear in hover tooltips. */
  iconOnlyButtons: boolean;
  /** KeePass DisableSaveIfNotModified; clean manual saves are allowed by default. */
  disableSaveIfNotModified: boolean;
  /** KeePass HideCloseDatabaseButton; multiple databases always expose the toolbar action. */
  hideCloseDatabaseButton: boolean;
  /** Collect lower-frequency toolbar actions in a shared More menu (legacy, kept for migration). */
  toolbarOverflowMenu: boolean;
  /** Per-item visibility for secondary actions (toolbar + window controls). */
  toolbarItems: ToolbarItemVisibility;
  /** Ordered ids for the right toolbar group; controls sort order on the main toolbar (legacy right-only). */
  toolbarOrder: ToolbarRightId[];
  /** Ids after which a vertical divider is rendered on the toolbar (legacy right-only). */
  toolbarSeparators: ToolbarRightId[];
  /** Global ordered ids for all toolbar buttons (including left group and moreMenu); controls full sort order. */
  toolbarFullOrder: ToolbarButtonId[];
  /** Per-button side assignment: 'left' or 'right' (moreMenu follows its position in fullOrder but still renders as More button). */
  toolbarSides: Record<ToolbarButtonId, "left" | "right">;
  /** Global separators: ids after which a vertical divider is rendered (applies within the same side group). */
  toolbarFullSeparators: ToolbarButtonId[];
  /** Persisted one-shot marker; legacy configs omit it and normalized configs keep it true. */
  toolbarDividerMigrationDone: boolean;
  /** KeePass MainWindow.ToolBar.Show; retain navigation/search/window chrome when folded. */
  showToolbar: boolean;
  /** Whether clicking an entry automatically shows the detail panel. */
  showDetailOnSelect: boolean;
  /** Type-to-search: typing a printable character that matches no shortcut
   *  focuses the search box and seeds the character. Default on. */
  focusSearchOnType: boolean;
  /** KeePass QuickFindExcludeExpired; advanced searches keep their own filters. */
  quickFindExcludeExpired: boolean;
  /** KeePass quick-find focus preferences; all default off. */
  focusResultsAfterQuickFind: boolean;
  /** KeePass window opening/start preferences; default off. */
  minimizeAfterOpeningDatabase: boolean;
  startMinimizedAndLocked: boolean;
  focusQuickFindOnRestore: boolean;
  focusQuickFindOnUntray: boolean;
  /** KeePass QuickFindSearchInPasswords; passwords stay backend-owned. */
  quickFindSearchInPasswords: boolean;
  /** KeePass QuickFindDerefData; expand supported read-only field references. */
  quickFindDerefData: boolean;
  /** KeePass ShowEntriesOfSubGroups; ordinary group browsing, default off. */
  showEntriesOfSubGroups: boolean;
  /** Render the full entry-table column grid on narrow screens too. */
  mobileColumns: boolean;
  /** Entry-table column layout (visible + px width per column id). */
  entryColumns: EntryColumnState[];
  /** Persisted ordinary list sorting; native report ordering stays separate. */
  entryListSorting: EntryListSorting;
  /** Named advanced-search queries. */
  savedSearches: SavedSearch[];
  /** KeePass LastUsedProfile purpose; only field code and switches persist. */
  lastUsedSearchOptions: LastUsedSearchOptions;
  /** Legacy separator flag; normalized from listGrouping for old consumers. */
  showGroupSeparators: boolean;
  /** KeePass ListGrouping; Auto groups virtual and subgroup views. */
  listGrouping: ListGroupingMode;
  /** KeePass EntrySelGroupSel; changes tree selection without replacing list scope. */
  entrySelGroupSel: boolean;
  /** Font color for the subgroup separator line (hex, empty = --text-muted). */
  groupSeparatorColor: string;
  /** Alternating row background in the entry table (KeePass
   * `EntryListAlternatingBgColors`). */
  alternatingRowColors: boolean;
  /** Empty uses the theme; custom #RRGGBB / #RRGGBBAA maps the official color. */
  alternatingRowColor: string;
  /** Fit visible columns equally on list/window changes (default off). */
  entryListAutoResizeColumns: boolean;
  /** Draw connector lines in the group tree (KeePass `TreeViewShowLines`). */
  groupTreeLines: boolean;
  /** Show the full vault file path in the window title (KeePass
   * `ShowFullPathInTitle`). */
  showFullPathInTitle: boolean;
  /** Clicking an entry URL copies it instead of opening the browser (KeePass
   * `CopyUrlsInsteadOfOpening`). */
  copyUrlsInsteadOfOpening: boolean;
}

/** 快捷键 section: the global auto-type hotkey plus app-window shortcuts
 *  for common actions. Mirrors `KeyboardSettings` in `src-tauri/src/config.rs`. */
export interface KeyboardSettings {
  /** Global auto-type hotkey (accelerator syntax, e.g. "Ctrl+Shift+A"); empty disables it. */
  autoTypeGlobal: string;
  /** Global password-only matching hotkey; empty disables it. */
  autoTypePasswordGlobal: string;
  /** Global auto-type for the current main-window selection; empty disables it. */
  autoTypeSelectedGlobal: string;
  /** Global TCATO summon hotkey: opens the overlay for the entry uniquely matching the foreground window; empty disables it. */
  tcatoSummonGlobal: string;
  /** Global show-window hotkey: brings the main window to front (KeePass
   *  `HotKeyShowWindow`, default Ctrl+Alt+K); empty disables it. */
  showWindowGlobal: string;
  /** Native menu of entries from all open databases (KeePass HotKeyEntryMenu).
   * Empty disables it. */
  entryMenuGlobal: string;
  /** App-window shortcuts: action id → accelerator. An absent key or empty value means unbound. */
  shortcuts: Record<string, string>;
}

/** KeePassHttp browser bridge. The loopback server runs only while enabled;
 * association keys are session-held and wiped on vault lock. */
export interface BridgeSettings {
  enabled: boolean;
}

/** KeePassRPC (Kee 4.x) bridge. Loopback-only server; SRP keys are
 * session-held, and the side-channel password is shown once per connection. */
export interface RpcSettings {
  enabled: boolean;
  /** Keep SRP session keys across a vault lock so the extension reconnects
   * without re-authorizing (official KeePassRPC behavior). */
  keepSessionAfterLock: boolean;
  /** Match the Domain tier by registrable domain (PSL) instead of strict
   * host/subdomain. Enables the official KeePassRPC behavior where sibling
   * hosts under one domain (e.g. `account.aliyun.com` / `passport.aliyun.com`
   * under `aliyun.com`) all match an entry. */
  matchByRegistrableDomain: boolean;
  /** SRP session-key lifetime in seconds, counted from the most recent vault
   *  unlock (each unlock resets it). `0` (default) = never expire. */
  sessionTimeoutSecs: number;
}

/** Favicon download behavior ("Download Favicons").
 *  Mirrors `FaviconSettings` in `src-tauri/src/config.rs`. */
export interface FaviconSettings {
  /** How many distinct hosts may be fetched at once (1-16, default 8). */
  concurrency: number;
  /** Persist the database right after applying downloaded icons. Off by
   * default: icons apply to the open session and the vault is left dirty
   * for a manual save. */
  autoSave: boolean;
}

/** One KeePass `AceUrlSchemeOverride`: a scheme → command/URL mapping. */
export interface UrlSchemeOverride {
  enabled: boolean;
  /** URI scheme without the trailing `:` (e.g. `http`, `ssh`, `kdbx`). */
  scheme: string;
  /** Target URL or `cmd://` command line; supports KeePass placeholders. */
  urlOverride: string;
}

/** KeePass automatic window matching, also consumed by TCATO summon. */
export interface AutoTypeMatchingSettings {
  matchTitle: boolean;
  matchUrl: boolean;
  matchHost: boolean;
  matchTags: boolean;
  normalizeDashes: boolean;
  allowExpired: boolean;
  alwaysShowSelection: boolean;
}

/** KeePass `Tools → Options → Integration → URL Overrides`. The built-in
 *  table is code-defined (27 entries, each with a bit flag); only the enabled
 *  bitmask and the user's overrides are persisted. */
export interface AutoTypeSafetySettings {
  /** KeePass defaults: false/false/false/empty. */
  allowInterleaved: boolean;
  cancelOnWindowChange: boolean;
  cancelOnTitleChange: boolean;
  abortOnWindows: string[];
}

/** KeePass `AceIntegration` proxy settings (`ProxyType`, `ProxyAddress`,
 *  `ProxyPort`, `ProxyAuthType`, `ProxyUserName`, `ProxyPassword`).
 *  `mode`: none | system (default) | manual.
 *  `authType`: none | default | manual | auto (upgrade default; resolves like
 *  KeePass to manual when a user/password exists, else default).
 *  `password` is stored protected, masked over IPC, and blank means keep. */
export type ProxyMode = "none" | "system" | "manual";
export type ProxyAuthType = "none" | "default" | "manual" | "auto";

export interface ProxySettings {
  mode: ProxyMode;
  address: string;
  port: string;
  authType: ProxyAuthType;
  userName: string;
  password: string;
}

export interface IntegrationSettings {
  /** KeePass CheckCtrlAltA: warn about Polish AltGr+A; default enabled. */
  checkHotKeys: boolean;
  /** KeePass AceIntegration window matching, shared with the TCATO summon flow. */
  autoTypeMatching: AutoTypeMatchingSettings;
  autoTypeSafety: AutoTypeSafetySettings;
  /** -1: official 35ms default; global 0: 1ms. Inline DELAY=0 stays zero. */
  autoTypeInterKeyDelay: number;
  /** KeePass sender-thread keyboard layout adjustment, default enabled on Windows. */
  autoTypeAdjustKeyboardLayout: boolean;
  /** KeePass drive-root keyfile suggestions; never selects or opens a file. */
  searchKeyFiles: boolean;
  /** Include removable drive roots; effective only while search is enabled. */
  searchKeyFilesOnRemovableMedia: boolean;
  /** Enables only the global template (KeePass `UrlOverrideEnabled`, default on). */
  urlOverrideEnabled: boolean;
  /** Single global template (KeePass `UrlOverride`); empty means use the entry URL. */
  urlOverride: string;
  /** Bitmask of enabled built-in overrides (KeePass `BuiltInOverridesEnabled`). */
  builtInOverridesEnabled: number;
  /** User overrides; evaluated after enabled built-ins, first match wins. */
  customOverrides: UrlSchemeOverride[];
  /** Outbound HTTP proxy (favicon, HIBP, S3/WebDAV), aligned with KeePass. */
  proxy: ProxySettings;
}

export interface AppSettings {
  localBackup: LocalBackupSettings;
  /** KeePass AceLogging.Enabled; only redacted native event templates are logged. */
  logging: { enabled: boolean };
  general: GeneralSettings;
  security: SecuritySettings;
  database: DatabaseDefaults;
  integration: IntegrationSettings;
  /** S3 and WebDAV configurations share one ordered collection but remain
   * separated by their discriminated `settings.kind`. */
  remoteProfiles: RemoteProfile[];
  /** Canonical active profile path, e.g. `s3/config_1`. */
  activeRemote: RemoteProfilePath;
  bridge: BridgeSettings;
  rpc: RpcSettings;
  keyboard: KeyboardSettings;
  favicon: FaviconSettings;
}
