import { writable, get } from "svelte/store";
import { normalizeListGrouping } from "$lib/utils/list-grouping";
import {
  DEFAULT_ENTRY_LIST_SORTING,
  normalizeEntryListSorting,
} from "$lib/utils/entry-list-sorting";
import { DEFAULT_SEARCH_OPTIONS, normalizeSearchOptions } from "$lib/utils/advanced-search-options";
import { SEARCH_FIELD_SCOPES, normalizeSearchFieldSelection } from "$lib/utils/entry-search";
import { invoke } from "@tauri-apps/api/core";
import type {
  AppSettings,
  LocalBackupSettings,
  GeneralSettings,
  SecuritySettings,
  DatabaseDefaults,
  RemoteSettings,
  RemoteS3Settings,
  RemoteWebDavSettings,
  RemoteProfile,
  RemoteKind,
  RemoteProfilePath,
  BridgeSettings,
  RpcSettings,
  KeyboardSettings,
  FaviconSettings,
  IntegrationSettings,
  ProxyMode,
  ProxyAuthType,
  ProxySettings,
  UrlSchemeOverride,
  EntryColumnState,
  PasswordGeneratorSettings,
  SavedSearch,
} from "$lib/types/settings";
import { DARK_THEME_COLORS, LIGHT_THEME_COLORS, type ThemeColors } from "$lib/types/theme";
import { KEYBOARD_ACTIONS } from "$lib/services/keyboard";
import { LatestPersistQueue } from "$lib/utils/latest-persist-queue";
import { normalizeMasterKeyTries } from "$lib/utils/master-key-attempts";
import { DEFAULT_DATA_EDITOR_FONT, normalizeDataEditorFont } from "$lib/utils/data-editor-settings";
import { DEFAULT_DISPLAY_FONT, normalizeDisplayFont } from "$lib/utils/display-font";
import { normalizeDatabaseSaveDirectory } from "$lib/utils/database-save-path";
import {
  DEFAULT_AUTOTYPE_CTX_FLAGS,
  normalizeAutoTypeCtxFlags,
} from "$lib/utils/autotype-picker-columns";
import { showTip } from "$lib/services/tips";
import { t } from "$lib/i18n";

export const PERSIST_DEBOUNCE_MS = 120;

export const RECENT_FILES_MAX = 12;

export function normalizeLocalBackup(
  source: Partial<LocalBackupSettings> | undefined,
  fallback?: LocalBackupSettings,
): LocalBackupSettings {
  const base = fallback ?? { enabled: false, count: 3, template: "{name}.{timestamp}.{ext}.bak" };
  const template = typeof source?.template === "string" ? source.template.trim() : base.template;
  return {
    enabled: typeof source?.enabled === "boolean" ? source.enabled : base.enabled,
    count: clampInt(typeof source?.count === "number" ? source.count : base.count, 1, 50, 3),
    template: template || "{name}.{timestamp}.{ext}.bak",
  };
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

/** Whether the app is running in a mobile (Android/iOS) web view. Tauri mobile
 * web views expose a mobile platform user-agent; the desktop webview does not
 * match these tokens. Used to hide desktop-only chrome (e.g. window controls)
 * on platforms that have no window concept. */
export function isMobile(): boolean {
  if (typeof navigator === "undefined") return false;
  return /Mobi|Android|iPhone|iPad|iPod/i.test(navigator.userAgent);
}

/** Android needs SAF for persistable document access; iOS is not shipped. */
export function isAndroid(): boolean {
  if (typeof navigator === "undefined") return false;
  return /Android/i.test(navigator.userAgent);
}

/** Default entry-table columns. `width: 0` on "title" is an auto sentinel
 *  (the frontend renders the default column width). Mirrors
 *  `default_entry_columns` in config.rs. */
export const DEFAULT_ENTRY_COLUMNS: EntryColumnState[] = [
  { id: "title", visible: true, width: 0 },
  { id: "username", visible: true, width: 120 },
  { id: "password", visible: true, width: 100 },
  { id: "url", visible: true, width: 180 },
  { id: "totp", visible: true, width: 96 },
  { id: "notes", visible: false, width: 160 },
  { id: "tags", visible: false, width: 120 },
  { id: "created", visible: false, width: 140 },
  { id: "modified", visible: false, width: 140 },
  { id: "expires", visible: false, width: 140 },
  { id: "size", visible: false, width: 80 },
  { id: "historyCount", visible: false, width: 70 },
  { id: "attachmentCount", visible: false, width: 90 },
  { id: "autoTypeEnabled", visible: false, width: 90 },
  { id: "overrideUrl", visible: false, width: 140 },
  { id: "uuid", visible: false, width: 280 },
];

/** Merge a persisted column list over the defaults: unknown ids (custom-field
 *  columns) survive, widths clamp to 30..=400 (title keeps its 0 auto
 *  sentinel). The persisted array order is the display order and is preserved;
 *  fallback columns missing from the source are appended at the end so newer
 *  defaults still appear. Mirrors `normalize_entry_columns` in config.rs. */
export function normalizeEntryColumns(
  source: EntryColumnState[] | undefined,
  fallback: EntryColumnState[] = DEFAULT_ENTRY_COLUMNS,
): EntryColumnState[] {
  if (!Array.isArray(source) || source.length === 0) {
    return fallback.map((c) => ({ ...c }));
  }
  const byId = new Map<string, EntryColumnState>();
  for (const col of source) {
    if (typeof col !== "object" || col === null) continue;
    const width =
      col.id === "title" && col.width === 0
        ? 0
        : clampInt(typeof col.width === "number" ? col.width : 120, 30, 400, 120);
    byId.set(String(col.id), {
      id: String(col.id),
      visible: typeof col.visible === "boolean" ? col.visible : true,
      width,
    });
  }
  for (const col of fallback) {
    if (!byId.has(col.id)) byId.set(col.id, { ...col });
  }
  return Array.from(byId.values());
}

export function defaultToolbarItems(): import("$lib/types/settings").ToolbarItemVisibility {
  const base = !isMobile();
  return {
    newEntry: true,
    save: true,
    saveAs: base,
    lock: true,
    toggleDetail: base,
    securityReport: base,
    similarPasswords: false,
    hibpCheck: false,
    importMenu: false,
    exportMenu: base,
    expiredEntries: false,
    clearHistory: false,
    dbSettings: false,
    appSettings: base,
    windowMinimize: true,
    windowMaximize: true,
    windowClose: true,
  };
}

export const DEFAULT_TOOLBAR_ORDER: import("$lib/types/settings").ToolbarRightId[] = [
  "toggleDetail",
  "securityReport",
  "similarPasswords",
  "hibpCheck",
  "expiredEntries",
  "clearHistory",
  "importMenu",
  "exportMenu",
  "dbSettings",
  "appSettings",
];

export const DEFAULT_TOOLBAR_SEPARATORS: import("$lib/types/settings").ToolbarRightId[] = [
  "toggleDetail",
  "expiredEntries",
  "clearHistory",
  "exportMenu",
];

export const DEFAULT_TOOLBAR_FULL_ORDER: import("$lib/types/settings").ToolbarButtonId[] = [
  "newEntry",
  "save",
  "saveAs",
  "lock",
  "toggleDetail",
  "securityReport",
  "similarPasswords",
  "hibpCheck",
  "expiredEntries",
  "importMenu",
  "exportMenu",
  "clearHistory",
  "dbSettings",
  "appSettings",
  "moreMenu",
  "windowMinimize",
  "windowMaximize",
  "windowClose",
];

export const DEFAULT_TOOLBAR_SIDES: Record<
  import("$lib/types/settings").ToolbarButtonId,
  "left" | "right"
> = {
  newEntry: "left",
  save: "left",
  saveAs: "left",
  lock: "left",
  toggleDetail: "right",
  securityReport: "right",
  similarPasswords: "right",
  hibpCheck: "right",
  expiredEntries: "right",
  clearHistory: "right",
  importMenu: "right",
  exportMenu: "right",
  dbSettings: "right",
  appSettings: "right",
  moreMenu: "right",
  windowMinimize: "right",
  windowMaximize: "right",
  windowClose: "right",
};

export const DEFAULT_TOOLBAR_FULL_SEPARATORS: import("$lib/types/settings").ToolbarButtonId[] = [
  "saveAs",
  "toggleDetail",
  "expiredEntries",
  "exportMenu",
  "dbSettings",
  "appSettings",
  "moreMenu",
];

export const DEFAULT_GENERAL_SETTINGS: GeneralSettings = {
  language: "zh-CN",
  theme: "dark",
  themeColors: { ...DARK_THEME_COLORS },
  customPresets: [],
  customThemes: [],
  density: {
    entryRowHeight: 30,
    groupGap: 2,
    groupPaddingY: 3,
    groupIndent: 12,
    groupRadius: 6,
    showGroupIcon: true,
    showGroupChevron: true,
  },
  showDescriptions: true,
  entryListShowDerefData: false,
  entryListShowDerefDataAsync: false,
  entryListShowDerefDataAndRefs: true,
  optimizeForScreenReader: false,
  showDbOpenUnkVerDialog: true,
  showCmdUriConfirmDialog: true,
  showRefPPlhConfirmDialog: true,
  dataEditorWordWrap: true,
  dataEditorFont: { ...DEFAULT_DATA_EDITOR_FONT },
  standardFont: { ...DEFAULT_DISPLAY_FONT },
  passwordFont: { ...DEFAULT_DISPLAY_FONT },
  fontSizes: { base: 14, secondary: 11, cardTitle: 13, cardPreview: 11 },
  windowEffect: "off",
  windowOpacity: 100,
  alwaysOnTop: false,
  minimizeAfterAutoType: false,
  escapeAction: "lock",
  dropToBackAfterClipboardCopy: false,
  minimizeAfterClipboardCopy: false,
  traySingleClickDefault: false,
  trayGrayIcon: false,
  trayShowOnlyIfTrayed: false,
  rememberLastDatabase: true,
  autoReloadChangedFiles: false,
  showDbMaintenanceResultsDialog: true,
  showImportStatusDialog: false,
  showAdvAutoTypeCommands: false,
  autoTypeCtxFlags: DEFAULT_AUTOTYPE_CTX_FLAGS,
  recentFiles: [],
  recentFilesMax: RECENT_FILES_MAX,
  recentFileNames: {},
  windowWidth: 1100,
  windowHeight: 720,
  panelWidths: { group: 200, detail: 300, urlCol: 200 },
  detailPanePosition: "right",
  detailPaneHeight: 220,
  iconOnlyButtons: false,
  disableSaveIfNotModified: false,
  hideCloseDatabaseButton: true,
  mobileColumns: false,
  toolbarOverflowMenu: isMobile(),
  toolbarItems: defaultToolbarItems(),
  toolbarOrder: [...DEFAULT_TOOLBAR_ORDER],
  toolbarSeparators: [...DEFAULT_TOOLBAR_SEPARATORS],
  toolbarFullOrder: [...DEFAULT_TOOLBAR_FULL_ORDER],
  toolbarSides: { ...DEFAULT_TOOLBAR_SIDES },
  toolbarFullSeparators: [...DEFAULT_TOOLBAR_FULL_SEPARATORS],
  toolbarDividerMigrationDone: true,
  showToolbar: true,
  showDetailOnSelect: true,
  focusSearchOnType: true,
  quickFindExcludeExpired: false,
  focusResultsAfterQuickFind: false,
  minimizeAfterOpeningDatabase: false,
  startMinimizedAndLocked: false,

  focusQuickFindOnRestore: false,
  focusQuickFindOnUntray: false,

  quickFindSearchInPasswords: false,
  quickFindDerefData: false,
  showEntriesOfSubGroups: false,
  entryColumns: DEFAULT_ENTRY_COLUMNS,
  entryListSorting: { ...DEFAULT_ENTRY_LIST_SORTING },
  savedSearches: [],
  lastUsedSearchOptions: { ...DEFAULT_SEARCH_OPTIONS },
  showGroupSeparators: true,
  listGrouping: "auto",
  entrySelGroupSel: true,
  groupSeparatorColor: "",
  alternatingRowColors: false,
  alternatingRowColor: "",
  entryListAutoResizeColumns: false,
  groupTreeLines: false,
  showFullPathInTitle: false,
  copyUrlsInsteadOfOpening: false,
};

export const DEFAULT_SECURITY_SETTINGS: SecuritySettings = {
  autoLockMinutes: 5,
  lockAfterGlobalSeconds: 0,
  exitInsteadOfLockingAfterTime: false,
  alwaysExitInsteadOfLocking: false,
  clipboardClearSeconds: 20,
  clipboardNoPersist: true,
  useClipboardViewerIgnoreFormat: true,
  minimizeToTray: true,
  lockOnMinimizeToTray: false,
  clearOnLock: true,
  clipboardClearOnExit: true,
  lockAfterAction: false,
  lockOnFocusLoss: false,
  lockOnWindowMinimize: false,
  lockOnSessionSwitch: false,
  lockOnSuspend: false,
  lockOnRemoteControlChange: false,
  defaultExpireDays: 0,
  autoSaveAfterEdit: false,
  autoSaveOnClose: false,
  repeatPasswordOnlyWhenHidden: true,
  rememberHidingPasswordsMain: false,
  hidePasswordsMain: true,
  separateHidingSettings: false,
  hideInEntryWindow: true,
  unhideEmptyData: false,
  unhideButtonAlsoUnhidesSource: false,
  keyTransformWeakWarning: true,
  masterKeyTries: 3,
  masterKeyExpiryRec: "",
  masterKeyExpiryForce: "",
  minimizeAfterLocking: true,
  showExpiredOnOpen: true,
  expirySoonDays: 7,
  rememberPassword: false,
  screenCaptureGuard: false,
};

export const DEFAULT_DATABASE_SETTINGS: DatabaseDefaults = {
  fileSaveAsDirectory: "",
  exportPostOpen: false,
  exportPostShow: false,
  exportParentGroups: false,
  exportMasterKeySpec: false,
  duplication: { extendTitle: true, createFieldReferences: false, copyHistory: true },
  recycleBinCollapse: false,
  kdf: "Argon2id",
  cipher: "Aes256",
  compression: "Gzip",
  generator: {
    length: 20,
    includeUpper: true,
    includeLower: true,
    includeDigits: true,
    includeSymbols: true,
    excludeSimilar: false,
    excludeAmbiguous: false,
  },
  generatorProfiles: [],
  fileExtension: "kdbx",
};

export const DEFAULT_S3_REMOTE_SETTINGS: RemoteS3Settings = {
  kind: "s3",
  endpoint: "https://s3.amazonaws.com",
  region: "us-east-1",
  bucket: "",
  accessKey: "",
  secretKey: "",
  prefix: "",
  backupCount: 3,
  backupTemplate: "{name}.{timestamp}.{ext}.bak",
};

export const DEFAULT_WEBDAV_REMOTE_SETTINGS: RemoteWebDavSettings = {
  kind: "webdav",
  endpoint: "",
  accessKey: "",
  secretKey: "",
  prefix: "",
  backupCount: 3,
  backupTemplate: "{name}.{timestamp}.{ext}.bak",
};

export const DEFAULT_REMOTE_PROFILES: RemoteProfile[] = [
  { name: "config_1", settings: DEFAULT_S3_REMOTE_SETTINGS },
  { name: "config_1", settings: DEFAULT_WEBDAV_REMOTE_SETTINGS },
];

export const DEFAULT_BRIDGE_SETTINGS: BridgeSettings = {
  enabled: false,
};

export const DEFAULT_RPC_SETTINGS: RpcSettings = {
  enabled: false,
  keepSessionAfterLock: true,
  matchByRegistrableDomain: false,
  sessionTimeoutSecs: 0,
};

/** App-window shortcuts start unbound; the panel shows the action's `default`
 *  accelerator until the user records a binding. */
export const DEFAULT_KEYBOARD_SETTINGS: KeyboardSettings = {
  autoTypeGlobal: "",
  autoTypePasswordGlobal: "",
  autoTypeSelectedGlobal: "",
  tcatoSummonGlobal: "",
  showWindowGlobal: "",
  entryMenuGlobal: "",
  shortcuts: {},
};

export const DEFAULT_FAVICON_SETTINGS: FaviconSettings = {
  concurrency: 8,
  autoSave: false,
};

export const DEFAULT_PROXY_SETTINGS: ProxySettings = {
  mode: "system",
  address: "",
  port: "",
  authType: "auto",
  userName: "",
  password: "",
};

/** KeePass proxy defaults: system proxy, automatic auth resolution. */
export function normalizeProxySettings(
  value: unknown,
  fallback: ProxySettings = DEFAULT_PROXY_SETTINGS,
): ProxySettings {
  const source =
    value && typeof value === "object" && !Array.isArray(value)
      ? (value as Partial<ProxySettings>)
      : {};
  const rawMode = typeof source.mode === "string" ? source.mode.trim().toLowerCase() : source.mode;
  const mode: ProxyMode =
    rawMode === "none" || rawMode === "system" || rawMode === "manual" ? rawMode : fallback.mode;
  const rawAuthType =
    typeof source.authType === "string" ? source.authType.trim().toLowerCase() : source.authType;
  const authType: ProxyAuthType =
    rawAuthType === "none" ||
    rawAuthType === "default" ||
    rawAuthType === "manual" ||
    rawAuthType === "auto"
      ? rawAuthType
      : fallback.authType;
  return {
    mode,
    address: (typeof source.address === "string" ? source.address : fallback.address).trim(),
    port: (typeof source.port === "string" ? source.port : fallback.port).trim(),
    authType,
    userName: (typeof source.userName === "string" ? source.userName : fallback.userName).trim(),
    // Preserve password whitespace exactly; only an empty string is the keep placeholder.
    password: typeof source.password === "string" ? source.password : fallback.password,
  };
}

export const DEFAULT_INTEGRATION_SETTINGS: IntegrationSettings = {
  autoTypeInterKeyDelay: -1,
  autoTypeAdjustKeyboardLayout: true,
  autoTypeSafety: {
    allowInterleaved: false,
    cancelOnWindowChange: false,
    cancelOnTitleChange: false,
    abortOnWindows: [],
  },
  checkHotKeys: true,
  autoTypeMatching: {
    matchTitle: true,
    matchUrl: false,
    matchHost: false,
    matchTags: false,
    normalizeDashes: true,
    allowExpired: false,
    alwaysShowSelection: false,
  },
  searchKeyFiles: true,
  searchKeyFilesOnRemovableMedia: false,
  urlOverrideEnabled: true,
  urlOverride: "",
  builtInOverridesEnabled: 0,
  customOverrides: [],
  proxy: DEFAULT_PROXY_SETTINGS,
};

export const DEFAULT_APP_SETTINGS: AppSettings = {
  localBackup: { enabled: false, count: 3, template: "{name}.{timestamp}.{ext}.bak" },
  logging: { enabled: false },
  general: DEFAULT_GENERAL_SETTINGS,
  security: DEFAULT_SECURITY_SETTINGS,
  database: DEFAULT_DATABASE_SETTINGS,
  integration: DEFAULT_INTEGRATION_SETTINGS,
  remoteProfiles: DEFAULT_REMOTE_PROFILES,
  activeRemote: "s3/config_1",
  bridge: DEFAULT_BRIDGE_SETTINGS,
  rpc: DEFAULT_RPC_SETTINGS,
  keyboard: DEFAULT_KEYBOARD_SETTINGS,
  favicon: DEFAULT_FAVICON_SETTINGS,
};

const hexColor = /^#[0-9a-fA-F]{6}$|^#[0-9a-fA-F]{8}$/;

/** Full `#RRGGBB` / `#RRGGBBAA` hex (also mirrored by the Rust `valid_hex`). */
export function isHexColor(value: string): boolean {
  return hexColor.test(value);
}

export function normalizeAutoTypeInterKeyDelay(value: unknown, fallback = -1): number {
  const valid = (candidate: unknown): candidate is number =>
    typeof candidate === "number" && Number.isInteger(candidate);
  const selected = valid(value) ? value : valid(fallback) ? fallback : -1;
  return Math.min(2147483647, Math.max(-1, selected));
}

function clampInt(value: number, min: number, max: number, fallback: number): number {
  if (typeof value !== "number" || Number.isNaN(value)) return fallback;
  return Math.min(max, Math.max(min, Math.round(value)));
}

function validHex(value: string, fallback: string): string {
  // An empty string is kept as-is so cleared inputs stay clear while the
  // user types a replacement (only non-empty invalid values fall back).
  return typeof value === "string" && (value === "" || isHexColor(value)) ? value : fallback;
}

/** Compact configurable capacity; invalid values preserve a valid caller fallback. */
export function normalizeRecentFilesMax(value: unknown, fallback = RECENT_FILES_MAX): number {
  const valid = (candidate: unknown): candidate is number =>
    typeof candidate === "number" &&
    Number.isInteger(candidate) &&
    candidate >= 0 &&
    candidate <= 100;
  return valid(value) ? value : valid(fallback) ? fallback : RECENT_FILES_MAX;
}

/** Trim, dedup (keep first occurrence), and cap the recent-files list. */
export function normalizeRecentFiles(files: unknown, maxItemCount = RECENT_FILES_MAX): string[] {
  const capacity = normalizeRecentFilesMax(maxItemCount);
  if (!Array.isArray(files) || capacity === 0) return [];
  const seen = new Set<string>();
  const out: string[] = [];
  for (const file of files) {
    if (typeof file !== "string") continue;
    const trimmed = file.trim();
    if (!trimmed || seen.has(trimmed)) continue;
    seen.add(trimmed);
    out.push(trimmed);
    if (out.length >= capacity) break;
  }
  return out;
}

/** Keep only readable names for paths still present in the recent list. */
export function normalizeRecentFileNames(
  value: unknown,
  recentFiles: string[],
): Record<string, string> {
  const out: Record<string, string> = {};
  if (!value || typeof value !== "object" || Array.isArray(value)) return out;
  const allowed = new Set(recentFiles);
  for (const [path, name] of Object.entries(value)) {
    const label = String(name ?? "").trim();
    if (allowed.has(path) && label) out[path] = Array.from(label).slice(0, 120).join("");
  }
  return out;
}

export function normalizeThemeColors(value: unknown, fallback: ThemeColors): ThemeColors {
  const base: ThemeColors = { ...fallback };
  if (!value || typeof value !== "object") return base;
  const source = value as Partial<ThemeColors>;
  for (const key of Object.keys(base) as (keyof ThemeColors)[]) {
    base[key] = validHex(String(source[key] ?? base[key]), base[key]);
  }
  return base;
}

export function normalizeRemoteSettings(
  source: Partial<RemoteSettings> | undefined,
  kind: RemoteKind,
): RemoteSettings {
  const r = (source ?? {}) as Record<string, unknown>;
  const fallback = kind === "webdav" ? DEFAULT_WEBDAV_REMOTE_SETTINGS : DEFAULT_S3_REMOTE_SETTINGS;
  const str = (key: string, fb: string): string => {
    const value = r[key];
    return typeof value === "string" ? value.trim() : fb;
  };
  // A password/signing key is opaque; surrounding whitespace is content.
  const secretKey = typeof r.secretKey === "string" ? r.secretKey : fallback.secretKey;
  const common = {
    prefix: str("prefix", fallback.prefix),
    backupCount: clampInt(
      typeof r.backupCount === "number" ? r.backupCount : fallback.backupCount,
      0,
      10,
      3,
    ),
    backupTemplate:
      typeof r.backupTemplate === "string" && r.backupTemplate.trim() !== ""
        ? r.backupTemplate.trim()
        : fallback.backupTemplate,
  };
  if (kind === "webdav") {
    return {
      kind,
      endpoint: str("endpoint", DEFAULT_WEBDAV_REMOTE_SETTINGS.endpoint),
      accessKey: str("accessKey", DEFAULT_WEBDAV_REMOTE_SETTINGS.accessKey),
      secretKey,
      ...common,
    };
  }
  return {
    kind,
    endpoint: str("endpoint", DEFAULT_S3_REMOTE_SETTINGS.endpoint),
    region: str("region", DEFAULT_S3_REMOTE_SETTINGS.region),
    bucket: str("bucket", DEFAULT_S3_REMOTE_SETTINGS.bucket),
    accessKey: str("accessKey", DEFAULT_S3_REMOTE_SETTINGS.accessKey),
    secretKey,
    ...common,
  };
}

/** Sanitize a user-supplied file extension: drop the leading dot, keep only
 *  alphanumeric characters, fall back to `kdbx` when nothing remains. */
export function normalizeFileExtension(ext: string): string {
  const cleaned = ext
    .trim()
    .replace(/^\.+/, "")
    .replace(/[^a-zA-Z0-9]/g, "");
  return cleaned === "" ? "kdbx" : cleaned;
}

/** Sanitize a remote profile name into a safe path segment, mirroring
 *  `sanitize_dir_name` in `src-tauri/src/remote/local.rs`: keeps letters/digits
 *  (Unicode-aware, so Chinese names survive) plus `-`/`_`; anything else
 *  becomes `_`. Empty/whitespace → `remote`. */
export function sanitizeDirName(name: string): string {
  const trimmed = name.trim();
  if (!trimmed) return "remote";
  let out = "";
  for (const ch of trimmed) {
    out += /\p{L}|\p{N}|[-_]/u.test(ch) ? ch : "_";
  }
  return out === "" ? "remote" : out;
}

function normalizeRemoteProfileName(name: unknown, fallback: string): string {
  const trimmed = String(name ?? "").trim();
  return trimmed === "" ? fallback : sanitizeDirName(trimmed);
}

export function remoteProfilePath(profile: RemoteProfile): RemoteProfilePath {
  return `${profile.settings.kind}/${profile.name}`;
}

export function remoteProfilesForKind(
  profiles: RemoteProfile[],
  kind: RemoteKind,
): RemoteProfile[] {
  return profiles.filter((profile) => profile.settings.kind === kind);
}

export function findRemoteProfile(
  profiles: RemoteProfile[],
  path: string,
): RemoteProfile | undefined {
  return profiles.find((profile) => remoteProfilePath(profile) === path);
}

export function activeRemoteProfile(settings: AppSettings): RemoteProfile {
  return (
    findRemoteProfile(settings.remoteProfiles, settings.activeRemote) ?? settings.remoteProfiles[0]
  );
}

export function remoteMirrorPath(profile: RemoteProfile): RemoteProfilePath {
  return `${profile.settings.kind}/${sanitizeDirName(profile.name)}`;
}

/** Normalize remote profiles into two transport namespaces. Every namespace
 * always retains at least one configuration, and names are unique only within
 * that namespace (`s3/config_1` and `webdav/config_1` may coexist). */
export function normalizeRemoteProfiles(
  source: Partial<RemoteProfile>[] | undefined,
): RemoteProfile[] {
  const counters: Record<RemoteKind, number> = { s3: 0, webdav: 0 };
  const profiles: RemoteProfile[] = [];
  for (const profile of Array.isArray(source) ? source : []) {
    const kind: RemoteKind = profile?.settings?.kind === "webdav" ? "webdav" : "s3";
    counters[kind] += 1;
    profiles.push({
      name: normalizeRemoteProfileName(profile?.name, `config_${counters[kind]}`),
      settings: normalizeRemoteSettings(profile?.settings, kind),
    });
  }
  for (const kind of ["s3", "webdav"] as const) {
    if (counters[kind] === 0) {
      profiles.push({
        name: "config_1",
        settings: normalizeRemoteSettings(undefined, kind),
      });
    }
  }

  const seen: Record<RemoteKind, Set<string>> = { s3: new Set(), webdav: new Set() };
  for (const profile of profiles) {
    const base = profile.name;
    let candidate = base;
    let n = 2;
    const kindSeen = seen[profile.settings.kind];
    while (kindSeen.has(candidate)) {
      candidate = `${base}_${n}`;
      n += 1;
    }
    kindSeen.add(candidate);
    profile.name = candidate;
  }
  return profiles;
}

function normalizeActiveRemote(
  value: unknown,
  profiles: RemoteProfile[],
  fallback: RemoteProfilePath,
): RemoteProfilePath {
  const normalizePath = (path: unknown): RemoteProfilePath | null => {
    if (typeof path !== "string") return null;
    const slash = path.indexOf("/");
    if (slash <= 0) return null;
    const kind = path.slice(0, slash) as RemoteKind;
    if (kind !== "s3" && kind !== "webdav") return null;
    const name = normalizeRemoteProfileName(path.slice(slash + 1), "");
    return name ? `${kind}/${name}` : null;
  };
  const requested = normalizePath(value);
  if (requested && findRemoteProfile(profiles, requested)) return requested;
  const fallbackPath = normalizePath(fallback);
  if (fallbackPath && findRemoteProfile(profiles, fallbackPath)) return fallbackPath;
  return remoteProfilePath(
    profiles.find((profile) => profile.settings.kind === "s3") ?? profiles[0],
  );
}

function normalizeGeneratorProfiles(
  profiles: PasswordGeneratorSettings[] | undefined,
): PasswordGeneratorSettings[] {
  const seen = new Set<string>();
  return (profiles ?? []).map((profile, index) => {
    const base = profile.name?.trim() || `Profile ${index + 1}`;
    let name = base;
    let suffix = 2;
    while (seen.has(name)) {
      name = `${base} ${suffix}`;
      suffix += 1;
    }
    seen.add(name);
    return {
      ...profile,
      name,
      length: clampInt(profile.length, 8, 128, 20),
    };
  });
}

const SEARCH_FIELDS = new Set<string>(SEARCH_FIELD_SCOPES);

function normalizeSavedSearches(searches: SavedSearch[] | undefined): SavedSearch[] {
  const seen = new Set<string>();
  return (searches ?? []).map((search) => {
    // Persisted JSON may predate the `name` field; a missing name must not
    // throw (normalizeSettings runs inside initialize, whose catch resets
    // every setting to defaults).
    const base = typeof search?.name === "string" ? search.name.trim() : "";
    let name = base || "Unnamed search";
    let suffix = 2;
    while (seen.has(name)) {
      name = `${base || "Unnamed search"} ${suffix}`;
      suffix += 1;
    }
    seen.add(name);
    const field = SEARCH_FIELDS.has(search.query?.field) ? search.query.field : "all";
    const { fields: sourceFields, ...query } = search.query ?? {};
    const fields = normalizeSearchFieldSelection(sourceFields);
    return {
      name,
      query: {
        ...query,
        field,
        ...(fields === undefined ? {} : { fields }),
        text: search.query?.text ?? "",
        regex: Boolean(search.query?.regex),
        matchAllTerms: search.query?.matchAllTerms === true,
        caseSensitive: search.query?.caseSensitive === true,
        exclude: Boolean(search.query?.exclude),
        onlyExpired: Boolean(search.query?.onlyExpired),
        excludeExpired: search.query?.excludeExpired === true,
        ignoreGroupSearching: search.query?.ignoreGroupSearching === true,
        searchInHistory: search.query?.searchInHistory === true,
        derefData: search.query?.derefData === true,
        onlyFavorites: Boolean(search.query?.onlyFavorites),
        tags: search.query?.tags ?? "",
        requireQualityCheck: Boolean(search.query?.requireQualityCheck),
      },
    };
  });
}

function normalizeToolbarItems(
  source: unknown,
  overflow: boolean | undefined,
  fallback: import("$lib/types/settings").ToolbarItemVisibility,
): import("$lib/types/settings").ToolbarItemVisibility {
  if (source && typeof source === "object") {
    const s = source as Record<string, unknown>;
    const b = (key: string, def: boolean): boolean =>
      typeof s[key] === "boolean" ? (s[key] as boolean) : def;
    return {
      newEntry: b("newEntry", (fallback as unknown as Record<string, boolean>).newEntry ?? true),
      save: b("save", (fallback as unknown as Record<string, boolean>).save ?? true),
      saveAs: b("saveAs", fallback.saveAs),
      lock: b("lock", (fallback as unknown as Record<string, boolean>).lock ?? true),
      toggleDetail: b("toggleDetail", fallback.toggleDetail),
      securityReport: b("securityReport", fallback.securityReport),
      similarPasswords: b("similarPasswords", fallback.similarPasswords),
      hibpCheck: b("hibpCheck", fallback.hibpCheck),
      importMenu: b("importMenu", fallback.importMenu),
      exportMenu: b("exportMenu", fallback.exportMenu),
      expiredEntries: b("expiredEntries", fallback.expiredEntries),
      clearHistory: b("clearHistory", fallback.clearHistory),
      dbSettings: b("dbSettings", fallback.dbSettings),
      appSettings: b("appSettings", fallback.appSettings),
      windowMinimize: b("windowMinimize", fallback.windowMinimize),
      windowMaximize: b("windowMaximize", fallback.windowMaximize),
      windowClose: b("windowClose", fallback.windowClose),
    };
  }
  if (typeof overflow === "boolean") {
    const base = !overflow;
    return {
      newEntry: true,
      save: true,
      saveAs: base,
      lock: true,
      toggleDetail: base,
      securityReport: base,
      similarPasswords: false,
      hibpCheck: false,
      importMenu: false,
      exportMenu: base,
      expiredEntries: false,
      clearHistory: false,
      dbSettings: false,
      appSettings: base,
      windowMinimize: true,
      windowMaximize: true,
      windowClose: true,
    };
  }
  return { ...fallback };
}

const TOOLBAR_ORDER_IDS = new Set<string>(DEFAULT_TOOLBAR_ORDER as unknown as string[]);
function normalizeToolbarOrder(
  source: unknown,
  fallback: import("$lib/types/settings").ToolbarRightId[],
): import("$lib/types/settings").ToolbarRightId[] {
  if (!Array.isArray(source) || source.length === 0) return [...fallback];
  const seen = new Set<string>();
  const out: import("$lib/types/settings").ToolbarRightId[] = [];
  for (const v of source) {
    const id = String(v);
    if (!TOOLBAR_ORDER_IDS.has(id)) continue;
    if (seen.has(id)) continue;
    seen.add(id);
    out.push(id as import("$lib/types/settings").ToolbarRightId);
  }
  for (const id of fallback) if (!seen.has(id as unknown as string)) out.push(id);
  return out;
}
function normalizeToolbarSeparators(
  source: unknown,
  order: import("$lib/types/settings").ToolbarRightId[],
): import("$lib/types/settings").ToolbarRightId[] {
  if (!Array.isArray(source)) return [];
  const orderSet = new Set<string>(order as unknown as string[]);
  const seen = new Set<string>();
  const out: import("$lib/types/settings").ToolbarRightId[] = [];
  for (const v of source) {
    const id = String(v);
    if (!orderSet.has(id)) continue;
    if (seen.has(id)) continue;
    seen.add(id);
    out.push(id as import("$lib/types/settings").ToolbarRightId);
  }
  return out;
}

const TOOLBAR_FULL_ORDER_IDS = new Set<string>(DEFAULT_TOOLBAR_FULL_ORDER as unknown as string[]);
function normalizeToolbarFullOrder(
  source: unknown,
  fallback: import("$lib/types/settings").ToolbarButtonId[],
): import("$lib/types/settings").ToolbarButtonId[] {
  if (!Array.isArray(source) || source.length === 0) return [...fallback];
  const seen = new Set<string>();
  const out: import("$lib/types/settings").ToolbarButtonId[] = [];
  for (const v of source) {
    const id = String(v);
    if (!TOOLBAR_FULL_ORDER_IDS.has(id)) continue;
    if (seen.has(id)) continue;
    seen.add(id);
    out.push(id as import("$lib/types/settings").ToolbarButtonId);
  }
  for (const id of fallback) if (!seen.has(id as unknown as string)) out.push(id);
  return out;
}
const LEGACY_TOOLBAR_FULL_ORDER = [
  "newEntry",
  "save",
  "saveAs",
  "lock",
  "toggleDetail",
  "securityReport",
  "similarPasswords",
  "hibpCheck",
  "expiredEntries",
  "clearHistory",
  "importMenu",
  "exportMenu",
  "dbSettings",
  "appSettings",
  "moreMenu",
  "windowMinimize",
  "windowMaximize",
  "windowClose",
];
const LEGACY_TOOLBAR_FULL_SEPARATORS = ["saveAs"];
function sameToolbarIds(left: readonly unknown[], right: readonly unknown[]): boolean {
  return (
    left.length === right.length &&
    left.every((value, index) => String(value) === String(right[index]))
  );
}
function normalizeToolbarFullSeparators(
  source: unknown,
  order: import("$lib/types/settings").ToolbarButtonId[],
): import("$lib/types/settings").ToolbarButtonId[] {
  if (!Array.isArray(source)) return [];
  const orderSet = new Set<string>(order as unknown as string[]);
  const seen = new Set<string>();
  const out: import("$lib/types/settings").ToolbarButtonId[] = [];
  for (const v of source) {
    const id = String(v);
    if (!orderSet.has(id)) continue;
    if (seen.has(id)) continue;
    seen.add(id);
    out.push(id as import("$lib/types/settings").ToolbarButtonId);
  }
  return out;
}
function normalizeToolbarSides(
  source: unknown,
  fallback: Record<import("$lib/types/settings").ToolbarButtonId, "left" | "right">,
  order: import("$lib/types/settings").ToolbarButtonId[],
): Record<import("$lib/types/settings").ToolbarButtonId, "left" | "right"> {
  const out: Record<string, "left" | "right"> = { ...fallback } as Record<string, "left" | "right">;
  if (source && typeof source === "object") {
    const s = source as Record<string, unknown>;
    for (const id of order) {
      const v = s[id];
      if (v === "left" || v === "right") out[id] = v;
    }
    // also handle ids not in order but in source
    for (const [k, v] of Object.entries(s)) {
      if (!TOOLBAR_FULL_ORDER_IDS.has(k)) continue;
      if (v === "left" || v === "right") out[k] = v;
    }
  }
  return out as Record<import("$lib/types/settings").ToolbarButtonId, "left" | "right">;
}

function normalizeCustomThemes(
  source: unknown,
  legacyPresets: unknown,
  fallback: import("$lib/types/settings").CustomTheme[],
): import("$lib/types/settings").CustomTheme[] {
  const fallbackColors = fallback;
  if (Array.isArray(source) && source.length > 0) {
    const seen = new Set<string>();
    const out: import("$lib/types/settings").CustomTheme[] = [];
    for (const item of source as unknown[]) {
      if (!item || typeof item !== "object") continue;
      const rec = item as Record<string, unknown>;
      const rawName = typeof rec.name === "string" ? rec.name.trim() : "";
      const rawColors = rec.colors ?? rec;
      const colors = normalizeThemeColors(rawColors, DARK_THEME_COLORS);
      let base = rawName || `Custom ${out.length + 1}`;
      let name = base;
      let n = 2;
      while (seen.has(name)) {
        name = `${base} ${n}`;
        n++;
      }
      seen.add(name);
      out.push({ name, colors });
    }
    return out;
  }
  if (Array.isArray(legacyPresets) && legacyPresets.length > 0) {
    const seen = new Set<string>();
    const out: import("$lib/types/settings").CustomTheme[] = [];
    for (const preset of legacyPresets as unknown[]) {
      const colors = normalizeThemeColors(preset, DARK_THEME_COLORS);
      let base = `Custom ${out.length + 1}`;
      let name = base;
      let n = 2;
      while (seen.has(name)) {
        name = `${base} ${n}`;
        n++;
      }
      seen.add(name);
      out.push({ name, colors });
    }
    return out;
  }
  return fallback.map((t) => ({ ...t, colors: { ...t.colors } }));
}

const URL_SCHEME_RE = /^[a-z0-9+.-]+$/;

/** Normalize user URL overrides: trim the scheme (dropping a trailing `:`),
 *  lowercase it, drop invalid/empty entries, and dedup by scheme + target. */
export function normalizeUrlOverrides(value: unknown): UrlSchemeOverride[] {
  if (!Array.isArray(value)) return [];
  const seen = new Set<string>();
  const out: UrlSchemeOverride[] = [];
  for (const raw of value) {
    if (!raw || typeof raw !== "object") continue;
    const item = raw as Partial<UrlSchemeOverride>;
    const scheme = String(item.scheme ?? "")
      .trim()
      .replace(/:$/, "")
      .toLowerCase();
    const urlOverride = String(item.urlOverride ?? "").trim();
    if (!scheme || !urlOverride || !URL_SCHEME_RE.test(scheme)) continue;
    const key = `${scheme}\u0000${urlOverride}`;
    if (seen.has(key)) continue;
    seen.add(key);
    out.push({
      enabled: typeof item.enabled === "boolean" ? item.enabled : true,
      scheme,
      urlOverride,
    });
    if (out.length >= 256) break;
  }
  return out;
}

/** Mask of all 27 official built-in override bit flags (0x07FFFFFF). */
export const ALL_BUILTIN_OVERRIDE_FLAGS = 0x07ffffff;

export function normalizeSettings(
  source: Partial<AppSettings>,
  fallback: AppSettings = DEFAULT_APP_SETTINGS,
): AppSettings {
  const g = source.general ?? fallback.general;
  const rawGeneral = g as unknown as Record<string, unknown>;
  const rawToolbarFullOrder = rawGeneral.toolbarFullOrder;
  const rawToolbarFullSeparators = rawGeneral.toolbarFullSeparators;
  const normalizedToolbarFullOrder = normalizeToolbarFullOrder(
    rawToolbarFullOrder,
    fallback.general.toolbarFullOrder,
  );
  const normalizedToolbarFullSeparators = normalizeToolbarFullSeparators(
    rawGeneral.toolbarFullSeparators,
    normalizedToolbarFullOrder,
  );
  const legacyToolbarDefaults =
    rawGeneral.toolbarDividerMigrationDone !== true &&
    (!Array.isArray(rawToolbarFullOrder) ||
      rawToolbarFullOrder.length === 0 ||
      sameToolbarIds(rawToolbarFullOrder, LEGACY_TOOLBAR_FULL_ORDER)) &&
    Array.isArray(rawToolbarFullSeparators) &&
    sameToolbarIds(rawToolbarFullSeparators, LEGACY_TOOLBAR_FULL_SEPARATORS);
  const toolbarFullOrder = legacyToolbarDefaults
    ? [...DEFAULT_TOOLBAR_FULL_ORDER]
    : normalizedToolbarFullOrder;
  const toolbarFullSeparators = legacyToolbarDefaults
    ? normalizeToolbarFullSeparators(DEFAULT_TOOLBAR_FULL_SEPARATORS, toolbarFullOrder)
    : normalizedToolbarFullSeparators;
  const listGrouping = normalizeListGrouping(
    g.listGrouping,
    g.showGroupSeparators,
    fallback.general.listGrouping,
  );
  const recentFilesMax = normalizeRecentFilesMax(g.recentFilesMax, fallback.general.recentFilesMax);
  const recentFiles = normalizeRecentFiles(g.recentFiles, recentFilesMax);
  const general: GeneralSettings = {
    ...fallback.general,
    ...(typeof g === "object" ? g : {}),
    entryListShowDerefData:
      typeof g.entryListShowDerefData === "boolean"
        ? g.entryListShowDerefData
        : fallback.general.entryListShowDerefData,
    entryListShowDerefDataAsync:
      typeof g.entryListShowDerefDataAsync === "boolean"
        ? g.entryListShowDerefDataAsync
        : fallback.general.entryListShowDerefDataAsync,
    entryListShowDerefDataAndRefs:
      typeof g.entryListShowDerefDataAndRefs === "boolean"
        ? g.entryListShowDerefDataAndRefs
        : fallback.general.entryListShowDerefDataAndRefs,
    showDbMaintenanceResultsDialog:
      typeof g.showDbMaintenanceResultsDialog === "boolean"
        ? g.showDbMaintenanceResultsDialog
        : fallback.general.showDbMaintenanceResultsDialog,
    showCmdUriConfirmDialog:
      typeof g.showCmdUriConfirmDialog === "boolean"
        ? g.showCmdUriConfirmDialog
        : fallback.general.showCmdUriConfirmDialog,
    showRefPPlhConfirmDialog:
      typeof g.showRefPPlhConfirmDialog === "boolean"
        ? g.showRefPPlhConfirmDialog
        : fallback.general.showRefPPlhConfirmDialog,
    showDbOpenUnkVerDialog:
      typeof g.showDbOpenUnkVerDialog === "boolean"
        ? g.showDbOpenUnkVerDialog
        : fallback.general.showDbOpenUnkVerDialog,
    optimizeForScreenReader:
      typeof g.optimizeForScreenReader === "boolean"
        ? g.optimizeForScreenReader
        : fallback.general.optimizeForScreenReader,
    dataEditorWordWrap:
      typeof g.dataEditorWordWrap === "boolean"
        ? g.dataEditorWordWrap
        : fallback.general.dataEditorWordWrap,
    dataEditorFont: normalizeDataEditorFont(g.dataEditorFont, fallback.general.dataEditorFont),
    standardFont: normalizeDisplayFont(g.standardFont, fallback.general.standardFont),
    passwordFont: normalizeDisplayFont(g.passwordFont, fallback.general.passwordFont),
    showImportStatusDialog:
      typeof g.showImportStatusDialog === "boolean" ? g.showImportStatusDialog : false,
    showAdvAutoTypeCommands:
      typeof g.showAdvAutoTypeCommands === "boolean" ? g.showAdvAutoTypeCommands : false,
    autoTypeCtxFlags: normalizeAutoTypeCtxFlags(g.autoTypeCtxFlags),
    theme:
      g.theme === "light" ||
      g.theme === "liquid-dark" ||
      g.theme === "liquid-light" ||
      g.theme === "custom"
        ? g.theme
        : g.theme === "dark"
          ? "dark"
          : // Invalid values resolve to the canonical default, matching the
            // Rust normalizer — never the previous (possibly custom) value.
            DEFAULT_APP_SETTINGS.general.theme,
    themeColors: normalizeThemeColors(g.themeColors, DARK_THEME_COLORS),
    customPresets: Array.isArray(g.customPresets)
      ? g.customPresets.map((p: unknown) => normalizeThemeColors(p, DARK_THEME_COLORS))
      : [],
    customThemes: normalizeCustomThemes(
      (g as unknown as Record<string, unknown>).customThemes,
      (g as unknown as Record<string, unknown>).customPresets,
      fallback.general.customThemes,
    ),
    savedSearches: normalizeSavedSearches(g.savedSearches),
    lastUsedSearchOptions: normalizeSearchOptions(
      g.lastUsedSearchOptions,
      fallback.general.lastUsedSearchOptions,
    ),
    fontSizes: {
      ...fallback.general.fontSizes,
      ...(g.fontSizes ?? {}),
      base: clampInt(g.fontSizes?.base ?? fallback.general.fontSizes.base, 11, 20, 14),
      secondary: clampInt(
        g.fontSizes?.secondary ?? fallback.general.fontSizes.secondary,
        9,
        16,
        11,
      ),
      cardTitle: clampInt(
        g.fontSizes?.cardTitle ?? fallback.general.fontSizes.cardTitle,
        11,
        18,
        13,
      ),
      cardPreview: clampInt(
        g.fontSizes?.cardPreview ?? fallback.general.fontSizes.cardPreview,
        9,
        16,
        11,
      ),
    },
    density: {
      ...fallback.general.density,
      ...(g.density ?? {}),
      entryRowHeight: clampInt(
        g.density?.entryRowHeight ?? fallback.general.density.entryRowHeight,
        24,
        72,
        30,
      ),
      groupGap: clampInt(g.density?.groupGap ?? fallback.general.density.groupGap, 0, 16, 2),
      groupPaddingY: clampInt(
        g.density?.groupPaddingY ?? fallback.general.density.groupPaddingY,
        0,
        16,
        3,
      ),
      groupIndent: clampInt(
        g.density?.groupIndent ?? fallback.general.density.groupIndent,
        4,
        32,
        12,
      ),
      groupRadius: clampInt(
        g.density?.groupRadius ?? fallback.general.density.groupRadius,
        0,
        12,
        6,
      ),
      showGroupIcon:
        typeof g.density?.showGroupIcon === "boolean"
          ? g.density.showGroupIcon
          : fallback.general.density.showGroupIcon,
      showGroupChevron:
        typeof g.density?.showGroupChevron === "boolean"
          ? g.density.showGroupChevron
          : fallback.general.density.showGroupChevron,
    },
    windowOpacity: clampInt(g.windowOpacity ?? fallback.general.windowOpacity, 40, 100, 100),
    alwaysOnTop:
      typeof (g as unknown as Record<string, unknown>).alwaysOnTop === "boolean"
        ? ((g as unknown as Record<string, unknown>).alwaysOnTop as boolean)
        : (fallback.general.alwaysOnTop ?? false),
    minimizeAfterAutoType:
      typeof g.minimizeAfterAutoType === "boolean"
        ? g.minimizeAfterAutoType
        : (fallback.general.minimizeAfterAutoType ?? false),
    autoReloadChangedFiles:
      typeof g.autoReloadChangedFiles === "boolean"
        ? g.autoReloadChangedFiles
        : (fallback.general.autoReloadChangedFiles ?? false),
    escapeAction:
      g.escapeAction === "none" ||
      g.escapeAction === "lock" ||
      g.escapeAction === "minimize" ||
      g.escapeAction === "minimizeToTray" ||
      g.escapeAction === "exit"
        ? g.escapeAction
        : (fallback.general.escapeAction ?? "lock"),
    dropToBackAfterClipboardCopy:
      typeof g.dropToBackAfterClipboardCopy === "boolean"
        ? g.dropToBackAfterClipboardCopy
        : (fallback.general.dropToBackAfterClipboardCopy ?? false),
    minimizeAfterOpeningDatabase:
      typeof g.minimizeAfterOpeningDatabase === "boolean"
        ? g.minimizeAfterOpeningDatabase
        : (fallback.general.minimizeAfterOpeningDatabase ?? false),
    startMinimizedAndLocked:
      typeof g.startMinimizedAndLocked === "boolean"
        ? g.startMinimizedAndLocked
        : (fallback.general.startMinimizedAndLocked ?? false),
    focusResultsAfterQuickFind:
      typeof g.focusResultsAfterQuickFind === "boolean"
        ? g.focusResultsAfterQuickFind
        : (fallback.general.focusResultsAfterQuickFind ?? false),
    focusQuickFindOnRestore:
      typeof g.focusQuickFindOnRestore === "boolean"
        ? g.focusQuickFindOnRestore
        : (fallback.general.focusQuickFindOnRestore ?? false),
    focusQuickFindOnUntray:
      typeof g.focusQuickFindOnUntray === "boolean"
        ? g.focusQuickFindOnUntray
        : (fallback.general.focusQuickFindOnUntray ?? false),
    minimizeAfterClipboardCopy:
      typeof g.minimizeAfterClipboardCopy === "boolean"
        ? g.minimizeAfterClipboardCopy
        : (fallback.general.minimizeAfterClipboardCopy ?? false),
    traySingleClickDefault:
      typeof g.traySingleClickDefault === "boolean"
        ? g.traySingleClickDefault
        : (fallback.general.traySingleClickDefault ?? false),
    trayGrayIcon:
      typeof g.trayGrayIcon === "boolean"
        ? g.trayGrayIcon
        : (fallback.general.trayGrayIcon ?? false),
    trayShowOnlyIfTrayed:
      typeof g.trayShowOnlyIfTrayed === "boolean"
        ? g.trayShowOnlyIfTrayed
        : (fallback.general.trayShowOnlyIfTrayed ?? false),
    quickFindExcludeExpired:
      typeof g.quickFindExcludeExpired === "boolean"
        ? g.quickFindExcludeExpired
        : (fallback.general.quickFindExcludeExpired ?? false),
    quickFindSearchInPasswords:
      typeof g.quickFindSearchInPasswords === "boolean"
        ? g.quickFindSearchInPasswords
        : (fallback.general.quickFindSearchInPasswords ?? false),
    quickFindDerefData:
      typeof g.quickFindDerefData === "boolean"
        ? g.quickFindDerefData
        : (fallback.general.quickFindDerefData ?? false),
    showEntriesOfSubGroups:
      typeof g.showEntriesOfSubGroups === "boolean"
        ? g.showEntriesOfSubGroups
        : (fallback.general.showEntriesOfSubGroups ?? false),
    windowWidth: clampInt(g.windowWidth ?? fallback.general.windowWidth, 560, 2560, 1100),
    windowHeight: clampInt(g.windowHeight ?? fallback.general.windowHeight, 420, 1600, 720),
    detailPanePosition:
      g.detailPanePosition === "right" || g.detailPanePosition === "bottom"
        ? g.detailPanePosition
        : fallback.general.detailPanePosition,
    detailPaneHeight:
      typeof g.detailPaneHeight === "number" &&
      Number.isInteger(g.detailPaneHeight) &&
      g.detailPaneHeight >= 120 &&
      g.detailPaneHeight <= 480
        ? g.detailPaneHeight
        : fallback.general.detailPaneHeight,
    panelWidths: {
      ...fallback.general.panelWidths,
      ...(g.panelWidths ?? {}),
      group: clampInt(g.panelWidths?.group ?? fallback.general.panelWidths.group, 140, 320, 200),
      detail: clampInt(g.panelWidths?.detail ?? fallback.general.panelWidths.detail, 260, 640, 300),
      urlCol: clampInt(g.panelWidths?.urlCol ?? fallback.general.panelWidths.urlCol, 30, 400, 200),
    },
    iconOnlyButtons:
      typeof g.iconOnlyButtons === "boolean" ? g.iconOnlyButtons : fallback.general.iconOnlyButtons,
    disableSaveIfNotModified:
      typeof g.disableSaveIfNotModified === "boolean"
        ? g.disableSaveIfNotModified
        : fallback.general.disableSaveIfNotModified,
    hideCloseDatabaseButton:
      typeof g.hideCloseDatabaseButton === "boolean"
        ? g.hideCloseDatabaseButton
        : fallback.general.hideCloseDatabaseButton,
    mobileColumns:
      typeof g.mobileColumns === "boolean" ? g.mobileColumns : fallback.general.mobileColumns,
    toolbarOverflowMenu:
      typeof g.toolbarOverflowMenu === "boolean"
        ? g.toolbarOverflowMenu
        : fallback.general.toolbarOverflowMenu,
    toolbarItems: normalizeToolbarItems(
      (g as unknown as Record<string, unknown>).toolbarItems,
      typeof g.toolbarOverflowMenu === "boolean" ? g.toolbarOverflowMenu : undefined,
      fallback.general.toolbarItems,
    ),
    toolbarOrder: normalizeToolbarOrder(
      (g as unknown as Record<string, unknown>).toolbarOrder,
      fallback.general.toolbarOrder,
    ),
    toolbarSeparators: normalizeToolbarSeparators(
      (g as unknown as Record<string, unknown>).toolbarSeparators,
      normalizeToolbarOrder(
        (g as unknown as Record<string, unknown>).toolbarOrder,
        fallback.general.toolbarOrder,
      ),
    ),
    toolbarFullOrder,
    toolbarSides: normalizeToolbarSides(
      (g as unknown as Record<string, unknown>).toolbarSides,
      fallback.general.toolbarSides,
      toolbarFullOrder,
    ),
    toolbarFullSeparators,
    toolbarDividerMigrationDone: true,
    showToolbar:
      typeof (g as unknown as Record<string, unknown>).showToolbar === "boolean"
        ? ((g as unknown as Record<string, unknown>).showToolbar as boolean)
        : (fallback.general.showToolbar ?? true),
    showDetailOnSelect:
      typeof (g as unknown as Record<string, unknown>).showDetailOnSelect === "boolean"
        ? ((g as unknown as Record<string, unknown>).showDetailOnSelect as boolean)
        : fallback.general.showDetailOnSelect,
    focusSearchOnType:
      typeof (g as unknown as Record<string, unknown>).focusSearchOnType === "boolean"
        ? ((g as unknown as Record<string, unknown>).focusSearchOnType as boolean)
        : (fallback.general.focusSearchOnType ?? true),
    listGrouping,
    showGroupSeparators: listGrouping !== "off",
    entrySelGroupSel:
      typeof g.entrySelGroupSel === "boolean"
        ? g.entrySelGroupSel
        : fallback.general.entrySelGroupSel,
    groupSeparatorColor: validHex(
      String(
        (g as unknown as Record<string, unknown>).groupSeparatorColor ??
          fallback.general.groupSeparatorColor ??
          "",
      ),
      fallback.general.groupSeparatorColor ?? "",
    ),
    alternatingRowColors:
      typeof (g as unknown as Record<string, unknown>).alternatingRowColors === "boolean"
        ? ((g as unknown as Record<string, unknown>).alternatingRowColors as boolean)
        : (fallback.general.alternatingRowColors ?? false),
    alternatingRowColor: validHex(
      typeof g.alternatingRowColor === "string"
        ? g.alternatingRowColor
        : (fallback.general.alternatingRowColor ?? ""),
      fallback.general.alternatingRowColor ?? "",
    ),
    entryListAutoResizeColumns:
      typeof g.entryListAutoResizeColumns === "boolean"
        ? g.entryListAutoResizeColumns
        : (fallback.general.entryListAutoResizeColumns ?? false),
    groupTreeLines:
      typeof (g as unknown as Record<string, unknown>).groupTreeLines === "boolean"
        ? ((g as unknown as Record<string, unknown>).groupTreeLines as boolean)
        : (fallback.general.groupTreeLines ?? false),
    showFullPathInTitle:
      typeof (g as unknown as Record<string, unknown>).showFullPathInTitle === "boolean"
        ? ((g as unknown as Record<string, unknown>).showFullPathInTitle as boolean)
        : (fallback.general.showFullPathInTitle ?? false),
    copyUrlsInsteadOfOpening:
      typeof (g as unknown as Record<string, unknown>).copyUrlsInsteadOfOpening === "boolean"
        ? ((g as unknown as Record<string, unknown>).copyUrlsInsteadOfOpening as boolean)
        : (fallback.general.copyUrlsInsteadOfOpening ?? false),
    entryColumns: normalizeEntryColumns(g.entryColumns, fallback.general.entryColumns),
    entryListSorting: normalizeEntryListSorting(
      g.entryListSorting,
      fallback.general.entryListSorting,
    ),
    recentFilesMax,
    recentFiles,
    recentFileNames: normalizeRecentFileNames(g.recentFileNames, recentFiles),
    language:
      g.language === "en" || g.language === "zh-CN"
        ? g.language
        : DEFAULT_APP_SETTINGS.general.language,
    windowEffect:
      g.windowEffect === "acrylic" || g.windowEffect === "mica" ? g.windowEffect : "off",
  };

  const s = source.security ?? fallback.security;
  const asBool = (v: unknown, fallback: boolean): boolean =>
    typeof v === "boolean" ? v : fallback;
  const security: SecuritySettings = {
    clipboardNoPersist: asBool(s.clipboardNoPersist, fallback.security.clipboardNoPersist ?? true),
    useClipboardViewerIgnoreFormat: asBool(
      s.useClipboardViewerIgnoreFormat,
      fallback.security.useClipboardViewerIgnoreFormat ?? true,
    ),
    minimizeToTray: asBool(s.minimizeToTray, fallback.security.minimizeToTray),
    lockOnMinimizeToTray: asBool(s.lockOnMinimizeToTray, fallback.security.lockOnMinimizeToTray),
    clearOnLock: asBool(s.clearOnLock, fallback.security.clearOnLock),
    clipboardClearOnExit: asBool(
      s.clipboardClearOnExit,
      fallback.security.clipboardClearOnExit ?? true,
    ),
    lockAfterAction: asBool(s.lockAfterAction, fallback.security.lockAfterAction),
    lockOnFocusLoss: asBool(s.lockOnFocusLoss, fallback.security.lockOnFocusLoss),
    lockOnWindowMinimize: asBool(
      s.lockOnWindowMinimize,
      fallback.security.lockOnWindowMinimize ?? false,
    ),
    lockOnSessionSwitch:
      typeof s.lockOnSessionSwitch === "boolean"
        ? s.lockOnSessionSwitch
        : fallback.security.lockOnSessionSwitch,
    lockOnSuspend:
      typeof s.lockOnSuspend === "boolean" ? s.lockOnSuspend : fallback.security.lockOnSuspend,
    lockOnRemoteControlChange:
      typeof s.lockOnRemoteControlChange === "boolean"
        ? s.lockOnRemoteControlChange
        : fallback.security.lockOnRemoteControlChange,
    defaultExpireDays: clampInt(
      s.defaultExpireDays ?? fallback.security.defaultExpireDays,
      0,
      3650,
      0,
    ),
    autoSaveAfterEdit: asBool(s.autoSaveAfterEdit, fallback.security.autoSaveAfterEdit),
    autoSaveOnClose: asBool(s.autoSaveOnClose, fallback.security.autoSaveOnClose),
    repeatPasswordOnlyWhenHidden: asBool(
      s.repeatPasswordOnlyWhenHidden,
      fallback.security.repeatPasswordOnlyWhenHidden,
    ),
    rememberHidingPasswordsMain: asBool(s.rememberHidingPasswordsMain, false),
    hidePasswordsMain: asBool(s.hidePasswordsMain, true),
    separateHidingSettings: asBool(s.separateHidingSettings, false),
    hideInEntryWindow: asBool(s.hideInEntryWindow, true),
    unhideEmptyData: asBool(s.unhideEmptyData, false),
    unhideButtonAlsoUnhidesSource: asBool(s.unhideButtonAlsoUnhidesSource, false),
    keyTransformWeakWarning: asBool(
      s.keyTransformWeakWarning,
      fallback.security.keyTransformWeakWarning,
    ),
    masterKeyTries: normalizeMasterKeyTries(s.masterKeyTries),
    masterKeyExpiryRec:
      typeof s.masterKeyExpiryRec === "string"
        ? s.masterKeyExpiryRec
        : fallback.security.masterKeyExpiryRec,
    masterKeyExpiryForce:
      typeof s.masterKeyExpiryForce === "string"
        ? s.masterKeyExpiryForce
        : fallback.security.masterKeyExpiryForce,
    minimizeAfterLocking: asBool(s.minimizeAfterLocking, fallback.security.minimizeAfterLocking),
    showExpiredOnOpen: asBool(s.showExpiredOnOpen, fallback.security.showExpiredOnOpen),
    expirySoonDays: clampInt(s.expirySoonDays ?? fallback.security.expirySoonDays, 0, 365, 7),
    rememberPassword: asBool(s.rememberPassword, fallback.security.rememberPassword),
    screenCaptureGuard: asBool(s.screenCaptureGuard, fallback.security.screenCaptureGuard),
    autoLockMinutes: clampInt(s.autoLockMinutes ?? fallback.security.autoLockMinutes, 0, 240, 5),
    lockAfterGlobalSeconds:
      typeof s.lockAfterGlobalSeconds === "number" &&
      Number.isInteger(s.lockAfterGlobalSeconds) &&
      s.lockAfterGlobalSeconds >= 0
        ? Math.min(s.lockAfterGlobalSeconds, 86_400)
        : 0,
    exitInsteadOfLockingAfterTime:
      typeof s.exitInsteadOfLockingAfterTime === "boolean"
        ? s.exitInsteadOfLockingAfterTime
        : false,
    alwaysExitInsteadOfLocking:
      typeof s.alwaysExitInsteadOfLocking === "boolean" ? s.alwaysExitInsteadOfLocking : false,
    clipboardClearSeconds: clampInt(
      s.clipboardClearSeconds ?? fallback.security.clipboardClearSeconds,
      0,
      600,
      20,
    ),
  };

  const d = source.database ?? fallback.database;
  const database: DatabaseDefaults = {
    ...fallback.database,
    ...(typeof d === "object" ? d : {}),
    exportPostOpen:
      typeof d.exportPostOpen === "boolean" ? d.exportPostOpen : fallback.database.exportPostOpen,
    exportPostShow:
      typeof d.exportPostShow === "boolean" ? d.exportPostShow : fallback.database.exportPostShow,
    exportMasterKeySpec:
      typeof d.exportMasterKeySpec === "boolean"
        ? d.exportMasterKeySpec
        : fallback.database.exportMasterKeySpec,
    exportParentGroups:
      typeof d.exportParentGroups === "boolean"
        ? d.exportParentGroups
        : fallback.database.exportParentGroups,
    duplication: {
      extendTitle:
        typeof d.duplication?.extendTitle === "boolean"
          ? d.duplication.extendTitle
          : fallback.database.duplication.extendTitle,
      createFieldReferences:
        typeof d.duplication?.createFieldReferences === "boolean"
          ? d.duplication.createFieldReferences
          : fallback.database.duplication.createFieldReferences,
      copyHistory:
        typeof d.duplication?.copyHistory === "boolean"
          ? d.duplication.copyHistory
          : fallback.database.duplication.copyHistory,
    },
    generator: {
      ...fallback.database.generator,
      ...(typeof d.generator === "object" ? d.generator : {}),
      length: clampInt(d.generator?.length ?? fallback.database.generator.length, 8, 128, 20),
    },
    generatorProfiles: normalizeGeneratorProfiles(d.generatorProfiles),
    fileExtension: normalizeFileExtension(d.fileExtension ?? fallback.database.fileExtension),
    fileSaveAsDirectory: normalizeDatabaseSaveDirectory(
      d.fileSaveAsDirectory === undefined
        ? fallback.database.fileSaveAsDirectory
        : d.fileSaveAsDirectory,
    ),
    recycleBinCollapse:
      typeof d.recycleBinCollapse === "boolean"
        ? d.recycleBinCollapse
        : fallback.database.recycleBinCollapse,
  };

  const remoteProfiles = normalizeRemoteProfiles(source.remoteProfiles ?? fallback.remoteProfiles);
  const activeRemote = normalizeActiveRemote(
    source.activeRemote,
    remoteProfiles,
    fallback.activeRemote,
  );

  const k = source.keyboard ?? fallback.keyboard;
  const legacyGlobal = (
    source.general as unknown as {
      globalAutoTypeShortcut?: unknown;
    }
  )?.globalAutoTypeShortcut;
  const keyboard: KeyboardSettings = {
    autoTypeGlobal:
      typeof k?.autoTypeGlobal === "string" && k.autoTypeGlobal.trim()
        ? k.autoTypeGlobal.trim()
        : typeof legacyGlobal === "string" && legacyGlobal.trim()
          ? legacyGlobal.trim()
          : (fallback.keyboard?.autoTypeGlobal ?? ""),
    autoTypePasswordGlobal:
      typeof k?.autoTypePasswordGlobal === "string"
        ? k.autoTypePasswordGlobal.trim()
        : (fallback.keyboard?.autoTypePasswordGlobal ?? ""),
    autoTypeSelectedGlobal:
      typeof k?.autoTypeSelectedGlobal === "string"
        ? k.autoTypeSelectedGlobal.trim()
        : (fallback.keyboard?.autoTypeSelectedGlobal ?? ""),
    tcatoSummonGlobal:
      typeof k?.tcatoSummonGlobal === "string" && k.tcatoSummonGlobal.trim()
        ? k.tcatoSummonGlobal.trim()
        : (fallback.keyboard?.tcatoSummonGlobal ?? ""),
    showWindowGlobal:
      typeof k?.showWindowGlobal === "string" && k.showWindowGlobal.trim()
        ? k.showWindowGlobal.trim()
        : (fallback.keyboard?.showWindowGlobal ?? ""),
    entryMenuGlobal:
      typeof k?.entryMenuGlobal === "string"
        ? k.entryMenuGlobal.trim()
        : (fallback.keyboard?.entryMenuGlobal ?? ""),
    shortcuts: {},
  };
  if (k && typeof k.shortcuts === "object" && k.shortcuts !== null) {
    for (const action of KEYBOARD_ACTIONS) {
      const value = (k.shortcuts as Record<string, unknown>)[action.id];
      if (typeof value === "string" && value.trim()) {
        keyboard.shortcuts[action.id] = value.trim();
      }
    }
  }

  const integration: IntegrationSettings = {
    autoTypeAdjustKeyboardLayout:
      typeof source.integration?.autoTypeAdjustKeyboardLayout === "boolean"
        ? source.integration.autoTypeAdjustKeyboardLayout
        : (fallback.integration?.autoTypeAdjustKeyboardLayout ?? true),
    autoTypeInterKeyDelay: normalizeAutoTypeInterKeyDelay(
      source.integration?.autoTypeInterKeyDelay,
      fallback.integration?.autoTypeInterKeyDelay ?? -1,
    ),
    autoTypeSafety: {
      allowInterleaved:
        typeof source.integration?.autoTypeSafety?.allowInterleaved === "boolean"
          ? source.integration.autoTypeSafety.allowInterleaved
          : (fallback.integration?.autoTypeSafety?.allowInterleaved ?? false),
      cancelOnWindowChange:
        typeof source.integration?.autoTypeSafety?.cancelOnWindowChange === "boolean"
          ? source.integration.autoTypeSafety.cancelOnWindowChange
          : (fallback.integration?.autoTypeSafety?.cancelOnWindowChange ?? false),
      cancelOnTitleChange:
        typeof source.integration?.autoTypeSafety?.cancelOnTitleChange === "boolean"
          ? source.integration.autoTypeSafety.cancelOnTitleChange
          : (fallback.integration?.autoTypeSafety?.cancelOnTitleChange ?? false),
      abortOnWindows:
        Array.isArray(source.integration?.autoTypeSafety?.abortOnWindows) &&
        source.integration.autoTypeSafety.abortOnWindows.every((value) => typeof value === "string")
          ? source.integration.autoTypeSafety.abortOnWindows
              .map((value) => value.trim())
              .filter(Boolean)
          : [...(fallback.integration?.autoTypeSafety?.abortOnWindows ?? [])],
    },
    checkHotKeys:
      typeof source.integration?.checkHotKeys === "boolean"
        ? source.integration.checkHotKeys
        : fallback.integration.checkHotKeys,
    autoTypeMatching: {
      matchTitle:
        typeof source.integration?.autoTypeMatching?.matchTitle === "boolean"
          ? source.integration.autoTypeMatching.matchTitle
          : fallback.integration.autoTypeMatching.matchTitle,
      matchUrl:
        typeof source.integration?.autoTypeMatching?.matchUrl === "boolean"
          ? source.integration.autoTypeMatching.matchUrl
          : fallback.integration.autoTypeMatching.matchUrl,
      matchHost:
        typeof source.integration?.autoTypeMatching?.matchHost === "boolean"
          ? source.integration.autoTypeMatching.matchHost
          : fallback.integration.autoTypeMatching.matchHost,
      matchTags:
        typeof source.integration?.autoTypeMatching?.matchTags === "boolean"
          ? source.integration.autoTypeMatching.matchTags
          : fallback.integration.autoTypeMatching.matchTags,
      normalizeDashes:
        typeof source.integration?.autoTypeMatching?.normalizeDashes === "boolean"
          ? source.integration.autoTypeMatching.normalizeDashes
          : fallback.integration.autoTypeMatching.normalizeDashes,
      allowExpired:
        typeof source.integration?.autoTypeMatching?.allowExpired === "boolean"
          ? source.integration.autoTypeMatching.allowExpired
          : fallback.integration.autoTypeMatching.allowExpired,
      alwaysShowSelection:
        typeof source.integration?.autoTypeMatching?.alwaysShowSelection === "boolean"
          ? source.integration.autoTypeMatching.alwaysShowSelection
          : fallback.integration.autoTypeMatching.alwaysShowSelection,
    },
    searchKeyFiles:
      typeof source.integration?.searchKeyFiles === "boolean"
        ? source.integration.searchKeyFiles
        : (fallback.integration?.searchKeyFiles ?? true),
    searchKeyFilesOnRemovableMedia:
      typeof source.integration?.searchKeyFilesOnRemovableMedia === "boolean"
        ? source.integration.searchKeyFilesOnRemovableMedia
        : (fallback.integration?.searchKeyFilesOnRemovableMedia ?? false),
    urlOverrideEnabled:
      typeof source.integration?.urlOverrideEnabled === "boolean"
        ? source.integration.urlOverrideEnabled
        : (fallback.integration?.urlOverrideEnabled ?? true),
    urlOverride:
      typeof source.integration?.urlOverride === "string"
        ? source.integration.urlOverride
        : (fallback.integration?.urlOverride ?? ""),
    builtInOverridesEnabled: clampInt(
      source.integration?.builtInOverridesEnabled ?? fallback.integration?.builtInOverridesEnabled,
      0,
      ALL_BUILTIN_OVERRIDE_FLAGS,
      0,
    ),
    customOverrides: normalizeUrlOverrides(source.integration?.customOverrides),
    proxy: normalizeProxySettings(
      (source.integration as { proxy?: unknown } | undefined)?.proxy,
      fallback.integration?.proxy ?? DEFAULT_PROXY_SETTINGS,
    ),
  };

  return {
    general,
    security,
    database,
    integration,
    logging: {
      enabled:
        typeof source.logging?.enabled === "boolean"
          ? source.logging.enabled
          : (fallback.logging?.enabled ?? false),
    },
    localBackup: normalizeLocalBackup(source.localBackup, fallback.localBackup),
    remoteProfiles,
    activeRemote,
    bridge: {
      enabled:
        typeof source.bridge?.enabled === "boolean"
          ? source.bridge.enabled
          : (fallback.bridge?.enabled ?? false),
    },
    rpc: {
      enabled:
        typeof source.rpc?.enabled === "boolean"
          ? source.rpc.enabled
          : (fallback.rpc?.enabled ?? false),
      keepSessionAfterLock:
        typeof source.rpc?.keepSessionAfterLock === "boolean"
          ? source.rpc.keepSessionAfterLock
          : (fallback.rpc?.keepSessionAfterLock ?? true),
      matchByRegistrableDomain:
        typeof source.rpc?.matchByRegistrableDomain === "boolean"
          ? source.rpc.matchByRegistrableDomain
          : (fallback.rpc?.matchByRegistrableDomain ?? false),
      sessionTimeoutSecs: clampInt(
        source.rpc?.sessionTimeoutSecs ?? fallback.rpc?.sessionTimeoutSecs,
        0,
        30 * 24 * 60 * 60,
        0,
      ),
    },
    keyboard,
    favicon: {
      concurrency: clampInt(source.favicon?.concurrency ?? fallback.favicon?.concurrency, 1, 16, 8),
      autoSave:
        typeof source.favicon?.autoSave === "boolean"
          ? source.favicon.autoSave
          : (fallback.favicon?.autoSave ?? false),
    },
  };
}

interface AppSettingsStore {
  updateLocalBackup: (patch: Partial<LocalBackupSettings>) => void;
  subscribe: typeof settings.subscribe;
  initialize: () => Promise<void>;
  updateLogging: (enabled: boolean) => void;
  updateGeneral: <K extends keyof GeneralSettings>(key: K, value: GeneralSettings[K]) => void;
  updateSecurity: <K extends keyof SecuritySettings>(key: K, value: SecuritySettings[K]) => void;
  updateDatabase: <K extends keyof DatabaseDefaults>(key: K, value: DatabaseDefaults[K]) => void;
  updateIntegration: <K extends keyof IntegrationSettings>(
    key: K,
    value: IntegrationSettings[K],
  ) => void;
  updateProxy: <K extends keyof ProxySettings>(key: K, value: ProxySettings[K]) => void;
  /** Explicitly delete the stored proxy password backend-side. */
  clearProxySecret: () => Promise<void>;
  updateRemote: <K extends RemoteUpdateKey>(
    path: RemoteProfilePath,
    key: K,
    value: RemoteUpdateValue<K>,
  ) => void;
  setActiveRemote: (path: RemoteProfilePath) => void;
  addRemoteProfile: (kind: RemoteKind, name: string) => void;
  removeRemoteProfile: (path: RemoteProfilePath) => void;
  renameRemoteProfile: (path: RemoteProfilePath, name: string) => void;
  updateBridge: <K extends keyof BridgeSettings>(key: K, value: BridgeSettings[K]) => void;
  updateRpc: <K extends keyof RpcSettings>(key: K, value: RpcSettings[K]) => void;
  updateKeyboard: <K extends keyof KeyboardSettings>(key: K, value: KeyboardSettings[K]) => void;
  updateFavicon: <K extends keyof FaviconSettings>(key: K, value: FaviconSettings[K]) => void;
  merge: (partial: Partial<AppSettings>) => void;
  /** Strict callers refuse operations when the latest value remains unwritten. */
  flush: (requireSuccess?: boolean) => Promise<void>;
  /** Confirm the hotkey warning's suppression only after a successful save. */
  disableHotkeyWarning: (whenCurrent: () => boolean) => Promise<boolean>;
  destroy: () => void;
}

/** Editable fields across the two discriminated remote profile shapes. */
export type RemoteUpdateKey =
  | (keyof Omit<RemoteS3Settings, "kind"> & string)
  | (keyof Omit<RemoteWebDavSettings, "kind"> & string);

export type RemoteUpdateValue<K extends RemoteUpdateKey> = K extends "backupCount"
  ? number
  : string;

function updateRemoteBlock(
  settings: RemoteSettings,
  key: RemoteUpdateKey,
  value: unknown,
): RemoteSettings {
  if (settings.kind === "webdav" && (key === "region" || key === "bucket")) return settings;
  return { ...settings, [key]: value } as RemoteSettings;
}

const settings = writable<AppSettings>(DEFAULT_APP_SETTINGS);

const STORAGE_KEY = "secpivot-settings";

const persistQueue = new LatestPersistQueue<AppSettings>();
let persistTimer: ReturnType<typeof setTimeout> | null = null;
/** Automatic retry budget for a failed write; a fresh user edit restarts it. */
const PERSIST_MAX_RETRIES = 5;
let persistRetries = 0;
let initialized = false;

/** Strip remote credentials from a settings clone so the browser-preview
 *  persistence never writes `accessKey`/`secretKey` to localStorage (mirrors
 *  `withoutSecrets` in vault.ts for the vault demo). */
function withoutSecrets(value: AppSettings): AppSettings {
  const strip = (settings: RemoteSettings): RemoteSettings =>
    ({
      ...settings,
      accessKey: "",
      secretKey: "",
    }) as RemoteSettings;
  return {
    ...value,
    integration: {
      ...value.integration,
      proxy: { ...value.integration.proxy, password: "" },
    },
    remoteProfiles: value.remoteProfiles.map((p) => ({ ...p, settings: strip(p.settings) })),
  };
}

async function writeSettings(value: AppSettings): Promise<AppSettings> {
  if (isTauriRuntime()) {
    return invoke<AppSettings>("set_config", { config: value });
  }
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(withoutSecrets(value)));
  } catch {
    // storage unavailable; keep running without persistence
  }
  return value;
}

/** Per-profile stored-credential presence (`<kind>/<name>` → flags). The
 *  secrets themselves never enter the renderer: `get_config`/`set_config`
 *  cross IPC masked, and an empty field means "keep the stored value". */
export interface RemoteSecretPresence {
  accessKey: boolean;
  secretKey: boolean;
  /** A saved reference could not be resolved on this machine. */
  unreadable?: boolean;
}

const secretPresence = writable<Record<string, RemoteSecretPresence>>({});

export const remoteSecretPresence = { subscribe: secretPresence.subscribe };

export interface ProxySecretPresence {
  saved: boolean;
  /** A saved reference could not be resolved on this machine. */
  unreadable?: boolean;
}

const proxySecretPresenceState = writable<ProxySecretPresence>({ saved: false });

export const proxySecretPresence = { subscribe: proxySecretPresenceState.subscribe };

async function refreshProxySecretPresence(): Promise<void> {
  if (!isTauriRuntime()) return;
  try {
    const presence = await invoke<ProxySecretPresence>("proxy_secret_present");
    proxySecretPresenceState.set(presence);
  } catch {
    proxySecretPresenceState.set({ saved: false });
  }
}

export function getRemoteSecretPresence(path: string): RemoteSecretPresence | undefined {
  return get(secretPresence)[path];
}

/** Query the backend for every profile's presence (best-effort: unknown on
 *  failure, which simply renders empty fields). */
async function refreshSecretPresence(profiles: RemoteProfile[]): Promise<void> {
  if (!isTauriRuntime()) return;
  const next: Record<string, RemoteSecretPresence> = {};
  await Promise.all(
    profiles.map(async (profile) => {
      const path = remoteProfilePath(profile);
      try {
        next[path] = await invoke<RemoteSecretPresence>("remote_secret_present", {
          profile: path,
        });
      } catch {
        next[path] = { accessKey: false, secretKey: false };
      }
    }),
  );
  secretPresence.set(next);
}

/** After a successful persist, submitted non-empty credentials are stored
 *  backend-side (empty means keep): reflect that optimistically so the
 *  placeholder UI flips to "saved" without waiting for a reload. */
function markSubmittedSecretsPresent(submitted: AppSettings): void {
  secretPresence.update((current) => {
    const next = { ...current };
    for (const profile of submitted.remoteProfiles) {
      const path = remoteProfilePath(profile);
      const prev = next[path] ?? { accessKey: false, secretKey: false };
      next[path] = {
        accessKey: prev.accessKey || profile.settings.accessKey !== "",
        secretKey: prev.secretKey || profile.settings.secretKey !== "",
      };
    }
    return next;
  });
  proxySecretPresenceState.update((current) => ({
    saved: current.saved || submitted.integration.proxy.password !== "",
    unreadable: false,
  }));
}

function applyPersistedSettings(saved: AppSettings, submitted: AppSettings): void {
  if (isTauriRuntime()) {
    settings.set(normalizeSettings(saved, submitted));
    markSubmittedSecretsPresent(submitted);
  }
}

/** Single-flight runner. Older acknowledgements are ignored whenever a newer
 * value arrived while they were in flight; failures continue directly to a
 * superseding value instead of leaving it stranded after the debounce timer. */
async function runPersist(): Promise<void> {
  await persistQueue.drain(writeSettings, applyPersistedSettings);
  // A failed write keeps its value pending in the queue, but the debounce
  // timer that triggered this run has already fired — re-arm one so the
  // pending value is retried instead of being silently lost until the next
  // user edit (or app close). The retry is bounded: a persistent failure
  // (disk full, policy denial) must not turn into an endless 120 ms hammer,
  // and an unbounded timer would also keep node:test processes alive forever.
  if (!persistQueue.hasPending) persistRetries = 0;
  if (persistQueue.hasPending && persistRetries < PERSIST_MAX_RETRIES && !persistTimer) {
    persistRetries += 1;
    persistTimer = setTimeout(() => {
      persistTimer = null;
      void runPersist();
    }, PERSIST_DEBOUNCE_MS);
  }
}

function schedulePersist(): void {
  persistQueue.enqueue(normalizeSettings(get(settings)));
  persistRetries = 0;
  if (persistTimer) clearTimeout(persistTimer);
  persistTimer = setTimeout(() => {
    persistTimer = null;
    void runPersist();
  }, PERSIST_DEBOUNCE_MS);
}

export const appSettings: AppSettingsStore = {
  subscribe: settings.subscribe,

  async initialize(): Promise<void> {
    if (initialized) return;
    initialized = true;
    if (isTauriRuntime()) {
      try {
        const loaded = await invoke<AppSettings>("get_config");
        const initial = normalizeSettings(loaded, DEFAULT_APP_SETTINGS);
        // KeePass resets a previous visible main password column on startup
        // unless remembering is enabled. Do this before publishing, so a late
        // configuration load cannot reveal an already-open workspace.
        if (!initial.security.rememberHidingPasswordsMain)
          initial.security.hidePasswordsMain = true;
        settings.set(initial);
        // Secrets arrive masked: fetch per-profile presence for the
        // placeholder UI ("saved — leave blank to keep").
        void refreshSecretPresence(get(settings).remoteProfiles);
        void refreshProxySecretPresence();
      } catch {
        settings.set(DEFAULT_APP_SETTINGS);
      }
    } else {
      try {
        const raw = localStorage.getItem(STORAGE_KEY);
        if (raw) {
          const parsed = JSON.parse(raw) as AppSettings;
          const initial = normalizeSettings(parsed, DEFAULT_APP_SETTINGS);
          if (!initial.security.rememberHidingPasswordsMain)
            initial.security.hidePasswordsMain = true;
          settings.set(initial);
        }
      } catch {
        settings.set(DEFAULT_APP_SETTINGS);
      }
      window.addEventListener("storage", (event) => {
        if (event.key === STORAGE_KEY && event.newValue) {
          try {
            settings.set(
              normalizeSettings(JSON.parse(event.newValue) as AppSettings, get(settings)),
            );
          } catch {
            // ignore malformed cross-tab update
          }
        }
      });
    }
  },

  updateGeneral(key, value): void {
    settings.update((s) => {
      const general = {
        ...s.general,
        [key]: key === "savedSearches" ? normalizeSavedSearches(value as SavedSearch[]) : value,
      };
      if (key === "lastUsedSearchOptions") {
        general.lastUsedSearchOptions = normalizeSearchOptions(
          value,
          s.general.lastUsedSearchOptions,
        );
      }
      if (key === "entryListSorting") {
        general.entryListSorting = normalizeEntryListSorting(value, s.general.entryListSorting);
      }
      if (key === "recentFilesMax" || key === "recentFiles" || key === "recentFileNames") {
        general.recentFilesMax = normalizeRecentFilesMax(
          general.recentFilesMax,
          s.general.recentFilesMax,
        );
        general.recentFiles = normalizeRecentFiles(general.recentFiles, general.recentFilesMax);
        general.recentFileNames = normalizeRecentFileNames(
          general.recentFileNames,
          general.recentFiles,
        );
      }
      return { ...s, general };
    });
    schedulePersist();
  },

  updateLogging(enabled): void {
    settings.update((s) => ({ ...s, logging: { enabled } }));
    schedulePersist();
  },

  updateLocalBackup(patch): void {
    settings.update((s) => ({
      ...s,
      localBackup: normalizeLocalBackup({ ...s.localBackup, ...patch }, s.localBackup),
    }));
    schedulePersist();
  },

  updateSecurity(key, value): void {
    settings.update((s) => ({ ...s, security: { ...s.security, [key]: value } }));
    schedulePersist();
  },

  updateDatabase(key, value): void {
    settings.update((s) => ({ ...s, database: { ...s.database, [key]: value } }));
    schedulePersist();
  },

  updateIntegration(key, value): void {
    settings.update((s) => ({ ...s, integration: { ...s.integration, [key]: value } }));
    schedulePersist();
  },

  updateProxy(key, value): void {
    settings.update((s) => ({
      ...s,
      integration: { ...s.integration, proxy: { ...s.integration.proxy, [key]: value } },
    }));
    schedulePersist();
  },

  async clearProxySecret(): Promise<void> {
    if (isTauriRuntime()) {
      // Persist any pending edit first so the explicit clear is the last write
      // and a queued snapshot cannot restore the deleted credential.
      await appSettings.flush(true);
      await invoke("clear_proxy_secret");
      proxySecretPresenceState.set({ saved: false, unreadable: false });
      settings.update((s) => ({
        ...s,
        integration: {
          ...s.integration,
          proxy: { ...s.integration.proxy, password: "" },
        },
      }));
      return;
    }
    settings.update((s) => ({
      ...s,
      integration: {
        ...s.integration,
        proxy: { ...s.integration.proxy, password: "" },
      },
    }));
    schedulePersist();
  },

  updateRemote(path, key, value): void {
    settings.update((s) => {
      const remoteProfiles = s.remoteProfiles.map((profile) =>
        remoteProfilePath(profile) === path
          ? { ...profile, settings: updateRemoteBlock(profile.settings, key, value) }
          : profile,
      );
      return { ...s, remoteProfiles };
    });
    // A freshly typed credential will be stored on persist: flip presence
    // optimistically so the field can clear to its "saved" placeholder.
    if ((key === "accessKey" || key === "secretKey") && value !== "") {
      secretPresence.update((current) => {
        const prev = current[path] ?? { accessKey: false, secretKey: false };
        return { ...current, [path]: { ...prev, [key]: true } };
      });
    }
    schedulePersist();
  },

  setActiveRemote(path): void {
    settings.update((s) => {
      if (!findRemoteProfile(s.remoteProfiles, path)) return s;
      return { ...s, activeRemote: path };
    });
    schedulePersist();
  },

  addRemoteProfile(kind, name): void {
    settings.update((s) => {
      const sameKind = remoteProfilesForKind(s.remoteProfiles, kind);
      const base = normalizeRemoteProfileName(name, `config_${sameKind.length + 1}`);
      const taken = new Set(sameKind.map((profile) => profile.name));
      let candidate = base;
      let n = 2;
      while (taken.has(candidate)) {
        candidate = `${base}_${n}`;
        n += 1;
      }
      const settingsForProfile = normalizeRemoteSettings(undefined, kind);
      const profile: RemoteProfile = { name: candidate, settings: settingsForProfile };
      const remoteProfiles = [...s.remoteProfiles, profile];
      return { ...s, remoteProfiles, activeRemote: remoteProfilePath(profile) };
    });
    schedulePersist();
  },

  removeRemoteProfile(path): void {
    const state = get(settings);
    const current = findRemoteProfile(state.remoteProfiles, path);
    if (!current || remoteProfilesForKind(state.remoteProfiles, current.settings.kind).length <= 1)
      return;
    secretPresence.update((current) => {
      if (!(path in current)) return current;
      const next = { ...current };
      delete next[path];
      return next;
    });
    settings.update((s) => {
      const remoteProfiles = s.remoteProfiles.filter(
        (profile) => remoteProfilePath(profile) !== path,
      );
      const replacement = remoteProfiles.find(
        (profile) => profile.settings.kind === current.settings.kind,
      );
      const activeRemote =
        s.activeRemote === path && replacement ? remoteProfilePath(replacement) : s.activeRemote;
      return { ...s, remoteProfiles, activeRemote };
    });
    schedulePersist();
  },

  renameRemoteProfile(path, name): void {
    const state = get(settings);
    const current = findRemoteProfile(state.remoteProfiles, path);
    if (!current) return;
    const nextName = normalizeRemoteProfileName(name, "");
    if (nextName === "" || nextName === current.name) return;
    const collides = state.remoteProfiles.some(
      (profile) =>
        remoteProfilePath(profile) !== path &&
        profile.settings.kind === current.settings.kind &&
        profile.name === nextName,
    );
    if (collides) return;

    // A rename changes the profile identity the backend merges credentials
    // by, so stored secrets do not follow it: drop presence for both paths
    // and tell the user to re-enter them.
    const hadSecrets = (() => {
      const presence = get(secretPresence)[path];
      return !!presence && (presence.accessKey || presence.secretKey);
    })();
    secretPresence.update((current) => {
      const next = { ...current };
      delete next[path];
      return next;
    });
    if (hadSecrets) {
      showTip(t(get(settings).general.language, "remote.renamedSecretsReset"), "error");
    }
    settings.update((s) => {
      const remoteProfiles = s.remoteProfiles.map((profile) =>
        remoteProfilePath(profile) === path ? { ...profile, name: nextName } : profile,
      );
      const renamed = remoteProfiles.find(
        (profile) => profile.settings.kind === current.settings.kind && profile.name === nextName,
      );
      const activeRemote =
        s.activeRemote === path && renamed ? remoteProfilePath(renamed) : s.activeRemote;
      return { ...s, remoteProfiles, activeRemote };
    });
    schedulePersist();
  },

  updateBridge(key, value): void {
    settings.update((s) => ({ ...s, bridge: { ...s.bridge, [key]: value } }));
    schedulePersist();
  },

  updateRpc(key, value): void {
    settings.update((s) => ({ ...s, rpc: { ...s.rpc, [key]: value } }));
    schedulePersist();
  },

  updateKeyboard(key, value): void {
    settings.update((s) => ({ ...s, keyboard: { ...s.keyboard, [key]: value } }));
    schedulePersist();
  },

  updateFavicon(key, value): void {
    settings.update((s) => ({ ...s, favicon: { ...s.favicon, [key]: value } }));
    schedulePersist();
  },

  merge(partial): void {
    settings.update((s) => normalizeSettings({ ...s, ...partial }, s));
    schedulePersist();
  },

  async flush(requireSuccess = false): Promise<void> {
    if (persistTimer) {
      clearTimeout(persistTimer);
      persistTimer = null;
    }
    await runPersist();
    if (requireSuccess && persistQueue.hasPending) {
      throw new Error(t(get(settings).general.language, "error.settingsPersistFailed"));
    }
  },

  async disableHotkeyWarning(whenCurrent): Promise<boolean> {
    await appSettings.flush(true);
    if (!whenCurrent()) return false;
    const current = get(settings);
    if (!current.integration.checkHotKeys) return false;
    // Stage the false flag in the existing persistence queue without changing
    // the visible store. Only the current successful acknowledgement publishes
    // it; concurrent user edits retain the queue's usual superseding semantics.
    persistQueue.enqueue(
      normalizeSettings({
        ...current,
        integration: { ...current.integration, checkHotKeys: false },
      }),
    );
    try {
      await appSettings.flush(true);
      return !get(settings).integration.checkHotKeys;
    } catch (error) {
      // The failed false snapshot must never be retried in the background.
      schedulePersist();
      throw error;
    }
  },

  destroy(): void {
    if (persistTimer) clearTimeout(persistTimer);
  },
};

export function selectThemeColors(s: AppSettings): ThemeColors {
  if (s.general.theme === "light" || s.general.theme === "liquid-light") return LIGHT_THEME_COLORS;
  if (s.general.theme === "custom") return s.general.themeColors;
  return DARK_THEME_COLORS;
}
