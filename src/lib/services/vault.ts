import {
  buildHistoryEventFindContext,
  copyHistoryEventFindResult,
} from "$lib/utils/history-event-find";
import {
  buildSimilarPasswordFindContext,
  copySimilarPasswordFindResult,
} from "$lib/utils/similar-password-find";
import { writable, get } from "svelte/store";
import {
  copyExpiryFindIds,
  resolveExpiryFindAction,
  type ExpiryFindRange,
} from "$lib/utils/expiry-find";
import {
  buildPasswordQualityFindContext,
  copyPasswordQualityFindReport,
  PASSWORD_QUALITY_MODEL,
} from "$lib/utils/password-quality-find";
import {
  buildDuplicatePasswordFindContext,
  copyDuplicatePasswordFindReport,
} from "$lib/utils/duplicate-password-find";
import { invoke } from "@tauri-apps/api/core";
import { publishEntryExchange } from "$lib/utils/clipboard";
import {
  applyEntryInputIcon,
  resolveEntryInputIcon,
  resolveEntryPatchIcon,
} from "$lib/utils/entry-input-icon";
import {
  openNativeImportProgress,
  type NativeImportStatusPhase,
} from "$lib/utils/native-import-progress";
import {
  isAndroid,
  isMobile,
  isTauriRuntime,
  appSettings,
  normalizeRecentFiles,
} from "$lib/services/settings";
import type { RemoteProfilePath } from "$lib/types/settings";
import type {
  VaultState,
  QuickFindResult,
  NativeAdvancedSearchResult,
  DuplicatePasswordFindResult,
  PasswordQualityFindResult,
  SimilarPasswordFindMode,
  SimilarPasswordFindResult,
  HistoryEventFindResult,
  DatabaseChangeLog,
  AutoTypeOtpKind,
  AutoTypeOtpResult,
  EntryListValuesResult,
  VaultGroup,
  VaultEntry,
  EntryInput,
  EntrySaveRequest,
  EntrySaveResult,
  EntryDuplicationResult,
  GroupDuplicationResult,
  GroupExpansionResult,
  DatabaseMaintenanceKind,
  DatabaseMaintenanceOffer,
  DatabaseMaintenanceResult,
  ImportEntryInput,
  GroupPathImportInput,
  OnePuxImportResult,
  OnePifImportResult,
  OnePifCounts,
  OnePuxCounts,
  KeePassXmlCounts,
  KeePassXmlImportResult,
  BitwardenCounts,
  BitwardenUriSettings,
  BitwardenImportResult,
  EntryPatch,
  EntryTagOperation,
  EntryExpiryAction,
  EntryIconSelection,
  EntryQuickEditResult,
  CustomIconOrigin,
  CustomIconCatalog,
  CustomIconPreviews,
  CustomIconFile,
  CustomIconImportResult,
  CustomIconExportDestination,
  CustomIconExportResult,
  EntryTagResult,
  AttachmentInput,
  EntryFlags,
  EntryAutoTypeConfig,
  GroupInput,
  GroupReorder,
  EntryReorder,
  GroupSort,
  GroupAutoTypeConfig,
  GroupMeta,
  GroupPropertiesOffer,
  AutoTypeSequenceSuggestions,
  GroupPropertiesPatch,
  CreateVaultRequest,
  TotpCode,
  OtpCodeResult,
  HistoryVersion,
  HistoryEntryPropertyPair,
  HistorySelection,
  HistoryRuleSource,
  EntryStorage,
  AttachmentPreview,
  TempAttachmentRef,
  SecurityReport,
  SimilarPasswordGroup,
  HistoryCleanResult,
  ExpiredEntry,
  ChangeTimelineEvent,
  BreachFinding,
  FaviconReport,
  MutationDelta,
  DatabaseSettings,
  DatabaseSettingsPatch,
  KdfParameters,
  KdfBenchmarkResult,
  KdfUpgradeOffer,
  MasterKeyExpiryOffer,
  VaultOpenResult,
  SessionInfo,
  RemoteObject,
  RemoteMode,
  WebsiteRuleSet,
  FileReloadResult,
} from "$lib/types/vault";
import { copyBitwardenUriSettings } from "$lib/utils/bitwarden-uri-settings";
import { copyLinkedFields } from "$lib/utils/linked-field-draft";
import { editableTagDisplay } from "$lib/utils/editable-tags";
import {
  copyGroupPropertiesPatch,
  copyGroupPropertyValues,
  isGroupPropertyHandle,
} from "$lib/utils/group-properties";
import { buildEntryCustomIconChoices } from "$lib/utils/entry-quick-edit";
import { copyAutoTypeSequenceSuggestions } from "$lib/utils/autotype-sequence-suggestions";
import { ROOT_GROUP_NAME } from "$lib/types/vault";
import { buildDemoVaultState } from "$lib/data/demo-vault";
import { computeTotp } from "$lib/utils/totp";
import { computeSecurityReport } from "$lib/utils/security-report";
import { resolveDemoGroupSearching } from "$lib/utils/group-search";
import { validateGroupMove } from "$lib/utils/group-drag";
import {
  GROUP_REORDER_ACTIONS,
  GROUP_SORT_ACTIONS,
  buildGroupReorderContext,
  planGroupReorder,
} from "$lib/utils/group-reorder";
import { buildGroupExpansionContext, planGroupExpansion } from "$lib/utils/group-expansion";
import {
  buildGroupPreviousParentContext,
  planGroupPreviousParent,
} from "$lib/utils/group-previous-parent";
import {
  buildEntryPreviousParentContext,
  planEntriesPreviousParent,
} from "$lib/utils/entry-previous-parent";
import {
  buildEntryReorderContext,
  planEntriesReorder,
  ENTRY_REORDER_MOVEMENTS,
} from "$lib/utils/entry-reorder";
import { planEntriesMoveToGroup } from "$lib/utils/entry-move-group";
import {
  collectGroups as collectAllGroups,
  findBinGroup,
  findEntry,
  findGroup,
  setGroupsExpandedInTree,
} from "$lib/utils/tree";
import {
  commitNewestSessionState,
  isOlderSessionState,
  resolveListedActiveId,
  SessionSwitchQueue,
  switchSession,
} from "$lib/utils/session-state";
import { t, type I18nKey } from "$lib/i18n";

/** Current UI locale for user-facing service errors (read lazily: the
 *  language can change at runtime via settings). */
function lang() {
  return get(appSettings).general.language;
}

/** Browser-preview guard: every feature-gated throw renders through one
 *  template so locales only translate the feature names. */
function browserUnsupported(featureKey: I18nKey): Error {
  return new Error(t(lang(), "browser.unsupported", { feature: t(lang(), featureKey) }));
}

/** Same template for the browser-mode history guards. */
function browserModeUnsupported(featureKey: I18nKey): Error {
  return new Error(t(lang(), "browser.modeUnsupported", { feature: t(lang(), featureKey) }));
}

/** Label of a picked vault file. `persistable` is `false` for a document
 *  whose provider grant does not survive a restart: such a path must not be
 *  remembered as a recent file, because reopening it would fail. */
export interface VaultLabel {
  name?: string | null;
  persistable?: boolean;
}

interface VaultStore {
  entryListValues: (
    sessionId: string,
    revision: number,
    entryIds: string[],
    columnIds: string[],
    requestId: string,
    whenCurrent: () => boolean,
  ) => Promise<EntryListValuesResult>;
  cancelEntryListValues: (requestId: string) => Promise<void>;
  quickFind: (query: string, revision: number, requestId: string) => Promise<QuickFindResult>;
  advancedSearch: (
    query: import("$lib/utils/entry-search").AdvancedSearchQuery,
    revision: number,
    requestId: string,
  ) => Promise<NativeAdvancedSearchResult>;
  findExpiry: (
    range: ExpiryFindRange,
    revision: number,
    requestId: string,
    whenCurrent?: () => boolean,
  ) => Promise<NativeAdvancedSearchResult>;
  findDuplicatePasswords: (
    revision: number,
    requestId: string,
    whenCurrent?: () => boolean,
  ) => Promise<DuplicatePasswordFindResult>;
  findPasswordQuality: (
    revision: number,
    requestId: string,
    whenCurrent?: () => boolean,
  ) => Promise<PasswordQualityFindResult>;
  findHistoryEvents: (
    revision: number,
    requestId: string,
    whenCurrent?: () => boolean,
  ) => Promise<HistoryEventFindResult>;
  findDatabaseChanges: (
    revision: number,
    requestId: string,
    whenCurrent?: () => boolean,
  ) => Promise<DatabaseChangeLog>;
  findSimilarPasswords: (
    mode: SimilarPasswordFindMode,
    revision: number,
    requestId: string,
    whenCurrent?: () => boolean,
  ) => Promise<SimilarPasswordFindResult>;
  cancelAdvancedSearch: (requestId: string) => Promise<void>;
  cancelQuickFind: (requestId: string) => Promise<void>;
  databaseMaintenanceOffer: (expectedRevision: number) => Promise<DatabaseMaintenanceOffer>;
  maintainDatabase: (
    kind: DatabaseMaintenanceKind,
    expectedRevision: number,
    token: string,
    historyDays?: number,
  ) => Promise<DatabaseMaintenanceResult>;
  prepareChangedFile: () => Promise<FileReloadResult>;
  applyChangedFile: (token: string) => Promise<FileReloadResult>;
  subscribe: typeof state.subscribe;
  tabs: typeof tabs;
  activeId: typeof activeId;
  get: () => VaultState | null;
  getActiveSessionId: () => string | null;
  getSessionEpoch: (sessionId: string) => symbol | undefined;
  callInSession: <T>(sessionId: string, operation: () => Promise<T>) => Promise<T>;
  getDatabaseSettings: () => Promise<DatabaseSettings | null>;
  getKdfUpgradeOffer: () => Promise<KdfUpgradeOffer>;
  getMasterKeyExpiryOffer: () => Promise<MasterKeyExpiryOffer>;
  upgradeWeakKdf: (offer: KdfUpgradeOffer) => Promise<VaultState>;
  benchmarkDatabaseKdf: (
    parameters: KdfParameters,
    targetMs: number,
  ) => Promise<KdfBenchmarkResult>;
  updateDatabaseSettings: (patch: DatabaseSettingsPatch) => Promise<VaultState>;
  open: (
    path: string,
    password: string,
    keyfile?: string,
    label?: VaultLabel,
  ) => Promise<VaultState>;
  create: (request: CreateVaultRequest, label?: VaultLabel) => Promise<VaultState>;
  listRemoteObjects: (profile?: RemoteProfilePath) => Promise<RemoteObject[]>;
  openRemote: (
    key: string,
    password: string,
    keyfile: string | undefined,
    mode: RemoteMode,
  ) => Promise<VaultState>;
  createRemote: (
    key: string,
    password: string,
    kdf: string,
    cipher: string,
    compression: string,
    keyfile: string | undefined,
    mode: RemoteMode,
  ) => Promise<VaultState>;
  /** Upload the open database to `profile`, then switch the session to that
   *  target. Rejects with `REMOTE_EXISTS\n<key>` when the key is taken and
   *  `overwrite` is false. */
  uploadToRemote: (
    profile: RemoteProfilePath,
    key: string,
    mode: RemoteMode,
    overwrite: boolean,
    label?: VaultLabel,
  ) => Promise<VaultState>;
  close: () => Promise<void>;
  /** Close every open session (lock path); `remembered` stays for quick-reopen. */
  closeAll: (
    whenCurrent?: () => boolean,
    copyWindowToken?: string,
    systemLockToken?: string,
    globalIdleToken?: string,
    timedIdle?: boolean,
  ) => Promise<boolean>;
  save: (force?: boolean) => Promise<VaultState>;
  /** Download the remote vault's latest bytes and replace the session. */
  refreshRemote: () => Promise<VaultState>;
  /** Merge the remote vault's latest bytes into the session by entry/group
   *  UUID + last-modified (histories preserved, recycle bin excluded). */
  mergeRemote: () => Promise<VaultState>;
  saveAs: (path: string, label?: VaultLabel) => Promise<VaultState>;
  changeMasterKey: (
    password: string,
    keyfile: string | null,
    expiryToken?: string,
  ) => Promise<VaultState>;
  addEntry: (input: EntryInput) => Promise<VaultState>;
  duplicateEntries: (uuids: string[]) => Promise<EntryDuplicationResult>;
  saveEntry: (request: EntrySaveRequest) => Promise<EntrySaveResult>;
  addEntries: (inputs: ImportEntryInput[]) => Promise<VaultState>;
  addEntriesWithGroupPaths: (
    inputs: GroupPathImportInput[],
    revision: number,
    whenCurrent: () => boolean,
  ) => Promise<VaultState>;
  importKeePassXml: (
    path: string,
    fileName: string | null,
    targetGroupUuid: string | null,
    onProgress?: (phase: NativeImportStatusPhase) => void,
  ) => Promise<KeePassXmlCounts>;
  importBitwarden: (
    path: string,
    fileName: string | null,
    targetGroupUuid: string | null,
    uriSettings: BitwardenUriSettings,
    onProgress?: (phase: NativeImportStatusPhase) => void,
  ) => Promise<BitwardenCounts>;
  importOnePif: (
    path: string,
    fileName: string | null,
    targetGroupUuid: string | null,
    onProgress?: (phase: NativeImportStatusPhase) => void,
  ) => Promise<OnePifCounts>;
  importOnePux: (
    path: string,
    fileName: string | null,
    targetGroupUuid: string | null,
    onProgress?: (phase: NativeImportStatusPhase) => void,
  ) => Promise<OnePuxCounts>;
  updateEntry: (uuid: string, input: EntryInput) => Promise<VaultState>;
  updateEntryFlags: (uuid: string, flags: EntryFlags) => Promise<VaultState>;
  updateEntries: (uuids: string[], patch: EntryPatch) => Promise<VaultState>;
  setEntriesExpiry: (
    uuids: string[],
    action: EntryExpiryAction,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  setEntriesColor: (
    uuids: string[],
    color: string | null,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  setEntriesIcon: (
    uuids: string[],
    selection: EntryIconSelection,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  getCustomIconCatalog: (
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<CustomIconCatalog>;
  getCustomIconPreviews: (
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<CustomIconPreviews>;
  renameCustomIcon: (
    uuid: string,
    name: string,
    origin: CustomIconOrigin,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  deleteCustomIcons: (
    uuids: string[],
    origin: CustomIconOrigin,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  importCustomIcons: (
    files: CustomIconFile[],
    origin: CustomIconOrigin,
    whenCurrent?: () => boolean,
  ) => Promise<CustomIconImportResult>;
  exportCustomIcons: (
    uuids: string[],
    destination: CustomIconExportDestination,
    origin: CustomIconOrigin,
    whenCurrent?: () => boolean,
  ) => Promise<CustomIconExportResult>;
  mutateEntryTags: (
    uuids: string[],
    tags: string[],
    operation: EntryTagOperation,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<EntryTagResult>;
  deleteEntry: (uuid: string, permanent?: boolean) => Promise<VaultState>;
  deleteEntries: (uuids: string[], permanent?: boolean) => Promise<VaultState>;
  moveEntry: (uuid: string, groupUuid: string) => Promise<VaultState>;
  restoreEntry: (uuid: string) => Promise<VaultState>;
  getEntryHistory: (uuid: string) => Promise<HistoryVersion[]>;
  getHistoryEntryProperties: (
    uuid: string,
    selection: HistorySelection,
  ) => Promise<HistoryEntryPropertyPair>;
  getHistoryWebsiteRules: (
    uuid: string,
    selection: HistorySelection,
    source: HistoryRuleSource,
  ) => Promise<WebsiteRuleSet | null>;
  deleteEntryHistory: (uuid: string, selection: HistorySelection) => Promise<VaultState>;
  getEntryStorage: (uuid: string) => Promise<EntryStorage>;
  exportText: (
    kind: "csv" | "xml" | "html",
    path: string,
    includePasswords?: boolean,
    whenCurrent?: () => boolean,
    scope?: import("$lib/types/vault").XmlExportScope,
  ) => Promise<{ postActionFailed: boolean }>;
  exportKdbx: (
    path: string,
    scope: import("$lib/types/vault").XmlExportScope,
    key: { password: string; keyfile: string | null } | null,
    whenCurrent?: () => boolean,
  ) => Promise<{ postActionFailed: boolean }>;
  restoreEntryVersion: (uuid: string, selection: HistorySelection) => Promise<VaultState>;
  totpCode: (uuid: string) => Promise<TotpCode>;
  getEntryPassword: (uuid: string) => Promise<string>;
  getEntryUsername: (uuid: string) => Promise<string>;
  /** Resolve entry OverrideURL / global scheme overrides; `handled: true`
   *  means the backend already launched the command or URL. */
  openEntryUrl: (uuid: string, whenCurrent?: () => boolean) => Promise<{ handled: boolean }>;
  /** KeePass `Entry → Data Exchange → Copy Entry`: put the entries on the
   *  clipboard as a KDBX entry-exchange payload. The payload is built and
   *  written entirely in the backend (it is binary, so the renderer cannot
   *  build it); returns how many entries were copied. */
  copyEntriesExchange: (uuids: string[], encrypt: boolean) => Promise<number>;
  /** KeePass `Entry → Data Exchange → Paste Entry`: insert the clipboard's
   *  entries into `groupUuid` under fresh UUIDs. */
  pasteEntriesExchange: (groupUuid: string) => Promise<{ uuids: string[]; state: VaultState }>;
  getEntryTotp: (uuid: string) => Promise<string | null>;
  getCustomFieldValue: (uuid: string, name: string) => Promise<string | null>;
  getEntryWebsiteRules: (uuid: string) => Promise<WebsiteRuleSet | null>;
  setEntryWebsiteRules: (uuid: string, rules: WebsiteRuleSet | null) => Promise<VaultState>;
  /** Update one custom field's value in place, keeping its protected flag and
   *  every other field untouched. Used by the detail panel inline editor. */
  updateCustomFieldValue: (
    uuid: string,
    name: string,
    value: string,
    protectedField: boolean,
  ) => Promise<VaultState>;
  securityReport: () => Promise<SecurityReport>;
  similarPasswords: () => Promise<SimilarPasswordGroup[]>;
  clearAllHistory: () => Promise<number>;
  expiredEntries: () => Promise<ExpiredEntry[]>;
  changeTimeline: () => Promise<ChangeTimelineEvent[]>;
  checkHibp: (uuids?: string[]) => Promise<BreachFinding[]>;
  cancelHibp: (sessionId?: string | null) => Promise<void>;
  downloadFavicons: (uuids?: string[]) => Promise<FaviconReport>;
  cancelFavicons: (sessionId?: string | null) => Promise<void>;
  toggleFavorite: (uuid: string) => Promise<VaultState>;
  autoType: (uuid: string, sequence?: string, requestId?: string) => Promise<void>;
  autoTypePick: (sessionId: string, uuid: string, requestId: string) => Promise<void>;
  autoTypeOtp: (uuid: string, kind: AutoTypeOtpKind) => Promise<AutoTypeOtpResult["status"]>;
  saveAttachment: (uuid: string, name: string, dest: string) => Promise<void>;
  previewAttachment: (uuid: string, name: string) => Promise<AttachmentPreview>;
  openAttachmentTemp: (uuid: string, name: string) => Promise<TempAttachmentRef>;
  cleanupAttachmentTemp: (token: string) => Promise<void>;
  importAttachmentFromTemp: (uuid: string, name: string, token: string) => Promise<VaultState>;
  /** Add (or replace by name) new attachments to an entry without rewriting
   *  its fields; used by the detail-pane drag-and-drop add flow. */
  addAttachments: (uuid: string, attachments: AttachmentInput[]) => Promise<VaultState>;
  addGroup: (input: GroupInput) => Promise<VaultState>;
  moveGroup: (uuid: string, parentUuid: string, beforeUuid?: string | null) => Promise<VaultState>;
  reorderGroup: (
    uuid: string,
    movement: GroupReorder,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  moveGroupPreviousParent: (
    uuid: string,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  reorderEntries: (
    uuids: readonly string[],
    movement: EntryReorder,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  moveEntriesToGroup: (
    uuids: readonly string[],
    groupUuid: string,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  moveEntriesPreviousParent: (
    uuids: readonly string[],
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  duplicateGroup: (
    uuid: string,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<GroupDuplicationResult>;
  sortGroups: (
    uuid: string,
    scope: GroupSort,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  renameGroup: (uuid: string, name: string) => Promise<VaultState>;
  setGroupIcon: (uuid: string, icon: number | null) => Promise<VaultState>;
  setGroupIconSelection: (
    uuid: string,
    selection: EntryIconSelection | null,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  updateGroupMeta: (uuid: string, meta: GroupMeta) => Promise<VaultState>;
  getGroupProperties: (
    uuid: string,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<GroupPropertiesOffer>;
  getAutoTypeSequenceSuggestions: (
    groupUuid: string,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<AutoTypeSequenceSuggestions>;
  updateGroupProperties: (
    uuid: string,
    patch: GroupPropertiesPatch,
    origin: CustomIconOrigin,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  setGroupExpanded: (uuid: string, expanded: boolean) => Promise<VaultState>;
  setGroupsExpanded: (uuids: string[], expanded: boolean) => Promise<VaultState>;
  setGroupSubtreeExpanded: (
    uuid: string,
    expanded: boolean,
    revision: number,
    whenCurrent?: () => boolean,
  ) => Promise<EntryQuickEditResult>;
  updateEntryAutoType: (uuid: string, input: EntryAutoTypeConfig) => Promise<VaultState>;
  updateGroupAutoType: (uuid: string, input: GroupAutoTypeConfig) => Promise<VaultState>;
  updateDbMeta: (name?: string, description?: string) => Promise<VaultState>;
  deleteGroup: (uuid: string, permanent?: boolean) => Promise<VaultState>;
  restoreGroup: (uuid: string) => Promise<VaultState>;
  emptyRecycleBin: () => Promise<VaultState>;
  refresh: () => Promise<void>;
  /** Switch the active backend session (multi-database tabs). */
  setActiveSession: (sessionId: string) => Promise<VaultState>;
  /** Close one tab's backend session (active close promotes the next one). */
  closeTab: (sessionId: string) => Promise<void>;
  remembered: typeof remembered.subscribe;
  getRemembered: () => RememberedVault | null;
  clearRemembered: () => void;
}

export interface RememberedVault {
  path: string;
  fileName: string;
}

const state = writable<VaultState | null>(null);
/** Open sessions for the tab bar (active first, then parked). */
const tabs = writable<SessionInfo[]>([]);
/** Id of the active backend session (kept in sync with `tabs`). */
const activeId = writable<string | null>(null);

/** Last opened/created vault path, kept across lock so the lock screen can offer a quick reopen. */
const remembered = writable<RememberedVault | null>(null);

const BROWSER_KEY = "secpivot-browser-vault";

let browserState: VaultState | null = null;
let initialized = false;
/** Registry id of the active backend session; the open browser demo uses the
 * synthetic "browser" id so the same view guards work without backend IPC. */
let activeSessionId: string | null = null;
/** Authoritative state cached per open backend session. Every renderer invoke
 * captures one id and updates only that session's cache; a late response can
 * never overwrite the currently visible tab. */
const sessionStates = new Map<string, VaultState>();
/** Epoch changes when a session is intentionally replaced from an external
 * source (remote download). A pre-replacement response must be rejected even
 * if its edit revision happens to be numerically higher. */
const sessionEpochs = new Map<string, symbol>();
/** Tokens of attachments extracted to the temp dir, bound to the session they
 * originated from; discarded on lock/close. */
let tempAttachmentTokens = new Map<string, string>();

/** Database custom icons cached per session, kept across mutation snapshots
 * that omit the image payload. */
const iconCaches = new Map<string, Record<string, string>>();
/** Every backend registry/topology change (open/create/close/switch) and its
 * matching frontend publish completes in invocation order. Ordinary renderer
 * commands do not wait because they address their captured session id. */
const topologyQueue = new SessionSwitchQueue();
/** Invalidate tab-list reads admitted before a successful registry transition. */
let topologyRevision = 0;
/** Temporary override used only while one async service method executes its
 * synchronous pre-await capture. Composite actions must wrap each nested
 * service call separately; a global async context would be unsafe when two
 * sessions run concurrently. */
let invocationSessionId: string | null = null;
/** Brief native commit lease; background reads leave the page interactive. */
export const fileReloadApplying = writable(false);

function applyBackendState(result: VaultState, sessionId?: string | null): VaultState {
  if (!sessionId) return result;
  if (result.customIcons !== undefined) iconCaches.set(sessionId, result.customIcons);
  result.customIcons = { ...(iconCaches.get(sessionId) ?? {}) };
  return result;
}

function captureSessionId(): string {
  const sessionId = invocationSessionId ?? activeSessionId;
  if (!sessionId) throw new Error(t(lang(), "error.noOpenDb"));
  return sessionId;
}

/** Cache one session result and publish it only if that tab is still visible. */
function commitSessionState(sessionId: string, result: VaultState): VaultState {
  const current = sessionStates.get(sessionId);
  if (current && isOlderSessionState(result, current)) return current;
  const normalized = applyBackendState(result, sessionId);
  const committed = commitNewestSessionState(sessionStates, sessionId, normalized);
  if (activeSessionId === sessionId) state.set(committed);
  return committed;
}

function currentSessionEpoch(sessionId: string): symbol | undefined {
  // Reading a completion's owner must never recreate a disposed lifetime.
  return sessionEpochs.get(sessionId);
}

function captureSessionEpoch(sessionId: string): symbol {
  // Explicit callers can address a valid backend session before its first list
  // or snapshot. Register at admission so a subsequent close invalidates it too.
  // A fresh identity also prevents failed re-admission of a disposed id from
  // matching an older reply. It requires no retained list of closed sessions.
  if (!sessionEpochs.has(sessionId)) sessionEpochs.set(sessionId, Symbol());
  return sessionEpochs.get(sessionId)!;
}

function commitSessionStateAtEpoch(
  sessionId: string,
  epoch: symbol,
  result: VaultState,
): VaultState {
  if (currentSessionEpoch(sessionId) !== epoch) {
    const current = sessionStates.get(sessionId);
    if (!current) throw new Error(t(lang(), "error.noOpenDb"));
    return current;
  }
  return commitSessionState(sessionId, result);
}

function replaceSessionState(sessionId: string, result: VaultState): VaultState {
  sessionEpochs.set(sessionId, Symbol());
  const normalized = applyBackendState(result, sessionId);
  sessionStates.set(sessionId, normalized);
  if (activeSessionId === sessionId) state.set(normalized);
  return normalized;
}

/** Apply a lightweight backend mutation delta to the current store state and
 *  return the merged `VaultState` (or null when no session is open). */
function applyBackendDelta(sessionId: string, delta: MutationDelta): VaultState | null {
  const current =
    sessionStates.get(sessionId) ?? (activeSessionId === sessionId ? get(state) : null);
  if (!current) return null;
  if (isOlderSessionState(delta, current)) return current;
  let entryPatches: Map<string, Partial<VaultEntry>> | null = null;
  let groupPatches: Map<string, Partial<VaultGroup>> | null = null;
  if (delta.kind === "favorite") {
    entryPatches = new Map([
      [delta.uuid, { favorite: delta.favorite, modified: delta.modified, size: delta.size }],
    ]);
  } else if (delta.kind === "groupsExpanded") {
    groupPatches = new Map(
      Object.entries(delta.groups).map(([uuid, expanded]) => [uuid, { isExpanded: expanded }]),
    );
  }
  const next = {
    ...current,
    revision: delta.revision,
    statusRevision: delta.statusRevision ?? 0,
    // Native deltas carry the complete status. Legacy deltas retain their
    // prior contract: favorite marks dirty, expansion retains cached status.
    dirty: delta.dirty ?? (delta.kind === "favorite" ? true : current.dirty),
    readOnly: delta.readOnly ?? current.readOnly,
    mirrorWarning: delta.mirrorWarning === undefined ? current.mirrorWarning : delta.mirrorWarning,
    modifiedAt:
      delta.modifiedAt ?? (delta.kind === "favorite" ? delta.modified : current.modifiedAt),
  };
  next.root = applyTreeDelta(current.root, entryPatches, groupPatches);
  return commitSessionState(sessionId, next);
}

/** Clone only the groups along the paths to the mutated nodes and the mutated
 *  nodes themselves, sharing every untouched subtree. Delta mutations must not
 *  deep-clone the whole vault (full JSON serialize/parse on every favorite
 *  toggle), and committed snapshots are immutable — a stale reference must
 *  never observe a mutation, so nodes are replaced, never edited in place. */
function applyTreeDelta(
  root: VaultGroup,
  entryPatches: Map<string, Partial<VaultEntry>> | null,
  groupPatches: Map<string, Partial<VaultGroup>> | null,
): VaultGroup {
  let entries = root.entries;
  if (entryPatches && root.entries.some((entry) => entryPatches.has(entry.uuid))) {
    entries = root.entries.map((entry) => {
      const patch = entryPatches.get(entry.uuid);
      return patch ? { ...entry, ...patch } : entry;
    });
  }
  let children = root.children;
  for (let i = 0; i < children.length; i += 1) {
    const nextChild = applyTreeDelta(children[i], entryPatches, groupPatches);
    if (nextChild !== children[i]) {
      if (children === root.children) children = [...children];
      children[i] = nextChild;
    }
  }
  const groupPatch = groupPatches?.get(root.uuid);
  const changed =
    groupPatch !== undefined || entries !== root.entries || children !== root.children;
  if (!changed) return root;
  return groupPatch
    ? { ...root, ...groupPatch, entries, children }
    : { ...root, entries, children };
}

function deepClone<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

function applyEdit(mutator: (draft: VaultState) => void, markDirty = true): VaultState {
  const current = browserState ?? buildDemoVaultState();
  const next = deepClone(current);
  resolveDemoGroupSearching(next.root);
  if (markDirty) {
    next.dirty = true;
    next.modifiedAt = new Date().toISOString();
  }
  mutator(next);
  resolveDemoGroupSearching(next.root);
  browserState = next;
  return deepClone(next);
}

function ensureBinGroup(root: VaultGroup): VaultGroup {
  const existing = findBinGroup(root);
  if (existing) return existing;
  const bin: VaultGroup = {
    uuid: newUuid(),
    parentUuid: root.uuid,
    name: "Recycle Bin",
    isRecycleBin: true,
    enableSearching: false,
    searchingSetting: false,
    icon: 43,
    isExpanded: !get(appSettings).database.recycleBinCollapse,
    children: [],
    entries: [],
  };
  root.children.push(bin);
  return bin;
}

function removeEntryFromGroup(root: VaultGroup, uuid: string): void {
  const index = root.entries.findIndex((e) => e.uuid === uuid);
  if (index >= 0) {
    root.entries.splice(index, 1);
    return;
  }
  for (const child of root.children) removeEntryFromGroup(child, uuid);
}

function moveEntriesToRoot(draft: VaultState, group: VaultGroup): void {
  for (const entry of group.entries) {
    entry.groupUuid = draft.root.uuid;
    draft.root.entries.push(entry);
  }
  for (const child of group.children) moveEntriesToRoot(draft, child);
}

function pushEntry(group: VaultGroup, entry: VaultEntry): void {
  group.entries.push(entry);
}

async function browserLoad(): Promise<VaultState | null> {
  try {
    const raw = localStorage.getItem(BROWSER_KEY);
    if (raw) {
      const parsed = JSON.parse(raw) as VaultState;
      parsed.revision ??= 0;
      parsed.statusRevision ??= 0;
      resolveDemoGroupSearching(parsed.root);
      return parsed;
    }
  } catch {
    // ignore corrupted demo persistence
  }
  return null;
}

/** Strip secrets (passwords, TOTP seeds, protected custom-field values) from
 * a structural clone so the browser-demo persistence never writes them to
 * localStorage. On reload the entries keep their metadata but secrets are
 * gone. */
function withoutSecrets(value: VaultState): VaultState {
  const clone = deepClone(value);
  const strip = (group: VaultGroup): void => {
    for (const entry of group.entries) {
      delete entry.password;
      delete entry.totp;
      // The demo keeps custom fields inline; protected values must not.
      if (entry.customFields) {
        for (const field of entry.customFields) {
          if (field.protected) field.value = "";
        }
      }
    }
    for (const child of group.children) strip(child);
  };
  strip(clone.root);
  return clone;
}

async function browserPersist(value: VaultState): Promise<void> {
  try {
    localStorage.setItem(BROWSER_KEY, JSON.stringify(withoutSecrets(value)));
  } catch {
    // storage unavailable; in-memory only
  }
}

function newUuid(): string {
  return crypto.randomUUID();
}

function removeGroupFromTree(group: VaultGroup, uuid: string): boolean {
  const index = group.children.findIndex((c) => c.uuid === uuid);
  if (index >= 0) {
    group.children.splice(index, 1);
    return true;
  }
  for (const child of group.children) {
    if (removeGroupFromTree(child, uuid)) return true;
  }
  return false;
}

/** Whether `uuid`'s group already lives inside the recycle-bin subtree. */
function groupInBin(root: VaultGroup, uuid: string): boolean {
  const bin = findBinGroup(root);
  if (!bin) return false;
  if (uuid === bin.uuid) return true;
  const byUuid = new Map(collectAllGroups(root).map((g) => [g.uuid, g]));
  const target = byUuid.get(uuid);
  if (!target) return false;
  let cursor = byUuid.get(target.parentUuid ?? "");
  while (cursor) {
    if (cursor.uuid === bin.uuid) return true;
    cursor = byUuid.get(cursor.parentUuid ?? "");
  }
  return false;
}

/** Mobile document pickers return transient content:// URIs whose grant does
 *  not survive a restart, so they are never persisted for quick reopen. */
function isDocumentUri(path: string): boolean {
  return path.startsWith("content://") || path.startsWith("file://");
}

/** Documents whose provider grant did not survive: they work in this session
 *  but cannot be reopened after a restart, so they must stay out of the
 *  recent list. */
const sessionOnlyPaths = new Set<string>();

/** Move a successfully opened/created vault path to the front of the recent list.
 * Remote (`s3://`) paths are excluded. On Android, SAF grants are persisted so
 * `content://` paths stay reopenable; other document URIs remain transient. */
function rememberRecent(path: string, label?: VaultLabel): void {
  if (!path || path.startsWith("s3://")) return;
  if (isDocumentUri(path) && !(isAndroid() && path.startsWith("content://"))) return;
  // A document the provider refused to grant persistently cannot be reopened
  // after a restart; remembering it would only produce a failing entry.
  if (label?.persistable === false) {
    sessionOnlyPaths.add(path);
    return;
  }
  if (sessionOnlyPaths.has(path)) return;
  const general = get(appSettings).general;
  const current = general.recentFiles;
  const names = { ...general.recentFileNames };
  const displayName = label?.name?.trim();
  if (displayName && isAndroid()) {
    names[path] = Array.from(displayName).slice(0, 120).join("");
  }
  const next = normalizeRecentFiles(
    [path, ...current.filter((p) => p !== path)],
    general.recentFilesMax,
  );
  const kept = new Set(next);
  const nextNames = Object.fromEntries(
    Object.entries(names).filter(([key, name]) => kept.has(key) && name),
  );
  if (next.length !== current.length || next.some((p, i) => p !== current[i])) {
    appSettings.updateGeneral("recentFiles", next);
  }
  if (JSON.stringify(nextNames) !== JSON.stringify(general.recentFileNames)) {
    appSettings.updateGeneral("recentFileNames", nextNames);
  }
}

async function backendInvoke<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
  return invoke<T>(command, args);
}

async function invokeSession<T>(
  command: string,
  args: Record<string, unknown> = {},
  sessionId = captureSessionId(),
): Promise<T> {
  return backendInvoke<T>(command, { ...args, sessionId });
}

async function invokeSessionState(
  command: string,
  args: Record<string, unknown> = {},
  flushSettings = false,
): Promise<VaultState> {
  const sessionId = captureSessionId();
  const epoch = captureSessionEpoch(sessionId);
  if (flushSettings) {
    // Capture origin before yielding; a pending settings write must not move
    // a confirmed deletion onto whichever tab became active in the meantime.
    await appSettings.flush(true);
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
  }
  const result = await invokeSession<VaultState>(command, args, sessionId);
  return commitSessionStateAtEpoch(sessionId, epoch, result);
}

async function mutateQuickEntries(
  command: "set_entries_expiry" | "set_entries_color" | "set_entries_icon",
  uuids: string[],
  args: Record<string, unknown>,
  revision: number,
  whenCurrent?: () => boolean,
): Promise<EntryQuickEditResult> {
  if (!isTauriRuntime()) throw browserUnsupported("menu.editEntry");
  const sessionId = captureSessionId();
  const epoch = captureSessionEpoch(sessionId);
  const targets = [...uuids];
  const parameters = { ...args };
  if (targets.length > 10_000 || !Number.isSafeInteger(revision) || revision < 0)
    throw new Error("ENTRY_EDIT_CANCELLED");
  const admitted = (): boolean =>
    currentSessionEpoch(sessionId) === epoch &&
    activeSessionId === sessionId &&
    (!whenCurrent || whenCurrent());
  if (!admitted()) throw new Error("ENTRY_EDIT_CANCELLED");
  const offer = await invokeSession<{ token: string; revision: number }>(
    "entry_quick_edit_offer",
    { expectedRevision: revision },
    sessionId,
  );
  if (!admitted() || offer.revision !== revision) throw new Error("ENTRY_EDIT_CANCELLED");
  await appSettings.flush(true);
  if (!admitted()) throw new Error("ENTRY_EDIT_CANCELLED");
  const result = await invokeSession<EntryQuickEditResult>(
    command,
    {
      ...parameters,
      uuids: targets,
      expectedRevision: revision,
      token: offer.token,
    },
    sessionId,
  );
  if (!admitted()) throw new Error("ENTRY_EDIT_CANCELLED");
  return {
    changed: result.changed,
    state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
  };
}

function requireCustomIconOrigin(origin: CustomIconOrigin): CustomIconOrigin {
  if (
    !origin ||
    !Number.isSafeInteger(origin.revision) ||
    origin.revision < 0 ||
    typeof origin.token !== "string" ||
    !/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(origin.token) ||
    /^0{8}-0{4}-0{4}-0{4}-0{12}$/.test(origin.token)
  )
    throw new Error("ICON_MANAGEMENT_CANCELLED");
  return { token: origin.token, revision: origin.revision };
}

async function mutateCustomIcons(
  command: "rename_custom_icon" | "delete_custom_icons",
  args: Record<string, unknown>,
  origin: CustomIconOrigin,
  whenCurrent?: () => boolean,
): Promise<EntryQuickEditResult> {
  if (!isTauriRuntime()) throw browserUnsupported("menu.editEntry");
  const source = requireCustomIconOrigin(origin);
  const parameters = { ...args };
  const sessionId = captureSessionId();
  const epoch = captureSessionEpoch(sessionId);
  const admitted = (): boolean =>
    currentSessionEpoch(sessionId) === epoch &&
    activeSessionId === sessionId &&
    (!whenCurrent || whenCurrent());
  if (!admitted()) throw new Error("ICON_MANAGEMENT_CANCELLED");
  await appSettings.flush(true);
  if (!admitted()) throw new Error("ICON_MANAGEMENT_CANCELLED");
  const result = await invokeSession<EntryQuickEditResult>(
    command,
    {
      ...parameters,
      expectedRevision: source.revision,
      token: source.token,
    },
    sessionId,
  );
  if (!admitted()) throw new Error("ICON_MANAGEMENT_CANCELLED");
  return {
    changed: result.changed,
    state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
  };
}

async function invokeCustomIconFiles<T>(
  command: "import_custom_icons" | "export_custom_icons",
  args: Record<string, unknown>,
  origin: CustomIconOrigin,
  whenCurrent?: () => boolean,
): Promise<{ result: T; sessionId: string; epoch: symbol }> {
  if (!isTauriRuntime()) throw browserUnsupported("customIcons.title");
  const source = requireCustomIconOrigin(origin);
  const parameters = { ...args };
  const sessionId = captureSessionId();
  const epoch = captureSessionEpoch(sessionId);
  const admitted = (): boolean =>
    currentSessionEpoch(sessionId) === epoch &&
    activeSessionId === sessionId &&
    (!whenCurrent || whenCurrent());
  if (!admitted()) throw new Error("ICON_MANAGEMENT_CANCELLED");
  await appSettings.flush(true);
  if (!admitted()) throw new Error("ICON_MANAGEMENT_CANCELLED");
  const result = await invokeSession<T>(
    command,
    {
      ...parameters,
      expectedRevision: source.revision,
      token: source.token,
    },
    sessionId,
  );
  if (!admitted()) throw new Error("ICON_MANAGEMENT_CANCELLED");
  return { result, sessionId, epoch };
}

function validIconFilePath(path: unknown): path is string {
  return (
    typeof path === "string" &&
    path.length > 0 &&
    !path.includes("\0") &&
    new TextEncoder().encode(path).byteLength <= 32_768
  );
}

async function mutateSelectedHistory(
  command: "restore_entry_version" | "delete_entry_history",
  uuid: string,
  selection: HistorySelection,
): Promise<VaultState> {
  requireHistorySelection(selection);
  const sessionId = captureSessionId();
  const epoch = captureSessionEpoch(sessionId);
  try {
    const result = await invokeSession<VaultState>(
      command,
      { uuid, index: selection.index, selectionToken: selection.selectionToken },
      sessionId,
    );
    if (currentSessionEpoch(sessionId) !== epoch) {
      throw new Error(t(lang(), "error.historyStale"));
    }
    return commitSessionStateAtEpoch(sessionId, epoch, result);
  } catch (error) {
    if (String(error).includes("HISTORY_SELECTION_STALE:")) {
      throw new Error(t(lang(), "error.historyStale"));
    }
    throw error;
  }
}

function requireHistorySelection(selection: HistorySelection): void {
  if (
    !selection ||
    !Number.isSafeInteger(selection.index) ||
    selection.index < 0 ||
    typeof selection.selectionToken !== "string" ||
    !selection.selectionToken
  ) {
    throw new Error(t(lang(), "error.historyStale"));
  }
}

async function invokeSessionDelta(
  command: string,
  args: Record<string, unknown> = {},
): Promise<VaultState> {
  const sessionId = captureSessionId();
  const epoch = captureSessionEpoch(sessionId);
  const delta = await invokeSession<MutationDelta>(command, args, sessionId);
  if (currentSessionEpoch(sessionId) !== epoch) {
    const current = sessionStates.get(sessionId);
    if (!current) throw new Error(t(lang(), "error.noOpenDb"));
    return current;
  }
  const result = applyBackendDelta(sessionId, delta);
  if (!result) throw new Error(t(lang(), "error.noOpenDb"));
  return result;
}

async function refreshInternal(sessionId = activeSessionId): Promise<VaultState | null> {
  if (isTauriRuntime()) {
    const epoch = sessionId ? captureSessionEpoch(sessionId) : undefined;
    const value = await backendInvoke<VaultState | null>("get_vault_state", {
      sessionId,
    });
    if (value && sessionId && epoch) return commitSessionStateAtEpoch(sessionId, epoch, value);
    return value;
  }
  const value = browserState ? deepClone(browserState) : null;
  activeSessionId = value ? "browser" : null;
  state.set(value ? applyBackendState(value) : null);
  return value;
}

/** Refresh the tab-bar session list from the backend. */
async function refreshTabs(): Promise<void> {
  if (isTauriRuntime()) {
    const topology = topologyRevision;
    const list = await backendInvoke<SessionInfo[]>("list_sessions");
    if (topology !== topologyRevision) return;
    // Existing backend tabs may be listed before their first snapshot is loaded.
    for (const tab of list) {
      captureSessionEpoch(tab.sessionId);
    }
    activeSessionId = resolveListedActiveId(activeSessionId, list);
    tabs.set(list);
    activeId.set(activeSessionId);
    return;
  }
  const current = browserState ?? get(state);
  activeSessionId = current ? "browser" : null;
  activeId.set(activeSessionId);
  tabs.set(
    current
      ? [
          {
            sessionId: "browser",
            fileName: current.fileName,
            path: current.path,
            dirty: current.dirty,
          },
        ]
      : [],
  );
}

/** A cancelled/failed native close retains all epochs and decrypted views.
 * Earlier saves in a multi-vault attempt may have succeeded; publish their
 * status and any read-only transition without treating the failure as close. */
let closePending = false;
const nativeCloseRequests = new Set<string>();
export const vaultClosePending = writable(false);

/** Native background close events own separate tokens from renderer commands. */
export function setNativeVaultClosePending(requestId: string, pending: boolean): void {
  if (pending && nativeCloseRequests.size < 16) nativeCloseRequests.add(requestId);
  else nativeCloseRequests.delete(requestId);
  vaultClosePending.set(isVaultClosePending());
}

/** Native dialogs can blur before their focus-lease event arrives. */
export function isVaultClosePending(): boolean {
  return closePending || nativeCloseRequests.size > 0;
}

async function invokeClose<T = void>(command: string, args?: Record<string, unknown>): Promise<T> {
  closePending = true;
  vaultClosePending.set(true);
  try {
    return await backendInvoke<T>(command, args);
  } catch (error) {
    await refreshTabs().catch(() => undefined);
    if (activeSessionId) await refreshInternal(activeSessionId).catch(() => undefined);
    throw error;
  } finally {
    closePending = false;
    vaultClosePending.set(isVaultClosePending());
  }
}

/** Native closures name only the lifetimes they actually wiped. Drop those
 * epochs immediately; synchronize topology in the existing open/switch queue.
 * A delayed notification cannot erase a newly opened, differently identified tab. */
export function reconcileNativeWorkspace(closedSessionIds: readonly string[] = []): Promise<void> {
  const forget = (ids: ReadonlySet<string>): void => {
    for (const id of ids) {
      sessionEpochs.delete(id);
      sessionStates.delete(id);
      iconCaches.delete(id);
    }
    for (const [token, owner] of tempAttachmentTokens) {
      if (ids.has(owner)) tempAttachmentTokens.delete(token);
    }
    if (activeSessionId && ids.has(activeSessionId)) {
      activeSessionId = null;
      activeId.set(null);
      state.set(null);
    }
    tabs.update((list) => list.filter((tab) => !ids.has(tab.sessionId)));
  };
  topologyRevision++;
  forget(new Set(closedSessionIds));
  return topologyQueue.enqueue(async () => {
    const revision = topologyRevision;
    await refreshTabs();
    if (revision !== topologyRevision) return;
    const existing = new Set(get(tabs).map((tab) => tab.sessionId));
    forget(new Set([...sessionEpochs.keys()].filter((id) => !existing.has(id))));
    if (!activeSessionId) {
      state.set(null);
      return;
    }
    await refreshInternal(activeSessionId);
  });
}

/** Best-effort cleanup of every extracted temp attachment (lock/close path). */
async function discardTempAttachments(): Promise<void> {
  await discardTempAttachmentsForSession();
}

/** Discard only one tab's extracted attachments when closing that tab. */
async function discardTempAttachmentsForSession(sessionId?: string): Promise<void> {
  const tokens = [...tempAttachmentTokens.entries()]
    .filter(([, owner]) => sessionId === undefined || owner === sessionId)
    .map(([token]) => token);
  if (!isTauriRuntime()) {
    for (const token of tokens) tempAttachmentTokens.delete(token);
    return;
  }
  await Promise.all(
    tokens.map(async (token) => {
      try {
        await backendInvoke("cleanup_attachment_temp", { token });
        tempAttachmentTokens.delete(token);
      } catch {
        // Keep the token so a later close/lock cleanup can retry it.
      }
    }),
  );
}

async function ensureBrowserLoaded(): Promise<VaultState> {
  if (browserState) return browserState;
  browserState = (await browserLoad()) ?? buildDemoVaultState();
  return browserState;
}

export const vault: VaultStore = {
  async entryListValues(sessionId, revision, entryIds, columnIds, requestId, whenCurrent) {
    if (!isTauriRuntime()) throw browserUnsupported("settings.entryListShowDerefData");
    const epoch = captureSessionEpoch(sessionId);
    const current = () => currentSessionEpoch(sessionId) === epoch && whenCurrent();
    if (!current()) throw new Error("ENTRY_LIST_STALE");
    // Flush the renderer's actual preference before the native policy is read.
    // Cancellation while a save is pending must not start a superseded query.
    await appSettings.flush(true);
    if (!current()) throw new Error("ENTRY_LIST_STALE");
    const result = await backendInvoke<EntryListValuesResult>("entry_list_values", {
      sessionId,
      revision,
      entryIds,
      columnIds,
      requestId,
    });
    if (!current() || result.revision !== revision) throw new Error("ENTRY_LIST_STALE");
    return result;
  },
  async cancelEntryListValues(requestId) {
    if (isTauriRuntime()) await backendInvoke("cancel_entry_list_values", { requestId });
  },
  async quickFind(query, revision, requestId): Promise<QuickFindResult> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featDbSettings");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const result = await backendInvoke<QuickFindResult>("quick_find_entries", {
      sessionId,
      query,
      revision,
      requestId,
    });
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error("QUICK_FIND_STALE");
    return result;
  },
  async cancelQuickFind(requestId): Promise<void> {
    if (isTauriRuntime()) await backendInvoke("cancel_quick_find", { requestId });
  },
  async advancedSearch(query, revision, requestId): Promise<NativeAdvancedSearchResult> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featDbSettings");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const result = await backendInvoke<NativeAdvancedSearchResult>("advanced_search_entries", {
      sessionId,
      query,
      revision,
      requestId,
    });
    if (currentSessionEpoch(sessionId) !== epoch || result.revision !== revision)
      throw new Error("ADVANCED_SEARCH_STALE");
    return result;
  },
  async findExpiry(range, revision, requestId, whenCurrent): Promise<NativeAdvancedSearchResult> {
    if (
      !isTauriRuntime() ||
      resolveExpiryFindAction(`find-expiry-${range}`) !== range ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      typeof requestId !== "string" ||
      !/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(requestId)
    )
      throw new Error("EXPIRY_FIND_UNAVAILABLE");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const original = get(state);
    const root = original?.root;
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      get(state) === original &&
      original?.root === root &&
      original?.revision === revision &&
      (!whenCurrent || whenCurrent());
    if (!original || !root || !admitted()) throw new Error("EXPIRY_FIND_STALE");
    const context = buildEntryPreviousParentContext(root);
    if (!context) throw new Error("EXPIRY_FIND_UNAVAILABLE");
    const result = await backendInvoke<NativeAdvancedSearchResult>("find_expiry_entries", {
      sessionId,
      range,
      revision,
      requestId,
    });
    if (!admitted()) throw new Error("EXPIRY_FIND_STALE");
    const ids = copyExpiryFindIds(root, result, revision, context);
    if (!ids) throw new Error("EXPIRY_FIND_UNAVAILABLE");
    return { revision, entryIds: [...ids] };
  },
  async findDuplicatePasswords(
    revision,
    requestId,
    whenCurrent,
  ): Promise<DuplicatePasswordFindResult> {
    if (
      !isTauriRuntime() ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      typeof requestId !== "string" ||
      !/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(requestId)
    )
      throw new Error("DUPLICATE_PASSWORD_FIND_UNAVAILABLE");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const original = get(state);
    const root = original?.root;
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      get(state) === original &&
      original?.root === root &&
      original?.revision === revision &&
      (!whenCurrent || whenCurrent());
    if (!original || !root || !admitted()) throw new Error("DUPLICATE_PASSWORD_FIND_STALE");
    const context = buildDuplicatePasswordFindContext(root);
    if (!context) throw new Error("DUPLICATE_PASSWORD_FIND_UNAVAILABLE");
    const result = await backendInvoke<DuplicatePasswordFindResult>("find_duplicate_passwords", {
      sessionId,
      revision,
      requestId,
    });
    if (!admitted()) throw new Error("DUPLICATE_PASSWORD_FIND_STALE");
    const report = copyDuplicatePasswordFindReport(root, result, revision, context);
    if (!report) throw new Error("DUPLICATE_PASSWORD_FIND_UNAVAILABLE");
    return { revision, groups: report.groups.map((group) => [...group]) };
  },
  async findPasswordQuality(revision, requestId, whenCurrent): Promise<PasswordQualityFindResult> {
    if (
      !isTauriRuntime() ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      typeof requestId !== "string" ||
      !/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(requestId)
    )
      throw new Error("PASSWORD_QUALITY_FIND_UNAVAILABLE");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const original = get(state);
    const root = original?.root;
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      get(state) === original &&
      original?.root === root &&
      original?.revision === revision &&
      (!whenCurrent || whenCurrent());
    if (!original || !root || !admitted()) throw new Error("PASSWORD_QUALITY_FIND_STALE");
    const context = buildPasswordQualityFindContext(root);
    if (!context) throw new Error("PASSWORD_QUALITY_FIND_UNAVAILABLE");
    const result = await backendInvoke<PasswordQualityFindResult>("find_password_quality", {
      sessionId,
      revision,
      requestId,
    });
    if (!admitted()) throw new Error("PASSWORD_QUALITY_FIND_STALE");
    const report = copyPasswordQualityFindReport(root, result, revision, context);
    if (!report) throw new Error("PASSWORD_QUALITY_FIND_UNAVAILABLE");
    return {
      revision,
      model: PASSWORD_QUALITY_MODEL,
      rows: [...report.entryIds].map((entryId) => ({
        entryId,
        quality: report.qualities.get(entryId)!,
      })),
    };
  },
  async findHistoryEvents(revision, requestId, whenCurrent): Promise<HistoryEventFindResult> {
    if (
      !isTauriRuntime() ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      typeof requestId !== "string" ||
      !/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(requestId)
    )
      throw new Error("HISTORY_EVENT_FIND_UNAVAILABLE");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const original = get(state);
    const root = original?.root;
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      get(state) === original &&
      original?.root === root &&
      original?.revision === revision &&
      (!whenCurrent || whenCurrent());
    if (!original || !root || !admitted()) throw new Error("HISTORY_EVENT_FIND_STALE");
    const context = buildHistoryEventFindContext(root);
    if (!context) throw new Error("HISTORY_EVENT_FIND_UNAVAILABLE");
    const result = await backendInvoke<HistoryEventFindResult>("find_history_events", {
      sessionId,
      revision,
      requestId,
    });
    if (!admitted()) throw new Error("HISTORY_EVENT_FIND_STALE");
    const resultCopy = copyHistoryEventFindResult(root, result, revision, context);
    if (!resultCopy) throw new Error("HISTORY_EVENT_FIND_UNAVAILABLE");
    return resultCopy;
  },
  async findDatabaseChanges(
    revision: number,
    requestId: string,
    whenCurrent?: () => boolean,
  ): Promise<DatabaseChangeLog> {
    if (
      !isTauriRuntime() ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      typeof requestId !== "string" ||
      !/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(requestId)
    )
      throw new Error("DATABASE_CHANGE_LOG_UNAVAILABLE");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const original = get(state);
    const root = original?.root;
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      get(state) === original &&
      original?.root === root &&
      original?.revision === revision &&
      (!whenCurrent || whenCurrent());
    if (!original || !root || !admitted()) throw new Error("DATABASE_CHANGE_LOG_STALE");
    const result = await backendInvoke<DatabaseChangeLog>("find_database_changes", {
      sessionId,
      revision,
      requestId,
    });
    if (!admitted()) throw new Error("DATABASE_CHANGE_LOG_STALE");
    if (!result || result.revision !== revision || !Array.isArray(result.records))
      throw new Error("DATABASE_CHANGE_LOG_UNAVAILABLE");
    return result;
  },
  async findSimilarPasswords(
    mode,
    revision,
    requestId,
    whenCurrent,
  ): Promise<SimilarPasswordFindResult> {
    if (
      (mode !== "pairs" && mode !== "clusters") ||
      !isTauriRuntime() ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      typeof requestId !== "string" ||
      !/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(requestId)
    )
      throw new Error("SIMILAR_PASSWORD_FIND_UNAVAILABLE");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const original = get(state);
    const root = original?.root;
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      get(state) === original &&
      original?.root === root &&
      original?.revision === revision &&
      (!whenCurrent || whenCurrent());
    if (!original || !root || !admitted()) throw new Error("SIMILAR_PASSWORD_FIND_STALE");
    const context = buildSimilarPasswordFindContext(root);
    if (!context) throw new Error("SIMILAR_PASSWORD_FIND_UNAVAILABLE");
    const result = await backendInvoke<SimilarPasswordFindResult>("find_similar_passwords", {
      sessionId,
      revision,
      requestId,
      mode,
    });
    if (!admitted()) throw new Error("SIMILAR_PASSWORD_FIND_STALE");
    const resultCopy = copySimilarPasswordFindResult(root, result, revision, mode, context);
    if (!resultCopy) throw new Error("SIMILAR_PASSWORD_FIND_UNAVAILABLE");
    return resultCopy;
  },
  async cancelAdvancedSearch(requestId): Promise<void> {
    if (isTauriRuntime()) await backendInvoke("cancel_advanced_search", { requestId });
  },
  async databaseMaintenanceOffer(expectedRevision) {
    if (!isTauriRuntime()) throw browserUnsupported("maintenance.title");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const offer = await invokeSession<DatabaseMaintenanceOffer>(
      "database_maintenance_offer",
      {
        expectedRevision,
      },
      sessionId,
    );
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    return offer;
  },
  async maintainDatabase(kind, expectedRevision, token, historyDays) {
    if (!isTauriRuntime()) throw browserUnsupported("maintenance.title");
    if (
      historyDays !== undefined &&
      (kind !== "oldHistory" ||
        !Number.isInteger(historyDays) ||
        historyDays < 0 ||
        historyDays > 3650)
    )
      throw new Error(t(lang(), "maintenance.failed"));
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    await appSettings.flush(true);
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    const result = await invokeSession<DatabaseMaintenanceResult>(
      "maintain_database",
      {
        kind,
        expectedRevision,
        token,
        ...(historyDays === undefined ? {} : { historyDays }),
      },
      sessionId,
    );
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    const committed = commitSessionStateAtEpoch(sessionId, epoch, result.state);
    await refreshTabs();
    return { ...result, state: committed };
  },
  async prepareChangedFile(): Promise<FileReloadResult> {
    if (!isTauriRuntime()) return { status: "disabled", token: null, state: null };
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    await appSettings.flush(true);
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    const result = await backendInvoke<FileReloadResult>("reload_changed_vault", { sessionId });
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    return result;
  },
  async applyChangedFile(token): Promise<FileReloadResult> {
    if (!isTauriRuntime()) return { status: "disabled", token: null, state: null };
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    if (get(fileReloadApplying)) return { status: "busy", token: null, state: null };
    fileReloadApplying.set(true);
    try {
      const result = await backendInvoke<FileReloadResult>("apply_changed_vault", {
        sessionId,
        token,
      });
      if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
      if (result.state) {
        const committed = commitSessionStateAtEpoch(sessionId, epoch, result.state);
        result.state = replaceSessionState(sessionId, committed);
        await refreshTabs();
      }
      return result;
    } finally {
      fileReloadApplying.set(false);
    }
  },
  subscribe: state.subscribe,
  tabs,
  activeId,

  /** Current vault snapshot (or `null` when closed) without subscribing. */
  get(): VaultState | null {
    return get(state);
  },

  /** Active tab id (synthetic "browser" in the demo; null when closed). */
  getActiveSessionId(): string | null {
    return activeSessionId;
  },

  /** Run an operation with every session-scoped vault call bound to
   *  `sessionId`, even when another tab is active. Async work after the first
   *  await is no longer bound — keep overrides synchronous. */
  callInSession<T>(sessionId: string, operation: () => Promise<T>): Promise<T> {
    const previous = invocationSessionId;
    invocationSessionId = sessionId;
    try {
      // Async functions execute synchronously until their first await; every
      // session-scoped vault method captures the override in that segment.
      return operation();
    } finally {
      invocationSessionId = previous;
    }
  },

  /** Database storage settings (KDF/cipher/compression/history cap) of the
   *  addressed session; `null` outside Tauri. */
  async getDatabaseSettings(): Promise<DatabaseSettings | null> {
    if (!isTauriRuntime()) return null;
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const result = await backendInvoke<DatabaseSettings | null>("get_database_settings", {
      sessionId,
    });
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    return result;
  },

  getSessionEpoch: currentSessionEpoch,

  async getKdfUpgradeOffer(): Promise<KdfUpgradeOffer> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featDbSettings");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const offer = await backendInvoke<KdfUpgradeOffer>("get_kdf_upgrade_offer", { sessionId });
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    return offer;
  },

  async getMasterKeyExpiryOffer(): Promise<MasterKeyExpiryOffer> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featDbSettings");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const offer = await backendInvoke<MasterKeyExpiryOffer>("get_master_key_expiry_offer", {
      sessionId,
    });
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    return offer;
  },

  async upgradeWeakKdf(offer: KdfUpgradeOffer): Promise<VaultState> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featDbSettings");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const result = await backendInvoke<VaultState>("upgrade_weak_kdf", {
      sessionId,
      token: offer.token,
      expected: offer.parameters,
    });
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    const committed = commitSessionStateAtEpoch(sessionId, epoch, result);
    await refreshTabs();
    return committed;
  },

  /** Credential-free calibration, bound to the original session lifetime. */
  async benchmarkDatabaseKdf(
    parameters: KdfParameters,
    targetMs: number,
  ): Promise<KdfBenchmarkResult> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featDbSettings");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const result = await backendInvoke<KdfBenchmarkResult>("benchmark_database_kdf", {
      sessionId,
      parameters,
      targetMs,
    });
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    return result;
  },

  /** Patch database storage settings; epoch-guarded commit. */
  async updateDatabaseSettings(patch: DatabaseSettingsPatch): Promise<VaultState> {
    if (isTauriRuntime()) {
      const sessionId = captureSessionId();
      const epoch = captureSessionEpoch(sessionId);
      const result = await backendInvoke<VaultState>("update_database_settings", {
        sessionId,
        patch,
      });
      return commitSessionStateAtEpoch(sessionId, epoch, result);
    }
    throw browserUnsupported("browser.featDbSettings");
  },

  remembered: remembered.subscribe,
  /** Last opened local vault for the lock screen quick-reopen; `null` after a
   *  remote open (a remote session cannot be reopened from the lock screen). */
  getRemembered(): RememberedVault | null {
    return get(remembered);
  },
  clearRemembered(): void {
    remembered.set(null);
  },

  /** Open a local KDBX file; serializes through the topology queue, records
   *  the path for quick reopen and recent files, and switches the tab bar. */
  async open(path, password, keyfile, label): Promise<VaultState> {
    if (isTauriRuntime()) {
      return topologyQueue.enqueue(async () => {
        await appSettings.flush(true);
        const result = await backendInvoke<VaultOpenResult>("open_vault", {
          path,
          password,
          keyfile: keyfile || null,
        });
        topologyRevision++;
        activeSessionId = result.sessionId;
        sessionEpochs.set(result.sessionId, Symbol());
        commitSessionState(result.sessionId, result.state);
        remembered.set({
          path: result.state.path,
          fileName: label?.name ?? result.state.fileName,
        });
        rememberRecent(result.state.path, label);
        await refreshTabs();
        return result.state;
      });
    }
    browserState = (await browserLoad()) ?? buildDemoVaultState();
    browserState.path = path;
    browserState.fileName = path.split(/[\\/]/).pop() ?? "vault.kdbx";
    const result = deepClone(browserState);
    activeSessionId = "browser";
    state.set(applyBackendState(result));
    remembered.set({ path: result.path, fileName: label?.name ?? result.fileName });
    rememberRecent(result.path, label);
    await refreshTabs();
    return result;
  },

  async create(request: CreateVaultRequest, label): Promise<VaultState> {
    if (isTauriRuntime()) {
      return topologyQueue.enqueue(async () => {
        const result = await backendInvoke<VaultOpenResult>("create_vault", {
          ...request,
          keyfile: request.keyfile || null,
        });
        topologyRevision++;
        activeSessionId = result.sessionId;
        sessionEpochs.set(result.sessionId, Symbol());
        commitSessionState(result.sessionId, result.state);
        remembered.set({
          path: result.state.path,
          fileName: label?.name ?? result.state.fileName,
        });
        rememberRecent(result.state.path, label);
        await refreshTabs();
        return result.state;
      });
    }
    const fresh = buildDemoVaultState();
    fresh.path = request.path;
    fresh.fileName = request.path.split(/[\\/]/).pop() ?? "vault.kdbx";
    fresh.dirty = false;
    browserState = fresh;
    const result = deepClone(fresh);
    activeSessionId = "browser";
    state.set(applyBackendState(result));
    remembered.set({ path: result.path, fileName: label?.name ?? result.fileName });
    rememberRecent(result.path, label);
    await browserPersist(result);
    await refreshTabs();
    return result;
  },

  /** Close the active session: zeroizes its backend state, discards its temp
   *  attachments, drops the remembered credential when not persisted, and
   *  promotes the next tab (clearing all state when none remains). */
  async close(): Promise<void> {
    if (isTauriRuntime()) {
      // Capture the target inside the queue: a switch enqueued earlier must
      // win over the id visible at call time.
      return topologyQueue.enqueue(async () => {
        const closingId = activeSessionId;
        if (!closingId) return;
        const path = get(tabs).find((t) => t.sessionId === closingId)?.path ?? get(state)?.path;
        await appSettings.flush();
        await invokeClose("close_vault", { sessionId: closingId });
        topologyRevision++;
        sessionStates.delete(closingId);
        iconCaches.delete(closingId);
        sessionEpochs.delete(closingId);
        if (path && !get(appSettings).security.rememberPassword) {
          void backendInvoke("clear_saved_credential", { path }).catch(() => undefined);
        }
        const list = await backendInvoke<SessionInfo[]>("list_sessions");
        activeSessionId = list[0]?.sessionId ?? null;
        tabs.set(list);
        activeId.set(activeSessionId);
        const remaining = activeSessionId ? await refreshInternal(activeSessionId) : null;
        if (!remaining) {
          state.set(null);
          sessionStates.clear();
          iconCaches.clear();
          sessionEpochs.clear();
        } else if (remaining.path.startsWith("s3://")) {
          remembered.set(null);
        } else {
          remembered.set({ path: remaining.path, fileName: remaining.fileName });
        }
        await discardTempAttachmentsForSession(closingId);
      });
    }
    browserState = null;
    sessionStates.clear();
    iconCaches.clear();
    sessionEpochs.clear();
    activeSessionId = null;
    state.set(null);
    tabs.set([]);
    activeId.set(null);
  },

  /** Lock-everything path shared by lock/idle/focus-loss: closes all backend
   *  sessions (zeroizing keys server-side) and discards every temp
   *  attachment directory. */
  async closeAll(
    whenCurrent?: () => boolean,
    copyWindowToken?: string,
    systemLockToken?: string,
    globalIdleToken?: string,
    timedIdle?: boolean,
  ): Promise<boolean> {
    if (isTauriRuntime()) {
      return topologyQueue.enqueue(async () => {
        // A copy follow-up may have queued behind open/switch. Admit it only
        // while its original visible lifetime remains current. Manual lock
        // omits the predicate and always closes every session.
        if (whenCurrent && !whenCurrent()) return false;
        // Capture every open vault path before the backend wipes the
        // sessions: when `rememberPassword` is disabled the OS-stored master
        // passwords must be dropped on lock, mirroring `close`/`closeTab`.
        const openPaths = new Set<string>();
        for (const tab of get(tabs)) {
          if (tab.path) openPaths.add(tab.path);
        }
        const activePath = get(state)?.path;
        if (activePath) openPaths.add(activePath);
        const dropSaved = !get(appSettings).security.rememberPassword;
        await appSettings.flush(true);
        if (whenCurrent && !whenCurrent()) return false;
        const exiting = await invokeClose<boolean>("close_all_vaults", {
          ...(copyWindowToken ? { copyWindowToken } : {}),
          ...(systemLockToken ? { systemLockToken } : {}),
          ...(globalIdleToken ? { globalIdleToken } : {}),
          ...(timedIdle ? { timedIdle: true } : {}),
        });
        topologyRevision++;
        activeSessionId = null;
        browserState = null;
        sessionStates.clear();
        iconCaches.clear();
        sessionEpochs.clear();
        state.set(null);
        tabs.set([]);
        activeId.set(null);
        if (dropSaved) {
          for (const path of openPaths) {
            void backendInvoke("clear_saved_credential", { path }).catch(() => undefined);
          }
        }
        await discardTempAttachments();
        return exiting === true;
      });
    }
    if (whenCurrent && !whenCurrent()) return false;
    await discardTempAttachments();
    if (whenCurrent && !whenCurrent()) return false;
    browserState = null;
    sessionStates.clear();
    iconCaches.clear();
    sessionEpochs.clear();
    activeSessionId = null;
    state.set(null);
    tabs.set([]);
    activeId.set(null);
    return false;
  },

  /** List remote vault objects under `profile` (`.kdbx` first, key
   *  descending), defaulting to the active profile. Flushes pending settings
   *  so a just-added profile is visible to the backend. */
  async listRemoteObjects(
    profile: RemoteProfilePath = get(appSettings).activeRemote,
  ): Promise<RemoteObject[]> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featRemote");
    await appSettings.flush();
    return backendInvoke<RemoteObject[]>("s3_list_objects", { profile });
  },

  /** Download and open a remote vault. `mode` is `"memory"` (upload back only)
   *  or `"local"` (mirror under Storage/remote/…); clears the remembered local
   *  path since a remote session cannot be reopened from the lock screen. */
  async openRemote(key, password, keyfile, mode): Promise<VaultState> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featRemote");
    return topologyQueue.enqueue(async () => {
      await appSettings.flush(true);
      const result = await backendInvoke<VaultOpenResult>("open_remote_vault", {
        profile: get(appSettings).activeRemote,
        key,
        password,
        keyfile: keyfile || null,
        mode,
      });
      topologyRevision++;
      activeSessionId = result.sessionId;
      sessionEpochs.set(result.sessionId, Symbol());
      commitSessionState(result.sessionId, result.state);
      // A remote session cannot be reopened from the lock screen; clear the
      // remembered local path so unlocking never silently targets the old vault.
      remembered.set(null);
      rememberRecent(result.state.path);
      await refreshTabs();
      return result.state;
    });
  },

  /** Create a fresh remote vault and open it with the same mode semantics as
   *  `openRemote`. */
  async createRemote(key, password, kdf, cipher, compression, keyfile, mode): Promise<VaultState> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featRemote");
    return topologyQueue.enqueue(async () => {
      await appSettings.flush();
      const result = await backendInvoke<VaultOpenResult>("create_remote_vault", {
        profile: get(appSettings).activeRemote,
        key,
        password,
        kdf,
        cipher,
        compression,
        keyfile: keyfile || null,
        mode,
      });
      topologyRevision++;
      activeSessionId = result.sessionId;
      sessionEpochs.set(result.sessionId, Symbol());
      commitSessionState(result.sessionId, result.state);
      // See `openRemote`: a remote session is never the lock-screen quick-reopen
      // target, so drop any stale remembered local path.
      remembered.set(null);
      rememberRecent(result.state.path);
      await refreshTabs();
      return result.state;
    });
  },

  /** Upload the captured database to `profile`, then adopt that remote target
   *  so later saves go straight to the transport. Rejects with
   *  `REMOTE_EXISTS\n<key>` when the object exists and `overwrite` is false. */
  async uploadToRemote(profile, key, mode, overwrite, label): Promise<VaultState> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featRemote");
    return topologyQueue.enqueue(async () => {
      await appSettings.flush(true);
      const sessionId = captureSessionId();
      const epoch = captureSessionEpoch(sessionId);
      const result = await backendInvoke<VaultState>("upload_vault_to_remote", {
        sessionId,
        profile,
        key,
        mode,
        overwrite,
      });
      const committed = commitSessionStateAtEpoch(sessionId, epoch, result);
      // A remote session cannot be reopened from the lock screen, so drop the
      // remembered local path the same way `openRemote` does.
      remembered.set(null);
      rememberRecent(result.path, label);
      await refreshTabs();
      return committed;
    });
  },

  /** Persist the captured database, including an explicit clean save;
   *  `force` overwrites a detected remote conflict.
   *  Rejects with the `REMOTE_CHANGED\n` sentinel when remote bytes moved. */
  async save(force = false): Promise<VaultState> {
    if (isTauriRuntime()) {
      const sessionId = captureSessionId();
      const epoch = captureSessionEpoch(sessionId);
      const result = await backendInvoke<VaultState>("save_vault", { sessionId, force });
      const committed = commitSessionStateAtEpoch(sessionId, epoch, result);
      await refreshTabs();
      return committed;
    }
    const current = browserState ?? (await ensureBrowserLoaded());
    const saved = deepClone(current);
    saved.dirty = false;
    browserState = saved;
    state.set(saved);
    await browserPersist(saved);
    return saved;
  },

  /** Re-download the remote bytes and replace session state, discarding local
   *  unsaved edits (the caller confirms that first). */
  async refreshRemote(): Promise<VaultState> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featRemoteRefresh");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    await appSettings.flush(true);
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    const result = await invokeSession<VaultState>("refresh_remote_vault", {}, sessionId);
    const replaced =
      currentSessionEpoch(sessionId) === epoch
        ? replaceSessionState(sessionId, result)
        : commitSessionStateAtEpoch(sessionId, epoch, result);
    await refreshTabs();
    return replaced;
  },

  /** Merge the remote vault's latest bytes into the session by entry/group
   *  UUID + last-modified, persisting the merged result back. Remote only. */
  async mergeRemote(): Promise<VaultState> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featRemoteMerge");
    const result = await invokeSessionState("merge_remote_vault", {}, true);
    await refreshTabs();
    return result;
  },

  /** Save As: persist to a new local path and switch the session target. */
  async saveAs(path: string, label?: VaultLabel): Promise<VaultState> {
    if (isTauriRuntime()) {
      const sessionId = captureSessionId();
      const epoch = captureSessionEpoch(sessionId);
      const result = await backendInvoke<VaultState>("save_vault_as", { sessionId, path });
      const committed = commitSessionStateAtEpoch(sessionId, epoch, result);
      // The picked name belongs to this response. A rejected revision/epoch
      // must not replace the newer lock-screen target or its display name.
      if (activeSessionId === sessionId && committed === result) {
        remembered.set({ path: result.path, fileName: label?.name ?? result.fileName });
      }
      rememberRecent(result.path, label);
      await refreshTabs();
      return committed;
    }
    const current = browserState ?? (await ensureBrowserLoaded());
    const saved = deepClone(current);
    saved.path = path;
    saved.fileName = path.split(/[\\/]/).pop() ?? "vault.kdbx";
    saved.dirty = false;
    browserState = saved;
    state.set(saved);
    remembered.set({ path: saved.path, fileName: label?.name ?? saved.fileName });
    rememberRecent(path, label);
    await browserPersist(saved);
    return saved;
  },

  /** Re-encrypt the session with a new master password and/or keyfile. */
  async changeMasterKey(
    password: string,
    keyfile: string | null,
    expiryToken?: string,
  ): Promise<VaultState> {
    if (isTauriRuntime()) {
      const sessionId = captureSessionId();
      const epoch = captureSessionEpoch(sessionId);
      const result = await backendInvoke<VaultState>("change_master_key", {
        sessionId,
        password,
        keyfile,
        ...(expiryToken === undefined ? {} : { expiryToken }),
      });
      const committed = commitSessionStateAtEpoch(sessionId, epoch, result);
      await refreshTabs();
      return committed;
    }
    return vault.save();
  },

  async saveEntry(request: EntrySaveRequest): Promise<EntrySaveResult> {
    if (request.linkedFields?.mode === "set") {
      request = {
        ...request,
        linkedFields: { mode: "set", fields: copyLinkedFields(request.linkedFields.fields) },
      };
    }
    if (isTauriRuntime()) {
      const sessionId = captureSessionId();
      const epoch = captureSessionEpoch(sessionId);
      const result = await invokeSession<EntrySaveResult>("save_entry", { request }, sessionId);
      // The UUID belongs to this database lifetime, not a replacement snapshot.
      if (currentSessionEpoch(sessionId) !== epoch) {
        throw new Error(t(lang(), "error.noOpenDb"));
      }
      return {
        uuid: result.uuid,
        state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
      };
    }
    const { target, input, autoType, flags } = request;
    if (request.websiteRules) throw browserUnsupported("browser.featWebsiteRules");
    if (
      request.linkedFields ||
      input.customFields?.some((field) => field.name.trim() === "SecPivot.LinkedFields")
    )
      throw browserUnsupported("browser.featLinkedFields");
    if (target.mode !== "create" && target.mode !== "edit")
      throw new Error("invalid editor target");
    if (input.customFields?.some((field) => field.name.trim() === "SecPivot.WebsiteRules")) {
      throw new Error(
        t(lang(), "browser.unsupported", { feature: t(lang(), "browser.featWebsiteRules") }),
      );
    }
    const foreground = flags?.foregroundColor?.trim();
    if (foreground && !/^#[0-9a-f]{6}$/i.test(foreground))
      throw new Error("invalid foreground color");
    let uuid = "";
    const result = applyEdit((draft) => {
      const iconUpdate = resolveEntryInputIcon(input, draft.customIcons);
      const group = findGroup(draft.root, input.groupUuid);
      if (!group) throw new Error("target group not found");
      let entry: VaultEntry;
      if (target.mode === "edit") {
        const existing = findEntry(draft.root, target.uuid);
        if (!existing) throw new Error("entry not found");
        entry = existing;
        if (entry.hasWebsiteRules && flags?.overrideUrl?.trim())
          throw new Error("website rules conflict");
        if (entry.groupUuid !== input.groupUuid) {
          const origin = collectAllGroups(draft.root).find((g) => g.entries.includes(entry));
          if (!origin) throw new Error("source group not found");
          origin.entries = origin.entries.filter((e) => e !== entry);
          pushEntry(group, entry);
        }
      } else {
        entry = {
          uuid: newUuid(),
          groupUuid: input.groupUuid,
          title: "",
          username: "",
          password: "",
          url: "",
          notes: "",
          created: new Date().toISOString(),
          hasTotp: false,
        };
        pushEntry(group, entry);
      }
      uuid = entry.uuid;
      const { icon, customIcon, customIconFallback, attachments, ...fields } = input;
      Object.assign(entry, fields, {
        hasTotp: Boolean(input.totp),
        totp: input.totp || undefined,
        expires: input.expires || undefined,
        modified: new Date().toISOString(),
        attachments: attachments?.map((a) => ({ name: a.name, size: a.data?.length ?? 0 })),
      });
      applyEntryInputIcon(entry, iconUpdate);
      if (autoType) entry.autoType = deepClone(autoType);
      if (flags?.overrideUrl !== undefined)
        entry.overrideUrl = flags.overrideUrl.trim() || undefined;
      if (flags?.qualityCheck !== undefined) entry.qualityCheck = flags.qualityCheck;
      if (flags?.foregroundColor !== undefined) entry.foregroundColor = foreground || undefined;
    });
    const committed = applyBackendState(result);
    state.set(committed);
    return { uuid, state: committed };
  },

  async duplicateEntries(uuids: string[]): Promise<EntryDuplicationResult> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featEntryDuplication");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const targets = [...uuids];
    // Native consumes persisted preferences; keep the original owner through
    // that yield, and never send UUIDs to a replacement database lifetime.
    await appSettings.flush(true);
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    const result = await invokeSession<EntryDuplicationResult>(
      "duplicate_entries",
      { uuids: targets },
      sessionId,
    );
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    return {
      uuids: result.uuids,
      state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
    };
  },

  async addEntry(input: EntryInput): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("add_entry", { input });
    }
    const result = applyEdit((draft) => {
      const iconUpdate = resolveEntryInputIcon(input, draft.customIcons);
      const group = findGroup(draft.root, input.groupUuid);
      if (!group) throw new Error("target group not found");
      const entry: VaultEntry = {
        uuid: newUuid(),
        groupUuid: input.groupUuid,
        title: input.title,
        username: input.username,
        password: input.password,
        url: input.url,
        notes: input.notes,
        tags: editableTagDisplay(input.tags),
        hasTotp: Boolean(input.totp),
        totp: input.totp || undefined,
        expires: input.expires || undefined,
        customFields: input.customFields,
        attachments: input.attachments?.map((a) => ({ name: a.name, size: a.data?.length ?? 0 })),
        created: new Date().toISOString(),
        modified: new Date().toISOString(),
      };
      applyEntryInputIcon(entry, iconUpdate);
      pushEntry(group, entry);
    });
    state.set(applyBackendState(result));
    return result;
  },

  async importBitwarden(
    path: string,
    fileName: string | null,
    targetGroupUuid: string | null,
    uriSettings: BitwardenUriSettings,
    onProgress?: (phase: NativeImportStatusPhase) => void,
  ): Promise<BitwardenCounts> {
    if (!isTauriRuntime())
      throw new Error(
        t(lang(), "browser.unsupported", { feature: t(lang(), "browser.featBitwardenImport") }),
      );
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const chosenSettings = copyBitwardenUriSettings(uriSettings);
    const source = get(state);
    const topology = topologyRevision;
    const revision = source?.revision;
    const progress = openNativeImportProgress(
      onProgress,
      () =>
        source !== null &&
        get(state) === source &&
        source.revision === revision &&
        activeSessionId === sessionId &&
        topologyRevision === topology &&
        currentSessionEpoch(sessionId) === epoch,
    );
    try {
      const result = await invokeSession<BitwardenImportResult>(
        "import_bitwarden_file",
        {
          path,
          fileName,
          targetGroupUuid,
          uriSettings: chosenSettings,
          ...(progress.channel ? { progress: progress.channel } : {}),
        },
        sessionId,
      );
      commitSessionStateAtEpoch(sessionId, epoch, result.state);
      return result.counts;
    } finally {
      progress.close();
    }
  },

  async importKeePassXml(
    path: string,
    fileName: string | null,
    targetGroupUuid: string | null,
    onProgress?: (phase: NativeImportStatusPhase) => void,
  ): Promise<KeePassXmlCounts> {
    if (!isTauriRuntime())
      throw new Error(t(lang(), "browser.unsupported", { feature: t(lang(), "page.filterXml") }));
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const source = get(state);
    const topology = topologyRevision;
    const revision = source?.revision;
    const progress = openNativeImportProgress(
      onProgress,
      () =>
        source !== null &&
        get(state) === source &&
        source.revision === revision &&
        activeSessionId === sessionId &&
        topologyRevision === topology &&
        currentSessionEpoch(sessionId) === epoch,
    );
    try {
      const result = await invokeSession<KeePassXmlImportResult>(
        "import_keepass_xml_file",
        {
          path,
          fileName,
          targetGroupUuid,
          ...(progress.channel ? { progress: progress.channel } : {}),
        },
        sessionId,
      );
      commitSessionStateAtEpoch(sessionId, epoch, result.state);
      return result.counts;
    } finally {
      progress.close();
    }
  },

  async importOnePif(
    path: string,
    fileName: string | null,
    targetGroupUuid: string | null,
    onProgress?: (phase: NativeImportStatusPhase) => void,
  ): Promise<OnePifCounts> {
    if (!isTauriRuntime()) {
      throw new Error(
        t(lang(), "browser.unsupported", { feature: t(lang(), "browser.feat1pImport") }),
      );
    }
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const source = get(state);
    const topology = topologyRevision;
    const revision = source?.revision;
    const progress = openNativeImportProgress(
      onProgress,
      () =>
        source !== null &&
        get(state) === source &&
        source.revision === revision &&
        activeSessionId === sessionId &&
        topologyRevision === topology &&
        currentSessionEpoch(sessionId) === epoch,
    );
    try {
      const result = await invokeSession<OnePifImportResult>(
        "import_1pif_file",
        {
          path,
          fileName,
          targetGroupUuid,
          ...(progress.channel ? { progress: progress.channel } : {}),
        },
        sessionId,
      );
      commitSessionStateAtEpoch(sessionId, epoch, result.state);
      return result.counts;
    } finally {
      progress.close();
    }
  },

  async importOnePux(
    path: string,
    fileName: string | null,
    targetGroupUuid: string | null,
    onProgress?: (phase: NativeImportStatusPhase) => void,
  ): Promise<OnePuxCounts> {
    if (!isTauriRuntime()) {
      throw new Error(
        t(lang(), "browser.unsupported", { feature: t(lang(), "browser.feat1pImport") }),
      );
    }
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const source = get(state);
    const topology = topologyRevision;
    const revision = source?.revision;
    const progress = openNativeImportProgress(
      onProgress,
      () =>
        source !== null &&
        get(state) === source &&
        source.revision === revision &&
        activeSessionId === sessionId &&
        topologyRevision === topology &&
        currentSessionEpoch(sessionId) === epoch,
    );
    try {
      const result = await invokeSession<OnePuxImportResult>(
        "import_1pux_file",
        {
          path,
          fileName,
          targetGroupUuid,
          ...(progress.channel ? { progress: progress.channel } : {}),
        },
        sessionId,
      );
      commitSessionStateAtEpoch(sessionId, epoch, result.state);
      return result.counts;
    } finally {
      progress.close();
    }
  },

  async addEntries(inputs: ImportEntryInput[]): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("import_entries", { inputs });
    }
    const result = applyEdit((draft) => {
      for (const input of inputs) {
        const iconUpdate = resolveEntryInputIcon(input, draft.customIcons);
        const group = findGroup(draft.root, input.groupUuid);
        if (!group) throw new Error("target group not found");
        const entry: VaultEntry = {
          uuid: newUuid(),
          groupUuid: input.groupUuid,
          qualityCheck: input.qualityCheck ?? true,
          favorite: input.favorite ?? false,
          title: input.title,
          username: input.username,
          password: input.password,
          url: input.url,
          notes: input.notes,
          tags: editableTagDisplay(input.tags),
          hasTotp: Boolean(input.totp),
          totp: input.totp || undefined,
          expires: input.expires || undefined,
          customFields: input.customFields,
          attachments: input.attachments?.map((a) => ({ name: a.name, size: a.data?.length ?? 0 })),
          created: new Date().toISOString(),
          modified: new Date().toISOString(),
        };
        applyEntryInputIcon(entry, iconUpdate);
        pushEntry(group, entry);
      }
    });
    state.set(applyBackendState(result));
    return result;
  },

  async addEntriesWithGroupPaths(
    inputs: GroupPathImportInput[],
    revision: number,
    whenCurrent: () => boolean,
  ): Promise<VaultState> {
    if (!isTauriRuntime()) throw browserUnsupported("menu.importCsv");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const source = sessionStates.get(sessionId);
    const copied = structuredClone(inputs);
    const admitted = () =>
      source !== undefined &&
      source.revision === revision &&
      !source.readOnly &&
      currentSessionEpoch(sessionId) === epoch &&
      activeSessionId === sessionId &&
      sessionStates.get(sessionId) === source &&
      whenCurrent();
    if (!Number.isSafeInteger(revision) || revision < 0 || copied.length > 8192 || !admitted())
      throw new Error("IMPORT_CANCELLED");
    const offer = await invokeSession<{ token: string; revision: number }>(
      "entry_quick_edit_offer",
      { expectedRevision: revision },
      sessionId,
    );
    if (
      !admitted() ||
      offer.revision !== revision ||
      typeof offer.token !== "string" ||
      !/^[\da-f]{8}-[\da-f]{4}-4[\da-f]{3}-[89ab][\da-f]{3}-[\da-f]{12}$/i.test(offer.token)
    )
      throw new Error("IMPORT_CANCELLED");
    const result = await invokeSession<VaultState>(
      "import_entries_with_group_paths",
      { inputs: copied, expectedRevision: revision, token: offer.token },
      sessionId,
    );
    if (!admitted()) throw new Error("IMPORT_CANCELLED");
    return commitSessionStateAtEpoch(sessionId, epoch, result);
  },

  async updateEntry(uuid: string, input: EntryInput): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("update_entry", { uuid, input });
    }
    const result = applyEdit((draft) => {
      const iconUpdate = resolveEntryInputIcon(input, draft.customIcons);
      const groups = collectAllGroups(draft.root);
      for (const group of groups) {
        const entry = group.entries.find((e) => e.uuid === uuid);
        if (entry) {
          // `icon` follows the backend contract: absent keeps the current
          // icon (custom favicons survive content-only edits), `null` clears
          // it. `Object.assign` would copy `icon: undefined` over the entry,
          // so the icon key is excluded from the merge and applied explicitly.
          const { icon, customIcon, customIconFallback, tags, ...rest } = input;
          Object.assign(entry, rest, {
            groupUuid: input.groupUuid,
            hasTotp: Boolean(input.totp),
            modified: new Date().toISOString(),
          });
          // Browser edits carry display tags; discard any old native literal hint.
          if (tags !== undefined) {
            entry.tags = editableTagDisplay(tags);
            delete entry.tagNames;
          }
          applyEntryInputIcon(entry, iconUpdate);
          return;
        }
      }
      throw new Error("entry not found");
    });
    state.set(applyBackendState(result));
    return result;
  },

  async updateEntryFlags(uuid: string, flags: EntryFlags): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("update_entry_flags", {
        uuid,
        overrideUrl: flags.overrideUrl ?? null,
        qualityCheck: flags.qualityCheck ?? null,
        foregroundColor: flags.foregroundColor ?? null,
      });
    }
    const result = applyEdit((draft) => {
      const groups = collectAllGroups(draft.root);
      for (const group of groups) {
        const entry = group.entries.find((e) => e.uuid === uuid);
        if (entry) {
          if (flags.overrideUrl !== undefined) {
            const value = flags.overrideUrl.trim();
            if (value) entry.overrideUrl = value;
            else delete entry.overrideUrl;
          }
          if (flags.qualityCheck !== undefined) entry.qualityCheck = flags.qualityCheck;
          if (flags.foregroundColor !== undefined) {
            const value = flags.foregroundColor.trim();
            if (value) entry.foregroundColor = value;
            else delete entry.foregroundColor;
          }
          return;
        }
      }
      throw new Error("entry not found");
    });
    state.set(applyBackendState(result));
    return result;
  },

  async setEntriesExpiry(
    uuids: string[],
    action: EntryExpiryAction,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (!["now", "never"].includes(action)) throw new Error("ENTRY_EDIT_CANCELLED");
    return mutateQuickEntries("set_entries_expiry", uuids, { action }, revision, whenCurrent);
  },

  async setEntriesColor(
    uuids: string[],
    color: string | null,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (color !== null && (typeof color !== "string" || !/^#[\da-f]{6}$/i.test(color)))
      throw new Error("ENTRY_EDIT_CANCELLED");
    return mutateQuickEntries("set_entries_color", uuids, { color }, revision, whenCurrent);
  },

  async setEntriesIcon(
    uuids: string[],
    selection: EntryIconSelection,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (
      !selection ||
      (selection.kind === "builtIn"
        ? !Number.isInteger(selection.index) || selection.index < 0 || selection.index > 68
        : selection.kind !== "custom" ||
          typeof selection.uuid !== "string" ||
          !/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(selection.uuid))
    )
      throw new Error("ENTRY_EDIT_CANCELLED");
    // Copy the nested scalar selection before native offer/config flushing yields.
    const icon =
      selection.kind === "builtIn"
        ? { kind: "builtIn", index: selection.index }
        : { kind: "custom", uuid: selection.uuid };
    return mutateQuickEntries(
      "set_entries_icon",
      uuids,
      { selection: icon },
      revision,
      whenCurrent,
    );
  },

  async getCustomIconCatalog(
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<CustomIconCatalog> {
    if (!isTauriRuntime()) throw browserUnsupported("menu.editEntry");
    if (!Number.isSafeInteger(revision) || revision < 0)
      throw new Error("ICON_MANAGEMENT_CANCELLED");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      activeSessionId === sessionId &&
      (!whenCurrent || whenCurrent());
    if (!admitted()) throw new Error("ICON_MANAGEMENT_CANCELLED");
    const result = await invokeSession<CustomIconCatalog>(
      "get_custom_icon_catalog",
      { expectedRevision: revision },
      sessionId,
    );
    if (!admitted() || result.revision !== revision) throw new Error("ICON_MANAGEMENT_CANCELLED");
    const origin = requireCustomIconOrigin(result);
    if (!Array.isArray(result.icons) || result.icons.length > 512)
      throw new Error("ICON_MANAGEMENT_CANCELLED");
    const ids = new Set<string>();
    const icons = result.icons.map((row) => {
      if (
        !row ||
        typeof row.uuid !== "string" ||
        !/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(row.uuid) ||
        ids.has(row.uuid.toLowerCase()) ||
        (row.name !== null &&
          (typeof row.name !== "string" ||
            row.name.includes("\0") ||
            new TextEncoder().encode(row.name).byteLength > 4096)) ||
        (row.lastModificationTime !== null &&
          (typeof row.lastModificationTime !== "string" ||
            row.lastModificationTime.length > 64 ||
            !Number.isFinite(Date.parse(row.lastModificationTime)))) ||
        [row.currentReferences, row.historicalReferences, row.groupReferences].some(
          (count) => !Number.isSafeInteger(count) || count < 0 || count > 2_000_000,
        )
      )
        throw new Error("ICON_MANAGEMENT_CANCELLED");
      ids.add(row.uuid.toLowerCase());
      return { ...row };
    });
    return { ...origin, icons };
  },

  async getCustomIconPreviews(
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<CustomIconPreviews> {
    if (!isTauriRuntime()) throw browserUnsupported("customIcons.title");
    if (!Number.isSafeInteger(revision) || revision < 0)
      throw new Error("ICON_MANAGEMENT_CANCELLED");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      activeSessionId === sessionId &&
      (!whenCurrent || whenCurrent());
    if (!admitted()) throw new Error("ICON_MANAGEMENT_CANCELLED");
    const result = await invokeSession<CustomIconPreviews>(
      "get_custom_icon_previews",
      { expectedRevision: revision },
      sessionId,
    );
    if (!admitted() || !result || result.revision !== revision)
      throw new Error("ICON_MANAGEMENT_CANCELLED");
    const origin = requireCustomIconOrigin(result);
    const choices = buildEntryCustomIconChoices(result.icons);
    if (
      choices === null ||
      !Array.isArray(result.unavailable) ||
      choices.length + result.unavailable.length > 512
    )
      throw new Error("ICON_MANAGEMENT_CANCELLED");
    const ids = new Set(choices.map((choice) => choice.uuid.toLowerCase()));
    const unavailable = result.unavailable.map((uuid) => {
      if (
        typeof uuid !== "string" ||
        !/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(uuid) ||
        ids.has(uuid.toLowerCase())
      )
        throw new Error("ICON_MANAGEMENT_CANCELLED");
      ids.add(uuid.toLowerCase());
      return uuid;
    });
    return {
      ...origin,
      icons: Object.fromEntries(choices.map((choice) => [choice.uuid, choice.url])),
      unavailable,
    };
  },

  async renameCustomIcon(
    uuid: string,
    name: string,
    origin: CustomIconOrigin,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (
      typeof uuid !== "string" ||
      !/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(uuid) ||
      typeof name !== "string" ||
      name.includes("\0") ||
      new TextEncoder().encode(name).byteLength > 4096
    )
      throw new Error("ICON_MANAGEMENT_CANCELLED");
    return mutateCustomIcons("rename_custom_icon", { uuid, name }, origin, whenCurrent);
  },

  async deleteCustomIcons(
    uuids: string[],
    origin: CustomIconOrigin,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    const targets = [...uuids];
    if (
      targets.length > 512 ||
      targets.some(
        (uuid) =>
          typeof uuid !== "string" ||
          !/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(uuid),
      )
    )
      throw new Error("ICON_MANAGEMENT_CANCELLED");
    return mutateCustomIcons("delete_custom_icons", { uuids: targets }, origin, whenCurrent);
  },

  async importCustomIcons(
    files: CustomIconFile[],
    origin: CustomIconOrigin,
    whenCurrent?: () => boolean,
  ): Promise<CustomIconImportResult> {
    if (!Array.isArray(files) || files.length > 64) throw new Error("ICON_MANAGEMENT_CANCELLED");
    const selected = files.map((file) => {
      if (
        !file ||
        !validIconFilePath(file.path) ||
        (file.name !== null &&
          (typeof file.name !== "string" ||
            file.name.includes("\0") ||
            new TextEncoder().encode(file.name).byteLength > 4096))
      )
        throw new Error("ICON_MANAGEMENT_CANCELLED");
      return { path: file.path, name: file.name };
    });
    const { result, sessionId, epoch } = await invokeCustomIconFiles<CustomIconImportResult>(
      "import_custom_icons",
      { files: selected },
      origin,
      whenCurrent,
    );
    if (
      !Array.isArray(result.uuids) ||
      result.uuids.length !== selected.length ||
      result.uuids.some(
        (uuid) =>
          typeof uuid !== "string" ||
          !/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(uuid),
      ) ||
      new Set(result.uuids.map((uuid) => uuid.toLowerCase())).size !== result.uuids.length
    )
      throw new Error("ICON_MANAGEMENT_CANCELLED");
    return {
      uuids: [...result.uuids],
      state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
    };
  },

  async exportCustomIcons(
    uuids: string[],
    destination: CustomIconExportDestination,
    origin: CustomIconOrigin,
    whenCurrent?: () => boolean,
  ): Promise<CustomIconExportResult> {
    if (
      !Array.isArray(uuids) ||
      uuids.length > 512 ||
      !uuids.length ||
      uuids.some(
        (uuid) =>
          typeof uuid !== "string" ||
          !/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(uuid),
      ) ||
      !destination ||
      !validIconFilePath(destination.path) ||
      !["file", "folder", "archive"].includes(destination.kind)
    )
      throw new Error("ICON_MANAGEMENT_CANCELLED");
    const selected = [...new Set(uuids.map((uuid) => uuid.toLowerCase()))];
    if (
      (destination.kind === "file" && selected.length !== 1) ||
      (destination.kind === "folder" &&
        (isMobile() ||
          typeof destination.fallbackName !== "string" ||
          destination.fallbackName.includes("\0") ||
          new TextEncoder().encode(destination.fallbackName).byteLength > 4096)) ||
      (destination.kind === "archive" &&
        (typeof destination.fallbackName !== "string" ||
          destination.fallbackName.includes("\0") ||
          new TextEncoder().encode(destination.fallbackName).byteLength > 4096))
    )
      throw new Error("ICON_MANAGEMENT_CANCELLED");
    const chosen: CustomIconExportDestination =
      destination.kind === "file"
        ? { kind: "file", path: destination.path }
        : destination.kind === "folder"
          ? { kind: "folder", path: destination.path, fallbackName: destination.fallbackName }
          : { kind: "archive", path: destination.path, fallbackName: destination.fallbackName };
    const { result } = await invokeCustomIconFiles<CustomIconExportResult>(
      "export_custom_icons",
      { uuids: selected, destination: chosen },
      origin,
      whenCurrent,
    );
    if (
      !result ||
      [result.exported, result.failed].some((count) => !Number.isSafeInteger(count) || count < 0) ||
      result.exported + result.failed !== selected.length
    )
      throw new Error("ICON_MANAGEMENT_CANCELLED");
    return { exported: result.exported, failed: result.failed };
  },

  async mutateEntryTags(
    uuids: string[],
    tags: string[],
    operation: EntryTagOperation,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<EntryTagResult> {
    if (!isTauriRuntime()) throw browserUnsupported("menu.editEntry");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const targets = [...uuids];
    const names = [...tags];
    if (
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      targets.length > 10_000 ||
      names.length > 128 ||
      names.some(
        (tag) => typeof tag !== "string" || !tag || tag.length > 4096 || tag.includes("\0"),
      ) ||
      !["add", "remove"].includes(operation)
    )
      throw new Error("TAG_MUTATION_CANCELLED");
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      activeSessionId === sessionId &&
      (!whenCurrent || whenCurrent());
    if (!admitted()) throw new Error("TAG_MUTATION_CANCELLED");
    const offer = await invokeSession<{ token: string; revision: number }>(
      "entry_tag_offer",
      { expectedRevision: revision },
      sessionId,
    );
    if (!admitted() || offer.revision !== revision) throw new Error("TAG_MUTATION_CANCELLED");
    await appSettings.flush(true);
    if (!admitted()) throw new Error("TAG_MUTATION_CANCELLED");
    const result = await invokeSession<EntryTagResult>(
      "mutate_entry_tags",
      {
        uuids: targets,
        tags: names,
        operation,
        expectedRevision: revision,
        token: offer.token,
      },
      sessionId,
    );
    if (!admitted()) throw new Error("TAG_MUTATION_CANCELLED");
    return {
      changed: result.changed,
      state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
    };
  },

  async updateEntries(uuids: string[], patch: EntryPatch): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("update_entries", { uuids, patch });
    }
    const result = applyEdit((draft) => {
      const icon = resolveEntryPatchIcon(patch, draft.customIcons);
      for (const uuid of new Set(uuids)) {
        if (!findEntry(draft.root, uuid)) throw new Error("entry not found");
      }
      const groups = collectAllGroups(draft.root);
      for (const group of groups) {
        for (const entry of group.entries) {
          if (!uuids.includes(entry.uuid)) continue;
          if (patch.title !== undefined) entry.title = patch.title;
          if (patch.username !== undefined) entry.username = patch.username;
          if (patch.password !== undefined) entry.password = patch.password;
          if (patch.url !== undefined) entry.url = patch.url;
          if (patch.notes !== undefined) entry.notes = patch.notes;
          if (patch.totp !== undefined) {
            entry.totp = patch.totp || undefined;
            entry.hasTotp = Boolean(patch.totp);
          }
          if (patch.clearExpires) entry.expires = undefined;
          else if (patch.expires !== undefined) entry.expires = patch.expires || undefined;
          applyEntryInputIcon(entry, icon);
          if (patch.clearColor) entry.color = undefined;
          else if (patch.color !== undefined) entry.color = patch.color || undefined;
          if (patch.tags !== undefined) {
            entry.tags = editableTagDisplay(patch.tags);
            delete entry.tagNames;
          }
          entry.modified = new Date().toISOString();
        }
      }
    });
    state.set(applyBackendState(result));
    return result;
  },

  /** Compute the entry's current TOTP/HOTP/Steam code with its validity window. */
  async totpCode(uuid: string): Promise<TotpCode> {
    if (isTauriRuntime()) {
      const sessionId = captureSessionId();
      const epoch = captureSessionEpoch(sessionId);
      const result = await invokeSession<OtpCodeResult>("totp_code", { uuid }, sessionId);
      if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
      if (result.state) commitSessionStateAtEpoch(sessionId, epoch, result.state);
      return result.code;
    }
    const current = browserState ?? (await ensureBrowserLoaded());
    const entry = findEntry(current.root, uuid);
    if (!entry) throw new Error("entry not found");
    if (!entry.totp) throw new Error(t(lang(), "error.noTotpSeed"));
    return computeTotp(entry.totp);
  },

  /** Resolve the entry's plaintext password server-side; only for explicit
   *  user actions (copy/reveal), never part of list state. */
  async getEntryPassword(uuid: string): Promise<string> {
    if (isTauriRuntime()) {
      return invokeSession<string>("get_entry_password", { uuid });
    }
    const current = browserState ?? (await ensureBrowserLoaded());
    return findEntry(current.root, uuid)?.password ?? "";
  },

  async getEntryUsername(uuid: string): Promise<string> {
    if (isTauriRuntime()) return invokeSession<string>("get_entry_username", { uuid });
    const current = browserState ?? (await ensureBrowserLoaded());
    return findEntry(current.root, uuid)?.username ?? "";
  },

  /** Resolve the KeePass URL override chain on the backend. Returns whether
   *  the backend handled the launch; if false, the caller opens the plain URL. */
  async openEntryUrl(uuid: string, whenCurrent?: () => boolean): Promise<{ handled: boolean }> {
    if (isTauriRuntime()) {
      const sessionId = captureSessionId();
      const epoch = captureSessionEpoch(sessionId);
      const admitted = () =>
        currentSessionEpoch(sessionId) === epoch &&
        activeSessionId === sessionId &&
        (!whenCurrent || whenCurrent());
      if (!admitted()) throw new Error("URL_OPEN_CANCELLED");
      await appSettings.flush(true);
      if (!admitted()) throw new Error("URL_OPEN_CANCELLED");
      const result = await invokeSession<{ handled: boolean }>(
        "open_entry_url",
        { uuid },
        sessionId,
      );
      if (!admitted()) throw new Error("URL_OPEN_CANCELLED");
      return result;
    }
    return { handled: false };
  },

  async exportText(
    kind: "csv" | "xml" | "html",
    path: string,
    includePasswords = false,
    whenCurrent?: () => boolean,
    scope?: import("$lib/types/vault").XmlExportScope,
  ): Promise<{ postActionFailed: boolean }> {
    if (!isTauriRuntime()) throw browserUnsupported("menu.exportCsv");
    const commands = { csv: "export_csv", xml: "export_xml", html: "export_emergency_sheet" };
    const command = commands[kind];
    if (!command) throw new Error("EXPORT_CANCELLED");
    if (scope && kind !== "xml") throw new Error("EXPORT_CANCELLED");
    // Snapshot mutable selection arrays before persistence yields control.
    const exportScope =
      scope?.kind === "entries"
        ? { ...scope, uuids: [...scope.uuids] }
        : scope
          ? { ...scope }
          : undefined;
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const admitted = () =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      (!whenCurrent || whenCurrent());
    if (!admitted()) throw new Error("EXPORT_CANCELLED");
    await appSettings.flush(true);
    if (!admitted()) throw new Error("EXPORT_CANCELLED");
    const result = await invokeSession<{ postActionFailed: boolean }>(
      command,
      {
        path,
        ...(kind === "html" ? { includePasswords: includePasswords === true } : {}),
        ...(exportScope ? { scope: exportScope } : {}),
      },
      sessionId,
    );
    if (!admitted()) throw new Error("EXPORT_CANCELLED");
    return result;
  },

  async exportKdbx(
    path: string,
    scope: import("$lib/types/vault").XmlExportScope,
    key: { password: string; keyfile: string | null } | null,
    whenCurrent?: () => boolean,
  ): Promise<{ postActionFailed: boolean }> {
    if (!isTauriRuntime() || isMobile()) throw browserUnsupported("menu.exportKdbx");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const exportScope =
      scope.kind === "entries" ? { ...scope, uuids: [...scope.uuids] } : { ...scope };
    let outputKey = key ? { password: key.password, keyfile: key.keyfile } : null;
    const admitted = () =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      (!whenCurrent || whenCurrent());
    try {
      if (!admitted()) throw new Error("EXPORT_CANCELLED");
      await appSettings.flush(true);
      if (!admitted()) throw new Error("EXPORT_CANCELLED");
      const result = await invokeSession<{ postActionFailed: boolean }>(
        "export_kdbx",
        { path, scope: exportScope, key: outputKey },
        sessionId,
      );
      if (!admitted()) throw new Error("EXPORT_CANCELLED");
      return result;
    } finally {
      if (outputKey) {
        outputKey.password = "";
        outputKey.keyfile = null;
      }
      outputKey = null;
    }
  },

  async copyEntriesExchange(uuids: string[], encrypt: boolean): Promise<number> {
    // Browser demo: there is no binary clipboard bridge, so the exchange is
    // desktop-only. Never silently fall back to a text copy — that would put
    // the entry on the clipboard in a form a paste cannot consume.
    if (!isTauriRuntime()) throw browserUnsupported("browser.featEntryExchange");
    const selected = [...uuids];
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const admitted = () =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId;
    return publishEntryExchange(async (whenCurrent) => {
      await appSettings.flush(true);
      if (!whenCurrent() || !admitted()) throw new Error("CLIPBOARD_COPY_REPLACED");
      return invokeSession<number>(
        "copy_entries_exchange",
        { uuids: selected, encrypt },
        sessionId,
      );
    });
  },

  async pasteEntriesExchange(groupUuid: string): Promise<{ uuids: string[]; state: VaultState }> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featEntryExchange");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const result = await invokeSession<{ uuids: string[]; state: VaultState }>(
      "paste_entries_exchange",
      { groupUuid },
      sessionId,
    );
    // The command returns the state alongside the new UUIDs, so it must be
    // committed explicitly (a stale epoch must not overwrite the live view).
    commitSessionStateAtEpoch(sessionId, epoch, result.state);
    return result;
  },

  async getEntryTotp(uuid: string): Promise<string | null> {
    if (isTauriRuntime()) {
      return invokeSession<string | null>("get_entry_totp", { uuid });
    }
    const current = browserState ?? (await ensureBrowserLoaded());
    return findEntry(current.root, uuid)?.totp ?? null;
  },

  async getCustomFieldValue(uuid: string, name: string): Promise<string | null> {
    if (isTauriRuntime()) {
      return invokeSession<string | null>("get_custom_field_value", { uuid, name });
    }
    const current = browserState ?? (await ensureBrowserLoaded());
    return findEntry(current.root, uuid)?.customFields?.find((f) => f.name === name)?.value ?? null;
  },

  async getEntryWebsiteRules(uuid: string): Promise<WebsiteRuleSet | null> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featWebsiteRules");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const result = await invokeSession<WebsiteRuleSet | null>(
      "get_entry_website_rules",
      { uuid },
      sessionId,
    );
    if (currentSessionEpoch(sessionId) !== epoch) {
      throw new Error(t(lang(), "error.websiteRulesStale"));
    }
    return result;
  },

  async setEntryWebsiteRules(uuid: string, rules: WebsiteRuleSet | null): Promise<VaultState> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featWebsiteRules");
    if (rules === undefined) throw new Error(t(lang(), "error.websiteRulesRequired"));
    return invokeSessionState("set_entry_website_rules", { request: { uuid, rules } });
  },

  /** Write back a custom field value, preserving or setting its protected
   *  flag; editing never downgrades an existing protection. */
  async updateCustomFieldValue(
    uuid: string,
    name: string,
    value: string,
    protectedField: boolean,
  ): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("update_custom_field", {
        uuid,
        name,
        value,
        protected: protectedField,
      });
    }
    const result = applyEdit((draft) => {
      const groups = collectAllGroups(draft.root);
      for (const group of groups) {
        const entry = group.entries.find((e) => e.uuid === uuid);
        if (entry) {
          const field = entry.customFields?.find((f) => f.name === name);
          if (field) field.value = value;
          return;
        }
      }
      throw new Error("entry not found");
    });
    state.set(applyBackendState(result));
    return result;
  },

  /** Session-wide security audit (reuse, weakness, expiry; no secrets in
   *  results). */
  async securityReport(): Promise<SecurityReport> {
    if (isTauriRuntime()) {
      return invokeSession<SecurityReport>("security_report");
    }
    const current = browserState ?? (await ensureBrowserLoaded());
    return computeSecurityReport(current.root);
  },

  /** Edit-distance clusters of similar passwords (values stay backend-side). */
  async similarPasswords(): Promise<SimilarPasswordGroup[]> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featSimilar");
    return invokeSession<SimilarPasswordGroup[]>("similar_passwords");
  },

  async clearAllHistory(): Promise<number> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featHistoryPurge");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const result = await invokeSession<HistoryCleanResult>("clear_all_history", {}, sessionId);
    commitSessionStateAtEpoch(sessionId, epoch, result.state);
    return result.cleared;
  },

  async expiredEntries(): Promise<ExpiredEntry[]> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featExpiry");
    return invokeSession<ExpiredEntry[]>("expired_entries");
  },

  async changeTimeline(): Promise<ChangeTimelineEvent[]> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featTimeline");
    return invokeSession<ChangeTimelineEvent[]>("change_timeline");
  },

  /** Opt-in k-anonymity breach check; `uuids` narrows the run to selected
   *  entries. Only SHA-1 prefixes leave the machine. */
  async checkHibp(uuids?: string[]): Promise<BreachFinding[]> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featHibp");
    return invokeSession<BreachFinding[]>("check_hibp", {
      uuids: uuids && uuids.length > 0 ? uuids : undefined,
    });
  },

  async cancelHibp(sessionId?: string | null): Promise<void> {
    if (!isTauriRuntime()) return;
    try {
      // Session-scoped: cancel the run owned by the originating tab, not
      // whatever tab happens to be active when the button is pressed.
      await backendInvoke<void>("cancel_hibp", { sessionId: sessionId ?? activeSessionId });
    } catch {
      // No active check — safe to ignore.
    }
  },

  /** Fetch site icons for all (or the given) entries; state is refreshed only
   *  when no user edit landed during the network run. */
  async downloadFavicons(uuids?: string[]): Promise<FaviconReport> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featFavicon");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const report = await backendInvoke<FaviconReport>("download_favicons", {
      sessionId,
      uuids: uuids && uuids.length > 0 ? uuids : undefined,
    });
    if (currentSessionEpoch(sessionId) === epoch) await refreshInternal(sessionId);
    await refreshTabs();
    return report;
  },

  async cancelFavicons(sessionId?: string | null): Promise<void> {
    if (!isTauriRuntime()) return;
    try {
      // Session-scoped: cancel the run owned by the originating tab, not
      // whatever tab happens to be active when the button is pressed.
      await backendInvoke<void>("cancel_favicons", {
        sessionId: sessionId ?? activeSessionId,
      });
    } catch {
      // No active download or already finished — safe to ignore.
    }
  },

  async toggleFavorite(uuid: string): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionDelta("toggle_favorite", { uuid });
    }
    const result = applyEdit((draft) => {
      const entry = findEntry(draft.root, uuid);
      if (!entry) throw new Error("entry not found");
      entry.favorite = !entry.favorite;
      entry.modified = new Date().toISOString();
    });
    state.set(applyBackendState(result));
    return result;
  },

  async autoType(uuid: string, sequence?: string, requestId?: string): Promise<void> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featAutotype");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const result = await invokeSession<AutoTypeOtpResult>(
      "auto_type",
      { uuid, sequence, requestId },
      sessionId,
    );
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    if (result.state) commitSessionStateAtEpoch(sessionId, epoch, result.state);
    if (result.status === "failed") throw new Error(t(lang(), "autoType.sequenceFailed"));
  },

  async autoTypePick(sessionId: string, uuid: string, requestId: string): Promise<void> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featAutotype");
    const epoch = captureSessionEpoch(sessionId);
    const result = await invokeSession<AutoTypeOtpResult>(
      "autotype_pick",
      { uuid, requestId },
      sessionId,
    );
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    if (result.state) commitSessionStateAtEpoch(sessionId, epoch, result.state);
    if (result.status === "failed") throw new Error(t(lang(), "autoType.sequenceFailed"));
  },

  async autoTypeOtp(uuid: string, kind: AutoTypeOtpKind): Promise<AutoTypeOtpResult["status"]> {
    if (!isTauriRuntime() || isAndroid()) throw browserUnsupported("browser.featAutotype");
    if (kind !== "hotp" && kind !== "totp") throw new Error(t(lang(), "autoType.otpFailed"));
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const result = await invokeSession<AutoTypeOtpResult>(
      "auto_type_otp",
      { uuid, kind },
      sessionId,
    );
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.noOpenDb"));
    // Consume publication before reporting replay failure: HOTP remains dirty
    // even when a target disappeared or input was refused after preparation.
    if (result.state) commitSessionStateAtEpoch(sessionId, epoch, result.state);
    return result.status;
  },

  async saveAttachment(uuid: string, name: string, dest: string): Promise<void> {
    await invokeSession<void>("save_attachment", { uuid, name, dest });
  },

  async previewAttachment(uuid: string, name: string): Promise<AttachmentPreview> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featAttachPreview");
    return invokeSession<AttachmentPreview>("preview_attachment", { uuid, name });
  },

  async openAttachmentTemp(uuid: string, name: string): Promise<TempAttachmentRef> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featAttachOpen");
    const ref = await invokeSession<TempAttachmentRef>("open_attachment_temp", { uuid, name });
    tempAttachmentTokens.set(ref.token, ref.sessionId);
    return ref;
  },

  /** Discard a temp extraction directory; failure keeps the token registered
   *  so the session close/lock path can retry it. */
  async cleanupAttachmentTemp(token: string): Promise<void> {
    if (!isTauriRuntime()) {
      tempAttachmentTokens.delete(token);
      return;
    }
    try {
      await backendInvoke("cleanup_attachment_temp", { token });
      tempAttachmentTokens.delete(token);
    } catch {
      // Keep the token so the session close/lock path can retry it.
    }
  },

  /** Import a previously extracted attachment back into the entry from its
   *  temp token (session-bound), then clean the token up. */
  async importAttachmentFromTemp(uuid: string, name: string, token: string): Promise<VaultState> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featAttachImport");
    const sessionId = tempAttachmentTokens.get(token);
    if (!sessionId) throw new Error(t(lang(), "error.attachmentGone"));
    const epoch = captureSessionEpoch(sessionId);
    const result = await invokeSession<VaultState>(
      "import_attachment_from_temp",
      {
        uuid,
        name,
        token,
      },
      sessionId,
    );
    try {
      await backendInvoke("cleanup_attachment_temp", { token });
      tempAttachmentTokens.delete(token);
    } catch {
      // Keep the token so the session close/lock path can retry it.
    }
    return commitSessionStateAtEpoch(sessionId, epoch, result);
  },

  async addAttachments(uuid: string, attachments: AttachmentInput[]): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("add_attachments", { uuid, attachments });
    }
    const result = applyEdit((draft) => {
      const groups = collectAllGroups(draft.root);
      for (const group of groups) {
        const entry = group.entries.find((e) => e.uuid === uuid);
        if (entry) {
          const existing = entry.attachments ?? [];
          for (const incoming of attachments) {
            if (!incoming.data) continue;
            // Approximate size from base64 length for the demo list display.
            const size = Math.floor((incoming.data.length * 3) / 4);
            const index = existing.findIndex((a) => a.name === incoming.name);
            if (index >= 0) existing[index] = { name: incoming.name, size };
            else existing.push({ name: incoming.name, size });
          }
          entry.attachments = existing;
          entry.modified = new Date().toISOString();
          return;
        }
      }
      throw new Error("entry not found");
    });
    state.set(applyBackendState(result));
    return result;
  },

  async addGroup(input: GroupInput): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("add_group", { input });
    }
    const result = applyEdit((draft) => {
      const parent = input.parentUuid ? findGroup(draft.root, input.parentUuid) : draft.root;
      if (!parent) throw new Error("parent group not found");
      parent.children.push({
        uuid: newUuid(),
        parentUuid: parent.uuid,
        name: input.name,
        isRecycleBin: false,
        enableSearching: true,
        searchingSetting: null,
        isExpanded: true,
        children: [],
        entries: [],
      });
    });
    state.set(applyBackendState(result));
    return result;
  },

  async moveGroup(
    uuid: string,
    parentUuid: string,
    beforeUuid: string | null = null,
  ): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("move_group", { uuid, parentUuid, beforeUuid });
    }
    captureSessionId();
    const current = browserState;
    if (!current) throw new Error(t(lang(), "error.noOpenDb"));
    if (current.readOnly) throw new Error("Database is read-only");
    const move = { uuid, parentUuid, beforeUuid };
    if (!validateGroupMove(current.root, move)) throw new Error("Invalid group move");
    const parent = findGroup(current.root, parentUuid)!;
    const nextOrder = parent.children.filter((g) => g.uuid !== uuid).map((g) => g.uuid);
    nextOrder.splice(
      beforeUuid === null ? nextOrder.length : nextOrder.indexOf(beforeUuid),
      0,
      uuid,
    );
    if (
      parent.children.map((g) => g.uuid).every((id, i) => id === nextOrder[i]) &&
      parent.children.length === nextOrder.length
    )
      return deepClone(current);
    const result = applyEdit((draft) => {
      const source = findGroup(draft.root, uuid)!;
      const oldParent = findGroup(draft.root, source.parentUuid!)!;
      const destination = findGroup(draft.root, parentUuid)!;
      oldParent.children.splice(
        oldParent.children.findIndex((g) => g.uuid === uuid),
        1,
      );
      const at =
        beforeUuid === null
          ? destination.children.length
          : destination.children.findIndex((g) => g.uuid === beforeUuid);
      destination.children.splice(at, 0, source);
      if (oldParent.uuid !== parentUuid) source.previousParentUuid = oldParent.uuid;
      source.parentUuid = parentUuid;
    });
    state.set(applyBackendState(result));
    return result;
  },

  async reorderGroup(
    uuid: string,
    movement: GroupReorder,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (
      typeof uuid !== "string" ||
      !uuid ||
      uuid.length > 36 ||
      !GROUP_REORDER_ACTIONS.some((action) => action.id === movement) ||
      !Number.isSafeInteger(revision) ||
      revision < 0
    )
      throw new Error("GROUP_REORDER_CANCELLED");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    // Leaving and returning to this tab does not replace its session epoch.
    const topology = topologyRevision;
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      (!whenCurrent || whenCurrent());
    if (!admitted()) throw new Error("GROUP_REORDER_CANCELLED");
    if (!isTauriRuntime()) {
      const current = browserState;
      if (!current || current.readOnly || current.revision !== revision)
        throw new Error("GROUP_REORDER_CANCELLED");
      const available = buildGroupReorderContext(current.root).available.get(uuid);
      if (!available) throw new Error("GROUP_REORDER_CANCELLED");
      if (!available.has(movement)) return { changed: 0, state: deepClone(current) };
      const move = planGroupReorder(current.root, uuid, movement);
      if (!move) throw new Error("GROUP_REORDER_CANCELLED");
      const result = await vault.moveGroup(move.uuid, move.parentUuid, move.beforeUuid);
      return { changed: 1, state: result };
    }
    const offer = await invokeSession<{ token: string; revision: number }>(
      "entry_quick_edit_offer",
      { expectedRevision: revision },
      sessionId,
    );
    if (!admitted() || !offer || offer.revision !== revision)
      throw new Error("GROUP_REORDER_CANCELLED");
    const source = requireCustomIconOrigin(offer);
    await appSettings.flush(true);
    if (!admitted()) throw new Error("GROUP_REORDER_CANCELLED");
    const result = await invokeSession<EntryQuickEditResult>(
      "reorder_group",
      { uuid, movement, expectedRevision: revision, token: source.token },
      sessionId,
    );
    if (
      !admitted() ||
      !result ||
      (result.changed !== 0 && result.changed !== 1) ||
      !result.state ||
      !Number.isSafeInteger(result.state.revision) ||
      result.state.revision !== revision + result.changed
    )
      throw new Error("GROUP_REORDER_CANCELLED");
    return {
      changed: result.changed,
      state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
    };
  },

  async moveGroupPreviousParent(
    uuid: string,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (
      typeof uuid !== "string" ||
      !uuid ||
      uuid.length > 36 ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      !Number.isSafeInteger(revision + 1)
    )
      throw new Error("GROUP_PREVIOUS_PARENT_CANCELLED");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const original = get(state);
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      get(state) === original &&
      (!whenCurrent || whenCurrent());
    if (!original || original.readOnly || original.revision !== revision || !admitted())
      throw new Error("GROUP_PREVIOUS_PARENT_CANCELLED");
    const context = buildGroupPreviousParentContext(original.root);
    const move = planGroupPreviousParent(original.root, uuid, context);
    const sourceRange = context?.ranges.get(uuid);
    const oldParent = sourceRange ? context!.groups[sourceRange[0]].parentUuid : null;
    if (!move || !oldParent) throw new Error("GROUP_PREVIOUS_PARENT_CANCELLED");
    if (!isTauriRuntime()) {
      const result = await vault.moveGroup(move.uuid, move.parentUuid, move.beforeUuid);
      return { changed: 1, state: result };
    }
    const offer = await invokeSession<{ token: string; revision: number }>(
      "entry_quick_edit_offer",
      { expectedRevision: revision },
      sessionId,
    );
    if (!admitted() || !offer || offer.revision !== revision)
      throw new Error("GROUP_PREVIOUS_PARENT_CANCELLED");
    const origin = requireCustomIconOrigin(offer);
    await appSettings.flush(true);
    if (!admitted()) throw new Error("GROUP_PREVIOUS_PARENT_CANCELLED");
    const result = await invokeSession<EntryQuickEditResult>(
      "move_group_previous_parent",
      { uuid, expectedRevision: revision, token: origin.token },
      sessionId,
    );
    if (
      !admitted() ||
      !result ||
      result.changed !== 1 ||
      !result.state ||
      result.state.readOnly ||
      result.state.revision !== revision + 1
    )
      throw new Error("GROUP_PREVIOUS_PARENT_CANCELLED");
    const returned = buildGroupPreviousParentContext(result.state.root);
    const returnedRange = returned?.ranges.get(uuid);
    const moved = returnedRange ? returned!.groups[returnedRange[0]] : null;
    if (!moved || moved.parentUuid !== move.parentUuid || moved.previousParentUuid !== oldParent)
      throw new Error("GROUP_PREVIOUS_PARENT_CANCELLED");
    return { changed: 1, state: commitSessionStateAtEpoch(sessionId, epoch, result.state) };
  },

  async reorderEntries(
    uuids: readonly string[],
    movement: EntryReorder,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (!isTauriRuntime() || isMobile()) throw new Error("ENTRY_REORDER_UNAVAILABLE");
    if (
      !Array.isArray(uuids) ||
      !uuids.length ||
      uuids.length > 10_000 ||
      !ENTRY_REORDER_MOVEMENTS.includes(movement) ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      !Number.isSafeInteger(revision + 1)
    )
      throw new Error("ENTRY_REORDER_CANCELLED");
    const selected = [...uuids];
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const original = get(state);
    const root = original?.root;
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      get(state) === original &&
      original?.root === root &&
      original?.revision === revision &&
      original?.readOnly === false &&
      (!whenCurrent || whenCurrent());
    if (!original || !root || !admitted()) throw new Error("ENTRY_REORDER_CANCELLED");
    const context = buildEntryReorderContext(root);
    const plan = planEntriesReorder(root, selected, movement, context);
    if (!context || !plan) throw new Error("ENTRY_REORDER_CANCELLED");
    const offer = await invokeSession<{ token: string; revision: number }>(
      "entry_quick_edit_offer",
      { expectedRevision: revision },
      sessionId,
    );
    if (!admitted() || !offer || offer.revision !== revision)
      throw new Error("ENTRY_REORDER_CANCELLED");
    const origin = requireCustomIconOrigin(offer);
    await appSettings.flush(true);
    if (!admitted()) throw new Error("ENTRY_REORDER_CANCELLED");
    const result = await invokeSession<EntryQuickEditResult>(
      "reorder_entries",
      { uuids: [...plan.selected], movement, expectedRevision: revision, token: origin.token },
      sessionId,
    );
    if (
      !admitted() ||
      !result ||
      result.changed !== plan.changed ||
      !result.state ||
      result.state.readOnly !== false ||
      result.state.revision !== revision + (plan.changed ? 1 : 0) ||
      (plan.changed ? result.state.dirty !== true : result.state.dirty !== original.dirty)
    )
      throw new Error("ENTRY_REORDER_CANCELLED");
    const returned = buildEntryReorderContext(result.state.root);
    if (
      !returned ||
      returned.entries.size !== context.entries.size ||
      returned.groups.size !== context.groups.size
    )
      throw new Error("ENTRY_REORDER_CANCELLED");
    for (const [uuid, group] of context.groups) {
      const after = returned.groups.get(uuid);
      const expected = uuid === plan.parentUuid ? plan.order : group.entryUuids;
      if (
        !after ||
        after.parentUuid !== group.parentUuid ||
        after.recycled !== group.recycled ||
        after.childUuids.length !== group.childUuids.length ||
        after.childUuids.some((child, position) => child !== group.childUuids[position]) ||
        after.entryUuids.length !== expected.length ||
        after.entryUuids.some((entry, position) => entry !== expected[position])
      )
        throw new Error("ENTRY_REORDER_CANCELLED");
    }
    for (const [uuid, entry] of context.entries) {
      const after = returned.entries.get(uuid);
      if (
        !after ||
        after.groupUuid !== entry.groupUuid ||
        after.previousParentUuid !== entry.previousParentUuid
      )
        throw new Error("ENTRY_REORDER_CANCELLED");
    }
    if (!admitted()) throw new Error("ENTRY_REORDER_CANCELLED");
    return {
      changed: result.changed,
      state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
    };
  },

  async moveEntriesToGroup(
    uuids: readonly string[],
    groupUuid: string,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (!isTauriRuntime() || isMobile()) throw new Error("ENTRY_MOVE_GROUP_UNAVAILABLE");
    if (
      !Array.isArray(uuids) ||
      !uuids.length ||
      uuids.length > 10_000 ||
      typeof groupUuid !== "string" ||
      !groupUuid ||
      groupUuid.length > 36 ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      !Number.isSafeInteger(revision + 1)
    )
      throw new Error("ENTRY_MOVE_GROUP_CANCELLED");
    const selected = [...uuids];
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const original = get(state);
    const root = original?.root;
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      get(state) === original &&
      original?.root === root &&
      original?.revision === revision &&
      original?.readOnly === false &&
      (!whenCurrent || whenCurrent());
    if (!original || !root || !admitted()) throw new Error("ENTRY_MOVE_GROUP_CANCELLED");
    const context = buildEntryReorderContext(root);
    const plan = planEntriesMoveToGroup(root, selected, groupUuid, context);
    const beforeGroups = buildGroupPreviousParentContext(root);
    if (!context || !plan || !beforeGroups) throw new Error("ENTRY_MOVE_GROUP_CANCELLED");
    const groupPreviousParents = new Map(
      beforeGroups.groups.map((group) => [group.uuid, group.previousParentUuid ?? null] as const),
    );
    const offer = await invokeSession<{ token: string; revision: number }>(
      "entry_quick_edit_offer",
      { expectedRevision: revision },
      sessionId,
    );
    if (!admitted() || !offer || offer.revision !== revision)
      throw new Error("ENTRY_MOVE_GROUP_CANCELLED");
    const origin = requireCustomIconOrigin(offer);
    await appSettings.flush(true);
    if (!admitted()) throw new Error("ENTRY_MOVE_GROUP_CANCELLED");
    const result = await invokeSession<EntryQuickEditResult>(
      "move_entries_to_group",
      { uuids: [...plan.selected], groupUuid, expectedRevision: revision, token: origin.token },
      sessionId,
    );
    if (
      !admitted() ||
      !result ||
      result.changed !== plan.changed ||
      !result.state ||
      result.state.readOnly !== false ||
      result.state.revision !== revision + (plan.changed ? 1 : 0) ||
      (plan.changed ? result.state.dirty !== true : result.state.dirty !== original.dirty)
    )
      throw new Error("ENTRY_MOVE_GROUP_CANCELLED");
    const returned = buildEntryReorderContext(result.state.root);
    const afterGroups = buildGroupPreviousParentContext(result.state.root);
    if (
      !returned ||
      !afterGroups ||
      returned.entries.size !== context.entries.size ||
      returned.groups.size !== context.groups.size
    )
      throw new Error("ENTRY_MOVE_GROUP_CANCELLED");
    for (const [uuid, group] of context.groups) {
      const after = returned.groups.get(uuid);
      const expected = plan.orders.get(uuid) ?? group.entryUuids;
      if (
        !after ||
        after.parentUuid !== group.parentUuid ||
        after.recycled !== group.recycled ||
        after.childUuids.length !== group.childUuids.length ||
        after.childUuids.some((child, position) => child !== group.childUuids[position]) ||
        after.entryUuids.length !== expected.length ||
        after.entryUuids.some((entry, position) => entry !== expected[position])
      )
        throw new Error("ENTRY_MOVE_GROUP_CANCELLED");
    }
    for (const [uuid, previous] of groupPreviousParents) {
      const range = afterGroups.ranges.get(uuid);
      if (!range || (afterGroups.groups[range[0]].previousParentUuid ?? null) !== previous)
        throw new Error("ENTRY_MOVE_GROUP_CANCELLED");
    }
    const moves = new Map(plan.moves.map((move) => [move.uuid, move]));
    for (const [uuid, entry] of context.entries) {
      const after = returned.entries.get(uuid);
      const move = moves.get(uuid);
      if (
        !after ||
        after.groupUuid !== (move?.parentUuid ?? entry.groupUuid) ||
        after.previousParentUuid !== (move?.sourceGroupUuid ?? entry.previousParentUuid)
      )
        throw new Error("ENTRY_MOVE_GROUP_CANCELLED");
    }
    if (!admitted()) throw new Error("ENTRY_MOVE_GROUP_CANCELLED");
    return {
      changed: result.changed,
      state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
    };
  },

  async moveEntriesPreviousParent(
    uuids: readonly string[],
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (!isTauriRuntime() || isMobile()) throw new Error("ENTRY_PREVIOUS_PARENT_UNAVAILABLE");
    if (
      !Array.isArray(uuids) ||
      !uuids.length ||
      uuids.length > 10_000 ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      !Number.isSafeInteger(revision + 1)
    )
      throw new Error("ENTRY_PREVIOUS_PARENT_CANCELLED");
    const selected = [...uuids];
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const original = get(state);
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      get(state) === original &&
      (!whenCurrent || whenCurrent());
    if (!original || original.readOnly !== false || original.revision !== revision || !admitted())
      throw new Error("ENTRY_PREVIOUS_PARENT_CANCELLED");
    const context = buildEntryPreviousParentContext(original.root);
    const plan = planEntriesPreviousParent(original.root, selected, context);
    if (!plan) throw new Error("ENTRY_PREVIOUS_PARENT_CANCELLED");
    const offer = await invokeSession<{ token: string; revision: number }>(
      "entry_quick_edit_offer",
      { expectedRevision: revision },
      sessionId,
    );
    if (!admitted() || !offer || offer.revision !== revision)
      throw new Error("ENTRY_PREVIOUS_PARENT_CANCELLED");
    const origin = requireCustomIconOrigin(offer);
    await appSettings.flush(true);
    if (!admitted()) throw new Error("ENTRY_PREVIOUS_PARENT_CANCELLED");
    const result = await invokeSession<EntryQuickEditResult>(
      "move_entries_previous_parent",
      { uuids: plan.map((move) => move.uuid), expectedRevision: revision, token: origin.token },
      sessionId,
    );
    if (
      !admitted() ||
      !result ||
      result.changed !== plan.length ||
      !result.state ||
      result.state.readOnly !== false ||
      result.state.revision !== revision + 1
    )
      throw new Error("ENTRY_PREVIOUS_PARENT_CANCELLED");
    const returned = buildEntryPreviousParentContext(result.state.root);
    if (
      !returned ||
      !context ||
      returned.entries.size !== context.entries.size ||
      returned.groupUuids.size !== context.groupUuids.size ||
      [...context.groupUuids].some((uuid) => !returned.groupUuids.has(uuid))
    )
      throw new Error("ENTRY_PREVIOUS_PARENT_CANCELLED");
    const moves = new Map(plan.map((move) => [move.uuid, move]));
    for (const [uuid, entry] of context.entries) {
      const moved = returned.entries.get(uuid);
      const move = moves.get(uuid);
      if (
        !moved ||
        moved.groupUuid !== (move?.parentUuid ?? entry.groupUuid) ||
        moved.previousParentUuid !== (move?.sourceGroupUuid ?? entry.previousParentUuid)
      )
        throw new Error("ENTRY_PREVIOUS_PARENT_CANCELLED");
    }
    return {
      changed: result.changed,
      state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
    };
  },

  async duplicateGroup(
    uuid: string,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<GroupDuplicationResult> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featGroupDuplication");
    if (
      typeof uuid !== "string" ||
      !uuid ||
      uuid.length > 36 ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      !Number.isSafeInteger(revision + 1)
    )
      throw new Error("GROUP_DUPLICATION_CANCELLED");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      (!whenCurrent || whenCurrent());
    if (!admitted()) throw new Error("GROUP_DUPLICATION_CANCELLED");
    const offer = await invokeSession<{ token: string; revision: number }>(
      "entry_quick_edit_offer",
      { expectedRevision: revision },
      sessionId,
    );
    if (!admitted() || !offer || offer.revision !== revision)
      throw new Error("GROUP_DUPLICATION_CANCELLED");
    const source = requireCustomIconOrigin(offer);
    await appSettings.flush(true);
    if (!admitted()) throw new Error("GROUP_DUPLICATION_CANCELLED");
    const result = await invokeSession<GroupDuplicationResult>(
      "duplicate_group",
      { uuid, expectedRevision: revision, token: source.token },
      sessionId,
    );
    if (
      !admitted() ||
      !result ||
      typeof result.uuid !== "string" ||
      !/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(result.uuid) ||
      result.uuid.toLowerCase() === uuid.toLowerCase() ||
      !Number.isSafeInteger(result.entryCount) ||
      result.entryCount < 0 ||
      result.entryCount > 100_000 ||
      !result.state ||
      result.state.readOnly ||
      result.state.revision !== revision + 1
    )
      throw new Error("GROUP_DUPLICATION_CANCELLED");
    return {
      uuid: result.uuid,
      entryCount: result.entryCount,
      state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
    };
  },

  async sortGroups(
    uuid: string,
    scope: GroupSort,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featGroupSorting");
    if (
      typeof uuid !== "string" ||
      !uuid ||
      uuid.length > 36 ||
      !GROUP_SORT_ACTIONS.some((action) => action.id === scope) ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      !Number.isSafeInteger(revision + 1)
    )
      throw new Error("GROUP_SORT_CANCELLED");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      (!whenCurrent || whenCurrent());
    if (!admitted()) throw new Error("GROUP_SORT_CANCELLED");
    const offer = await invokeSession<{ token: string; revision: number }>(
      "entry_quick_edit_offer",
      { expectedRevision: revision },
      sessionId,
    );
    if (!admitted() || !offer || offer.revision !== revision)
      throw new Error("GROUP_SORT_CANCELLED");
    const source = requireCustomIconOrigin(offer);
    await appSettings.flush(true);
    if (!admitted()) throw new Error("GROUP_SORT_CANCELLED");
    const result = await invokeSession<EntryQuickEditResult>(
      "sort_groups",
      { uuid, scope, expectedRevision: revision, token: source.token },
      sessionId,
    );
    if (
      !admitted() ||
      !result ||
      !Number.isSafeInteger(result.changed) ||
      result.changed < 0 ||
      result.changed > 100_000 ||
      !result.state ||
      result.state.readOnly ||
      result.state.revision !== revision + (result.changed > 0 ? 1 : 0)
    )
      throw new Error("GROUP_SORT_CANCELLED");
    return {
      changed: result.changed,
      state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
    };
  },

  async renameGroup(uuid: string, name: string): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("rename_group", { uuid, name });
    }
    const result = applyEdit((draft) => {
      const group = findGroup(draft.root, uuid);
      if (!group) throw new Error("group not found");
      group.name = name;
    });
    state.set(applyBackendState(result));
    return result;
  },

  async setGroupIcon(uuid: string, icon: number | null): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("set_group_icon", { uuid, icon });
    }
    const result = applyEdit((draft) => {
      const group = findGroup(draft.root, uuid);
      if (!group) throw new Error("group not found");
      if (icon === null) group.icon = undefined;
      else group.icon = icon;
    });
    state.set(applyBackendState(result));
    return result;
  },

  async setGroupIconSelection(
    uuid: string,
    selection: EntryIconSelection | null,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (
      typeof uuid !== "string" ||
      (uuid !== "root" &&
        !/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(uuid)) ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      (selection !== null &&
        (!selection ||
          (selection.kind === "builtIn"
            ? !Number.isInteger(selection.index) || selection.index < 0 || selection.index > 68
            : selection.kind !== "custom" ||
              typeof selection.uuid !== "string" ||
              !/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(selection.uuid))))
    )
      throw new Error("GROUP_ICON_CANCELLED");
    const chosen =
      selection === null
        ? null
        : selection.kind === "builtIn"
          ? { kind: "builtIn" as const, index: selection.index }
          : { kind: "custom" as const, uuid: selection.uuid };
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      activeSessionId === sessionId &&
      (!whenCurrent || whenCurrent());
    if (!admitted()) throw new Error("GROUP_ICON_CANCELLED");
    if (!isTauriRuntime()) {
      const current = get(state);
      if (!current || current.readOnly || current.revision !== revision)
        throw new Error("GROUP_ICON_CANCELLED");
      if (chosen?.kind === "custom") throw browserUnsupported("page.setGroupIcon");
      const group = findGroup(current.root, uuid);
      if (!group) throw new Error("GROUP_ICON_CANCELLED");
      const index = chosen?.index;
      if (!group.customIcon && (group.icon === index || (group.icon === undefined && index === 48)))
        return { changed: 0, state: current };
      const result = applyEdit((draft) => {
        const target = findGroup(draft.root, uuid);
        if (!target) throw new Error("GROUP_ICON_CANCELLED");
        if (index === undefined) target.icon = undefined;
        else target.icon = index;
        target.customIcon = undefined;
      });
      state.set(applyBackendState(result));
      return { changed: 1, state: result };
    }
    const offer = await invokeSession<{ token: string; revision: number }>(
      "entry_quick_edit_offer",
      { expectedRevision: revision },
      sessionId,
    );
    const origin = requireCustomIconOrigin(offer);
    if (!admitted() || origin.revision !== revision) throw new Error("GROUP_ICON_CANCELLED");
    await appSettings.flush(true);
    if (!admitted()) throw new Error("GROUP_ICON_CANCELLED");
    const result = await invokeSession<EntryQuickEditResult>(
      "set_group_icon_selection",
      {
        uuid,
        selection: chosen,
        expectedRevision: revision,
        token: origin.token,
      },
      sessionId,
    );
    if (
      !admitted() ||
      !result ||
      !Number.isSafeInteger(result.changed) ||
      result.changed < 0 ||
      result.changed > 1 ||
      !result.state ||
      !Number.isSafeInteger(result.state.revision) ||
      result.state.revision < revision
    )
      throw new Error("GROUP_ICON_CANCELLED");
    return {
      changed: result.changed,
      state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
    };
  },

  async getGroupProperties(
    uuid: string,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<GroupPropertiesOffer> {
    if (!isTauriRuntime()) throw browserUnsupported("groupmeta.title");
    if (!isGroupPropertyHandle(uuid) || !Number.isSafeInteger(revision) || revision < 0)
      throw new Error("GROUP_PROPERTIES_CANCELLED");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      activeSessionId === sessionId &&
      (!whenCurrent || whenCurrent());
    if (!admitted()) throw new Error("GROUP_PROPERTIES_CANCELLED");
    const result = await invokeSession<GroupPropertiesOffer>(
      "get_group_properties",
      { uuid, expectedRevision: revision },
      sessionId,
    );
    if (!admitted() || !result || result.revision !== revision)
      throw new Error("GROUP_PROPERTIES_CANCELLED");
    const origin = requireCustomIconOrigin(result);
    const group = copyGroupPropertyValues(result.group);
    if (uuid !== "root" && group.uuid.toLowerCase() !== uuid.toLowerCase())
      throw new Error("GROUP_PROPERTIES_CANCELLED");
    return { ...origin, group };
  },

  async getAutoTypeSequenceSuggestions(
    groupUuid: string,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<AutoTypeSequenceSuggestions> {
    if (!isTauriRuntime()) throw browserUnsupported("sequenceEditor.title");
    if (!isGroupPropertyHandle(groupUuid) || !Number.isSafeInteger(revision) || revision < 0)
      throw new Error("AUTOTYPE_SEQUENCE_SUGGESTIONS_CANCELLED");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      activeSessionId === sessionId &&
      get(state)?.revision === revision &&
      (!whenCurrent || whenCurrent());
    if (!admitted()) throw new Error("AUTOTYPE_SEQUENCE_SUGGESTIONS_CANCELLED");
    const response = await invokeSession<unknown>(
      "get_auto_type_sequence_suggestions",
      { groupUuid, expectedRevision: revision },
      sessionId,
    );
    if (!admitted()) throw new Error("AUTOTYPE_SEQUENCE_SUGGESTIONS_CANCELLED");
    const result = copyAutoTypeSequenceSuggestions(response);
    if (
      !admitted() ||
      result.revision !== revision ||
      (groupUuid !== "root" && result.groupUuid.toLowerCase() !== groupUuid.toLowerCase())
    )
      throw new Error("AUTOTYPE_SEQUENCE_SUGGESTIONS_CANCELLED");
    return result;
  },

  async updateGroupProperties(
    uuid: string,
    patch: GroupPropertiesPatch,
    origin: CustomIconOrigin,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (!isTauriRuntime()) throw browserUnsupported("groupmeta.title");
    if (!isGroupPropertyHandle(uuid)) throw new Error("GROUP_PROPERTIES_CANCELLED");
    const copied = copyGroupPropertiesPatch(patch);
    const source = requireCustomIconOrigin(origin);
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      activeSessionId === sessionId &&
      (!whenCurrent || whenCurrent());
    const current = get(state);
    if (!admitted() || !current || current.readOnly || current.revision !== source.revision)
      throw new Error("GROUP_PROPERTIES_CANCELLED");
    await appSettings.flush(true);
    if (!admitted()) throw new Error("GROUP_PROPERTIES_CANCELLED");
    const result = await invokeSession<EntryQuickEditResult>(
      "update_group_properties",
      {
        uuid,
        patch: copied,
        expectedRevision: source.revision,
        token: source.token,
      },
      sessionId,
    );
    if (
      !admitted() ||
      !result ||
      !Number.isSafeInteger(result.changed) ||
      result.changed < 0 ||
      result.changed > 1 ||
      !result.state ||
      !Number.isSafeInteger(result.state.revision) ||
      result.state.revision !== source.revision + result.changed
    )
      throw new Error("GROUP_PROPERTIES_CANCELLED");
    return {
      changed: result.changed,
      state: commitSessionStateAtEpoch(sessionId, epoch, result.state),
    };
  },

  async updateGroupMeta(uuid: string, meta: GroupMeta): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("update_group_meta", {
        uuid,
        notes: meta.notes ?? null,
        tags: meta.tags ?? null,
        enableSearching: meta.enableSearching ?? null,
      });
    }
    const result = applyEdit((draft) => {
      const group = findGroup(draft.root, uuid);
      if (!group) throw new Error("group not found");
      if (meta.notes !== undefined) group.notes = meta.notes.trim() || undefined;
      if (meta.tags !== undefined) {
        group.tags = editableTagDisplay(meta.tags);
        delete group.tagNames;
      }
      if (meta.enableSearching !== undefined) group.searchingSetting = meta.enableSearching;
    });
    state.set(applyBackendState(result));
    return result;
  },

  async setGroupSubtreeExpanded(
    uuid: string,
    expanded: boolean,
    revision: number,
    whenCurrent?: () => boolean,
  ): Promise<EntryQuickEditResult> {
    if (
      !isGroupPropertyHandle(uuid) ||
      typeof expanded !== "boolean" ||
      !Number.isSafeInteger(revision) ||
      revision < 0
    )
      throw new Error("GROUP_EXPANSION_CANCELLED");
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const topology = topologyRevision;
    const original = get(state);
    const admitted = (): boolean =>
      currentSessionEpoch(sessionId) === epoch &&
      topologyRevision === topology &&
      activeSessionId === sessionId &&
      get(state)?.revision === revision &&
      (!whenCurrent || whenCurrent());
    if (!original || !admitted()) throw new Error("GROUP_EXPANSION_CANCELLED");
    const context = buildGroupExpansionContext(original.root);
    const targets = planGroupExpansion(original.root, uuid, context);
    if (!targets) throw new Error("GROUP_EXPANSION_CANCELLED");
    if (!isTauriRuntime()) {
      const desired = new Set(targets);
      const changed = context!.groups.filter(
        (group) => desired.has(group.uuid) && (group.isExpanded ?? false) !== expanded,
      ).length;
      if (!changed) return { changed: 0, state: original };
      const result = applyEdit((draft) => {
        setGroupsExpandedInTree(draft.root, targets, expanded);
      }, false);
      state.set(applyBackendState(result));
      return { changed, state: get(state)! };
    }
    const offer = await invokeSession<CustomIconOrigin>(
      "group_expansion_offer",
      { expectedRevision: revision },
      sessionId,
    );
    if (!admitted() || !offer || offer.revision !== revision)
      throw new Error("GROUP_EXPANSION_CANCELLED");
    const origin = requireCustomIconOrigin(offer);
    const result = await invokeSession<GroupExpansionResult>(
      "set_group_subtree_expanded",
      { uuid, expanded, expectedRevision: revision, token: origin.token },
      sessionId,
    );
    if (
      !admitted() ||
      !result ||
      !Number.isSafeInteger(result.changed) ||
      result.changed < 0 ||
      result.changed > targets.length ||
      result.delta?.kind !== "groupsExpanded" ||
      !Number.isSafeInteger(result.delta.revision) ||
      result.delta.revision !== revision + (result.changed > 0 ? 1 : 0) ||
      !result.delta.groups ||
      typeof result.delta.groups !== "object" ||
      Array.isArray(result.delta.groups) ||
      !Number.isSafeInteger(result.delta.statusRevision) ||
      result.delta.statusRevision! < 0 ||
      typeof result.delta.dirty !== "boolean" ||
      typeof result.delta.readOnly !== "boolean" ||
      typeof result.delta.modifiedAt !== "string"
    )
      throw new Error("GROUP_EXPANSION_CANCELLED");
    const keys = Object.keys(result.delta.groups);
    if (
      keys.length !== targets.length ||
      targets.some(
        (id) => !Object.hasOwn(result.delta.groups, id) || result.delta.groups[id] !== expanded,
      )
    )
      throw new Error("GROUP_EXPANSION_CANCELLED");
    const published = applyBackendDelta(sessionId, result.delta);
    if (!published) throw new Error("GROUP_EXPANSION_CANCELLED");
    return { changed: result.changed, state: published };
  },

  async setGroupExpanded(uuid: string, expanded: boolean): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionDelta("set_group_expanded", {
        uuid,
        expanded,
      });
    }
    const result = applyEdit((draft) => {
      const group = findGroup(draft.root, uuid);
      if (!group) throw new Error("group not found");
      group.isExpanded = expanded;
    }, false);
    state.set(applyBackendState(result));
    return result;
  },

  async setGroupsExpanded(uuids: string[], expanded: boolean): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionDelta("set_groups_expanded", {
        uuids,
        expanded,
      });
    }
    if (uuids.length === 0) {
      const result = deepClone(browserState ?? buildDemoVaultState());
      state.set(applyBackendState(result));
      return result;
    }
    const result = applyEdit((draft) => {
      setGroupsExpandedInTree(draft.root, uuids, expanded);
    }, false);
    state.set(applyBackendState(result));
    return result;
  },

  async updateEntryAutoType(uuid: string, input: EntryAutoTypeConfig): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("update_entry_autotype", { uuid, input });
    }
    const result = applyEdit((draft) => {
      const entry = findEntry(draft.root, uuid);
      if (!entry) throw new Error("entry not found");
      entry.autoType = {
        enabled: input.enabled,
        defaultSequence: input.defaultSequence,
        associations: input.associations,
      };
    });
    state.set(applyBackendState(result));
    return result;
  },

  async updateGroupAutoType(uuid: string, input: GroupAutoTypeConfig): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("update_group_autotype", { uuid, input });
    }
    const result = applyEdit((draft) => {
      const group = findGroup(draft.root, uuid);
      if (!group) throw new Error("group not found");
      group.autoType = {
        enabled: input.enabled,
        defaultSequence: input.defaultSequence,
      };
    });
    state.set(applyBackendState(result));
    return result;
  },

  async updateDbMeta(name?: string, description?: string): Promise<VaultState> {
    if (isTauriRuntime()) {
      const args: Record<string, string> = {};
      if (name !== undefined) args.name = name;
      if (description !== undefined) args.description = description;
      return invokeSessionState("update_db_meta", args);
    }
    const result = applyEdit((draft) => {
      if (name !== undefined) draft.databaseName = name ? name : undefined;
      if (description !== undefined)
        draft.databaseDescription = description ? description : undefined;
    });
    state.set(applyBackendState(result));
    return result;
  },

  async deleteEntry(uuid: string, permanent = false): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("delete_entry", { uuid, permanent }, true);
    }
    const result = applyEdit((draft) => {
      const entry = findEntry(draft.root, uuid);
      if (!entry) throw new Error("entry not found");
      const removePermanently = permanent || groupInBin(draft.root, entry.groupUuid);
      removeEntryFromGroup(draft.root, uuid);
      if (removePermanently) return;
      const bin = ensureBinGroup(draft.root);
      entry.groupUuid = bin.uuid;
      bin.entries.push(entry);
    });
    state.set(applyBackendState(result));
    return result;
  },

  /** Delete entries to the recycle bin (multi-select). */
  async deleteEntries(uuids: string[], permanent = false): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("delete_entries", { uuids, permanent }, true);
    }
    if (uuids.length === 0) return get(state)!;
    const result = applyEdit((draft) => {
      const entries = [...new Set(uuids)].map((uuid) => {
        const entry = findEntry(draft.root, uuid);
        if (!entry) throw new Error("entry not found");
        return entry;
      });
      for (const entry of entries) {
        const removePermanently = permanent || groupInBin(draft.root, entry.groupUuid);
        removeEntryFromGroup(draft.root, entry.uuid);
        if (removePermanently) continue;
        const bin = ensureBinGroup(draft.root);
        entry.groupUuid = bin.uuid;
        bin.entries.push(entry);
      }
    });
    state.set(applyBackendState(result));
    return result;
  },

  async moveEntry(uuid: string, groupUuid: string): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("move_entry", { uuid, groupUuid });
    }
    const result = applyEdit((draft) => {
      const entry = findEntry(draft.root, uuid);
      if (!entry) throw new Error("entry not found");
      // Validate the target group before touching the tree, so an invalid
      // `groupUuid` fails atomically instead of silently dropping the entry.
      const target = findGroup(draft.root, groupUuid);
      if (!target) throw new Error("target group not found");
      removeEntryFromGroup(draft.root, uuid);
      entry.groupUuid = groupUuid;
      target.entries.push(entry);
    });
    state.set(applyBackendState(result));
    return result;
  },

  async restoreEntry(uuid: string): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("restore_entry", { uuid });
    }
    const result = applyEdit((draft) => {
      const bin = findBinGroup(draft.root);
      if (!bin) throw new Error("recycle bin not found");
      const index = bin.entries.findIndex((e) => e.uuid === uuid);
      if (index < 0) throw new Error("entry not in recycle bin");
      const [entry] = bin.entries.splice(index, 1);
      entry.groupUuid = draft.root.uuid;
      draft.root.entries.push(entry);
    });
    state.set(applyBackendState(result));
    return result;
  },

  async getEntryHistory(uuid: string): Promise<HistoryVersion[]> {
    if (isTauriRuntime()) {
      const sessionId = captureSessionId();
      const epoch = captureSessionEpoch(sessionId);
      const result = await invokeSession<HistoryVersion[]>(
        "get_entry_history",
        { uuid },
        sessionId,
      );
      if (currentSessionEpoch(sessionId) !== epoch) {
        throw new Error(t(lang(), "error.historyStale"));
      }
      return result;
    }
    return [];
  },

  async getHistoryWebsiteRules(
    uuid: string,
    selection: HistorySelection,
    source: HistoryRuleSource,
  ): Promise<WebsiteRuleSet | null> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featWebsiteRules");
    requireHistorySelection(selection);
    if (source !== "version" && source !== "current")
      throw new Error(t(lang(), "error.historyStale"));
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const result = await invokeSession<WebsiteRuleSet | null>(
      "get_history_website_rules",
      {
        request: { uuid, index: selection.index, selectionToken: selection.selectionToken, source },
      },
      sessionId,
    );
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.historyStale"));
    return result;
  },

  async getHistoryEntryProperties(
    uuid: string,
    selection: HistorySelection,
  ): Promise<HistoryEntryPropertyPair> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featHistoryProperties");
    requireHistorySelection(selection);
    const sessionId = captureSessionId();
    const epoch = captureSessionEpoch(sessionId);
    const result = await invokeSession<HistoryEntryPropertyPair>(
      "get_history_entry_properties",
      { request: { uuid, index: selection.index, selectionToken: selection.selectionToken } },
      sessionId,
    );
    if (currentSessionEpoch(sessionId) !== epoch) throw new Error(t(lang(), "error.historyStale"));
    return result;
  },

  async deleteEntryHistory(uuid: string, selection: HistorySelection): Promise<VaultState> {
    if (isTauriRuntime()) {
      return mutateSelectedHistory("delete_entry_history", uuid, selection);
    }
    throw browserModeUnsupported("browser.featHistoryDelete");
  },

  async getEntryStorage(uuid: string): Promise<EntryStorage> {
    if (isTauriRuntime()) {
      return invokeSession<EntryStorage>("get_entry_storage", { uuid });
    }
    return { fields: 0, attachments: 0, history: 0, total: 0 };
  },

  async restoreEntryVersion(uuid: string, selection: HistorySelection): Promise<VaultState> {
    if (isTauriRuntime()) {
      return mutateSelectedHistory("restore_entry_version", uuid, selection);
    }
    throw browserModeUnsupported("browser.featHistoryRestore");
  },

  async deleteGroup(uuid: string, permanent = false): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("delete_group", { uuid, permanent }, true);
    }
    const result = applyEdit((draft) => {
      if (uuid === "root" || uuid === draft.root.uuid) throw new Error("cannot delete root");
      const group = collectAllGroups(draft.root).find((g) => g.uuid === uuid);
      if (!group) throw new Error("group not found");
      if (!permanent && collectAllGroups(group).some((g) => g.isRecycleBin)) {
        throw new Error("permanent deletion confirmation required");
      }
      // A group already inside the recycle bin is permanently deleted; any
      // other group moves (with its contents) into the bin.
      if (permanent || groupInBin(draft.root, uuid)) {
        if (!removeGroupFromTree(draft.root, uuid)) throw new Error("group not found");
        return;
      }
      const bin = ensureBinGroup(draft.root);
      const groups = collectAllGroups(draft.root);
      for (const group of groups) {
        const index = group.children.findIndex((c) => c.uuid === uuid);
        if (index >= 0) {
          const [removed] = group.children.splice(index, 1);
          removed.parentUuid = bin.uuid;
          bin.children.push(removed);
          return;
        }
      }
      throw new Error("group not found");
    });
    state.set(applyBackendState(result));
    return result;
  },

  async restoreGroup(uuid: string): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("restore_group", { uuid });
    }
    const result = applyEdit((draft) => {
      const bin = findBinGroup(draft.root);
      if (!bin) throw new Error("recycle bin not found");
      const index = bin.children.findIndex((c) => c.uuid === uuid);
      if (index < 0) throw new Error("group not in recycle bin");
      const [removed] = bin.children.splice(index, 1);
      removed.parentUuid = draft.root.uuid;
      draft.root.children.push(removed);
    });
    state.set(applyBackendState(result));
    return result;
  },

  async emptyRecycleBin(): Promise<VaultState> {
    if (isTauriRuntime()) {
      return invokeSessionState("empty_recycle_bin");
    }
    const result = applyEdit((draft) => {
      const bin = findBinGroup(draft.root);
      if (bin) {
        bin.entries = [];
        bin.children = [];
      }
    });
    state.set(applyBackendState(result));
    return result;
  },

  async refresh(): Promise<void> {
    if (!initialized) {
      initialized = true;
      if (!isTauriRuntime()) {
        browserState = await browserLoad();
      }
    }
    if (isTauriRuntime() && !activeSessionId) await refreshTabs();
    await refreshInternal(activeSessionId);
    await refreshTabs();
  },

  /** Switch the active tab: validates an uncached session before swapping the
   *  backend-active session, epoch-guarding the commit so a failed load never
   *  leaves renderer and backend pointing at different sessions. */
  async setActiveSession(sessionId: string): Promise<VaultState> {
    if (!isTauriRuntime()) throw browserUnsupported("browser.featTabs");
    if (sessionId === activeSessionId) {
      const current = sessionStates.get(sessionId);
      if (current) return current;
    }
    const epoch = captureSessionEpoch(sessionId);
    // The whole validation + backend-active swap is serialized. An uncached
    // tab is validated before the backend switch, so a failed snapshot cannot
    // leave the renderer restored to A while the queued backend later moves to
    // B. Later clicks still run strictly after this complete attempt.
    const resolved = await switchSession({
      queue: topologyQueue,
      cached: sessionStates.get(sessionId),
      lang: lang(),
      load: async () =>
        backendInvoke<VaultState | null>("get_vault_state", {
          sessionId,
        }),
      activate: async () => backendInvoke<VaultState>("set_active_session", { sessionId }),
      commit: (incoming) => commitSessionStateAtEpoch(sessionId, epoch, incoming),
      publish: async (committed) => {
        topologyRevision++;
        activeSessionId = sessionId;
        activeId.set(sessionId);
        state.set(committed);
        // The lock-screen quick-reopen follows the newly active tab; remote
        // sessions never become a quick-reopen target.
        if (committed.path.startsWith("s3://")) {
          remembered.set(null);
        } else {
          remembered.set({ path: committed.path, fileName: committed.fileName });
        }
        await refreshTabs();
      },
    });
    return resolved;
  },

  /** Close one tab's session (same semantics as `close`, addressed by id) and
   *  promote the next tab. */
  async closeTab(sessionId: string): Promise<void> {
    if (!isTauriRuntime()) return;
    return topologyQueue.enqueue(async () => {
      // Capture the target inside the queue: a concurrent switch/close may have
      // replaced the tab list between the click and this operation running.
      const tab = get(tabs).find((t) => t.sessionId === sessionId);
      await appSettings.flush();
      await invokeClose("close_vault", { sessionId });
      topologyRevision++;
      sessionStates.delete(sessionId);
      iconCaches.delete(sessionId);
      sessionEpochs.delete(sessionId);
      await discardTempAttachmentsForSession(sessionId);
      if (tab?.path && !get(appSettings).security.rememberPassword) {
        void backendInvoke("clear_saved_credential", { path: tab.path }).catch(() => undefined);
      }
      const list = await backendInvoke<SessionInfo[]>("list_sessions");
      activeSessionId = list[0]?.sessionId ?? null;
      tabs.set(list);
      activeId.set(activeSessionId);
      const remaining = activeSessionId ? await refreshInternal(activeSessionId) : null;
      if (!remaining) {
        state.set(null);
      } else if (remaining.path.startsWith("s3://")) {
        remembered.set(null);
      } else {
        remembered.set({ path: remaining.path, fileName: remaining.fileName });
      }
    });
  },
};

export { ROOT_GROUP_NAME };
