<script lang="ts">
  import { initializePasswordHiding } from "$lib/services/password-hiding";
  import { isVaultOpenCancelled } from "$lib/utils/vault-open-cancelled";
  import { onMount, onDestroy, tick, untrack } from "svelte";
  import { goto } from "$app/navigation";
  import { get } from "svelte/store";
  import { invoke } from "@tauri-apps/api/core";
  import { listen, type UnlistenFn } from "@tauri-apps/api/event";
  import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
  import { open, save } from "@tauri-apps/plugin-dialog";
  import {
    vault,
    fileReloadApplying,
    isVaultClosePending,
    vaultClosePending,
  } from "$lib/services/vault";
  import { isFileReloadBlocked } from "$lib/services/file-reload";
  import {
    appSettings,
    findRemoteProfile,
    isAndroid,
    isMobile,
    isTauriRuntime,
  } from "$lib/services/settings";
  import { createDocument } from "$lib/services/saf";
  import { databaseSaveDefaultPath } from "$lib/utils/database-save-path";
  import type {
    EntryColumnState,
    Language,
    EntryDuplicationSettings,
    RemoteProfilePath,
  } from "$lib/types/settings";
  import type { SavedSearch } from "$lib/types/settings";
  import {
    copySearchProfileQuery,
    findSearchProfileAction,
    type SearchProfileRange,
  } from "$lib/utils/search-profiles";
  import { normalizeSearchOptions } from "$lib/utils/advanced-search-options";
  import { advancedSearchInputError } from "$lib/utils/entry-search";
  import { buildTagViewIndex, findTagViewAction } from "$lib/utils/tag-views";
  import { buildEntryTagMenuModel, resolveEntryTagAction } from "$lib/utils/entry-tag-menu";
  import {
    buildEntryCustomIconChoices,
    resolveEntryColorAction,
  } from "$lib/utils/entry-quick-edit";
  import ColumnConfigMenu, {
    type ColumnMenuSection,
  } from "$lib/components/ColumnConfigMenu.svelte";
  import { dispatchShortcut, effectiveShortcuts } from "$lib/services/keyboard";
  import { armIdleLock, beginTcatoOverlayOpen, lockVault, copyValue } from "$lib/services/security";
  import { reportCloseError } from "$lib/services/vault-close";
  import { canSaveDatabase } from "$lib/utils/database-actions";
  import DatabaseMaintenanceDialog from "$lib/components/DatabaseMaintenanceDialog.svelte";
  import EntryTagDialog from "$lib/components/EntryTagDialog.svelte";
  import EntryMoveGroupDialog from "$lib/components/EntryMoveGroupDialog.svelte";
  import EntryColorDialog from "$lib/components/EntryColorDialog.svelte";
  import EntryIconDialog from "$lib/components/EntryIconDialog.svelte";
  import GroupPropertiesDialog from "$lib/components/GroupPropertiesDialog.svelte";
  import CustomIconsDialog from "$lib/components/CustomIconsDialog.svelte";
  import type { DatabaseMaintenanceKind, RemoteMode } from "$lib/types/vault";
  import type { GroupPropertiesOffer, GroupPropertiesPatch } from "$lib/types/vault";
  import type { EntryReorder, GroupReorder, GroupSort } from "$lib/types/vault";
  import {
    buildEntryReorderContext,
    planEntriesReorder,
    availableEntryReorders,
    resolveEntryReorderAction,
  } from "$lib/utils/entry-reorder";
  import {
    availableEntryMoveGroupTargets,
    buildEntryMoveGroupChoices,
    planEntriesMoveToGroup,
    type EntryMoveGroupChoice,
  } from "$lib/utils/entry-move-group";
  import {
    buildBrowserEntryParentNavigationContext,
    planEntryParentNavigation,
  } from "$lib/utils/entry-parent-navigation";
  import { entryGroupedMenuPath, enabledEntryGroupedAction } from "$lib/utils/entry-grouped-menu";
  import { detailPaneMenuAction } from "$lib/utils/detail-pane-menu";
  import {
    ENTRY_METADATA_FIND_ACTIONS,
    buildEntryMetadataFindContext,
    resolveEntryMetadataFindAction,
    type EntryMetadataReport,
    type EntryMetadataFindKind,
  } from "$lib/utils/entry-metadata-find";
  import {
    buildPasswordQualityFindContext,
    copyPasswordQualityFindReport,
    type PasswordQualityReport,
  } from "$lib/utils/password-quality-find";
  import {
    buildSimilarPasswordFindContext,
    copySimilarPasswordFindReport,
    buildSimilarPasswordDisplayRows,
    type SimilarPasswordReport,
  } from "$lib/utils/similar-password-find";
  import {
    buildSimilarPasswordOccurrenceContext,
    similarPasswordRangeIds,
    similarPasswordGroupIds,
    type SimilarPasswordOccurrenceContext,
  } from "$lib/utils/similar-password-find";
  import type { SimilarPasswordFindMode } from "$lib/types/vault";
  import {
    buildDuplicatePasswordFindContext,
    copyDuplicatePasswordFindReport,
    buildDuplicatePasswordDisplayRows,
    duplicatePasswordGroupIds,
    type DuplicatePasswordReport,
  } from "$lib/utils/duplicate-password-find";
  import HistoryEventsDialog from "$lib/components/HistoryEventsDialog.svelte";
  import {
    buildHistoryEventFindContext,
    copyHistoryEventFindResult,
    historyEventDisplayRows,
    type HistoryEventFindContext,
    type HistoryEventDisplayRow,
  } from "$lib/utils/history-event-find";
  import { databaseChangeDisplayRows } from "$lib/utils/database-change-log";
  import type { DatabaseChangeDisplayRow } from "$lib/types/vault";
  import { formatLocalDateTime } from "$lib/utils/date";
  import {
    EXPIRY_FIND_ACTIONS,
    buildBrowserExpiryFindContext,
    browserExpiryFindIds,
    copyExpiryFindIds,
    resolveExpiryFindAction,
    type ExpiryFindRange,
  } from "$lib/utils/expiry-find";
  import { buildGroupReorderContext, planGroupReorder } from "$lib/utils/group-reorder";
  import { planGroupExpansion, type GroupExpansionCommit } from "$lib/utils/group-expansion";
  import { planGroupPreviousParent } from "$lib/utils/group-previous-parent";
  import { resolveGroupSearchAction, type GroupSearchContext } from "$lib/utils/group-search-menu";
  import { usePanelLayout } from "$lib/composables/usePanelLayout.svelte";
  import { useEntrySortPersistence } from "$lib/composables/useEntrySortPersistence.svelte";
  import { alwaysOnTopMenuAction } from "$lib/utils/window-view-menu";
  import { detailVisibilityMenuAction } from "$lib/utils/detail-visibility-menu";
  import { viewLanguageMenuAction } from "$lib/utils/view-language-menu";
  import {
    toolbarVisibilityMenuAction,
    collapsedToolbarMenuAction,
  } from "$lib/utils/toolbar-visibility-menu";
  import { prepareEntrySortMenu, resolveEntrySortMenuAction } from "$lib/utils/entry-sort-menu";
  import {
    prepareEntryColumnChoices,
    copyEntryColumnChoiceResult,
    sameEntryColumnChoices,
    entryColumnsMenuEnabled,
    type EntryColumnChoice,
  } from "$lib/utils/entry-column-settings";
  import { useVaultSelection } from "$lib/composables/useVaultSelection.svelte";
  import { useEntryFilter } from "$lib/composables/useEntryFilter.svelte";
  import { QuickFindController, type QuickFindState } from "$lib/services/quick-find";
  import {
    NativeAdvancedSearchController,
    type NativeAdvancedSearchContext,
  } from "$lib/services/advanced-search";
  import type { EntryListProjectionContext } from "$lib/services/entry-list-values";
  import { useEntryEditor } from "$lib/composables/useEntryEditor.svelte";
  import { buildDisplayRows, type DisplayRow } from "$lib/utils/display-rows";
  import { shouldGroupEntries } from "$lib/utils/list-grouping";
  import { isAnyModalOpen } from "$lib/utils/escape-stack";
  import { collectTemplateEntries } from "$lib/utils/templates";
  import { t } from "$lib/i18n";
  import { advancedAutoTypeSequence, advancedAutoTypeOtpKind } from "$lib/utils/autotype-commands";
  import {
    BUILTIN_COLUMNS,
    COL_TITLE_DEFAULT,
    columnLabel,
    useEntryColumns,
  } from "$lib/services/columns.svelte";
  import {
    cancelFaviconDownload,
    runFaviconDownload,
    type FaviconFlowHost,
  } from "$lib/services/favicon-flow";
  import {
    changeGroupIconFlow,
    confirmDeleteGroupFlow,
    confirmEmptyRecycleBinFlow,
    createGroupFlow,
    moveEntriesFlow,
    renameGroupFlow,
    restoreGroupFlow,
    saveGroupMetaFlow,
    setGroupExpandedFlow,
    setGroupsExpandedFlow,
    type GroupFlowHost,
  } from "$lib/services/group-flows";
  import {
    csvToImportEntries,
    chooseLastPassCsvDecoding,
    downloadTextFile,
    importTextFile as runImportTextFile,
    importOnePux as runImportOnePux,
    importOnePif as runImportOnePif,
    importKeePassXml as runImportKeePassXml,
    importBitwarden as runImportBitwarden,
    toCsvExportRows,
    toXmlExportRows,
    xmlToImportEntries,
    type IoHost,
    type ImportStatusOwner,
    type ImportStatusPhase,
    pickSaveFile,
    pickCustomIconFiles,
    pickCustomIconExportDestination,
  } from "$lib/services/io";
  import { showTip, type TipKind } from "$lib/services/tips";
  import ImportStatusDialog from "$lib/components/ImportStatusDialog.svelte";
  import type {
    EntryInput,
    EntryPatch,
    EntryTagOperation,
    EntryExpiryAction,
    EntryIconSelection,
    CustomIconCatalog,
    EntryFlags,
    EntryAutoTypeConfig,
    AutoTypePickRequest,
    SelectedAutoTypeRequest,
    VaultEntry,
    VaultGroup,
    VaultState,
    SecurityReport,
    FaviconProgress,
    BitwardenUriSettings,
  } from "$lib/types/vault";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import { ownCustomIconUrl } from "$lib/components/CustomIconPreview.svelte";
  import type { IconName } from "$lib/components/AppIcon.svelte";
  import {
    KEEPASS_ICON_CHOICES,
    keepassIconName,
    keepassGroupIconName,
  } from "$lib/utils/keepass-icons";
  import ContextMenu, { type ContextMenuItem } from "$lib/components/ContextMenu.svelte";
  import {
    activeContextMenu,
    closeContextMenu,
    openContextMenu,
  } from "$lib/stores/activeContextMenu.svelte";
  import VaultWelcome from "$lib/components/VaultWelcome.svelte";
  import KdfOpenPrompt from "$lib/components/KdfOpenPrompt.svelte";
  import type { KdfPromptOwner } from "$lib/services/kdf-open-prompt";
  import FileReloadMonitor from "$lib/components/FileReloadMonitor.svelte";
  import BitwardenImportSettingsDialog from "$lib/components/BitwardenImportSettingsDialog.svelte";
  import LastPassCsvSettingsDialog from "$lib/components/LastPassCsvSettingsDialog.svelte";
  import XmlExportDialog from "$lib/components/XmlExportDialog.svelte";
  import KdbxExportDialog from "$lib/components/KdbxExportDialog.svelte";
  import RemoteUploadDialog from "$lib/components/RemoteUploadDialog.svelte";
  import type { XmlExportScope } from "$lib/types/vault";
  import LockScreen from "$lib/components/LockScreen.svelte";
  import GroupTree from "$lib/components/GroupTree.svelte";
  import VaultTabs from "$lib/components/VaultTabs.svelte";
  import GroupAutoTypeDialog from "$lib/components/GroupAutoTypeDialog.svelte";
  import EntryDuplicationDialog from "$lib/components/EntryDuplicationDialog.svelte";
  import GroupDuplicationDialog from "$lib/components/GroupDuplicationDialog.svelte";
  import GroupMetaDialog from "$lib/components/GroupMetaDialog.svelte";
  import EntryDetail from "$lib/components/EntryDetail.svelte";
  import EntryColumnsDialog from "$lib/components/EntryColumnsDialog.svelte";
  import EntryEditorDialog from "$lib/components/EntryEditorDialog.svelte";
  import EntryTable, {
    type ContextMenuPoint,
    type EntryTableColumn,
  } from "$lib/components/EntryTable.svelte";
  import AdvancedSearchDialog from "$lib/components/AdvancedSearchDialog.svelte";
  import ModalShell from "$lib/components/ModalShell.svelte";
  import AppToolbar from "$lib/components/AppToolbar.svelte";
  import AutotypePickDialog from "$lib/components/AutotypePickDialog.svelte";
  import FaviconProgressDialog from "$lib/components/FaviconProgressDialog.svelte";
  import SecurityReportDialog from "$lib/components/SecurityReportDialog.svelte";
  import SimilarPasswordsDialog from "$lib/components/SimilarPasswordsDialog.svelte";
  import ExpiredEntriesDialog from "$lib/components/ExpiredEntriesDialog.svelte";
  import DatabaseChangesDialog from "$lib/components/DatabaseChangesDialog.svelte";
  import LargeEntriesDialog from "$lib/components/LargeEntriesDialog.svelte";
  import ChangeTimelineDialog from "$lib/components/ChangeTimelineDialog.svelte";
  import HibpCheckDialog from "$lib/components/HibpCheckDialog.svelte";
  import DbMetaDialog from "$lib/components/DbMetaDialog.svelte";
  import DatabaseSettingsDialog from "$lib/components/DatabaseSettingsDialog.svelte";
  import TcatoOverlay from "$lib/components/TcatoOverlay.svelte";
  import WindowControls from "$lib/components/WindowControls.svelte";
  import { buildCsv, parseCsv, parseCsvRows } from "$lib/utils/csv";
  import { buildKeePassXml, parseKdbxXml } from "$lib/utils/kdbx-xml";
  import { formatDateOnly } from "$lib/utils/date";
  import { formatBytes, formatKeePassSize } from "$lib/utils/format";
  import { resolveImportGroupPath, type ImportGroupResolver } from "$lib/utils/import-groups";
  import {
    awaitCurrentView,
    consumeCurrentView,
    LatestOperationGuard,
    sessionResourceKey,
    SessionViewGuard,
    type SessionViewToken,
  } from "$lib/utils/session-state";
  import { requiresNativeAdvancedSearch, type AdvancedSearchQuery } from "$lib/utils/entry-search";
  import Button from "$lib/components/templates/action/Button.svelte";
  import TextField from "$lib/components/templates/form/TextField.svelte";
  import {
    buildBlankMenuItems,
    buildEntryMenuItems,
    buildToolbarMenuItems,
  } from "$lib/utils/menu-items";
  import {
    buildEntryPreviousParentContext,
    planEntriesPreviousParent,
  } from "$lib/utils/entry-previous-parent";
  import {
    buildGroupPathIndex,
    buildVaultTreeIndex,
    collectGroups,
    collectEntries,
    findEntryIn,
    findGroupIn,
  } from "$lib/utils/tree";

  const ENTRY_SORT_COLLATOR = new Intl.Collator("zh-CN", { numeric: true });

  /** The TCATO overlay window loads the same SPA with a `#/tcato` hash. */
  const isTcatoOverlay =
    typeof window !== "undefined" && window.location.hash.startsWith("#/tcato");
  const showWindowControls = isTauriRuntime() && !isMobile();

  let currentVault = $state<VaultState | null>(null);
  let lastMirrorWarning: string | null = null;
  $effect(() => {
    const warning = currentVault?.mirrorWarning ?? null;
    if (warning && warning !== lastMirrorWarning) flash(warning);
    lastMirrorWarning = warning;
  });
  let currentVaultSessionId = $state<string | null>(null);
  const currentVaultEpoch = $derived.by(() => {
    void currentVault;
    return currentVaultSessionId ? vault.getSessionEpoch(currentVaultSessionId) : undefined;
  });
  let activeSessionId = $state<string | null>(null);
  /** Database-level recycle-bin flag of the visible session; drives the
   *  delete-confirmation wording (permanent vs recoverable). */
  let recycleBinEnabled = $state(true);
  const sessionView = new SessionViewGuard();
  const busyOperations = new LatestOperationGuard();
  const groupCreateOperations = new LatestOperationGuard();
  const groupIconOperations = new LatestOperationGuard();
  const tcatoOperations = new LatestOperationGuard();
  let rememberedPath = $state<{ path: string; fileName: string } | null>(null);
  let search = $state("");
  /** A fresh owner retires captured filters even when values return through ABA. */
  let entryFilterOwner = $state.raw<object>({});
  let advancedQuery = $state<AdvancedSearchQuery | null>(null);
  let tagView = $state.raw<{
    name: string;
    view: SessionViewToken;
    epoch: symbol | undefined;
  } | null>(null);
  type ExpiryFindSource = {
    view: SessionViewToken;
    epoch: symbol | undefined;
    revision: number;
    root: VaultGroup;
    sourceCurrent: () => boolean;
  };
  type ExpiryFindView = ExpiryFindSource & {
    range: ExpiryFindRange;
    requestId: string;
    status: { ids: Set<string>; pending: boolean; error: boolean };
  };
  type ExpiryFindTarget = ExpiryFindSource & {
    /** Capture raw filter owners in a closure across the menu proxy boundary. */
    filterCurrent: () => boolean;
  };
  type EntryReportView = ExpiryFindSource & {
    report:
      EntryMetadataReport | DuplicatePasswordReport | PasswordQualityReport | SimilarPasswordReport;
    columnState: { width: number };
    requestId?: string;
    status?: { pending: boolean; error: boolean };
  };
  let entryReportView = $state.raw<EntryReportView | null>(null);
  let expiryView = $state.raw<ExpiryFindView | null>(null);
  type HistoryEventsDraft = ExpiryFindTarget & {
    requestId: string;
    context: HistoryEventFindContext;
    status: { rows: HistoryEventDisplayRow[]; pending: boolean; error: boolean };
  };
  let historyEventsDraft = $state.raw<HistoryEventsDraft | null>(null);
  type DatabaseChangesDraft = ExpiryFindTarget & {
    requestId: string;
    status: { rows: DatabaseChangeDisplayRow[]; pending: boolean; error: boolean };
  };
  let databaseChangesDraft = $state.raw<DatabaseChangesDraft | null>(null);
  let expiryFindDisposed = false;
  onDestroy(() => {
    expiryFindDisposed = true;
    entryFilterOwner = {};
    expiryView = null;
    entryReportView = null;
  });
  type AdvancedSearchDraft = {
    view: SessionViewToken;
    epoch: symbol | undefined;
    currentGroupUuid: string | null;
    groupUuid: string | null;
    range: SearchProfileRange;
    profile: SavedSearch | null;
    /** Group-menu dialogs retain their exact captured root across validation. */
    sourceRoot?: VaultGroup;
  };
  let advancedSearchDraft = $state<AdvancedSearchDraft | null>(null);
  const advancedSearchOpen = $derived(advancedSearchDraft !== null);
  let selectedGroup = $state<string | null>(null);
  /** Tree selection can follow a result without changing the list's browse scope. */
  let browseGroup = $state<string | null>(null);
  let revealGroupUuid = $state<string | null>(null);
  let entryLocateRequest = 0;
  let entryLocateDisposed = false;
  onDestroy(() => {
    entryLocateDisposed = true;
    entryLocateRequest += 1;
  });
  let groupModalOpen = $state(false);
  let groupModalParent = $state<string | null>(null);
  let newGroupName = $state("");
  let groupIconIndex = $state<number | null>(null);
  let groupCreating = $state(false);
  let groupIconDialogUuid = $state<string | null>(null);
  let groupAutoTypeUuid = $state<string | null>(null);
  let groupMetaUuid = $state<string | null>(null);
  let groupIconSaving = $state(false);
  let confirmState = $state<{ message: string; onconfirm: () => void } | null>(null);
  let maintenancePrompt = $state<{
    view: SessionViewToken;
    epoch: symbol | undefined;
    revision: number;
    token: string;
    kind: DatabaseMaintenanceKind;
    phase: "confirm" | "result";
    count: number;
    historyDays: number;
    busy: boolean;
    error: string;
  } | null>(null);

  $effect(() => {
    const snapshot = currentVault;
    const epoch = currentVaultEpoch;
    const prompt = maintenancePrompt;
    if (prompt && (!snapshot || epoch !== prompt.epoch || !sessionView.isCurrent(prompt.view))) {
      maintenancePrompt = null;
    }
  });
  let duplicationDraft = $state<{ view: SessionViewToken; uuids: string[] } | null>(null);
  type GroupDuplicationDraft = {
    view: SessionViewToken;
    epoch: symbol | undefined;
    revision: number;
    root: VaultGroup;
    uuid: string;
    name: string;
    count: number;
  };
  let groupDuplicationDraft = $state.raw<GroupDuplicationDraft | null>(null);
  let groupDuplicationRequest = 0;
  let groupDuplicationDisposed = false;
  onDestroy(() => {
    groupDuplicationDisposed = true;
    groupDuplicationRequest += 1;
    groupDuplicationDraft = null;
  });
  $effect(() => {
    const draft = groupDuplicationDraft;
    if (draft && !groupDuplicationSourceCurrent(draft)) {
      groupDuplicationDraft = null;
      groupDuplicationRequest += 1;
    }
  });
  type EntryTagTarget = {
    view: SessionViewToken;
    epoch: symbol | undefined;
    revision: number;
    uuids: string[];
  };
  type EntryPreviousParentTarget = EntryTagTarget & {
    sourceRoot: VaultGroup | null;
    sourceCurrent: () => boolean;
  };
  type EntryGroupedActionTarget = EntryPreviousParentTarget & {
    selectionCurrent: () => boolean;
    duplicateGroup?: (() => readonly string[] | null) | null;
    similarGroup?: (() => readonly string[] | null) | null;
  };
  type EntryReorderTarget = EntryPreviousParentTarget & {
    databaseOrder: boolean;
    sortCol: string;
    sortDir: "asc" | "desc";
  };
  const entryPreviousParentContext = $derived(
    currentVault ? buildEntryPreviousParentContext(currentVault.root) : null,
  );
  const entryParentNavigationContext = $derived(
    currentVault
      ? isTauriRuntime()
        ? entryPreviousParentContext
        : buildBrowserEntryParentNavigationContext(currentVault.root)
      : null,
  );
  const entryMetadataFindContext = $derived(
    currentVault ? buildEntryMetadataFindContext(currentVault.root) : null,
  );
  const historyEventFindContext = $derived(
    isTauriRuntime() && currentVault ? buildHistoryEventFindContext(currentVault.root) : null,
  );
  const passwordQualityFindContext = $derived(
    isTauriRuntime() && currentVault ? buildPasswordQualityFindContext(currentVault.root) : null,
  );
  const duplicatePasswordFindContext = $derived(
    isTauriRuntime() && currentVault ? buildDuplicatePasswordFindContext(currentVault.root) : null,
  );
  const similarPasswordFindContext = $derived(
    isTauriRuntime() && currentVault ? buildSimilarPasswordFindContext(currentVault.root) : null,
  );
  const expiryFindContext = $derived(
    currentVault
      ? isTauriRuntime()
        ? entryPreviousParentContext
        : buildBrowserExpiryFindContext(currentVault.root)
      : null,
  );
  const entryReorderContext = $derived(
    currentVault ? buildEntryReorderContext(currentVault.root, entryPreviousParentContext) : null,
  );
  type EntryMoveGroupDraft = EntryPreviousParentTarget & {
    groups: EntryMoveGroupChoice[];
    status: { busy: boolean; error: string };
  };
  let entryMoveGroupDraft = $state.raw<EntryMoveGroupDraft | null>(null);
  let pendingEntryPreviousParentTarget = $state.raw<EntryPreviousParentTarget | null>(null);
  let entryPreviousParentDisposed = false;
  onDestroy(() => {
    entryPreviousParentDisposed = true;
    pendingEntryPreviousParentTarget = null;
    entryMoveGroupDraft = null;
  });
  $effect(() => {
    const draft = entryMoveGroupDraft;
    if (
      draft &&
      (!entryTagOwnerCurrent(draft) || (!draft.status.busy && !entryMoveGroupTargetCurrent(draft)))
    ) {
      entryMoveGroupDraft = null;
    }
  });
  type IconPickerDraft = EntryTagTarget & {
    icon: EntryIconSelection;
    customIcons: Record<string, string> | null;
    previewLoading: boolean;
    previewUnavailable: number;
    previewError: string;
  };
  type GroupIconDraft = IconPickerDraft & { uuid: string; useDefault: boolean };
  interface GroupPropertiesDraft extends EntryTagTarget {
    uuid: string;
    readOnly: boolean;
    initialTab: "general" | "autoType";
    offer: GroupPropertiesOffer | null;
    loading: boolean;
    busy: boolean;
    error: string;
    request: number;
    customIcons: Record<string, string> | null;
    previewLoading: boolean;
    previewUnavailable: number;
    previewError: string;
    previewRequest: number;
    sequences: string[] | null;
    sequencesLoading: boolean;
    sequencesError: string;
    sequencesRequest: number;
  }
  let groupPropertiesDraft = $state<GroupPropertiesDraft | null>(null);
  $effect(() => {
    const draft = groupPropertiesDraft;
    if (
      draft &&
      (!groupPropertiesOwnerCurrent(draft) ||
        !currentVault ||
        (!draft.busy && currentVault.revision !== draft.revision) ||
        $fileReloadApplying ||
        isFileReloadBlocked() ||
        isVaultClosePending())
    ) {
      groupPropertiesDraft = null;
    }
  });
  let groupIconDraft = $state<GroupIconDraft | null>(null);
  $effect(() => {
    const draft = groupIconDraft;
    if (
      draft &&
      (!entryTagOwnerCurrent(draft) ||
        !currentVault ||
        currentVault.readOnly ||
        !treeIndex?.groupByUuid.has(draft.uuid) ||
        (!groupIconSaving && currentVault.revision !== draft.revision) ||
        $fileReloadApplying ||
        isFileReloadBlocked() ||
        isVaultClosePending())
    ) {
      groupIconDraft = null;
      groupIconDialogUuid = null;
      groupIconSaving = false;
    }
  });
  let entryTagDraft = $state.raw<EntryTagTarget | null>(null);
  let pendingEntryTagTarget = $state.raw<EntryTagTarget | null>(null);
  let pendingEntryQuickEditTarget = $state.raw<EntryTagTarget | null>(null);
  let entryColorDraft = $state.raw<(EntryTagTarget & { color: string }) | null>(null);
  let entryIconDraft = $state<IconPickerDraft | null>(null);
  interface CustomIconDraft extends EntryTagTarget {
    returnTo: "entry" | "group" | "standalone";
    groupUuid?: string;
    returnDefault?: boolean;
    catalog: CustomIconCatalog | null;
    customIcons: Record<string, string> | null;
    previewUnavailable: number;
    returnIcon: EntryIconSelection;
    loading: boolean;
    busy: boolean;
    error: string;
    request: number;
    selectUuid: string | null;
  }
  let customIconDraft = $state<CustomIconDraft | null>(null);
  $effect(() => {
    const draft = customIconDraft;
    if (!draft) return;
    const snapshot = currentVault;
    void currentVaultEpoch;
    if (
      !snapshot ||
      !entryTagOwnerCurrent(draft) ||
      $fileReloadApplying ||
      isFileReloadBlocked() ||
      isVaultClosePending()
    ) {
      customIconDraft = null;
    } else if (!draft.busy && snapshot.revision !== draft.revision) {
      draft.request++;
      draft.loading = false;
      draft.catalog = null;
      draft.revision = snapshot.revision;
      draft.error = t(settings.general.language, "customIcons.changed");
    }
  });
  $effect(() => {
    const draft = entryTagDraft;
    if (draft && !entryTagTargetCurrent(draft)) entryTagDraft = null;
  });
  $effect(() => {
    const draft = entryColorDraft;
    if (draft && !entryTagTargetCurrent(draft)) entryColorDraft = null;
  });
  $effect(() => {
    const draft = entryIconDraft;
    if (draft && !entryTagTargetCurrent(draft)) entryIconDraft = null;
  });
  let autotypePick = $state<AutoTypePickRequest | null>(null);
  let busy = $state(false);
  interface GroupExportSource {
    uuid: string;
    root: VaultGroup;
  }
  interface XmlExportDraft {
    view: SessionViewToken;
    epoch: symbol | undefined;
    groupUuid: string | null;
    selectedUuids: string[];
    fileName: string;
    busy: boolean;
    sourceCurrent?: () => boolean;
  }
  let xmlExportDraft = $state<XmlExportDraft | null>(null);
  let kdbxExportDraft = $state<XmlExportDraft | null>(null);
  interface RemoteUploadDraft {
    view: SessionViewToken;
    sessionEpoch: symbol | undefined;
    profile: RemoteProfilePath | null;
    suggestedKey: string;
    busy: boolean;
    error: string | null;
    conflictKey: string | null;
  }
  let remoteUploadDraft = $state<RemoteUploadDraft | null>(null);
  $effect(() => {
    void currentVault;
    void currentVaultEpoch;
    void $vaultClosePending;
    const draft = xmlExportDraft;
    if (draft && !xmlExportCurrent(draft)) xmlExportDraft = null;
    const encryptedDraft = kdbxExportDraft;
    if (encryptedDraft && !kdbxExportCurrent(encryptedDraft)) kdbxExportDraft = null;
    const uploadDraft = remoteUploadDraft;
    if (uploadDraft && !remoteUploadCurrent(uploadDraft)) remoteUploadDraft = null;
  });
  let bitwardenPrompt = $state<{
    view: SessionViewToken;
    epoch: unknown;
    resolve: (settings: BitwardenUriSettings | null) => void;
  } | null>(null);

  function finishBitwardenPrompt(
    settings: BitwardenUriSettings | null,
    prompt = bitwardenPrompt,
  ): void {
    if (prompt !== bitwardenPrompt) return;
    bitwardenPrompt = null;
    prompt?.resolve(settings);
  }

  $effect(() => {
    const prompt = bitwardenPrompt;
    void currentVaultEpoch;
    if (
      prompt &&
      (!sessionView.isCurrent(prompt.view) ||
        vault.getSessionEpoch(prompt.view.sessionId) !== prompt.epoch)
    ) {
      finishBitwardenPrompt(null);
    }
  });
  let lastPassCsvPrompt = $state<{
    view: SessionViewToken;
    epoch: unknown;
    whenCurrent: () => boolean;
    resolve: (decode: boolean | null) => void;
  } | null>(null);

  function lastPassCsvPromptCurrent(prompt: NonNullable<typeof lastPassCsvPrompt>): boolean {
    return (
      sessionView.isCurrent(prompt.view) &&
      vault.getSessionEpoch(prompt.view.sessionId) === prompt.epoch &&
      prompt.whenCurrent()
    );
  }

  function finishLastPassCsvPrompt(decode: boolean | null, prompt = lastPassCsvPrompt): void {
    if (!prompt || prompt !== lastPassCsvPrompt) return;
    const chosen = typeof decode === "boolean" && lastPassCsvPromptCurrent(prompt) ? decode : null;
    lastPassCsvPrompt = null;
    prompt.resolve(chosen);
  }

  $effect(() => {
    const prompt = lastPassCsvPrompt;
    void currentVaultEpoch;
    if (prompt && !lastPassCsvPromptCurrent(prompt)) finishLastPassCsvPrompt(null, prompt);
  });
  let reportOpen = $state(false);
  let remoteConflict = $state<string | null>(null);
  let similarOpen = $state(false);
  let expiredOpen = $state(false);
  let largeOpen = $state(false);
  let timelineOpen = $state(false);
  let hibpOpen = $state(false);
  let emergencyExportOpen = $state(false);
  let emergencyIncludePasswords = $state(false);
  let dbMetaOpen = $state(false);
  let dbSettingsOpen = $state(false);
  let securityReport = $state<SecurityReport | null>(null);
  let faviconDialog = $state<{
    phase: "working" | "done";
    progress: FaviconProgress;
    result: string;
    error: boolean;
  } | null>(null);

  /** Component hooks handed to the shared import/export orchestration in
   *  `$lib/services/io`; keeps every stale-view branch behavior-identical. */
  const ioHost: IoHost = {
    sessionView,
    operations: busyOperations,
    setBusy: (value) => {
      busy = value;
    },
    notify: flash,
    currentState: () => currentVault,
    importGroupPaths: isTauriRuntime()
      ? (ownerId, inputs, revision, whenCurrent) =>
          vault.callInSession(ownerId, () =>
            vault.addEntriesWithGroupPaths(inputs, revision, whenCurrent),
          )
      : undefined,
    setImportStatus: (owner, phase) => {
      if (phase === null) {
        if (importStatus?.owner.id === owner.id) importStatus = null;
        return;
      }
      if (
        !sessionView.isCurrent(owner.view) ||
        !busyOperations.isCurrent(owner.operation) ||
        vault.getSessionEpoch(owner.view.sessionId) !== owner.epoch
      )
        return;
      importStatus = { owner, phase };
    },
    requestLastPassCsvSettings: (view, whenCurrent) => {
      finishLastPassCsvPrompt(null);
      if (
        !currentVault ||
        currentVault.readOnly ||
        !sessionView.isCurrent(view) ||
        !whenCurrent() ||
        $fileReloadApplying ||
        isVaultClosePending() ||
        isAnyModalOpen()
      )
        return Promise.resolve(null);
      // Keep raw snapshot identity in a closure so $state cannot proxy it.
      const source = currentVault;
      const current = () =>
        whenCurrent() &&
        currentVault === source &&
        !source.readOnly &&
        !$fileReloadApplying &&
        !isVaultClosePending();
      return new Promise((resolve) => {
        lastPassCsvPrompt = {
          view,
          epoch: vault.getSessionEpoch(view.sessionId),
          whenCurrent: current,
          resolve,
        };
      });
    },
    requestBitwardenSettings: (view) => {
      finishBitwardenPrompt(null);
      if (!sessionView.isCurrent(view)) return Promise.resolve(null);
      return new Promise((resolve) => {
        bitwardenPrompt = { view, epoch: vault.getSessionEpoch(view.sessionId), resolve };
      });
    },
  };

  let importStatus = $state<{ owner: ImportStatusOwner; phase: ImportStatusPhase } | null>(null);
  $effect(() => {
    // A native reload can replace a session lifetime without switching its tab.
    void currentVault;
    const status = importStatus;
    if (
      status &&
      (currentVaultSessionId !== status.owner.view.sessionId ||
        !sessionView.isCurrent(status.owner.view) ||
        !busyOperations.isCurrent(status.owner.operation) ||
        vault.getSessionEpoch(status.owner.view.sessionId) !== status.owner.epoch)
    )
      importStatus = null;
  });

  /** Component hooks for the extracted favicon download flow. */
  const faviconHost: FaviconFlowHost = {
    sessionView,
    operations: busyOperations,
    isBusy: () => busy,
    setBusy: (value) => {
      busy = value;
    },
    notify: flash,
    setDialog: (state) => {
      faviconDialog = state;
    },
  };

  /** Component hooks for the extracted group/recycle-bin flows; `ask` feeds
   *  the page-owned confirmation dialog. */
  const groupFlowHost: GroupFlowHost = {
    sessionView,
    createOperations: groupCreateOperations,
    iconOperations: groupIconOperations,
    notify: flash,
    ask: (message, onconfirm) => {
      confirmState = { message, onconfirm };
    },
  };
  /** Seen (sessionId, path) pairs that already flashed the expired-entries
   *  toast. Session ids are never recycled, so the keys accumulate for the
   *  whole window lifetime; cap the set and evict the oldest key so long
   *  sessions cannot grow it without bound. The dedupe only suppresses a
   *  transient toast, so a rare re-notify for an evicted key is benign. */
  const expiredNotifiedViews = new Set<string>();
  const MAX_EXPIRED_NOTIFICATIONS = 256;
  function markExpiredNotified(key: string): void {
    if (expiredNotifiedViews.size >= MAX_EXPIRED_NOTIFICATIONS) {
      const oldest = expiredNotifiedViews.values().next().value;
      if (oldest !== undefined) expiredNotifiedViews.delete(oldest);
    }
    expiredNotifiedViews.add(key);
  }

  function countExpiredEntries(group: VaultGroup): number {
    return collectEntries(group).filter((e) => e.expired).length;
  }

  async function notifyExpiredEntries(view: SessionViewToken): Promise<void> {
    if (currentVaultSessionId !== view.sessionId || !currentVault) return;
    const requestedPath = currentVault.path;
    const delayed = await awaitCurrentView(
      sessionView,
      view,
      () => new Promise<void>((resolve) => setTimeout(resolve, 300)),
    );
    if (
      !delayed.current ||
      currentVaultSessionId !== view.sessionId ||
      currentVault?.path !== requestedPath
    ) {
      return;
    }

    const notificationKey = sessionResourceKey(view.sessionId, requestedPath);
    if (expiredNotifiedViews.has(notificationKey)) return;
    markExpiredNotified(notificationKey);

    // KeePass `ShowExpiredEntries` (default on): the reminder is skippable.
    if (!settings.security.showExpiredOnOpen) return;

    const expired = countExpiredEntries(currentVault.root);
    // KeePass `ExpirySoonDays` (default 7): entries expiring within the
    // window count as "soon" and share the same reminder line. 0 disables.
    const soonDays = settings.security.expirySoonDays;
    let soon = 0;
    if (soonDays > 0) {
      const horizon = Date.now() + soonDays * 86_400_000;
      soon = collectEntries(currentVault.root).filter((e) => {
        if (e.expired || !e.expires) return false;
        const ts = new Date(e.expires).getTime();
        return !Number.isNaN(ts) && ts <= horizon;
      }).length;
    }
    if (expired > 0 && soon > 0) {
      flash(t(settings.general.language, "page.expiredFlashBoth", { expired, soon }));
    } else if (expired > 0) {
      flash(t(settings.general.language, "page.expiredFlash", { n: expired }));
    } else if (soon > 0) {
      flash(t(settings.general.language, "page.expiredSoonFlash", { n: soon }));
    }
  }

  function entryIconName(entry: VaultEntry): IconName {
    return keepassIconName(entry.icon);
  }

  /** Data URL of the entry's database-stored custom icon (favicon), if any. */
  function customIconUrl(entry: VaultEntry): string | undefined {
    return ownCustomIconUrl(currentVault?.customIcons, entry.customIcon);
  }

  function groupIconName(index: number): IconName {
    return keepassGroupIconName(index);
  }

  onMount(() => {
    // The TCATO overlay window loads this SPA with a `#/tcato` hash; it must
    // not run any of the main-window side effects (vault subscription, idle
    // auto-lock, window-size tracking) or it could lock the real session or
    // resize the fixed-size overlay.
    if (isTcatoOverlay) return;
    const unsubscribe = vault.subscribe((value) => {
      const opened = Boolean(value) && !currentVault;
      const closed = !value;
      const previousOwner = currentVaultSessionId;
      const previousPath = currentVault?.path ?? null;
      currentVault = value;
      currentVaultSessionId = value
        ? (vault.getActiveSessionId() ?? (!isTauriRuntime() ? "browser" : null))
        : null;
      if (
        currentVaultSessionId &&
        (currentVaultSessionId !== previousOwner || value?.path !== previousPath)
      ) {
        const view = sessionView.capture();
        if (view?.sessionId === currentVaultSessionId) void notifyExpiredEntries(view);
      }
      if (!value) {
        entryFilterOwner = {};
        advancedSearchDraft = null;
        xmlExportDraft = null;
        kdbxExportDraft = null;
        remoteUploadDraft = null;
        selection.selectedEntry = null;
        selection.selectedUuids = new Set();
        selection.selectionAnchor = null;
        search = "";
        advancedQuery = null;
        tagView = null;
        expiryView = null;
        entryReportView = null;
        selectedGroup = null;
        browseGroup = null;
        editor.reset();
      } else {
        selection.selectedEntry = findEntryByUuid(value, selection.selectedEntry?.uuid ?? null);
      }
      // Re-arm the idle timer only on open/close transitions; every refresh
      // (save, favicon run, RPC write) otherwise silently resets the deadline
      // and auto-lock stops measuring real user inactivity.
      if (opened || closed) armIdleLock();
    });
    initializePasswordHiding();
    const unsubRemembered = vault.remembered((value) => {
      rememberedPath = value;
    });
    const unsubActive = vault.activeId.subscribe((value) => {
      if (value === activeSessionId) return;
      activeSessionId = value;
      sessionView.activate(value);
      xmlExportDraft = null;
      kdbxExportDraft = null;
      remoteUploadDraft = null;
      finishBitwardenPrompt(null);
      finishLastPassCsvPrompt(null);
      const view = sessionView.capture();
      if (view) void notifyExpiredEntries(view);
      // A long operation that started in the previous tab intentionally skips
      // its `finally` write after switching. Reset shared activity flags here
      // so the newly visible tab cannot inherit a disabled toolbar/dialog.
      busyOperations.invalidate();
      importStatus = null;
      groupCreateOperations.invalidate();
      groupIconOperations.invalidate();
      tcatoOperations.invalidate();
      busy = false;
      groupCreating = false;
      groupIconSaving = false;
      entryFilterOwner = {};
      search = "";
      advancedQuery = null;
      tagView = null;
      expiryView = null;
      entryReportView = null;
      selectedGroup = null;
      browseGroup = null;
      revealGroupUuid = null;
      selection.selectedEntry = null;
      selection.selectedUuids = new Set();
      selection.selectionAnchor = null;
      securityReport = null;
      // The delete wording follows the newly visible database's meta.
      void vault
        .getDatabaseSettings()
        .then((s) => (recycleBinEnabled = s ? s.recycleBinEnabled : true))
        .catch(() => (recycleBinEnabled = true));
      // Session-scoped overlays/forms must never survive a tab switch: their
      // captured uuids may also exist in an identical copy of another vault.
      editor.reset();
      groupModalOpen = false;
      groupIconDialogUuid = null;
      groupAutoTypeUuid = null;
      groupIconDraft = null;
      groupMetaUuid = null;
      groupPropertiesDraft = null;
      reportOpen = false;
      similarOpen = false;
      expiredOpen = false;
      largeOpen = false;
      databaseChangesDraft = null;
      timelineOpen = false;
      hibpOpen = false;
      emergencyExportOpen = false;
      dbMetaOpen = false;
      dbSettingsOpen = false;
      confirmState = null;
      duplicationDraft = null;
      groupDuplicationDraft = null;
      groupDuplicationRequest += 1;
      entryTagDraft = null;
      pendingEntryTagTarget = null;
      pendingEntryQuickEditTarget = null;
      pendingEntryPreviousParentTarget = null;
      entryMoveGroupDraft = null;
      entryColorDraft = null;
      entryIconDraft = null;
      customIconDraft = null;
      autotypePick = null;
      faviconDialog = null;
      remoteConflict = null;
      entryMenu = null;
      blankMenu = null;
      toolbarMenu = null;
      columnMenu = null;
      closeContextMenu();
      advancedSearchDraft = null;
      layout.mobileNavOpen = false;
      emergencyIncludePasswords = false;
      if (isTauriRuntime()) void invoke("close_tcato_overlay").catch(() => {});
    });
    // Browser-extension writes land straight in the backend session; refresh
    // so the entry list and dirty tab state update without a reopen.
    // Keep the promises: if cleanup runs before listen() resolves, the
    // then-callback still unregisters, closing the unmount race.
    let unlistenVaultChanged: Promise<UnlistenFn> | undefined;
    let unlistenAutotypePick: Promise<UnlistenFn> | undefined;
    let unlistenSelectedAutotype: Promise<UnlistenFn> | undefined;
    let unlistenWindowSearch: Promise<UnlistenFn> | undefined;
    if (isTauriRuntime()) {
      unlistenVaultChanged = listen("browser-vault-changed", () => void vault.refresh());
      if (!isMobile())
        unlistenWindowSearch = listen<WindowSearchFocusRequest>(
          "window-search-focus",
          (event) => void handleWindowSearchFocus(event.payload),
        );
      unlistenAutotypePick = listen<AutoTypePickRequest>("autotype-pick-request", (event) => {
        handleAutotypePickRequest(event.payload);
      });
      unlistenSelectedAutotype = listen<SelectedAutoTypeRequest>(
        "autotype-selected-request",
        (event) => {
          handleSelectedAutotypeRequest(event.payload);
        },
      );
    }
    void vault.refresh();
    return () => {
      unsubscribe();
      unsubRemembered();
      unsubActive();
      void unlistenVaultChanged?.then((stop) => stop());
      void unlistenAutotypePick?.then((stop) => stop());
      void unlistenSelectedAutotype?.then((stop) => stop());
      void unlistenWindowSearch?.then((stop) => stop());
      searchFocusGeneration++;
      pendingOpenMinimize = null;
      reviewedOpenWindows.clear();
      if (windowResizeTimer) clearTimeout(windowResizeTimer);
      sessionView.activate(null);
      xmlExportDraft = null;
      kdbxExportDraft = null;
      remoteUploadDraft = null;
      finishBitwardenPrompt(null);
      finishLastPassCsvPrompt(null);
    };
  });

  function flash(message: string, kind: TipKind = "success"): void {
    showTip(message, kind);
  }

  /** Reactive mirror of the settings store. `$derived(get(appSettings))` would
   * evaluate once and freeze (get() is untracked in Svelte 5); subscribing to
   * a $state mirror keeps every derived below fresh. */
  let settings = $state(get(appSettings));
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      settings = value;
    });
    return unsubscribe;
  });

  const groupDensity = $derived(settings.general.density);
  const iconOnlyButtons = $derived(settings.general.iconOnlyButtons);
  const toolbarItems = $derived(settings.general.toolbarItems);
  const toolbarOrder = $derived(settings.general.toolbarOrder);
  const toolbarSeparators = $derived(settings.general.toolbarSeparators);
  const toolbarFullOrder = $derived(
    ((settings.general as unknown as Record<string, unknown>).toolbarFullOrder as string[]) ?? [],
  );
  const toolbarSides = $derived(
    ((settings.general as unknown as Record<string, unknown>).toolbarSides as Record<
      string,
      "left" | "right"
    >) ?? {},
  );
  const toolbarFullSeparators = $derived(
    ((settings.general as unknown as Record<string, unknown>).toolbarFullSeparators as string[]) ??
      [],
  );
  const showDescriptions = $derived(settings.general.showDescriptions);
  const showLockScreen = $derived(
    !currentVault && rememberedPath !== null && settings.general.rememberLastDatabase,
  );

  const WELCOME_WINDOW_SIZE = { width: 550, height: 730 };
  let lastAppliedSize = $state("");
  let windowResizeTimer: ReturnType<typeof setTimeout> | undefined;
  /** Mirror of the window-size settings; `get(appSettings)` is untracked in
   *  an effect, so a plain read would freeze at the initial value. */
  let winSize = $state({
    width: get(appSettings).general.windowWidth,
    height: get(appSettings).general.windowHeight,
  });
  $effect(() => {
    const unsubscribe = appSettings.subscribe((s) => {
      winSize = { width: s.general.windowWidth, height: s.general.windowHeight };
    });
    return unsubscribe;
  });

  $effect(() => {
    const view = currentVault === null ? (showLockScreen ? "lock" : "welcome") : "main";
    if (!isTauriRuntime() || isTcatoOverlay || view === "lock") return;
    const width = view === "welcome" ? WELCOME_WINDOW_SIZE.width : winSize.width;
    const height = view === "welcome" ? WELCOME_WINDOW_SIZE.height : winSize.height;
    const key = `${width}x${height}`;
    if (lastAppliedSize === key) return;
    lastAppliedSize = key;
    void getCurrentWindow().setSize(new LogicalSize(width, height));
  });

  // KeePass "Show full path in title": reflect the vault path in the window
  // and document title; falls back to the plain app name when off/no vault.
  $effect(() => {
    const name = currentVault?.databaseName ?? "";
    const path = currentVault?.path ?? "";
    const showPath = settings.general.showFullPathInTitle;
    const title = !name
      ? "SecPivot"
      : showPath && path
        ? `SecPivot — ${path}`
        : `SecPivot — ${name}`;
    document.title = title;
    if (isTauriRuntime() && !isTcatoOverlay) {
      void getCurrentWindow()
        .setTitle(title)
        .catch(() => {});
    }
  });

  const treeIndex = $derived(currentVault ? buildVaultTreeIndex(currentVault.root) : null);
  const allGroups = $derived(treeIndex?.groups ?? []);
  const allEntries = $derived(treeIndex?.entries ?? []);
  const tagViewIndex = $derived(currentVault ? buildTagViewIndex(currentVault.root) : null);
  const tagViewCurrent = $derived(
    Boolean(
      tagView &&
      currentVault &&
      currentVaultSessionId === tagView.view.sessionId &&
      sessionView.isCurrent(tagView.view) &&
      currentVaultEpoch === tagView.epoch,
    ),
  );
  $effect(() => {
    if (tagView && !tagViewCurrent) {
      entryFilterOwner = {};
      tagView = null;
      expiryView = null;
      entryReportView = null;
    }
  });

  const expiryViewCurrent = $derived(
    !!expiryView && expirySourceCurrent(expiryView) && !search.trim() && !advancedQuery && !tagView,
  );
  $effect(() => {
    const owner = expiryView;
    if (owner && !expiryViewCurrent) {
      entryFilterOwner = {};
      expiryView = null;
    }
    return () => {
      if (owner) void vault.cancelAdvancedSearch(owner.requestId).catch(() => undefined);
    };
  });

  const entryReportViewCurrent = $derived(
    !!entryReportView &&
      expirySourceCurrent(entryReportView) &&
      !search.trim() &&
      !advancedQuery &&
      !tagView &&
      !expiryView,
  );
  $effect(() => {
    const owner = entryReportView;
    if (owner && !entryReportViewCurrent) {
      entryFilterOwner = {};
      entryReportView = null;
    }
    return () => {
      if (owner?.requestId) void vault.cancelAdvancedSearch(owner.requestId).catch(() => undefined);
    };
  });

  const reportEntries = $derived.by(() => {
    if (!treeIndex) return [];
    return allEntries.map((entry) => ({
      entry,
      path: treeIndex.pathByGroupUuid.get(entry.groupUuid) ?? "",
    }));
  });

  function pathOf(groupUuid: string): string {
    return treeIndex?.pathByGroupUuid.get(groupUuid) ?? "";
  }

  /** Whether the given group uuid is the recycle bin or nested inside it. */
  function groupInBin(groupUuid: string): boolean {
    return treeIndex?.recycleBinUuids.has(groupUuid) ?? false;
  }

  function selectedGroupInBin(uuid: string): boolean {
    return groupInBin(uuid);
  }

  function entryInBin(entryUuid: string): boolean {
    const entry = treeIndex?.entryByUuid.get(entryUuid);
    if (!entry) return false;
    return groupInBin(entry.groupUuid);
  }

  const selectedSubtree = $derived.by((): VaultGroup[] => {
    if (!currentVault) return [];
    if (tagView !== null || expiryView !== null || entryReportView !== null) return allGroups;
    if (browseGroup === null) return allGroups.filter((g) => !groupInBin(g.uuid));
    const group = treeIndex?.groupByUuid.get(browseGroup);
    if (!group) return allGroups;
    return collectGroups(group);
  });

  $effect(() => {
    if (!currentVault || !treeIndex) return;
    if (selectedGroup !== null && !treeIndex.groupByUuid.has(selectedGroup)) {
      entryFilterOwner = {};
      selectedGroup = null;
    }
    if (browseGroup !== null && !treeIndex.groupByUuid.has(browseGroup)) {
      entryFilterOwner = {};
      browseGroup = null;
    }
  });

  /** Search/filter pipeline lives in the extracted composable; see
   *  `useEntryFilter.svelte.ts`. */
  let quickFindState = $state.raw<QuickFindState>({ entryIds: null, pending: false, error: false });
  const emptyQuickFindIds = new Set<string>();
  const quickFind = new QuickFindController({
    query: async (context, requestId, whenCurrent) => {
      await appSettings.flush(true);
      if (!whenCurrent()) throw new Error("QUICK_FIND_STALE");
      return vault.callInSession(context.sessionId, () =>
        vault.quickFind(context.query, context.revision, requestId),
      );
    },
    cancel: (requestId) => vault.cancelQuickFind(requestId),
    publish: (state) => {
      quickFindState = state;
    },
  });
  $effect(() => {
    const snapshot = currentVault;
    const sessionId = currentVaultSessionId;
    const epoch = currentVaultEpoch;
    const query = search.trim();
    const advanced = advancedQuery;
    const options = {
      searchInPasswords: settings.general.quickFindSearchInPasswords,
      derefData: settings.general.quickFindDerefData,
      excludeExpired: settings.general.quickFindExcludeExpired,
    };
    const view = sessionView.capture();
    if (
      !isTauriRuntime() ||
      isTcatoOverlay ||
      !snapshot ||
      !sessionId ||
      !epoch ||
      !query ||
      advanced ||
      !view ||
      view.sessionId !== sessionId
    ) {
      quickFind.update(null);
      return;
    }
    quickFind.update({
      sessionId,
      epoch,
      revision: snapshot.revision,
      query,
      options,
      whenCurrent: () =>
        sessionView.isCurrent(view) &&
        vault.getSessionEpoch(sessionId) === epoch &&
        currentVaultSessionId === sessionId &&
        currentVault?.revision === snapshot.revision &&
        search.trim() === query &&
        !advancedQuery,
    });
  });
  onDestroy(() => quickFind.dispose());
  let nativeAdvancedState = $state.raw<QuickFindState>({
    entryIds: null,
    pending: false,
    error: false,
  });
  const nativeAdvancedSearch = new NativeAdvancedSearchController({
    query: async (context, requestId, whenCurrent) => {
      if (!whenCurrent()) throw new Error("ADVANCED_SEARCH_STALE");
      return vault.callInSession(context.sessionId, () =>
        vault.advancedSearch(context.query, context.revision, requestId),
      );
    },
    cancel: (requestId) => vault.cancelAdvancedSearch(requestId),
    publish: (state) => {
      nativeAdvancedState = state;
    },
  });
  const nativeAdvancedContext = $derived.by((): NativeAdvancedSearchContext | null => {
    const source = currentVault;
    const sessionId = currentVaultSessionId;
    const epoch = currentVaultEpoch;
    const query = advancedQuery;
    const view = sessionView.capture();
    if (
      !isTauriRuntime() ||
      isTcatoOverlay ||
      !source ||
      !sessionId ||
      !epoch ||
      !query ||
      !requiresNativeAdvancedSearch(query) ||
      !view ||
      view.sessionId !== sessionId ||
      busy ||
      $fileReloadApplying ||
      $vaultClosePending
    )
      return null;
    return {
      sessionId,
      epoch,
      revision: source.revision,
      query,
      whenCurrent: () =>
        sessionView.isCurrent(view) &&
        currentVault === source &&
        currentVaultSessionId === sessionId &&
        vault.getSessionEpoch(sessionId) === epoch &&
        advancedQuery === query &&
        !busy &&
        !get(fileReloadApplying) &&
        !isVaultClosePending(),
    };
  });
  $effect(() => {
    nativeAdvancedSearch.update(nativeAdvancedContext);
  });
  onDestroy(() => nativeAdvancedSearch.dispose());
  const listValuesContext = $derived.by((): EntryListProjectionContext | null => {
    const source = currentVault;
    const sessionId = currentVaultSessionId;
    const epoch = currentVaultEpoch;
    const view = sessionView.capture();
    if (
      !isTauriRuntime() ||
      isTcatoOverlay ||
      !source ||
      !sessionId ||
      !epoch ||
      !view ||
      view.sessionId !== sessionId ||
      busy ||
      $fileReloadApplying ||
      $vaultClosePending
    )
      return null;
    return {
      source,
      sessionId,
      epoch,
      revision: source.revision,
      whenCurrent: () =>
        sessionView.isCurrent(view) &&
        currentVault === source &&
        currentVaultSessionId === sessionId &&
        vault.getSessionEpoch(sessionId) === epoch &&
        !busy &&
        !get(fileReloadApplying) &&
        !isVaultClosePending(),
    };
  });
  $effect(() => {
    if (quickFindState.error)
      flash(t(settings.general.language, "search.quickFindFailed"), "error");
  });
  $effect(() => {
    if (nativeAdvancedState.error)
      flash(t(settings.general.language, "search.nativeAdvancedFailed"), "error");
  });
  const entryFilter = useEntryFilter({
    currentVault: () => currentVault,
    selectedSubtree: () => selectedSubtree,
    selectedGroup: () => browseGroup,
    showEntriesOfSubGroups: () => settings.general.showEntriesOfSubGroups,
    search: () => search,
    advancedQuery: () => advancedQuery,
    expiryEntryIds: () =>
      entryReportView !== null
        ? entryReportViewCurrent
          ? entryReportView.report.entryIds
          : emptyQuickFindIds
        : expiryView === null
          ? null
          : expiryViewCurrent
            ? expiryView.status.ids
            : emptyQuickFindIds,
    tagEntryIds: () =>
      tagView === null
        ? null
        : tagViewCurrent
          ? (tagViewIndex?.entryIds.get(tagView.name) ?? emptyQuickFindIds)
          : emptyQuickFindIds,
    advancedEntryIds: () => {
      const context = nativeAdvancedContext;
      return context && nativeAdvancedSearch.matches(context)
        ? (nativeAdvancedState.entryIds ?? emptyQuickFindIds)
        : emptyQuickFindIds;
    },
    quickFindExcludeExpired: () => settings.general.quickFindExcludeExpired,
    quickFindEntryIds: () => {
      if (!isTauriRuntime() || isTcatoOverlay) return null;
      const ids = quickFindState.entryIds;
      const sessionId = currentVaultSessionId;
      const epoch = currentVaultEpoch;
      const snapshot = currentVault;
      if (!sessionId || !epoch || !snapshot) return emptyQuickFindIds;
      return quickFind.matches({
        sessionId,
        epoch,
        revision: snapshot.revision,
        query: search.trim(),
        options: {
          searchInPasswords: settings.general.quickFindSearchInPasswords,
          derefData: settings.general.quickFindDerefData,
          excludeExpired: settings.general.quickFindExcludeExpired,
        },
      })
        ? (ids ?? emptyQuickFindIds)
        : emptyQuickFindIds;
    },
  });
  const filteredEntries = $derived(entryFilter.filteredEntries);
  const entryListGrouped = $derived(
    !entryReportView &&
      shouldGroupEntries(
        settings.general.listGrouping,
        browseGroup === null || Boolean(search.trim() || advancedQuery),
        settings.general.showEntriesOfSubGroups,
      ),
  );

  type SortCol = string;
  let sortCol = $state<SortCol>("title");
  let sortDir = $state<"asc" | "desc">("asc");
  let databaseOrder = $state(false);
  useEntrySortPersistence({
    read: () => ({ column: sortCol, direction: sortDir, databaseOrder }),
    apply: (sorting) => {
      sortCol = sorting.column;
      sortDir = sorting.direction;
      databaseOrder = sorting.databaseOrder;
    },
  });
  let entryDatabaseOrderDisposed = false;
  onDestroy(() => {
    entryDatabaseOrderDisposed = true;
  });
  type EntryDatabaseOrderTarget = {
    view: SessionViewToken;
    epoch: symbol | undefined;
    root: VaultGroup;
    enabled: boolean;
    sourceCurrent: () => boolean;
  };
  /** Column visibility/width/order, grid template, sort keys and cell text
   *  live in the extracted service; see `columns.svelte.ts`. */
  const columns = useEntryColumns(() => allEntries);
  const reportColumn = $derived(
    entryReportViewCurrent && entryReportView
      ? entryReportView.report.kind === "lastModified"
        ? "modified"
        : entryReportView.report.kind === "historyCount"
          ? "historyCount"
          : entryReportView.report.kind === "large"
            ? "size"
            : entryReportView.report.kind === "quality"
              ? "quality-estimate"
              : entryReportView.report.kind === "similarPairs" ||
                  entryReportView.report.kind === "similarClusters"
                ? "similarity-score"
                : null
      : null,
  );
  const tableColumns = $derived.by((): EntryTableColumn[] => {
    const visible = columns.visibleCols;
    if (!reportColumn) return visible;
    const metric = visible.find((column) => column.id === reportColumn) ?? {
      id: reportColumn,
      label:
        reportColumn === "quality-estimate"
          ? t(settings.general.language, "passwordQualityFind.column")
          : reportColumn === "similarity-score"
            ? t(settings.general.language, "similarPasswordFind.column")
            : columnLabel(settings.general.language, reportColumn, reportColumn),
      ...(reportColumn === "quality-estimate"
        ? { hint: t(settings.general.language, "passwordQualityFind.estimateHint") }
        : {}),
      width: entryReportView!.columnState.width,
      sortable:
        reportColumn !== "quality-estimate" &&
        reportColumn !== "similarity-score" &&
        reportColumn !== "historyCount",
    };
    const title = visible.find((column) => column.id === "title");
    // Report criteria lead the temporary view; saved layout keeps its own order.
    return [
      metric,
      ...(title ? [title] : []),
      ...visible.filter((column) => column.id !== reportColumn && column.id !== "title"),
    ];
  });
  const tableGridCols = $derived(
    tableColumns === columns.visibleCols
      ? columns.entryGridCols
      : [
          "34px",
          ...tableColumns.map(
            (column) =>
              (column.id === "title" && column.width <= 0 ? COL_TITLE_DEFAULT : column.width) +
              "px",
          ),
          "70px",
        ].join(" "),
  );
  const resizeTableColumn = $derived.by(() => {
    const owner = entryReportView;
    const temporaryColumn =
      reportColumn && !columns.visibleCols.some((column) => column.id === reportColumn)
        ? reportColumn
        : null;
    return (colId: string, width: number): false | void => {
      if (colId !== temporaryColumn) {
        columns.resizeEntryColumn(colId, width);
        return;
      }
      if (
        owner &&
        entryReportView === owner &&
        expirySourceCurrent(owner) &&
        Number.isFinite(width)
      )
        owner.columnState.width = Math.min(400, Math.max(30, width));
      // Temporary report width never enters saved column preferences.
      return false;
    };
  });
  function reportColumnText(entry: VaultEntry, colId: string): string {
    // Similarity belongs to the report occurrence, never to the entry itself.
    if (colId === "similarity-score") return "";
    if (colId === "quality-estimate") {
      const report = entryReportViewCurrent ? entryReportView?.report : null;
      const quality = report?.kind === "quality" ? report.qualities.get(entry.uuid) : undefined;
      return quality === undefined ? "" : `${quality} bit`;
    }
    if (reportColumn === "modified" && colId === "modified")
      return formatLocalDateTime(entry.modified, settings.general.language);
    return columns.columnText(entry, colId);
  }
  const sortedEntries = $derived.by(() => {
    if (entryReportView) {
      if (!entryReportViewCurrent) return [];
      const rows = new Map(filteredEntries.map((row) => [row.entry.uuid, row]));
      const ordered: typeof filteredEntries = [];
      for (const uuid of entryReportView.report.entryIds) {
        const row = rows.get(uuid);
        if (!row) return [];
        ordered.push(row);
      }
      return ordered;
    }
    // The filter retains group traversal and each group's stored entry order.
    if (databaseOrder) return filteredEntries;
    const dir = sortDir === "asc" ? 1 : -1;
    const col = sortCol;
    if (filteredEntries.length === 0) return [];
    // When group separators are disabled, fall back to global flat sorting.
    const grouped = entryListGrouped;
    if (!grouped) {
      const keyed = filteredEntries.map((row) => ({
        row,
        favorite: Number(row.entry.favorite),
        key: columns.sortKeyFor(row.entry, col),
      }));
      keyed.sort((a, b) => {
        const fav = b.favorite - a.favorite;
        if (fav !== 0) return fav;
        return ENTRY_SORT_COLLATOR.compare(a.key, b.key) * dir;
      });
      return keyed.map(({ row }) => row);
    }
    // KeePass-style per-group sorting: entries are grouped by their direct group and sorted only within that group, preserving group DFS order.
    if (!treeIndex || selectedSubtree.length === 0) {
      const keyed = filteredEntries.map((row) => ({
        row,
        favorite: Number(row.entry.favorite),
        key: columns.sortKeyFor(row.entry, col),
      }));
      keyed.sort((a, b) => {
        const fav = b.favorite - a.favorite;
        if (fav !== 0) return fav;
        return ENTRY_SORT_COLLATOR.compare(a.key, b.key) * dir;
      });
      return keyed.map(({ row }) => row);
    }
    const byGroup = new Map<string, typeof filteredEntries>();
    for (const r of filteredEntries) {
      const g = r.entry.groupUuid;
      const arr = byGroup.get(g);
      if (arr) arr.push(r);
      else byGroup.set(g, [r]);
    }
    if (byGroup.size <= 1) {
      const keyed = filteredEntries.map((row) => ({
        row,
        favorite: Number(row.entry.favorite),
        key: columns.sortKeyFor(row.entry, col),
      }));
      keyed.sort((a, b) => {
        const fav = b.favorite - a.favorite;
        if (fav !== 0) return fav;
        return ENTRY_SORT_COLLATOR.compare(a.key, b.key) * dir;
      });
      return keyed.map(({ row }) => row);
    }
    const out: typeof filteredEntries = [];
    const seen = new Set<string>();
    for (const g of selectedSubtree) {
      const entries = byGroup.get(g.uuid);
      if (!entries) continue;
      seen.add(g.uuid);
      const keyed = entries.map((row) => ({
        row,
        favorite: Number(row.entry.favorite),
        key: columns.sortKeyFor(row.entry, col),
      }));
      keyed.sort((a, b) => {
        const fav = b.favorite - a.favorite;
        if (fav !== 0) return fav;
        return ENTRY_SORT_COLLATOR.compare(a.key, b.key) * dir;
      });
      for (const k of keyed) out.push(k.row);
    }
    for (const [g, entries] of byGroup) {
      if (seen.has(g)) continue;
      const keyed = entries.map((row) => ({
        row,
        favorite: Number(row.entry.favorite),
        key: columns.sortKeyFor(row.entry, col),
      }));
      keyed.sort((a, b) => {
        const fav = b.favorite - a.favorite;
        if (fav !== 0) return fav;
        return ENTRY_SORT_COLLATOR.compare(a.key, b.key) * dir;
      });
      for (const k of keyed) out.push(k.row);
    }
    return out;
  });

  const displayRowsBuilt = $derived.by(() => {
    const report = entryReportViewCurrent ? entryReportView?.report : null;
    if (report?.kind === "duplicates")
      return buildDuplicatePasswordDisplayRows(report, sortedEntries, (number, count) =>
        t(settings.general.language, "duplicatePasswordFind.group", { number, count }),
      );
    if (report?.kind === "similarPairs" || report?.kind === "similarClusters") {
      const percent = new Intl.NumberFormat(settings.general.language, {
        minimumFractionDigits: 2,
        maximumFractionDigits: 2,
      });
      const score = (similarity: number): string =>
        percent.format(Math.fround(Math.fround(similarity) * 100));
      return buildSimilarPasswordDisplayRows(
        report,
        sortedEntries,
        (number, similarity) =>
          t(settings.general.language, "similarPasswordFind.pairGroup", {
            number,
            similarity: score(similarity),
          }),
        (number, cluster) =>
          t(settings.general.language, "similarPasswordFind.clusterGroup", {
            number,
            count: cluster.members.length + 1,
            above90: cluster.above90,
            above70: cluster.above70,
            above50: cluster.above50,
          }),
        (similarity) =>
          similarity === null
            ? t(settings.general.language, "similarPasswordFind.center")
            : score(similarity) + "%",
      );
    }
    return buildDisplayRows(sortedEntries, treeIndex, entryListGrouped, true);
  });
  const displayRows = $derived(displayRowsBuilt.rows);
  /** Entry-only total counted inside the single display-rows build pass. */
  const displayEntryCount = $derived(displayRowsBuilt.entryCount);

  /** Selection model (single/shift-range/ctrl-toggle) lives in the extracted
   *  composable; see `useVaultSelection.svelte.ts`. */
  const selection = useVaultSelection({
    visibleUuids: () => sortedEntries.map((r) => r.entry.uuid),
  });
  const similarPasswordOccurrences = $derived(
    entryReportViewCurrent &&
      (entryReportView?.report.kind === "similarPairs" ||
        entryReportView?.report.kind === "similarClusters")
      ? buildSimilarPasswordOccurrenceContext(displayRows)
      : null,
  );
  let similarSelectionAnchor: {
    owner: EntryReportView;
    context: SimilarPasswordOccurrenceContext;
    occurrenceId: string;
    entryId: string;
    version: number;
    selected: Set<string>;
  } | null = null;
  $effect(() => {
    const owner = entryReportView;
    const context = similarPasswordOccurrences;
    untrack(() => {
      if (similarSelectionAnchor?.owner !== owner || similarSelectionAnchor?.context !== context)
        similarSelectionAnchor = null;
    });
  });
  onDestroy(() => {
    similarSelectionAnchor = null;
  });

  function handleReportRowClick(event: MouseEvent, entry: VaultEntry, occurrenceId?: string): void {
    const owner = entryReportView;
    const context = similarPasswordOccurrences;
    if (owner?.report.kind !== "similarPairs" && owner?.report.kind !== "similarClusters") {
      similarSelectionAnchor = null;
      selection.handleRowClick(event, entry);
      return;
    }
    if (
      !context ||
      !occurrenceId ||
      context.entries.get(occurrenceId) !== entry.uuid ||
      !entryReportViewCurrent ||
      !expirySourceCurrent(owner)
    )
      return;
    const anchor = similarSelectionAnchor;
    if (
      event.shiftKey &&
      anchor?.owner === owner &&
      anchor.context === context &&
      anchor.version === selection.selectionVersion &&
      anchor.selected === selection.selectedUuids &&
      anchor.entryId === selection.selectedEntry?.uuid &&
      selection.selectionAnchor === anchor.entryId
    ) {
      const ids = similarPasswordRangeIds(context, anchor.occurrenceId, occurrenceId);
      if (!ids) return;
      selection.selectedUuids = new Set(ids);
      selection.selectedEntry = entry;
      selection.selectionAnchor = entry.uuid;
      selection.selectionVersion += 1;
    } else if (event.shiftKey) {
      selection.setSingleSelection(entry);
    } else {
      selection.handleRowClick(event, entry);
    }
    similarSelectionAnchor = {
      owner,
      context,
      occurrenceId,
      entryId: entry.uuid,
      version: selection.selectionVersion,
      selected: selection.selectedUuids,
    };
  }

  function selectReportEntry(entry: VaultEntry, occurrenceId?: string): void {
    handleReportRowClick(new MouseEvent("click"), entry, occurrenceId);
  }

  // KeePass selects the first selected list item in the tree with its group
  // selection handler blocked, so this must never change browseGroup.
  $effect(() => {
    if (!settings.general.entrySelGroupSel || !currentVault) return;
    const selected = selection.selectedUuids;
    const entry = sortedEntries.find((row) => selected.has(row.entry.uuid))?.entry;
    if (!entry || !treeIndex?.groupByUuid.has(entry.groupUuid)) return;
    const target = entry.groupUuid === currentVault.root.uuid ? null : entry.groupUuid;
    untrack(() => {
      if (selectedGroup === target) return;
      entryFilterOwner = {};
      selectedGroup = target;
      revealGroupUuid = target;
    });
  });

  // A direct-group view must not leave hidden descendants selected or editable
  // when a preference, snapshot or group change removes them from the list.
  $effect(() => {
    const directBrowse =
      browseGroup !== null &&
      !settings.general.showEntriesOfSubGroups &&
      !search.trim() &&
      !advancedQuery;
    const visible = sortedEntries;
    if (directBrowse)
      untrack(() => selection.reconcileVisibleSelection(visible.map((row) => row.entry.uuid)));
  });

  /** Panel widths, detail visibility, mobile drawer and drag-resize logic live
   *  in the extracted composable; see `usePanelLayout.svelte.ts`. */
  const layout = usePanelLayout({
    entryColumns: () => columns.entryColumns,
    urlColWidth: () => columns.colState("url").width || 200,
    selectedEntry: () => selection.selectedEntry,
    selectionVersion: () => selection.selectionVersion,
    layoutOwner: () => currentVaultEpoch,
  });

  function cycleSort(col: SortCol): void {
    if (entryReportView) {
      entryFilterOwner = {};
      entryReportView = null;
      databaseOrder = false;
      sortCol = col;
      sortDir = "asc";
      return;
    }
    if (databaseOrder || sortCol !== col) {
      databaseOrder = false;
      sortCol = col;
      sortDir = "asc";
    } else if (sortDir === "asc") {
      sortDir = "desc";
    } else {
      databaseOrder = true;
    }
  }

  function currentEntrySortMenu(enabled: boolean) {
    return prepareEntrySortMenu(
      columns.visibleCols.map((column) => ({
        id: column.id,
        label: columnLabel(settings.general.language, column.id, column.label),
        sortable: column.sortable,
      })),
      sortCol,
      sortDir,
      enabled,
    );
  }

  /** Right-click a table column header → column config menu. */
  type EntryColumnsTarget = { current: () => boolean };
  type EntryDetailVisibilityTarget = { current: () => boolean };
  let detailPreferenceOwner = $state.raw<object>({});
  // svelte-ignore state_referenced_locally (Baseline read: the effect compares against the last observed value.)
  let observedDetailPreference = settings.general.showDetailOnSelect ?? true;
  $effect(() => {
    let live = true;
    const unsubscribe = appSettings.subscribe((value) =>
      untrack(() => {
        if (!live) return;
        const next = value.general.showDetailOnSelect ?? true;
        if (next !== observedDetailPreference) {
          observedDetailPreference = next;
          detailPreferenceOwner = {};
        }
      }),
    );
    return () => {
      live = false;
      unsubscribe();
    };
  });
  type ToolbarVisibilityTarget = { current: () => boolean };
  let toolbarPreferenceOwner = $state.raw<object>({});
  // svelte-ignore state_referenced_locally (Baseline read: the effect compares against the last observed value.)
  let observedToolbarPreference = settings.general.showToolbar ?? true;
  $effect(() => {
    let live = true;
    const unsubscribe = appSettings.subscribe((value) =>
      untrack(() => {
        if (!live) return;
        const next = value.general.showToolbar ?? true;
        if (next !== observedToolbarPreference) {
          observedToolbarPreference = next;
          toolbarPreferenceOwner = {};
        }
      }),
    );
    return () => {
      live = false;
      unsubscribe();
    };
  });
  type ViewLanguageTarget = { current: () => boolean };
  let languagePreferenceOwner = $state.raw<object>({});
  // svelte-ignore state_referenced_locally (Baseline read: the effect compares against the last observed value.)
  let observedLanguagePreference = settings.general.language;
  $effect(() => {
    let live = true;
    const unsubscribe = appSettings.subscribe((value) =>
      untrack(() => {
        if (!live) return;
        const next = value.general.language;
        if (next !== observedLanguagePreference) {
          observedLanguagePreference = next;
          languagePreferenceOwner = {};
        }
      }),
    );
    return () => {
      live = false;
      unsubscribe();
    };
  });
  type EntryColumnsDraft = {
    kind: "dialog";
    target: EntryColumnsTarget;
    baseline: EntryColumnState[];
    catalog: EntryColumnChoice[];
  };
  let entryColumnsDisposed = false;
  let columnMenu = $state.raw<EntryColumnsDraft | { kind?: "menu"; x: number; y: number } | null>(
    null,
  );
  const columnMenuSections = $derived.by(() => {
    const sections: ColumnMenuSection[] = [
      {
        label: t(settings.general.language, "columns.builtin"),
        items: BUILTIN_COLUMNS.map((def) => ({
          id: def.id,
          label: columnLabel(settings.general.language, def.id, def.label),
          visible: columns.colState(def.id).visible,
        })),
      },
    ];
    if (columns.customColumnNames.length > 0) {
      sections.push({
        label: t(settings.general.language, "columns.custom"),
        items: columns.customColumnNames.map((name) => {
          const id = `custom:${name}`;
          return { id, label: name, visible: columns.colState(id).visible };
        }),
      });
    }
    return sections;
  });
  function openColumnMenu(e: MouseEvent, point?: ContextMenuPoint): void {
    entryMenuOccurrenceGeneration += 1;
    e.preventDefault();
    entryMenu = null;
    blankMenu = null;
    toolbarMenu = null;
    columnMenu = { x: point?.x ?? e.clientX, y: point?.y ?? e.clientY };
    openContextMenu("page");
  }

  function captureEntryColumnsTarget(): EntryColumnsTarget | null {
    const view = sessionView.capture();
    const source = vault.get();
    const root = currentVault?.root;
    if (!view || !source || !root || view.sessionId !== currentVaultSessionId) return null;
    const epoch = vault.getSessionEpoch(view.sessionId);
    return {
      current: () =>
        !entryColumnsDisposed &&
        sessionView.isCurrent(view) &&
        vault.getSessionEpoch(view.sessionId) === epoch &&
        vault.get() === source &&
        currentVault?.root === root &&
        !busy &&
        !$fileReloadApplying &&
        !isFileReloadBlocked() &&
        !isVaultClosePending(),
    };
  }

  function entryColumnsDraftCurrent(draft: EntryColumnsDraft): boolean {
    return (
      columnMenu === draft &&
      draft.target.current() &&
      sameEntryColumnChoices(settings.general.entryColumns, draft.baseline)
    );
  }

  // Captured callbacks retain identity through the toolbar menu's deep state proxy.
  function captureEntryDetailVisibilityTarget(): EntryDetailVisibilityTarget | null {
    const source = captureEntryColumnsTarget();
    if (!source || !source.current() || isCommandSurfaceOpen()) return null;
    const owner = detailPreferenceOwner;
    const preference = settings.general.showDetailOnSelect ?? true;
    const target: EntryDetailVisibilityTarget = {
      current: () =>
        source.current() &&
        detailPreferenceOwner === owner &&
        (settings.general.showDetailOnSelect ?? true) === preference &&
        (toolbarMenu === null || toolbarMenu.detailTarget?.current === target.current) &&
        !isCommandSurfaceOpen({ allowToolbarMenu: true }),
    };
    return target;
  }

  function captureToolbarVisibilityTarget(): ToolbarVisibilityTarget | null {
    const source = captureEntryColumnsTarget();
    if (!source || !source.current() || isCommandSurfaceOpen()) return null;
    const owner = toolbarPreferenceOwner;
    const preference = settings.general.showToolbar ?? true;
    const target: ToolbarVisibilityTarget = {
      current: () =>
        source.current() &&
        toolbarPreferenceOwner === owner &&
        (settings.general.showToolbar ?? true) === preference &&
        (toolbarMenu === null || toolbarMenu.toolbarTarget?.current === target.current) &&
        !isCommandSurfaceOpen({ allowToolbarMenu: true }),
    };
    return target;
  }

  function captureViewLanguageTarget(): ViewLanguageTarget | null {
    const source = captureEntryColumnsTarget();
    if (!source || !source.current() || isCommandSurfaceOpen()) return null;
    const owner = languagePreferenceOwner;
    const preference = settings.general.language;
    const target: ViewLanguageTarget = {
      current: () =>
        source.current() &&
        languagePreferenceOwner === owner &&
        settings.general.language === preference &&
        (toolbarMenu === null || toolbarMenu.languageTarget?.current === target.current) &&
        !isCommandSurfaceOpen({ allowToolbarMenu: true }),
    };
    return target;
  }

  function openEntryColumnsDialog(target: EntryColumnsTarget): void {
    if (!target.current() || isCommandSurfaceOpen()) return;
    const baseline = settings.general.entryColumns.map(({ id, visible, width }) => ({
      id,
      visible,
      width,
    }));
    const catalog = prepareEntryColumnChoices(
      baseline,
      BUILTIN_COLUMNS.map((column) => ({
        id: column.id,
        label: columnLabel(settings.general.language, column.id, column.label),
      })),
      columns.customColumnNames,
    );
    if (!catalog) {
      flash(t(settings.general.language, "colconfig.unavailable"), "error");
      return;
    }
    if (
      !target.current() ||
      !sameEntryColumnChoices(settings.general.entryColumns, baseline) ||
      isCommandSurfaceOpen()
    )
      return;
    columnMenu = { kind: "dialog", target, baseline, catalog };
  }

  function closeEntryColumnsDialog(draft: EntryColumnsDraft): void {
    if (columnMenu === draft) columnMenu = null;
  }

  function applyEntryColumnsDialog(draft: EntryColumnsDraft, value: unknown): void {
    if (!entryColumnsDraftCurrent(draft)) return;
    const result = copyEntryColumnChoiceResult(draft.catalog, value);
    if (!result) {
      flash(t(settings.general.language, "colconfig.invalidInput"), "error");
      return;
    }
    if (!entryColumnsDraftCurrent(draft)) return;
    closeEntryColumnsDialog(draft);
    if (!sameEntryColumnChoices(draft.catalog, result))
      appSettings.updateGeneral("entryColumns", result);
  }

  $effect(() => {
    const surface = columnMenu;
    if (surface?.kind !== "dialog") return;
    void currentVaultEpoch;
    void currentVault?.root;
    void settings.general.entryColumns;
    void busy;
    void $fileReloadApplying;
    if (!entryColumnsDraftCurrent(surface)) columnMenu = null;
  });

  onDestroy(() => {
    entryColumnsDisposed = true;
    if (columnMenu?.kind === "dialog") columnMenu = null;
  });

  // Owner symmetry with GroupNode: when another surface (e.g. the group
  // tree) owns the context menu, drop every page-level menu so two menus
  // can never be visible at once.
  $effect(() => {
    if ($activeContextMenu !== "page") {
      if (entryMenu) entryMenuOccurrenceGeneration += 1;
      entryMenu = null;
      blankMenu = null;
      toolbarMenu = null;
      if (columnMenu?.kind !== "dialog") columnMenu = null;
    }
  });

  function findEntryByUuid(state: VaultState | null, uuid: string | null): VaultEntry | null {
    if (!state || !uuid) return null;
    return findEntryIn(state.root, uuid);
  }

  function setSingleSelection(entry: VaultEntry | null): void {
    selection.setSingleSelection(entry);
  }

  async function toggleFavorite(entry: VaultEntry): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    try {
      const saved = await vault.callInSession(sessionId, () => vault.toggleFavorite(entry.uuid));
      if (!sessionView.isCurrent(view)) return;
      if (selection.selectedEntry?.uuid === entry.uuid) {
        selection.selectedEntry = findEntryByUuid(saved, entry.uuid);
      }
    } catch (e) {
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.favFailed", { e: String(e) }), "error");
    }
  }

  const databaseTabs = vault.tabs;

  async function handleSave(): Promise<void> {
    if (busy || $fileReloadApplying || isVaultClosePending()) return;
    if (!currentVault || (settings.general.disableSaveIfNotModified && !currentVault.dirty)) {
      flash(t(settings.general.language, "page.nothingToSave"));
      return;
    }
    if (currentVault.readOnly) {
      flash(t(settings.general.language, "page.readonlyMode"), "error");
      return;
    }
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    const operation = busyOperations.begin();
    busy = true;
    try {
      const saved = await vault.callInSession(sessionId, () => vault.save());
      if (!sessionView.isCurrent(view)) return;
      selection.selectedEntry = findEntryByUuid(saved, selection.selectedEntry?.uuid ?? null);
      flash(t(settings.general.language, "page.saved"));
    } catch (e) {
      if (!sessionView.isCurrent(view)) return;
      const message = String(e);
      if (message.startsWith("REMOTE_CHANGED")) {
        remoteConflict = message.replace("REMOTE_CHANGED\n", "");
      } else {
        flash(t(settings.general.language, "page.saveFailed", { e: message }), "error");
      }
    } finally {
      if (sessionView.isCurrent(view) && busyOperations.isCurrent(operation)) busy = false;
    }
  }

  async function handleCloseDatabase(): Promise<void> {
    if (busy || $fileReloadApplying || isVaultClosePending()) return;
    const view = sessionView.capture();
    if (!view) return;
    if (
      !isTauriRuntime() &&
      currentVault?.dirty &&
      !window.confirm(t(settings.general.language, "page.lockConfirm"))
    )
      return;
    const operation = busyOperations.begin();
    busy = true;
    try {
      if (isTauriRuntime()) await vault.closeTab(view.sessionId);
      else await vault.close();
    } catch (error) {
      if (sessionView.isCurrent(view)) reportCloseError(error);
    } finally {
      if (sessionView.isCurrent(view) && busyOperations.isCurrent(operation)) busy = false;
    }
  }

  async function resolveRemoteConflict(action: "merge" | "overwrite" | "download"): Promise<void> {
    const message = remoteConflict;
    remoteConflict = null;
    if (!currentVault) return;
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    if (
      action === "download" &&
      !window.confirm(t(settings.general.language, "page.remoteDownloadConfirm"))
    ) {
      if (sessionView.isCurrent(view)) remoteConflict = message;
      return;
    }
    const operation = busyOperations.begin();
    busy = true;
    try {
      if (action === "merge") {
        const merged = await vault.callInSession(sessionId, () => vault.mergeRemote());
        if (!sessionView.isCurrent(view)) return;
        selection.selectedEntry = findEntryByUuid(merged, selection.selectedEntry?.uuid ?? null);
        flash(t(settings.general.language, "page.merged"));
      } else if (action === "overwrite") {
        const saved = await vault.callInSession(sessionId, () => vault.save(true));
        if (!sessionView.isCurrent(view)) return;
        selection.selectedEntry = findEntryByUuid(saved, selection.selectedEntry?.uuid ?? null);
        flash(t(settings.general.language, "page.remoteOverwritten"));
      } else {
        const refreshed = await vault.callInSession(sessionId, () => vault.refreshRemote());
        if (!sessionView.isCurrent(view)) return;
        selection.selectedEntry = findEntryByUuid(refreshed, selection.selectedEntry?.uuid ?? null);
        flash(t(settings.general.language, "page.remoteDownloaded"));
      }
    } catch (e) {
      if (!sessionView.isCurrent(view)) return;
      if (isVaultOpenCancelled(e)) {
        remoteConflict = message;
        return;
      }
      flash(t(settings.general.language, "editor.opFailed", { e: String(e) }), "error");
    } finally {
      if (sessionView.isCurrent(view) && busyOperations.isCurrent(operation)) busy = false;
    }
  }

  /** Save As: pick a new local path, persist there and switch to it. */
  async function handleSaveAs(): Promise<void> {
    if (!currentVault) return;
    if (!isTauriRuntime()) {
      flash(
        t(settings.general.language, "browser.unsupported", {
          feature: t(settings.general.language, "browser.featSaveAs"),
        }),
        "error",
      );
      return;
    }
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    const fileName = currentVault.fileName;
    try {
      const ext = get(appSettings).database.fileExtension;
      const sourceName = get(appSettings).general.recentFileNames[currentVault.path] ?? fileName;
      const baseName = (sourceName.replace(/\.\w+$/i, "") || "secpivot") + "." + ext;
      const picked = await awaitCurrentView(sessionView, view, async () => {
        if (isAndroid()) {
          const doc = await createDocument(baseName);
          return doc
            ? { path: doc.uri, name: doc.name ?? null, persistable: doc.persisted !== false }
            : null;
        }
        const selected = await save({
          defaultPath: databaseSaveDefaultPath(
            get(appSettings).database.fileSaveAsDirectory,
            baseName,
          ),
          filters: [
            { name: t(settings.general.language, "welcome.filterKdbx"), extensions: [ext] },
          ],
        });
        return selected ? { path: String(selected), name: null } : null;
      });
      if (!picked.current || !picked.value) return;
      const target = picked.value;
      await vault.callInSession(sessionId, () =>
        vault.saveAs(target.path, { name: target.name, persistable: target.persistable }),
      );
      if (!sessionView.isCurrent(view)) return;
      flash(t(settings.general.language, "page.savedAsFile"));
    } catch (e) {
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.saveAsFailed", { e: String(e) }), "error");
    }
  }

  /** Upload the captured database to the dialog-selected remote profile. The
   *  dialog keeps its own busy state and asks before replacing an object. */
  function remoteUploadCurrent(draft: RemoteUploadDraft): boolean {
    return (
      remoteUploadDraft === draft &&
      Boolean(currentVault) &&
      !isTcatoOverlay &&
      sessionView.isCurrent(draft.view) &&
      vault.getSessionEpoch(draft.view.sessionId) === draft.sessionEpoch &&
      !busy &&
      !$fileReloadApplying &&
      !isVaultClosePending()
    );
  }

  function openRemoteUpload(): void {
    if (!currentVault || !isTauriRuntime() || isCommandSurfaceOpen() || remoteUploadDraft) return;
    const view = sessionView.capture();
    if (!view || view.sessionId !== currentVaultSessionId) return;
    const sessionEpoch = vault.getSessionEpoch(view.sessionId);
    remoteUploadDraft = {
      view,
      sessionEpoch,
      profile: null,
      suggestedKey: currentVault.fileName,
      busy: false,
      error: null,
      conflictKey: null,
    };
  }

  async function confirmRemoteUpload(
    profile: RemoteProfilePath,
    rawKey: string,
    mode: RemoteMode,
    overwrite: boolean,
    draft = remoteUploadDraft,
  ): Promise<void> {
    const key = rawKey.trim();
    if (!draft || draft.busy || !remoteUploadCurrent(draft) || key.length === 0) return;
    const selectedProfile = findRemoteProfile(settings.remoteProfiles, profile);
    if (!selectedProfile) return;
    draft.profile = profile;
    draft.busy = true;
    draft.error = null;
    const view = draft.view;
    try {
      await vault.callInSession(view.sessionId, () =>
        vault.uploadToRemote(profile, key, mode, overwrite, { name: key, persistable: false }),
      );
      if (!remoteUploadCurrent(draft)) return;
      if (!findRemoteProfile(settings.remoteProfiles, profile)) return;
      if (profile !== settings.activeRemote) {
        appSettings.setActiveRemote(profile);
        await appSettings.flush(true);
      }
      remoteUploadDraft = null;
      flash(t(settings.general.language, "remoteUpload.succeeded", { key }));
    } catch (e) {
      if (!remoteUploadCurrent(draft)) return;
      const message = e instanceof Error ? e.message : String(e);
      const existsAt = message.indexOf("REMOTE_EXISTS\n");
      if (existsAt >= 0 && !overwrite) {
        draft.conflictKey = message.slice(existsAt + "REMOTE_EXISTS\n".length);
        draft.error = null;
      } else {
        draft.error = t(settings.general.language, "remoteUpload.failed", { error: message });
      }
    } finally {
      draft.busy = false;
    }
  }

  async function handleExportCsv(): Promise<void> {
    if (!currentVault) return;
    const view = sessionView.capture();
    if (!view) return;
    if (
      !window.confirm(t(settings.general.language, "page.exportCsvConfirm")) ||
      !sessionView.isCurrent(view)
    )
      return;
    const { sessionId } = view;
    const fileName = currentVault.fileName;
    try {
      let postActionFailed = false;
      if (isTauriRuntime()) {
        const picked = await awaitCurrentView(sessionView, view, () =>
          pickSaveFile({
            defaultPath: (fileName.replace(/\.kdbx$/i, "") || "secpivot") + ".csv",
            filters: [
              { name: t(settings.general.language, "page.filterCsv"), extensions: ["csv"] },
            ],
          }),
        );
        if (!picked.current || !picked.value) return;
        const result = await vault.callInSession(sessionId, () =>
          vault.exportText("csv", String(picked.value), false, () => sessionView.isCurrent(view)),
        );
        postActionFailed = result.postActionFailed;
      } else {
        if (!sessionView.isCurrent(view)) return;
        downloadTextFile(
          buildCsv(toCsvExportRows(reportEntries)),
          "secpivot-export.csv",
          "text/csv;charset=utf-8",
        );
      }
      if (sessionView.isCurrent(view)) {
        if (postActionFailed)
          flash(t(settings.general.language, "page.exportPostActionFailed"), "error");
        else flash(t(settings.general.language, "page.exportedCsv"));
      }
    } catch (e) {
      if (
        String(e) === "EXPORT_CANCELLED" ||
        (e instanceof Error && e.message === "EXPORT_CANCELLED")
      )
        return;
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.exportFailed", { e: String(e) }), "error");
    }
  }

  function groupExportSourceCurrent(source: GroupExportSource): boolean {
    return (
      isTauriRuntime() &&
      !isMobile() &&
      Boolean(currentVault) &&
      currentVault?.root === source.root &&
      typeof source.uuid === "string" &&
      source.uuid.length > 0 &&
      source.uuid.length <= 36 &&
      Boolean(treeIndex?.groupByUuid.has(source.uuid))
    );
  }

  function handleGroupExport(uuid: string, format: "xml" | "kdbx", sourceRoot: VaultGroup): void {
    if ((format !== "xml" && format !== "kdbx") || isCommandSurfaceOpen() || isFileReloadBlocked())
      return;
    const source = { uuid, root: sourceRoot };
    if (!groupExportSourceCurrent(source)) return;
    if (format === "xml") void handleExportXml(source);
    else handleExportKdbx(source);
  }

  async function handleExportXml(source?: GroupExportSource): Promise<void> {
    if (
      !currentVault ||
      isTcatoOverlay ||
      busy ||
      $fileReloadApplying ||
      isVaultClosePending() ||
      xmlExportDraft ||
      kdbxExportDraft ||
      (source && !groupExportSourceCurrent(source))
    )
      return;
    const view = sessionView.capture();
    if (!view || (source && view.sessionId !== currentVaultSessionId)) return;
    const fileName = currentVault.fileName;
    const epoch = vault.getSessionEpoch(view.sessionId);
    const sourcePublication = source ? vault.get() : null;
    if (source && !sourcePublication) return;
    if (isTauriRuntime() && !isMobile()) {
      xmlExportDraft = {
        view,
        epoch,
        groupUuid:
          source?.uuid ??
          (browseGroup && treeIndex?.groupByUuid.has(browseGroup) ? browseGroup : null),
        selectedUuids: source
          ? []
          : [...selection.selectedUuids].filter((uuid) => treeIndex?.entryByUuid.has(uuid)),
        fileName,
        busy: false,
        ...(source
          ? {
              sourceCurrent: () =>
                vault.get() === sourcePublication && groupExportSourceCurrent(source),
            }
          : {}),
      };
      return;
    }
    const whenCurrent = () =>
      Boolean(currentVault) &&
      sessionView.isCurrent(view) &&
      vault.getSessionEpoch(view.sessionId) === epoch &&
      !get(fileReloadApplying) &&
      !busy &&
      !isVaultClosePending();
    if (!window.confirm(t(settings.general.language, "page.exportXmlConfirm")) || !whenCurrent())
      return;
    await performExportXml(view, fileName, whenCurrent);
  }

  function xmlExportCurrent(draft: XmlExportDraft): boolean {
    return (
      xmlExportDraft === draft &&
      Boolean(currentVault) &&
      !isTcatoOverlay &&
      sessionView.isCurrent(draft.view) &&
      vault.getSessionEpoch(draft.view.sessionId) === draft.epoch &&
      (!draft.sourceCurrent || draft.sourceCurrent()) &&
      !busy &&
      !$fileReloadApplying &&
      !isVaultClosePending()
    );
  }

  function closeXmlExport(draft = xmlExportDraft): void {
    if (draft && draft === xmlExportDraft && !draft.busy) xmlExportDraft = null;
  }

  async function confirmXmlExport(scope: XmlExportScope, draft = xmlExportDraft): Promise<void> {
    if (!draft || draft.busy || !xmlExportCurrent(draft)) return;
    if (scope.kind === "group" && scope.uuid !== draft.groupUuid) return;
    if (
      scope.kind === "entries" &&
      (scope.uuids.length === 0 ||
        scope.uuids.length > 4096 ||
        scope.uuids.length !== draft.selectedUuids.length ||
        scope.uuids.some((uuid, index) => uuid !== draft.selectedUuids[index]))
    )
      return;
    draft.busy = true;
    try {
      await performExportXml(draft.view, draft.fileName, () => xmlExportCurrent(draft), scope);
    } finally {
      if (xmlExportDraft === draft) xmlExportDraft = null;
    }
  }

  async function performExportXml(
    view: SessionViewToken,
    fileName: string,
    whenCurrent: () => boolean,
    scope?: XmlExportScope,
  ): Promise<void> {
    if (!whenCurrent()) return;
    const { sessionId } = view;
    try {
      let postActionFailed = false;
      if (isTauriRuntime()) {
        const picked = await awaitCurrentView(sessionView, view, () =>
          pickSaveFile({
            defaultPath: (fileName.replace(/\.kdbx$/i, "") || "secpivot") + ".xml",
            filters: [
              { name: t(settings.general.language, "page.filterXml"), extensions: ["xml"] },
            ],
          }),
        );
        if (!picked.current || !picked.value || !whenCurrent()) return;
        const result = await vault.callInSession(sessionId, () =>
          vault.exportText("xml", String(picked.value), false, whenCurrent, scope),
        );
        postActionFailed = result.postActionFailed;
      } else {
        if (!whenCurrent()) return;
        downloadTextFile(
          buildKeePassXml(toXmlExportRows(reportEntries), settings.general.language),
          "secpivot-export.xml",
          "text/xml;charset=utf-8",
        );
      }
      if (whenCurrent()) {
        if (postActionFailed)
          flash(t(settings.general.language, "page.exportPostActionFailed"), "error");
        else flash(t(settings.general.language, "page.exportedXml"));
      }
    } catch (e) {
      if (
        String(e) === "EXPORT_CANCELLED" ||
        (e instanceof Error && e.message === "EXPORT_CANCELLED")
      )
        return;
      if (whenCurrent())
        flash(t(settings.general.language, "page.exportFailed", { e: String(e) }), "error");
    }
  }

  function handleExportKdbx(source?: GroupExportSource): void {
    if (
      !currentVault ||
      busy ||
      $fileReloadApplying ||
      isVaultClosePending() ||
      xmlExportDraft ||
      kdbxExportDraft ||
      isTcatoOverlay ||
      !isTauriRuntime() ||
      isMobile() ||
      (source && !groupExportSourceCurrent(source))
    )
      return;
    const view = sessionView.capture();
    if (!view || (source && view.sessionId !== currentVaultSessionId)) return;
    const sourcePublication = source ? vault.get() : null;
    if (source && !sourcePublication) return;
    kdbxExportDraft = {
      view,
      epoch: vault.getSessionEpoch(view.sessionId),
      groupUuid:
        source?.uuid ??
        (browseGroup && treeIndex?.groupByUuid.has(browseGroup) ? browseGroup : null),
      selectedUuids: source
        ? []
        : [...selection.selectedUuids].filter((uuid) => treeIndex?.entryByUuid.has(uuid)),
      fileName: currentVault.fileName,
      busy: false,
      ...(source
        ? {
            sourceCurrent: () =>
              vault.get() === sourcePublication && groupExportSourceCurrent(source),
          }
        : {}),
    };
  }

  function kdbxExportCurrent(draft: XmlExportDraft): boolean {
    return (
      kdbxExportDraft === draft &&
      Boolean(currentVault) &&
      !isTcatoOverlay &&
      sessionView.isCurrent(draft.view) &&
      vault.getSessionEpoch(draft.view.sessionId) === draft.epoch &&
      (!draft.sourceCurrent || draft.sourceCurrent()) &&
      !busy &&
      !$fileReloadApplying &&
      !isVaultClosePending()
    );
  }

  function closeKdbxExport(draft = kdbxExportDraft): void {
    if (draft && draft === kdbxExportDraft && !draft.busy) kdbxExportDraft = null;
  }

  async function confirmKdbxExport(
    scope: XmlExportScope,
    key: { password: string; keyfile: string | null } | null,
    draft = kdbxExportDraft,
  ): Promise<void> {
    let ownsBusy = false;
    try {
      if (!draft || draft.busy || !kdbxExportCurrent(draft)) return;
      if (scope.kind === "group" && scope.uuid !== draft.groupUuid) return;
      if (
        scope.kind === "entries" &&
        (scope.uuids.length === 0 ||
          scope.uuids.length > 4096 ||
          scope.uuids.length !== draft.selectedUuids.length ||
          scope.uuids.some((uuid, index) => uuid !== draft.selectedUuids[index]))
      )
        return;
      draft.busy = true;
      ownsBusy = true;
      const picked = await awaitCurrentView(sessionView, draft.view, () =>
        pickSaveFile({
          defaultPath: (draft.fileName.replace(/\.kdbx$/i, "") || "secpivot") + "-export.kdbx",
          filters: [
            { name: t(settings.general.language, "welcome.filterKdbx"), extensions: ["kdbx"] },
          ],
        }),
      );
      if (!picked.current || !picked.value || !kdbxExportCurrent(draft)) return;
      const result = await vault.callInSession(draft.view.sessionId, () =>
        vault.exportKdbx(String(picked.value), scope, key, () => kdbxExportCurrent(draft)),
      );
      if (!kdbxExportCurrent(draft)) return;
      flash(
        t(
          settings.general.language,
          result.postActionFailed ? "page.exportPostActionFailed" : "kdbxExport.exported",
        ),
        result.postActionFailed ? "error" : "success",
      );
    } catch (error) {
      const code = error instanceof Error ? error.message : typeof error === "string" ? error : "";
      if (code === "EXPORT_CANCELLED") return;
      if (draft && kdbxExportCurrent(draft)) {
        const message =
          code === "EXPORT_DESTINATION_IS_OPEN_DATABASE"
            ? "kdbxExport.openDestination"
            : code === "EXPORT_DESTINATION_INVALID"
              ? "kdbxExport.invalidDestination"
              : code === "EXPORT_KEY_INVALID" || code === "EXPORT_KEYFILE_FAILED"
                ? "kdbxExport.invalidKey"
                : "kdbxExport.failed";
        flash(t(settings.general.language, message), "error");
      }
    } finally {
      if (key) {
        key.password = "";
        key.keyfile = null;
      }
      if (ownsBusy && draft && kdbxExportDraft === draft) kdbxExportDraft = null;
    }
  }

  async function confirmExportEmergency(): Promise<void> {
    if (!currentVault) return;
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    const includePasswords = emergencyIncludePasswords;
    try {
      const picked = await awaitCurrentView(sessionView, view, () =>
        pickSaveFile({
          defaultPath: `SecPivot-emergency-${new Date().toISOString().slice(0, 10)}.html`,
          filters: [
            { name: t(settings.general.language, "page.filterHtml"), extensions: ["html"] },
          ],
        }),
      );
      if (!picked.current || !picked.value) return;
      const result = await vault.callInSession(sessionId, () =>
        vault.exportText("html", String(picked.value), includePasswords, () =>
          sessionView.isCurrent(view),
        ),
      );
      if (!sessionView.isCurrent(view)) return;
      emergencyExportOpen = false;
      if (result.postActionFailed)
        flash(t(settings.general.language, "page.exportPostActionFailed"), "error");
      else flash(t(settings.general.language, "page.emergencyExported"));
    } catch (e) {
      if (
        String(e) === "EXPORT_CANCELLED" ||
        (e instanceof Error && e.message === "EXPORT_CANCELLED")
      )
        return;
      if (sessionView.isCurrent(view))
        flash(
          t(settings.general.language, "page.emergencyExportFailed", { e: String(e) }),
          "error",
        );
    }
  }

  async function openDatabaseMaintenance(kind: DatabaseMaintenanceKind): Promise<void> {
    if (
      !isTauriRuntime() ||
      !currentVault ||
      currentVault.readOnly ||
      busy ||
      $fileReloadApplying ||
      isVaultClosePending() ||
      isCommandSurfaceOpen()
    )
      return;
    const view = sessionView.capture();
    if (!view) return;
    maintenancePrompt = {
      view,
      epoch: vault.getSessionEpoch(view.sessionId),
      revision: currentVault.revision,
      token: "",
      kind,
      phase: "confirm" as const,
      count: 0,
      historyDays: 365,
      busy: true,
      error: "",
    };
    const prompt = maintenancePrompt;
    const isCurrent = () =>
      maintenancePrompt === prompt &&
      sessionView.isCurrent(view) &&
      vault.getSessionEpoch(view.sessionId) === prompt.epoch;
    try {
      const offer = await vault.callInSession(view.sessionId, () =>
        vault.databaseMaintenanceOffer(prompt.revision),
      );
      if (!isCurrent()) return;
      prompt.token = offer.token;
      prompt.revision = offer.revision;
      prompt.historyDays =
        Number.isInteger(offer.historyDays) && offer.historyDays! >= 0 && offer.historyDays! <= 3650
          ? offer.historyDays!
          : 365;
    } catch {
      if (isCurrent()) prompt.error = t(settings.general.language, "maintenance.failed");
    } finally {
      if (maintenancePrompt === prompt) prompt.busy = false;
    }
  }

  async function confirmDatabaseMaintenance(historyDays?: number): Promise<void> {
    const prompt = maintenancePrompt;
    if (
      !prompt ||
      !prompt.token ||
      prompt.phase !== "confirm" ||
      prompt.busy ||
      busy ||
      $fileReloadApplying ||
      isVaultClosePending() ||
      !sessionView.isCurrent(prompt.view) ||
      vault.getSessionEpoch(prompt.view.sessionId) !== prompt.epoch
    )
      return;
    const days = prompt.kind === "oldHistory" ? (historyDays ?? prompt.historyDays) : undefined;
    if (days !== undefined && (!Number.isInteger(days) || days < 0 || days > 3650)) return;
    if (days !== undefined) prompt.historyDays = days;
    const operation = busyOperations.begin();
    busy = true;
    prompt.busy = true;
    prompt.error = "";
    const isCurrent = () =>
      maintenancePrompt === prompt &&
      sessionView.isCurrent(prompt.view) &&
      vault.getSessionEpoch(prompt.view.sessionId) === prompt.epoch &&
      busyOperations.isCurrent(operation);
    try {
      const result = await vault.callInSession(prompt.view.sessionId, () =>
        vault.maintainDatabase(prompt.kind, prompt.revision, prompt.token, days),
      );
      if (!isCurrent()) return;
      await tick();
      if (!isCurrent()) return;
      pruneSelectionToVisible();
      if (selectedGroup !== null && !treeIndex?.groupByUuid.has(selectedGroup)) {
        entryFilterOwner = {};
        selectedGroup = null;
      }
      if (browseGroup !== null && !treeIndex?.groupByUuid.has(browseGroup)) {
        entryFilterOwner = {};
        browseGroup = null;
      }
      const count = prompt.kind === "repairTags" ? (result.changed ?? 0) : result.deleted;
      flash(
        t(
          settings.general.language,
          prompt.kind === "repairTags"
            ? "maintenance.repairedTags"
            : prompt.kind === "oldHistory"
              ? "maintenance.oldHistoryRemoved"
              : "maintenance.deleted",
          { count, days: prompt.historyDays },
        ),
      );
      if (settings.general.showDbMaintenanceResultsDialog) {
        prompt.phase = "result";
        prompt.count = count;
      } else maintenancePrompt = null;
    } catch {
      if (isCurrent()) prompt.error = t(settings.general.language, "maintenance.failed");
    } finally {
      if (sessionView.isCurrent(prompt.view) && busyOperations.isCurrent(operation)) busy = false;
      if (maintenancePrompt === prompt) prompt.busy = false;
    }
  }

  async function handleClearHistory(): Promise<void> {
    if (!currentVault) return;
    if (!window.confirm(t(settings.general.language, "page.purgeHistoryConfirm"))) return;
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    try {
      const cleared = await vault.callInSession(sessionId, () => vault.clearAllHistory());
      if (!sessionView.isCurrent(view)) return;
      flash(t(settings.general.language, "page.historyPurged", { n: cleared }));
    } catch (e) {
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.historyPurgeFailed", { e: String(e) }), "error");
    }
  }

  async function handleOpenReport(): Promise<void> {
    if (reportOpen || busy || !currentVault) return;
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    const operation = busyOperations.begin();
    busy = true;
    try {
      const report = await vault.callInSession(sessionId, () => vault.securityReport());
      if (!sessionView.isCurrent(view)) return;
      securityReport = report;
      reportOpen = true;
    } catch (e) {
      if (!sessionView.isCurrent(view)) return;
      flash(t(settings.general.language, "page.securityFailed", { e: String(e) }), "error");
    } finally {
      if (sessionView.isCurrent(view) && busyOperations.isCurrent(operation)) busy = false;
    }
  }

  async function handleDownloadFavicons(): Promise<void> {
    await runFaviconDownload(
      faviconHost,
      undefined,
      t(settings.general.language, "page.noFaviconAll"),
    );
  }

  /** Download icons for the selected entries only (context menu, multi-select aware). */
  async function downloadSelectedFavicons(entry: VaultEntry): Promise<void> {
    const uuids =
      selection.selectedUuids.size > 1 ? Array.from(selection.selectedUuids) : [entry.uuid];
    await runFaviconDownload(
      faviconHost,
      uuids,
      t(settings.general.language, "page.noFaviconSelected"),
    );
  }

  async function copyEntryPassword(entry: VaultEntry): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    try {
      const copied = await consumeCurrentView(
        sessionView,
        view,
        () => vault.callInSession(sessionId, () => vault.getEntryPassword(entry.uuid)),
        (password) => copyValue(password, true),
      );
      if (copied && sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.copiedPassword"));
    } catch {
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.copyFailed"), "error");
    }
  }

  function handleAutotypePickRequest(request: AutoTypePickRequest): void {
    const owner = vault.getActiveSessionId();
    if (
      request.sessionId !== owner ||
      request.candidates.some((candidate) => candidate.sessionId !== owner)
    )
      return;
    autotypePick = request;
  }

  function handleSelectedAutotypeRequest(request: SelectedAutoTypeRequest): void {
    if (
      request.sessionId !== vault.getActiveSessionId() ||
      !isTauriRuntime() ||
      isTcatoOverlay ||
      !currentVault ||
      busy ||
      $fileReloadApplying ||
      isVaultClosePending() ||
      $activeContextMenu !== null ||
      isCommandSurfaceOpen() ||
      !selection.selectedEntry ||
      selection.selectedUuids.size !== 1
    )
      return;
    void runAutoType(selection.selectedEntry, undefined, request.requestId);
  }

  async function copyEntryUsername(entry: VaultEntry): Promise<void> {
    if (!/^\{REF:[UP]@I:/i.test(entry.username)) {
      await copyEntryValue(entry.username, t(settings.general.language, "page.fieldUsername"));
      return;
    }
    const view = sessionView.capture();
    if (!view) return;
    try {
      const copied = await consumeCurrentView(
        sessionView,
        view,
        () => vault.callInSession(view.sessionId, () => vault.getEntryUsername(entry.uuid)),
        (value) => copyValue(value, true),
      );
      if (copied && sessionView.isCurrent(view))
        flash(
          t(settings.general.language, "page.copiedField", {
            label: t(settings.general.language, "page.fieldUsername"),
          }),
        );
    } catch {
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.copyFailed"), "error");
    }
  }

  /** KeePass `Entry → Data Exchange → Copy Entry`: put the selected entries on
   *  the clipboard as a KDBX entry-exchange payload. Both variants carry
   *  plaintext field values; the native transaction publishes and schedules
   *  the binary wipe before replying. The payload remains server-side. */
  async function copyEntriesExchange(encrypt: boolean): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    const uuids =
      selection.selectedUuids.size > 1
        ? Array.from(selection.selectedUuids)
        : selection.selectedEntry
          ? [selection.selectedEntry.uuid]
          : [];
    if (uuids.length === 0) {
      flash(t(settings.general.language, "page.noEntrySelected"));
      return;
    }
    try {
      const copied = await vault.callInSession(sessionId, () =>
        vault.copyEntriesExchange(uuids, encrypt),
      );
      if (!sessionView.isCurrent(view)) return;
      flash(t(settings.general.language, "page.copiedEntries", { count: copied }));
    } catch (e) {
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.copyFailed"), "error");
    }
  }

  /** KeePass `Entry → Data Exchange → Paste Entry`: insert the clipboard's
   *  entries into the current group under fresh UUIDs and select them. */
  async function pasteEntriesExchange(): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    const groupUuid = selectedGroup ?? currentVault?.root.uuid ?? "root";
    try {
      const result = await vault.callInSession(sessionId, () =>
        vault.pasteEntriesExchange(groupUuid),
      );
      if (!sessionView.isCurrent(view)) return;
      selection.selectedUuids = new Set(result.uuids);
      selection.selectedEntry = findEntryByUuid(result.state, result.uuids[0] ?? null);
      flash(t(settings.general.language, "page.pastedEntries", { count: result.uuids.length }));
    } catch (e) {
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.pasteEntryFailed", { e: String(e) }), "error");
    }
  }

  /** In-place reveal for the entry-list password column: resolve the secret
   *  only for the still-current session view; any staleness or failure keeps
   *  the cell masked (EntryTable re-masks on timeout/mouse leave as well). */
  async function revealEntryPassword(entry: VaultEntry): Promise<string | null> {
    const view = sessionView.capture();
    if (!view || busy || $fileReloadApplying || isVaultClosePending()) return null;
    const { sessionId } = view;
    const epoch = vault.getSessionEpoch(sessionId);
    try {
      const password = await vault.callInSession(sessionId, () =>
        vault.getEntryPassword(entry.uuid),
      );
      // A→B→A during the IPC flight must not paint A's secret into B's cell
      // (same uuid can exist in a cloned database on the other tab).
      if (
        !sessionView.isCurrent(view) ||
        vault.getSessionEpoch(sessionId) !== epoch ||
        busy ||
        $fileReloadApplying ||
        isVaultClosePending() ||
        findEntryByUuid(currentVault, entry.uuid) !== entry
      )
        return null;
      return password;
    } catch {
      return null;
    }
  }

  async function handleImportCsv(): Promise<void> {
    if (!currentVault || busy) return;
    const view = sessionView.capture();
    if (!view) return;
    const baseGroupUuid = selectedGroup;
    let decodeXmlEntities = false;
    await runImportTextFile(ioHost, view, baseGroupUuid, {
      filters: [{ name: t(settings.general.language, "page.filterCsv"), extensions: ["csv"] }],
      prepare: async (text, whenCurrent) => {
        const chosen = await chooseLastPassCsvDecoding(ioHost, view, text, whenCurrent);
        if (chosen === null || !whenCurrent()) return false;
        decodeXmlEntities = chosen;
        return true;
      },
      parse: (text) =>
        csvToImportEntries(text, settings.general.language, {
          lastPassXmlEntities: decodeXmlEntities,
        }),
      emptyMessage: t(settings.general.language, "page.noCsvEntries"),
    });
  }

  async function handleImportXml(): Promise<void> {
    if (!currentVault || busy) return;
    const view = sessionView.capture();
    if (!view) return;
    const baseGroupUuid = selectedGroup;
    if (isTauriRuntime()) {
      await runImportKeePassXml(ioHost, view, baseGroupUuid);
      return;
    }
    // Browser demo imports remain a partial flat preview; native XML uses the complete tree.
    await runImportTextFile(ioHost, view, baseGroupUuid, {
      filters: [{ name: t(settings.general.language, "page.filterXml"), extensions: ["xml"] }],
      parse: (text) => xmlToImportEntries(text, settings.general.language),
      emptyMessage: t(settings.general.language, "page.noXmlEntries"),
    });
  }

  async function handleImportBitwarden(): Promise<void> {
    if (!currentVault) return;
    const view = sessionView.capture();
    if (!view) return;
    const baseGroupUuid = selectedGroup;
    await runImportBitwarden(ioHost, view, baseGroupUuid);
  }

  async function handleImportOnePassword(): Promise<void> {
    if (!currentVault || busy) return;
    const view = sessionView.capture();
    if (!view) return;
    await runImportOnePif(ioHost, view, selectedGroup);
  }

  async function handleImportOnePux(): Promise<void> {
    if (!currentVault) return;
    const view = sessionView.capture();
    if (!view) return;
    await runImportOnePux(ioHost, view, selectedGroup);
  }

  function openSettings(): void {
    void goto("/settings");
  }

  async function handleLock(): Promise<void> {
    if (
      !isTauriRuntime() &&
      currentVault?.dirty &&
      !window.confirm(t(settings.general.language, "page.lockConfirm"))
    )
      return;
    try {
      await lockVault();
      flash(t(settings.general.language, "page.locked"));
    } catch (error) {
      reportCloseError(error);
    }
  }

  /** Editor dialog flow (open modes + guarded save pipeline); see
   *  `useEntryEditor.svelte.ts`. */
  const editor = useEntryEditor({
    sessionView,
    notify: flash,
    findEntry: findEntryByUuid,
    setSingleSelection,
    setSelectedEntry: (entry) => (selection.selectedEntry = entry),
    getSelectedEntry: () => selection.selectedEntry,
    persistAfterEdit: () => {
      // Guard on the same session view/busy token as the manual save so an
      // auto-save cannot persist a different tab's edits after a switch.
      const view = sessionView.capture();
      if (!view || currentVault?.readOnly || !currentVault?.dirty) return Promise.resolve();
      const operation = busyOperations.begin();
      busy = true;
      return vault
        .callInSession(view.sessionId, () => vault.save())
        .then((saved) => {
          if (!sessionView.isCurrent(view)) return;
          selection.selectedEntry = findEntryByUuid(saved, selection.selectedEntry?.uuid ?? null);
        })
        .finally(() => {
          if (sessionView.isCurrent(view) && busyOperations.isCurrent(operation)) busy = false;
        });
    },
  });

  /** New-entry templates: direct entries of the database's configured
   *  templates group (empty when unset — the editor hides the selector). */
  const templateEntries = $derived(
    currentVault ? collectTemplateEntries(currentVault.root, currentVault.entryTemplatesGroup) : [],
  );

  let toolbarEl: {
    focusSearch: (seed?: string) => void;
  } | null = $state(null);

  let resultTable: { focusResults: (whenCurrent: () => boolean) => Promise<void> } | null =
    $state(null);
  let searchFocusGeneration = 0;
  interface WindowSearchFocusRequest {
    requestId: string;
    sessionId: string;
    reason: "restore" | "untray";
  }

  function canFocusSearch(): boolean {
    return Boolean(
      currentVault &&
      !busy &&
      !escapeActionPending &&
      !isCommandSurfaceOpen() &&
      !isFileReloadBlocked() &&
      !isVaultClosePending(),
    );
  }

  let pendingOpenMinimize = $state<KdfPromptOwner | null>(null);
  const reviewedOpenWindows = new Map<string, symbol>();
  function handleOpenReady(owner: KdfPromptOwner): void {
    const live = new Set(get(vault.tabs).map((tab) => tab.sessionId));
    for (const id of reviewedOpenWindows.keys()) if (!live.has(id)) reviewedOpenWindows.delete(id);
    if (reviewedOpenWindows.get(owner.sessionId) === owner.epoch) return;
    reviewedOpenWindows.set(owner.sessionId, owner.epoch);
    if (
      isTauriRuntime() &&
      !isMobile() &&
      settings.general.minimizeAfterOpeningDatabase &&
      currentVaultSessionId === owner.sessionId &&
      vault.getSessionEpoch(owner.sessionId) === owner.epoch
    )
      pendingOpenMinimize = owner;
  }
  $effect(() => {
    const owner = pendingOpenMinimize;
    if (!owner) return;
    if (
      !settings.general.minimizeAfterOpeningDatabase ||
      currentVaultSessionId !== owner.sessionId ||
      vault.getSessionEpoch(owner.sessionId) !== owner.epoch
    ) {
      pendingOpenMinimize = null;
      return;
    }
    if (!canFocusSearch()) return;
    pendingOpenMinimize = null;
    void minimizeReviewedOpen(owner);
  });
  async function minimizeReviewedOpen(owner: KdfPromptOwner): Promise<void> {
    const view = sessionView.capture();
    if (!view || view.sessionId !== owner.sessionId) return;
    const current = (): boolean =>
      canFocusSearch() &&
      settings.general.minimizeAfterOpeningDatabase &&
      sessionView.isCurrent(view) &&
      vault.getSessionEpoch(owner.sessionId) === owner.epoch;
    try {
      await tick();
      await appSettings.flush(true);
      if (!current()) return;
      const token = await invoke<string | null>("prepare_open_window_minimize", {
        sessionId: owner.sessionId,
      });
      if (token && current())
        await invoke<boolean>("complete_open_window_minimize", {
          token,
          sessionId: owner.sessionId,
        });
    } catch {
      /* A failed optional window action keeps the opened database visible. */
    }
  }

  function handleQuickFindSubmit(): boolean {
    if (!settings.general.focusResultsAfterQuickFind || !canFocusSearch()) return false;
    const view = sessionView.capture();
    if (!view) return false;
    const epoch = vault.getSessionEpoch(view.sessionId);
    const query = search;
    const group = browseGroup;
    const advanced = advancedQuery;
    const capturedTagView = tagView;
    const revision = currentVault?.revision;
    const nativeQuickFind =
      isTauriRuntime() && !isTcatoOverlay && Boolean(query.trim()) && !advanced;
    const generation = ++searchFocusGeneration;
    const current = (): boolean =>
      generation === searchFocusGeneration &&
      canFocusSearch() &&
      sessionView.isCurrent(view) &&
      vault.getSessionEpoch(view.sessionId) === epoch &&
      search === query &&
      browseGroup === group &&
      advancedQuery === advanced &&
      tagView === capturedTagView &&
      (!nativeQuickFind || currentVault?.revision === revision) &&
      settings.general.focusResultsAfterQuickFind;
    void tick().then(async () => {
      if (!current()) return;
      // A submitted native search may still be debouncing or matching.
      if (nativeQuickFind && !(await quickFind.ready())) return;
      await tick();
      if (current()) return resultTable?.focusResults(current);
    });
    return true;
  }

  async function handleWindowSearchFocus(request: WindowSearchFocusRequest): Promise<void> {
    if (
      !request ||
      typeof request.requestId !== "string" ||
      typeof request.sessionId !== "string" ||
      (request.reason !== "restore" && request.reason !== "untray")
    )
      return;
    const enabled = (): boolean =>
      request.reason === "restore"
        ? settings.general.focusQuickFindOnRestore
        : settings.general.focusQuickFindOnUntray;
    if (!enabled() || !canFocusSearch() || currentVaultSessionId !== request.sessionId) return;
    const view = sessionView.capture();
    if (!view || view.sessionId !== request.sessionId) return;
    const epoch = vault.getSessionEpoch(view.sessionId);
    const generation = ++searchFocusGeneration;
    const current = (): boolean =>
      generation === searchFocusGeneration &&
      enabled() &&
      canFocusSearch() &&
      sessionView.isCurrent(view) &&
      currentVaultSessionId === request.sessionId &&
      vault.getSessionEpoch(view.sessionId) === epoch;
    await tick();
    if (!current()) return;
    try {
      const admitted = await invoke<boolean>("consume_window_search_focus", {
        requestId: request.requestId,
        sessionId: request.sessionId,
      });
      if (admitted && current() && document.hasFocus() && document.visibilityState === "visible")
        toolbarEl?.focusSearch();
    } catch {
      /* Optional focus never disrupts restoration. */
    }
  }

  type EntryParentNavigationTarget = {
    view: SessionViewToken;
    epoch: symbol | undefined;
    revision: number;
    root: VaultGroup;
    entryUuid: string;
    sourceCurrent: () => boolean;
  };

  function captureEntryParentNavigation(): EntryParentNavigationTarget | null {
    const view = sessionView.capture();
    const source = vault.get();
    const root = currentVault?.root;
    const entryUuid = selection.selectedEntry?.uuid;
    const revision = currentVault?.revision;
    if (
      !view ||
      !source ||
      !root ||
      !entryUuid ||
      revision === undefined ||
      !Number.isSafeInteger(revision) ||
      revision < 0 ||
      !planEntryParentNavigation(root, entryUuid, entryParentNavigationContext)
    )
      return null;
    return {
      view,
      epoch: vault.getSessionEpoch(view.sessionId),
      revision,
      root,
      entryUuid,
      sourceCurrent: () => vault.get() === source && currentVault?.root === root,
    };
  }

  function entryParentNavigationCurrent(target: EntryParentNavigationTarget | null): boolean {
    return (
      !!target &&
      !entryLocateDisposed &&
      sessionView.isCurrent(target.view) &&
      vault.getSessionEpoch(target.view.sessionId) === target.epoch &&
      currentVault?.root === target.root &&
      currentVault?.revision === target.revision &&
      target.sourceCurrent() &&
      selection.selectedEntry?.uuid === target.entryUuid &&
      !busy &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending()
    );
  }

  /** Menu, Ctrl+G and tree button share one captured navigation owner. */
  function locateEntryParentInTree(target: EntryParentNavigationTarget): void {
    if (!entryParentNavigationCurrent(target) || isCommandSurfaceOpen()) return;
    const plan = planEntryParentNavigation(
      target.root,
      target.entryUuid,
      entryParentNavigationContext,
    );
    if (!plan) return;
    const request = ++entryLocateRequest;
    const query = search;
    const advanced = advancedQuery;
    entryFilterOwner = {};
    selectedGroup = plan.selectedGroupUuid;
    browseGroup = plan.groupUuid;
    tagView = null;
    // A fresh null-to-ID transition also reveals after repeated full collapse.
    revealGroupUuid = null;
    requestAnimationFrame(() => {
      if (
        request !== entryLocateRequest ||
        !entryParentNavigationCurrent(target) ||
        selectedGroup !== plan.selectedGroupUuid ||
        browseGroup !== plan.groupUuid ||
        search !== query ||
        advancedQuery !== advanced ||
        tagView !== null ||
        isCommandSurfaceOpen()
      )
        return;
      revealGroupUuid = plan.groupUuid;
    });
    flash(t(settings.general.language, "page.locatedGroup"));
  }

  function locateSelectedInTree(): void {
    const target = captureEntryParentNavigation();
    if (target) locateEntryParentInTree(target);
  }

  /** Page-owned command surfaces, plus dialogs owned by child components. */
  function isCommandSurfaceOpen(options: { allowToolbarMenu?: boolean } = {}): boolean {
    return Boolean(
      isAnyModalOpen() ||
      editor.editorOpen ||
      groupModalOpen ||
      groupIconDialogUuid ||
      groupAutoTypeUuid ||
      groupMetaUuid ||
      groupPropertiesDraft ||
      reportOpen ||
      confirmState ||
      duplicationDraft ||
      groupDuplicationDraft ||
      entryTagDraft ||
      pendingEntryTagTarget ||
      pendingEntryQuickEditTarget ||
      pendingEntryPreviousParentTarget ||
      entryMoveGroupDraft ||
      entryColorDraft ||
      entryIconDraft ||
      customIconDraft ||
      entryMenu ||
      blankMenu ||
      (toolbarMenu !== null && !options.allowToolbarMenu) ||
      columnMenu !== null ||
      advancedSearchOpen ||
      autotypePick !== null ||
      remoteConflict !== null ||
      emergencyExportOpen ||
      xmlExportDraft !== null ||
      kdbxExportDraft !== null ||
      remoteUploadDraft !== null ||
      dbMetaOpen ||
      dbSettingsOpen ||
      similarOpen ||
      expiredOpen ||
      largeOpen ||
      timelineOpen ||
      historyEventsDraft !== null ||
      databaseChangesDraft !== null ||
      hibpOpen ||
      faviconDialog !== null ||
      maintenancePrompt !== null ||
      importStatus !== null ||
      lastPassCsvPrompt !== null,
    );
  }

  let escapeActionPending = false;

  async function handleEscapeAction(): Promise<void> {
    const action = settings.general.escapeAction;
    if (action === "none") return;
    escapeActionPending = true;
    try {
      if (action === "lock") {
        if (currentVault) await handleLock();
      } else if (!isTauriRuntime() || isMobile()) {
        flash(t(settings.general.language, "page.windowActionDesktop"), "error");
      } else {
        await invoke("perform_window_action", { action });
      }
    } catch {
      flash(t(settings.general.language, "page.windowActionFailed"), "error");
    } finally {
      escapeActionPending = false;
    }
  }

  /** Bubble phase lets the focused control cancel its edit/listbox first. */
  function handleEscapeKeydown(event: KeyboardEvent): void {
    if (
      event.key !== "Escape" ||
      event.defaultPrevented ||
      event.ctrlKey ||
      event.altKey ||
      event.shiftKey ||
      event.metaKey ||
      event.isComposing ||
      event.repeat ||
      isTcatoOverlay ||
      $activeContextMenu !== null ||
      $fileReloadApplying ||
      busy ||
      escapeActionPending ||
      isVaultClosePending() ||
      isCommandSurfaceOpen() ||
      isFileReloadBlocked()
    )
      return;
    // The standalone unlock fields own their credential draft. Main-window
    // quick search is an ordinary control, as in KeePass, and permits locking.
    const target = event.target as HTMLElement | null;
    if (
      !currentVault &&
      target &&
      (target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName))
    )
      return;
    event.preventDefault();
    void handleEscapeAction();
  }

  /** Dispatch recorded app shortcuts; skipped while typing or modals are open. */
  function handleShortcutKeydown(event: KeyboardEvent): void {
    if ($fileReloadApplying) {
      event.preventDefault();
      return;
    }
    if (event.defaultPrevented || isTcatoOverlay || !currentVault || $activeContextMenu !== null)
      return;
    // Close the group icon picker with Escape (mirrors the group modal input).
    if (event.key === "Escape") {
      if (groupIconDialogUuid && !groupIconSaving) {
        event.preventDefault();
        groupIconDialogUuid = null;
        groupIconDraft = null;
      }
      return;
    }
    // Holding a key fires repeats: never dispatch the same shortcut twice, and
    // never start a second action while another (import/favicon/save) is running.
    if (event.repeat || busy) return;
    // Any open modal blocks global shortcuts. The explicit state list below
    // covers page-owned surfaces; the escape stack also covers dialogs owned
    // by child components (entry detail's history/attachment previews, dialogs
    // opened inside the editor, …) that this handler cannot see.
    if (isCommandSurfaceOpen()) return;
    const target = event.target as HTMLElement | null;
    if (
      target &&
      (target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName))
    ) {
      return;
    }
    const shortcuts = effectiveShortcuts(get(appSettings).keyboard.shortcuts);
    if (event.key === "Delete" && !event.ctrlKey && !event.altKey && !event.metaKey) {
      if (currentVault.readOnly) return;
      // Tree focus targets the selected group; list/detail focus targets entries.
      if (target?.closest(".group-tree")) {
        if (!selectedGroup) return;
        askDeleteGroup(selectedGroup, event.shiftKey);
      } else if (selection.selectedUuids.size > 1) {
        askDeleteEntries(event.shiftKey);
      } else if (selection.selectedEntry) {
        askDeleteEntry(selection.selectedEntry, event.shiftKey);
      } else return;
      event.preventDefault();
      return;
    }
    if (
      dispatchShortcut(event, shortcuts, {
        duplicate: () => openEntryDuplication(),
        save: () => void handleSave(),
        lock: () => void handleLock(),
        edit: () => {
          if (selection.selectedEntry) openEditEntry(selection.selectedEntry);
        },
        "copy-password": () => {
          if (selection.selectedEntry) void copyEntryPassword(selection.selectedEntry);
        },
        autotype: () => {
          if (selection.selectedEntry && selection.selectedUuids.size === 1)
            void runAutoType(selection.selectedEntry);
        },
        "autotype-password": () => {
          if (selection.selectedEntry && selection.selectedUuids.size === 1)
            void runAutoType(selection.selectedEntry, AUTOTYPE_PASSWORD_SEQUENCE);
        },
        "new-entry": () => editor.openCreate(),
        "focus-search": () => toolbarEl?.focusSearch(),
        "global-search": () => {
          entryFilterOwner = {};
          browseGroup = null;
          selectedGroup = null;
          tagView = null;
          expiryView = null;
          entryReportView = null;
          toolbarEl?.focusSearch();
        },
        "clear-search": () => {
          entryFilterOwner = {};
          search = "";
          tagView = null;
          expiryView = null;
          entryReportView = null;
        },
        "locate-in-tree": locateSelectedInTree,
      })
    )
      return;
    // Type-to-search: a plain printable character (no shortcut, no modifier)
    // focuses the search box and seeds the character so it is not lost.
    if (
      settings.general.focusSearchOnType &&
      toolbarEl &&
      !event.ctrlKey &&
      !event.altKey &&
      !event.metaKey &&
      event.key.length === 1 &&
      !target?.closest(
        'button, a[href], input, select, textarea, [role="button"], [role="link"], [contenteditable="true"], [contenteditable=""]',
      )
    ) {
      event.preventDefault();
      entryFilterOwner = {};
      toolbarEl.focusSearch(event.key);
    }
  }

  /** Collect the fully-populated entries behind the current selection. */
  function collectSelectedEntries(): VaultEntry[] {
    return allEntries.filter((entry) => selection.selectedUuids.has(entry.uuid));
  }

  function entryTagOwnerCurrent(target: EntryTagTarget): boolean {
    return (
      sessionView.isCurrent(target.view) &&
      vault.getSessionEpoch(target.view.sessionId) === target.epoch
    );
  }

  function entryTagTargetCurrent(target: EntryTagTarget): boolean {
    return entryTagOwnerCurrent(target) && currentVault?.revision === target.revision;
  }

  function entryTagModel(target: EntryTagTarget) {
    if (!entryTagTargetCurrent(target) || !target.uuids.length || target.uuids.length > 10_000)
      return null;
    const ids = new Set(target.uuids);
    const entries = allEntries.filter((entry) => ids.has(entry.uuid));
    if (entries.length !== ids.size) return null;
    return buildEntryTagMenuModel(tagViewIndex?.tags ?? null, entries);
  }

  function canMutateEntryTags(): boolean {
    return (
      isTauriRuntime() &&
      !!currentVault &&
      !currentVault.readOnly &&
      !busy &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending()
    );
  }

  function customIconSourceCurrent(draft: CustomIconDraft, revision: number): boolean {
    return (
      customIconDraft === draft &&
      entryTagOwnerCurrent(draft) &&
      currentVault?.revision === revision &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending()
    );
  }

  async function loadIconPickerPreviews(
    draft: IconPickerDraft,
    kind: "entry" | "group",
  ): Promise<void> {
    if (!isTauriRuntime()) return;
    const admitted = (): boolean =>
      (kind === "entry" ? entryIconDraft === draft : groupIconDraft === draft) &&
      entryTagTargetCurrent(draft) &&
      canMutateGroupIcons();
    if (!admitted()) return;
    draft.previewLoading = true;
    draft.previewError = "";
    try {
      const previews = await vault.callInSession(draft.view.sessionId, () =>
        vault.getCustomIconPreviews(draft.revision, admitted),
      );
      if (!admitted()) return;
      draft.customIcons = { ...previews.icons };
      draft.previewUnavailable = previews.unavailable.length;
    } catch {
      if (admitted()) {
        draft.customIcons = null;
        draft.previewError = t(settings.general.language, "entryQuickEdit.iconsUnavailable");
      }
    } finally {
      if ((kind === "entry" ? entryIconDraft : groupIconDraft) === draft)
        draft.previewLoading = false;
    }
  }

  async function loadCustomIcons(draft: CustomIconDraft): Promise<void> {
    const revision = draft.revision;
    if (!customIconSourceCurrent(draft, revision)) return;
    const request = ++draft.request;
    draft.loading = true;
    draft.error = "";
    try {
      const catalog = await vault.callInSession(draft.view.sessionId, () =>
        vault.getCustomIconCatalog(
          revision,
          () => customIconSourceCurrent(draft, revision) && draft.request === request,
        ),
      );
      if (!customIconSourceCurrent(draft, revision) || draft.request !== request) return;
      draft.catalog = catalog;
      const previews = await vault.callInSession(draft.view.sessionId, () =>
        vault.getCustomIconPreviews(
          revision,
          () => customIconSourceCurrent(draft, revision) && draft.request === request,
        ),
      );
      if (!customIconSourceCurrent(draft, revision) || draft.request !== request) return;
      if (previews.token !== catalog.token) throw new Error("ICON_MANAGEMENT_CANCELLED");
      draft.customIcons = { ...previews.icons };
      draft.previewUnavailable = previews.unavailable.length;
    } catch (error) {
      if (customIconSourceCurrent(draft, revision) && draft.request === request) {
        draft.catalog = null;
        draft.error = t(settings.general.language, "customIcons.failed", { e: String(error) });
      }
    } finally {
      if (customIconDraft === draft && draft.request === request) draft.loading = false;
    }
  }

  function openCustomIcons(
    target: NonNullable<typeof entryIconDraft>,
    icon: EntryIconSelection | null,
  ): void {
    if (entryIconDraft !== target || !entryTagTargetCurrent(target) || !canMutateEntryTags())
      return;
    entryIconDraft = null;
    customIconDraft = {
      ...target,
      uuids: [...target.uuids],
      returnTo: "entry",
      returnIcon: { ...(icon ?? target.icon) },
      catalog: null,
      customIcons: target.customIcons ? { ...target.customIcons } : null,
      previewUnavailable: target.previewUnavailable,
      loading: false,
      busy: false,
      error: "",
      request: 0,
      selectUuid: null,
    };
    // Use the actual reactive draft identity, rather than its pre-proxy input.
    void loadCustomIcons(customIconDraft);
  }

  function closeCustomIcons(draft: CustomIconDraft): void {
    if (customIconDraft !== draft || draft.busy) return;
    customIconDraft = null;
    if (draft.returnTo === "group") {
      if (
        !draft.groupUuid ||
        !entryTagOwnerCurrent(draft) ||
        !currentVault ||
        !canMutateGroupIcons()
      )
        return;
      const group = treeIndex?.groupByUuid.get(draft.groupUuid);
      if (!group) return;
      const reusable = !draft.loading && draft.catalog?.revision === currentVault.revision;
      const icons = buildEntryCustomIconChoices(reusable ? draft.customIcons : null);
      const wanted = draft.returnIcon;
      const icon: EntryIconSelection =
        wanted.kind === "builtIn" ||
        Object.keys(currentVault.customIcons ?? {}).some(
          (uuid) => uuid.toLowerCase() === wanted.uuid.toLowerCase(),
        )
          ? { ...wanted }
          : group.customIcon
            ? { kind: "custom", uuid: group.customIcon }
            : { kind: "builtIn", index: group.icon ?? 48 };
      groupIconDraft = {
        view: draft.view,
        epoch: draft.epoch,
        revision: currentVault.revision,
        uuids: [],
        uuid: draft.groupUuid,
        icon,
        useDefault: draft.returnDefault ?? false,
        customIcons:
          icons === null ? null : Object.fromEntries(icons.map((value) => [value.uuid, value.url])),
        previewLoading: !reusable,
        previewUnavailable: reusable ? draft.previewUnavailable : 0,
        previewError: "",
      };
      groupIconDialogUuid = draft.groupUuid;
      groupIconSaving = false;
      if (!reusable) void loadIconPickerPreviews(groupIconDraft, "group");
      return;
    }
    if (draft.returnTo !== "entry") return;
    if (
      !entryTagOwnerCurrent(draft) ||
      !currentVault ||
      !canMutateEntryTags() ||
      !draft.uuids.every((uuid) => allEntries.some((entry) => entry.uuid === uuid))
    )
      return;
    const first = allEntries.find((entry) => entry.uuid === draft.uuids[0]);
    if (!first) return;
    const reusable = !draft.loading && draft.catalog?.revision === currentVault.revision;
    const icons = buildEntryCustomIconChoices(reusable ? draft.customIcons : null);
    const wanted = draft.returnIcon;
    const icon: EntryIconSelection =
      wanted.kind === "builtIn" ||
      Object.keys(currentVault.customIcons ?? {}).some(
        (uuid) => uuid.toLowerCase() === wanted.uuid.toLowerCase(),
      )
        ? { ...wanted }
        : first.customIcon
          ? { kind: "custom", uuid: first.customIcon }
          : { kind: "builtIn", index: first.icon ?? 0 };
    entryIconDraft = {
      view: draft.view,
      epoch: draft.epoch,
      revision: currentVault.revision,
      uuids: [...draft.uuids],
      icon,
      customIcons:
        icons === null ? null : Object.fromEntries(icons.map((value) => [value.uuid, value.url])),
      previewLoading: !reusable,
      previewUnavailable: reusable ? draft.previewUnavailable : 0,
      previewError: "",
    };
    if (!reusable) void loadIconPickerPreviews(entryIconDraft, "entry");
  }

  function openStandaloneCustomIcons(): void {
    if (
      !isTauriRuntime() ||
      !currentVault ||
      busy ||
      $fileReloadApplying ||
      isFileReloadBlocked() ||
      isVaultClosePending() ||
      isCommandSurfaceOpen()
    )
      return;
    const view = sessionView.capture();
    if (!view || view.sessionId !== currentVaultSessionId) return;
    customIconDraft = {
      view,
      epoch: vault.getSessionEpoch(view.sessionId),
      revision: currentVault.revision,
      uuids: [],
      returnTo: "standalone",
      returnIcon: { kind: "builtIn", index: 0 },
      catalog: null,
      customIcons: null,
      loading: false,
      busy: false,
      previewUnavailable: 0,
      error: "",
      request: 0,
      selectUuid: null,
    };
    void loadCustomIcons(customIconDraft);
  }

  async function mutateCustomIconDraft(
    draft: CustomIconDraft,
    source: CustomIconCatalog,
    action: { kind: "rename"; uuid: string; name: string } | { kind: "delete"; uuids: string[] },
  ): Promise<void> {
    if (
      draft.busy ||
      draft.loading ||
      draft.catalog !== source ||
      !canMutateEntryTags() ||
      !customIconSourceCurrent(draft, source.revision)
    )
      return;
    const change =
      action.kind === "delete" ? { ...action, uuids: [...action.uuids] } : { ...action };
    const ownedOperation = busyOperations.begin();
    draft.busy = true;
    draft.error = "";
    busy = true;
    try {
      const admitted = (): boolean =>
        draft.catalog === source && customIconSourceCurrent(draft, source.revision);
      const result = await vault.callInSession(draft.view.sessionId, () =>
        change.kind === "rename"
          ? vault.renameCustomIcon(change.uuid, change.name, source, admitted)
          : vault.deleteCustomIcons(change.uuids, source, admitted),
      );
      if (customIconDraft !== draft || !entryTagOwnerCurrent(draft)) return;
      draft.revision = result.state.revision;
      draft.catalog = null;
      if (selection.selectedEntry)
        selection.selectedEntry = findEntryByUuid(result.state, selection.selectedEntry.uuid);
      flash(
        t(
          settings.general.language,
          result.changed ? "customIcons.done" : "entryQuickEdit.unchanged",
          { count: result.changed },
        ),
      );
      await loadCustomIcons(draft);
    } catch (error) {
      if (customIconDraft === draft && entryTagOwnerCurrent(draft))
        draft.error = t(settings.general.language, "customIcons.failed", { e: String(error) });
    } finally {
      if (customIconDraft === draft) draft.busy = false;
      if (entryTagOwnerCurrent(draft) && busyOperations.isCurrent(ownedOperation)) busy = false;
    }
  }

  async function customIconFileDraft(
    draft: CustomIconDraft,
    source: CustomIconCatalog,
    action: { kind: "import" } | { kind: "export"; uuids: string[] },
  ): Promise<void> {
    if (
      !isTauriRuntime() ||
      !currentVault ||
      busy ||
      draft.busy ||
      draft.loading ||
      draft.catalog !== source ||
      !customIconSourceCurrent(draft, source.revision) ||
      (action.kind === "import" && currentVault.readOnly)
    )
      return;
    const selected = action.kind === "export" ? [...new Set(action.uuids)] : [];
    const icons = selected.map((uuid) => source.icons.find((row) => row.uuid === uuid));
    if (
      action.kind === "export" &&
      (!selected.length || icons.some((row) => !row) || (isMobile() && selected.length !== 1))
    )
      return;
    const ownedOperation = busyOperations.begin();
    const admitted = (): boolean =>
      draft.catalog === source &&
      customIconSourceCurrent(draft, source.revision) &&
      (action.kind === "export" || !currentVault?.readOnly);
    draft.busy = true;
    draft.error = "";
    busy = true;
    try {
      if (action.kind === "import") {
        const files = await pickCustomIconFiles();
        if (!admitted() || !files?.length) return;
        const result = await vault.callInSession(draft.view.sessionId, () =>
          vault.importCustomIcons(files, source, admitted),
        );
        if (customIconDraft !== draft || !entryTagOwnerCurrent(draft)) return;
        draft.revision = result.state.revision;
        draft.catalog = null;
        draft.selectUuid = result.uuids[0] ?? null;
        if (draft.selectUuid) {
          draft.returnIcon = { kind: "custom", uuid: draft.selectUuid };
          draft.returnDefault = false;
        }
        if (selection.selectedEntry)
          selection.selectedEntry = findEntryByUuid(result.state, selection.selectedEntry.uuid);
        flash(t(settings.general.language, "customIcons.imported", { count: result.uuids.length }));
        await loadCustomIcons(draft);
      } else {
        const destination = await pickCustomIconExportDestination(
          icons.map((row) => row?.name ?? null),
          t(settings.general.language, "customIcons.exportName"),
        );
        if (!admitted() || !destination) return;
        const result = await vault.callInSession(draft.view.sessionId, () =>
          vault.exportCustomIcons(selected, destination, source, admitted),
        );
        if (!admitted()) return;
        if (result.failed)
          draft.error = t(settings.general.language, "customIcons.exportPartial", {
            count: result.exported,
            failed: result.failed,
          });
        else
          flash(t(settings.general.language, "customIcons.exported", { count: result.exported }));
      }
    } catch (error) {
      if (customIconDraft === draft && entryTagOwnerCurrent(draft))
        draft.error = t(settings.general.language, "customIcons.failed", { e: String(error) });
    } finally {
      if (customIconDraft === draft) draft.busy = false;
      if (entryTagOwnerCurrent(draft) && busyOperations.isCurrent(ownedOperation)) busy = false;
    }
  }

  function handleEntryTagMenuAction(id: string, target: EntryTagTarget): void {
    if (!canMutateEntryTags() || !entryTagTargetCurrent(target)) return;
    const captured: EntryTagTarget = { ...target, uuids: [...target.uuids] };
    if (id === "entry-tag-new") {
      if (captured.uuids.length && captured.uuids.length <= 10_000) entryTagDraft = captured;
      return;
    }
    const action = resolveEntryTagAction(entryTagModel(captured), id);
    if (action) void runEntryTagMutation(captured, [action.name], action.operation);
  }

  function entryPreviousParentPlan(target: EntryPreviousParentTarget) {
    if (
      !target.sourceRoot ||
      !target.sourceCurrent() ||
      !entryTagTargetCurrent(target) ||
      currentVault?.root !== target.sourceRoot
    )
      return null;
    return planEntriesPreviousParent(target.sourceRoot, target.uuids, entryPreviousParentContext);
  }

  function entryMoveGroupTargetCurrent(target: EntryPreviousParentTarget): boolean {
    return (
      !entryPreviousParentDisposed &&
      !!target.sourceRoot &&
      target.sourceCurrent() &&
      entryTagTargetCurrent(target) &&
      currentVault?.root === target.sourceRoot &&
      currentVault?.readOnly === false &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending()
    );
  }

  function entryMoveGroupTargets(target: EntryPreviousParentTarget): ReadonlySet<string> | null {
    if (!target.sourceRoot || !entryMoveGroupTargetCurrent(target)) return null;
    return availableEntryMoveGroupTargets(target.sourceRoot, target.uuids, entryReorderContext);
  }

  function openEntryMoveGroup(target: EntryPreviousParentTarget): void {
    if (
      !canMutateEntryTags() ||
      isMobile() ||
      isCommandSurfaceOpen() ||
      !target.sourceRoot ||
      !entryMoveGroupTargetCurrent(target)
    )
      return;
    const groups = buildEntryMoveGroupChoices(
      target.sourceRoot,
      target.uuids,
      t(settings.general.language, "page.root"),
      t(settings.general.language, "entryMoveGroup.unnamed"),
      entryReorderContext,
    );
    if (!groups) {
      flash(t(settings.general.language, "entryMoveGroup.targetsUnavailable"), "error");
      return;
    }
    if (!groups.length) return;
    const status = $state({ busy: false, error: "" });
    entryMoveGroupDraft = { ...target, uuids: [...target.uuids], groups, status };
  }

  async function confirmEntryMoveGroup(
    draft: EntryMoveGroupDraft,
    groupUuid: string,
  ): Promise<void> {
    if (
      entryMoveGroupDraft !== draft ||
      draft.status.busy ||
      !canMutateEntryTags() ||
      isMobile() ||
      !draft.sourceRoot ||
      !entryMoveGroupTargetCurrent(draft) ||
      !draft.groups.some((group) => group.uuid === groupUuid)
    )
      return;
    const plan = planEntriesMoveToGroup(
      draft.sourceRoot,
      draft.uuids,
      groupUuid,
      entryReorderContext,
    );
    if (!plan || !plan.changed) return;
    draft.status.busy = true;
    draft.status.error = "";
    pendingEntryPreviousParentTarget = draft;
    const operation = busyOperations.begin();
    busy = true;
    const ownerCurrent = (): boolean =>
      !entryPreviousParentDisposed &&
      entryMoveGroupDraft === draft &&
      pendingEntryPreviousParentTarget === draft &&
      busyOperations.isCurrent(operation) &&
      entryTagOwnerCurrent(draft);
    const whenCurrent = (): boolean => ownerCurrent() && entryMoveGroupTargetCurrent(draft);
    try {
      const result = await vault.callInSession(draft.view.sessionId, () =>
        vault.moveEntriesToGroup(plan.selected, groupUuid, draft.revision, whenCurrent),
      );
      const published = vault.get();
      const publishedRoot = currentVault?.root;
      if (
        !ownerCurrent() ||
        published !== result.state ||
        !publishedRoot ||
        currentVault?.readOnly ||
        currentVault?.revision !== draft.revision + 1 ||
        result.changed !== plan.changed ||
        $fileReloadApplying ||
        isFileReloadBlocked() ||
        isVaultClosePending()
      )
        return;
      const selectedUuid = selection.selectedEntry?.uuid;
      if (selectedUuid) selection.selectedEntry = findEntryIn(publishedRoot, selectedUuid);
      entryMoveGroupDraft = null;
      flash(t(settings.general.language, "groupflow.moved", { n: result.changed }));
    } catch (error) {
      if (whenCurrent())
        draft.status.error = t(settings.general.language, "groupflow.moveFailed", {
          e: String(error),
        });
    } finally {
      if (pendingEntryPreviousParentTarget === draft) pendingEntryPreviousParentTarget = null;
      draft.status.busy = false;
      if (
        !entryPreviousParentDisposed &&
        entryTagOwnerCurrent(draft) &&
        busyOperations.isCurrent(operation)
      )
        busy = false;
    }
  }

  function entryReorderTargetCurrent(target: EntryReorderTarget): boolean {
    return (
      !entryPreviousParentDisposed &&
      !!target.sourceRoot &&
      target.sourceCurrent() &&
      entryTagTargetCurrent(target) &&
      currentVault?.root === target.sourceRoot &&
      (databaseOrder && !entryReportView) === target.databaseOrder &&
      sortCol === target.sortCol &&
      sortDir === target.sortDir
    );
  }

  async function reorderEntries(target: EntryReorderTarget, movement: EntryReorder): Promise<void> {
    if (
      !canMutateEntryTags() ||
      isMobile() ||
      isCommandSurfaceOpen() ||
      !entryReorderTargetCurrent(target) ||
      !target.sourceRoot
    )
      return;
    const plan = planEntriesReorder(target.sourceRoot, target.uuids, movement, entryReorderContext);
    if (!plan || !plan.changed) return;
    if (!target.databaseOrder) {
      // KeePass first deactivates column sorting, then requires another action.
      if (
        window.confirm(t(settings.general.language, "entryReorder.sortingConfirm")) &&
        canMutateEntryTags() &&
        !isCommandSurfaceOpen() &&
        entryReorderTargetCurrent(target)
      ) {
        entryFilterOwner = {};
        entryReportView = null;
        databaseOrder = true;
        flash(t(settings.general.language, "entryReorder.sortingDisabled"));
      }
      return;
    }
    const captured: EntryReorderTarget = { ...target, uuids: [...plan.selected] };
    // Both entry rearrangement paths share this exclusive source-owned slot.
    pendingEntryPreviousParentTarget = captured;
    const operation = busyOperations.begin();
    busy = true;
    const ownerCurrent = (): boolean =>
      !entryPreviousParentDisposed &&
      pendingEntryPreviousParentTarget === captured &&
      busyOperations.isCurrent(operation) &&
      entryTagOwnerCurrent(captured);
    const whenCurrent = (): boolean =>
      ownerCurrent() &&
      entryReorderTargetCurrent(captured) &&
      currentVault?.readOnly === false &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending();
    try {
      const result = await vault.callInSession(captured.view.sessionId, () =>
        vault.reorderEntries(captured.uuids, movement, captured.revision, whenCurrent),
      );
      const published = vault.get();
      const publishedRoot = currentVault?.root;
      if (
        !ownerCurrent() ||
        published !== result.state ||
        !publishedRoot ||
        currentVault?.readOnly ||
        currentVault?.revision !== captured.revision + 1 ||
        result.changed !== plan.changed ||
        databaseOrder !== captured.databaseOrder ||
        sortCol !== captured.sortCol ||
        sortDir !== captured.sortDir ||
        $fileReloadApplying ||
        isFileReloadBlocked() ||
        isVaultClosePending()
      )
        return;
      const selectedUuid = selection.selectedEntry?.uuid;
      if (selectedUuid) selection.selectedEntry = findEntryIn(publishedRoot, selectedUuid);
      flash(t(settings.general.language, "entryReorder.done", { count: result.changed }));
    } catch (error) {
      if (whenCurrent())
        flash(t(settings.general.language, "entryReorder.failed", { e: String(error) }), "error");
    } finally {
      if (pendingEntryPreviousParentTarget === captured) pendingEntryPreviousParentTarget = null;
      if (
        !entryPreviousParentDisposed &&
        entryTagOwnerCurrent(captured) &&
        busyOperations.isCurrent(operation)
      )
        busy = false;
    }
  }

  async function moveEntriesPreviousParent(target: EntryPreviousParentTarget): Promise<void> {
    if (!canMutateEntryTags() || isMobile() || isCommandSurfaceOpen()) return;
    const plan = entryPreviousParentPlan(target);
    if (!plan) return;
    const captured = { ...target, uuids: plan.map((move) => move.uuid) };
    pendingEntryPreviousParentTarget = captured;
    const operation = busyOperations.begin();
    busy = true;
    const ownerCurrent = (): boolean =>
      !entryPreviousParentDisposed &&
      pendingEntryPreviousParentTarget === captured &&
      busyOperations.isCurrent(operation) &&
      entryTagOwnerCurrent(captured);
    const whenCurrent = (): boolean =>
      ownerCurrent() &&
      captured.sourceCurrent() &&
      currentVault?.root === captured.sourceRoot &&
      !currentVault.readOnly &&
      currentVault.revision === captured.revision &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending();
    try {
      const result = await vault.callInSession(captured.view.sessionId, () =>
        vault.moveEntriesPreviousParent(captured.uuids, captured.revision, whenCurrent),
      );
      const published = vault.get();
      const publishedRoot = currentVault?.root;
      if (
        !ownerCurrent() ||
        published !== result.state ||
        !publishedRoot ||
        currentVault?.readOnly ||
        currentVault?.revision !== captured.revision + 1 ||
        result.changed !== plan.length ||
        $fileReloadApplying ||
        isFileReloadBlocked() ||
        isVaultClosePending()
      )
        return;
      // Refresh whichever entry is selected now; preserve browse/search and selection IDs.
      const selectedUuid = selection.selectedEntry?.uuid;
      if (selectedUuid) selection.selectedEntry = findEntryIn(publishedRoot, selectedUuid);
      flash(t(settings.general.language, "groupflow.moved", { n: result.changed }));
    } catch (error) {
      if (whenCurrent())
        flash(t(settings.general.language, "groupflow.moveFailed", { e: String(error) }), "error");
    } finally {
      if (pendingEntryPreviousParentTarget === captured) pendingEntryPreviousParentTarget = null;
      if (
        !entryPreviousParentDisposed &&
        entryTagOwnerCurrent(captured) &&
        busyOperations.isCurrent(operation)
      )
        busy = false;
    }
  }

  type EntryQuickEdit =
    | { kind: "expiry"; action: EntryExpiryAction }
    | { kind: "color"; color: string | null }
    | { kind: "icon"; selection: EntryIconSelection };
  async function runEntryQuickEdit(target: EntryTagTarget, action: EntryQuickEdit): Promise<void> {
    if (!canMutateEntryTags() || !entryTagTargetCurrent(target)) return;
    const captured = { ...target, uuids: [...target.uuids] };
    const change =
      action.kind === "icon" ? { ...action, selection: { ...action.selection } } : { ...action };
    entryColorDraft = null;
    entryIconDraft = null;
    pendingEntryQuickEditTarget = captured;
    const ownedOperation = busyOperations.begin();
    busy = true;
    try {
      const admitted = (): boolean =>
        pendingEntryQuickEditTarget === captured &&
        entryTagTargetCurrent(captured) &&
        !$fileReloadApplying &&
        !isFileReloadBlocked() &&
        !isVaultClosePending();
      const result = await vault.callInSession(captured.view.sessionId, () =>
        change.kind === "expiry"
          ? vault.setEntriesExpiry(captured.uuids, change.action, captured.revision, admitted)
          : change.kind === "color"
            ? vault.setEntriesColor(captured.uuids, change.color, captured.revision, admitted)
            : vault.setEntriesIcon(captured.uuids, change.selection, captured.revision, admitted),
      );
      if (pendingEntryQuickEditTarget !== captured || !entryTagOwnerCurrent(captured)) return;
      if (change.kind === "color") {
        // Official color quick edits deselect so the row color is visible.
        selection.selectedUuids = new Set();
        selection.selectedEntry = null;
        selection.selectionAnchor = null;
      } else {
        const selected = selection.selectedEntry?.uuid;
        if (selected) selection.selectedEntry = findEntryByUuid(result.state, selected);
      }
      flash(
        t(
          settings.general.language,
          result.changed ? "entryQuickEdit.done" : "entryQuickEdit.unchanged",
          { count: result.changed },
        ),
      );
    } catch (error) {
      if (pendingEntryQuickEditTarget === captured && entryTagOwnerCurrent(captured))
        flash(t(settings.general.language, "entryQuickEdit.failed", { e: String(error) }), "error");
    } finally {
      if (pendingEntryQuickEditTarget === captured) pendingEntryQuickEditTarget = null;
      if (entryTagOwnerCurrent(captured) && busyOperations.isCurrent(ownedOperation)) busy = false;
    }
  }

  async function runEntryTagMutation(
    target: EntryTagTarget,
    tags: string[],
    operation: EntryTagOperation,
  ): Promise<void> {
    if (!canMutateEntryTags() || !entryTagTargetCurrent(target)) return;
    entryTagDraft = null;
    pendingEntryTagTarget = target;
    const ownedOperation = busyOperations.begin();
    busy = true;
    try {
      const result = await vault.callInSession(target.view.sessionId, () =>
        vault.mutateEntryTags(
          target.uuids,
          tags,
          operation,
          target.revision,
          () =>
            pendingEntryTagTarget === target &&
            entryTagTargetCurrent(target) &&
            !$fileReloadApplying &&
            !isFileReloadBlocked() &&
            !isVaultClosePending(),
        ),
      );
      if (pendingEntryTagTarget !== target || !entryTagOwnerCurrent(target)) return;
      const selected = selection.selectedEntry?.uuid;
      if (selected) selection.selectedEntry = findEntryByUuid(result.state, selected);
      flash(
        t(settings.general.language, result.changed ? "entryTags.done" : "entryTags.unchanged", {
          count: result.changed,
        }),
      );
    } catch (error) {
      if (pendingEntryTagTarget === target && entryTagOwnerCurrent(target))
        flash(t(settings.general.language, "entryTags.failed", { e: String(error) }), "error");
    } finally {
      if (pendingEntryTagTarget === target) pendingEntryTagTarget = null;
      if (entryTagOwnerCurrent(target) && busyOperations.isCurrent(ownedOperation)) busy = false;
    }
  }

  function openEntryDuplication(entry?: VaultEntry): void {
    if (
      !isTauriRuntime() ||
      !currentVault ||
      currentVault.readOnly ||
      busy ||
      $fileReloadApplying ||
      isVaultClosePending() ||
      isFileReloadBlocked() ||
      duplicationDraft
    )
      return;
    const view = sessionView.capture();
    if (!view) return;
    const uuids =
      entry && selection.selectedUuids.size <= 1
        ? [entry.uuid]
        : collectSelectedEntries().map((value) => value.uuid);
    if (uuids.length === 0) return;
    duplicationDraft = { view, uuids };
  }

  async function confirmEntryDuplication(options: EntryDuplicationSettings): Promise<void> {
    const draft = duplicationDraft;
    if (
      !draft ||
      !sessionView.isCurrent(draft.view) ||
      busy ||
      currentVault?.readOnly ||
      $fileReloadApplying ||
      isVaultClosePending()
    )
      return;
    duplicationDraft = null;
    const operation = busyOperations.begin();
    busy = true;
    try {
      appSettings.updateDatabase("duplication", { ...options });
      const result = await vault.callInSession(draft.view.sessionId, () =>
        vault.duplicateEntries(draft.uuids),
      );
      if (!sessionView.isCurrent(draft.view)) return;
      const created = result.uuids
        .map((uuid) => findEntryByUuid(result.state, uuid))
        .filter((entry): entry is VaultEntry => entry !== null);
      selection.selectedUuids = new Set(created.map((entry) => entry.uuid));
      selection.selectedEntry = created[0] ?? null;
      selection.selectionAnchor = null;
      flash(t(settings.general.language, "duplication.done", { count: created.length }));
    } catch (e) {
      if (sessionView.isCurrent(draft.view))
        flash(t(settings.general.language, "duplication.failed", { e: String(e) }), "error");
    } finally {
      if (sessionView.isCurrent(draft.view) && busyOperations.isCurrent(operation)) busy = false;
    }
  }

  function groupDuplicationSourceCurrent(draft: GroupDuplicationDraft): boolean {
    return (
      !groupDuplicationDisposed &&
      sessionView.isCurrent(draft.view) &&
      currentVaultEpoch === draft.epoch &&
      !!currentVault &&
      currentVault.root === draft.root &&
      currentVault.revision === draft.revision &&
      !currentVault.readOnly &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending()
    );
  }

  function openGroupDuplication(uuid: string): void {
    if (!isTauriRuntime() || !canMutateGroupIcons() || isCommandSurfaceOpen()) return;
    const view = sessionView.capture();
    const source = currentVault;
    if (!view || !source) return;
    const context = buildGroupReorderContext(source.root);
    const group = treeIndex?.groupByUuid.get(uuid);
    if (!group || !context.duplicateEligible.has(uuid)) return;
    groupDuplicationRequest += 1;
    groupDuplicationDraft = {
      view,
      epoch: currentVaultEpoch,
      revision: source.revision,
      root: source.root,
      uuid,
      name: group.name,
      count: collectEntries(group).length,
    };
  }

  async function confirmGroupDuplication(
    draft: GroupDuplicationDraft,
    options: EntryDuplicationSettings,
  ): Promise<void> {
    if (groupDuplicationDraft !== draft || busy || !groupDuplicationSourceCurrent(draft)) return;
    groupDuplicationDraft = null;
    const request = ++groupDuplicationRequest;
    const operation = busyOperations.begin();
    const priorSelected = selectedGroup;
    const priorBrowse = browseGroup;
    busy = true;
    const whenCurrent = (): boolean =>
      request === groupDuplicationRequest &&
      busyOperations.isCurrent(operation) &&
      groupDuplicationSourceCurrent(draft);
    try {
      appSettings.updateDatabase("duplication", { ...options });
      const result = await vault.callInSession(draft.view.sessionId, () =>
        vault.duplicateGroup(draft.uuid, draft.revision, whenCurrent),
      );
      const published = vault.get();
      const publishedRoot = currentVault?.root;
      if (
        groupDuplicationDisposed ||
        request !== groupDuplicationRequest ||
        !sessionView.isCurrent(draft.view) ||
        currentVaultEpoch !== draft.epoch ||
        published !== result.state ||
        !publishedRoot ||
        currentVault?.readOnly
      )
        return;
      flash(t(settings.general.language, "groupDuplication.done", { count: result.entryCount }));
      // Preserve a newer user selection while the native copy was in flight.
      if (
        selectedGroup !== priorSelected ||
        browseGroup !== priorBrowse ||
        !buildVaultTreeIndex(publishedRoot).groupByUuid.has(result.uuid)
      )
        return;
      selection.selectedEntry = null;
      selection.selectedUuids = new Set();
      selection.selectionAnchor = null;
      selectedGroup = result.uuid;
      entryFilterOwner = {};
      browseGroup = result.uuid;
      tagView = null;
      expiryView = null;
      entryReportView = null;
      revealGroupUuid = null;
      await tick();
      if (
        !groupDuplicationDisposed &&
        request === groupDuplicationRequest &&
        sessionView.isCurrent(draft.view) &&
        currentVaultEpoch === draft.epoch &&
        vault.get() === published &&
        currentVault?.root === publishedRoot &&
        selectedGroup === result.uuid &&
        browseGroup === result.uuid
      )
        revealGroupUuid = result.uuid;
    } catch (error) {
      if (whenCurrent())
        flash(
          t(settings.general.language, "groupDuplication.failed", { e: String(error) }),
          "error",
        );
    } finally {
      if (
        !groupDuplicationDisposed &&
        sessionView.isCurrent(draft.view) &&
        busyOperations.isCurrent(operation)
      )
        busy = false;
    }
  }

  function openEditEntry(entry: VaultEntry): void {
    if (selection.selectedUuids.size > 1 && selection.selectedUuids.has(entry.uuid)) {
      const multiEntries = collectSelectedEntries();
      if (multiEntries.length < 2) {
        setSingleSelection(entry);
        editor.openEdit(entry);
        return;
      }
      editor.openEdit(entry, multiEntries);
      return;
    }
    editor.openEdit(entry);
  }

  function openGroupModal(parentUuid: string | null): void {
    groupModalParent = parentUuid;
    newGroupName = "";
    groupIconIndex = null;
    groupModalOpen = true;
  }

  async function confirmCreateGroup(): Promise<void> {
    const name = newGroupName.trim();
    if (!name || groupCreating) return;
    const view = sessionView.capture();
    if (!view) return;
    await createGroupFlow(groupFlowHost, {
      view,
      sessionId: view.sessionId,
      parentUuid: groupModalParent,
      name,
      iconIndex: groupIconIndex,
      closeModal: () => (groupModalOpen = false),
      setBusy: (value) => (groupCreating = value),
      resetBusy: () => (groupCreating = false),
    });
  }

  async function renameGroup(uuid: string, name: string): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    await renameGroupFlow(groupFlowHost, { view, sessionId: view.sessionId, uuid, name });
  }

  async function saveGroupMeta(meta: {
    notes?: string;
    tags?: string;
    enableSearching?: boolean;
  }): Promise<boolean> {
    if (!groupMetaUuid) return false;
    const view = sessionView.capture();
    if (!view) return false;
    const targetUuid = groupMetaUuid;
    return saveGroupMetaFlow(groupFlowHost, {
      view,
      sessionId: view.sessionId,
      uuid: targetUuid,
      meta,
      stillTarget: () => groupMetaUuid === targetUuid,
    });
  }

  function canMutateGroupIcons(): boolean {
    return (
      !!currentVault &&
      !currentVault.readOnly &&
      !busy &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending()
    );
  }

  function groupPropertiesOwnerCurrent(draft: GroupPropertiesDraft): boolean {
    return (
      groupPropertiesDraft === draft &&
      entryTagOwnerCurrent(draft) &&
      currentVault?.readOnly === draft.readOnly &&
      !!treeIndex?.groupByUuid.has(draft.uuid)
    );
  }

  function canReadGroupProperties(): boolean {
    return (
      !!currentVault &&
      !busy &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending()
    );
  }

  function groupPropertiesTargetCurrent(draft: GroupPropertiesDraft): boolean {
    return (
      groupPropertiesOwnerCurrent(draft) &&
      currentVault?.revision === draft.revision &&
      canReadGroupProperties()
    );
  }

  function openGroupProperties(uuid: string, initialTab: "general" | "autoType" = "general"): void {
    if (!canReadGroupProperties() || isCommandSurfaceOpen() || !treeIndex?.groupByUuid.has(uuid))
      return;
    if (!isTauriRuntime()) {
      if (currentVault?.readOnly) return;
      if (initialTab === "autoType") groupAutoTypeUuid = uuid;
      else groupMetaUuid = uuid;
      return;
    }
    const view = sessionView.capture();
    if (!view || !currentVault) return;
    groupPropertiesDraft = {
      view,
      epoch: vault.getSessionEpoch(view.sessionId),
      revision: currentVault.revision,
      uuids: [],
      uuid,
      readOnly: currentVault.readOnly,
      initialTab,
      offer: null,
      loading: false,
      busy: false,
      error: "",
      request: 0,
      customIcons: null,
      previewLoading: false,
      previewUnavailable: 0,
      previewError: "",
      previewRequest: 0,
      sequences: null,
      sequencesLoading: false,
      sequencesError: "",
      sequencesRequest: 0,
    };
    void loadGroupProperties(groupPropertiesDraft);
  }

  function closeGroupProperties(draft: GroupPropertiesDraft): void {
    if (groupPropertiesDraft !== draft || draft.busy) return;
    draft.request++;
    groupPropertiesDraft = null;
  }

  async function loadGroupProperties(draft: GroupPropertiesDraft): Promise<void> {
    if (draft.loading || draft.busy || !groupPropertiesTargetCurrent(draft)) return;
    const request = ++draft.request;
    const admitted = (): boolean =>
      draft.request === request && groupPropertiesTargetCurrent(draft);
    draft.loading = true;
    draft.error = "";
    try {
      const offer = await vault.callInSession(draft.view.sessionId, () =>
        vault.getGroupProperties(draft.uuid, draft.revision, admitted),
      );
      if (admitted()) {
        draft.offer = offer;
        if (draft.readOnly && offer.group.customIcon) void loadGroupPropertyIconPreviews(draft);
      }
    } catch {
      if (admitted()) draft.error = t(settings.general.language, "groupmeta.readFailed");
    } finally {
      if (groupPropertiesDraft === draft && draft.request === request) draft.loading = false;
    }
  }

  async function loadGroupSequenceSuggestions(draft: GroupPropertiesDraft): Promise<void> {
    if (
      draft.readOnly ||
      draft.busy ||
      draft.sequencesLoading ||
      draft.sequences !== null ||
      !groupPropertiesTargetCurrent(draft)
    )
      return;
    const request = ++draft.sequencesRequest;
    const admitted = (): boolean =>
      draft.sequencesRequest === request && !draft.readOnly && groupPropertiesTargetCurrent(draft);
    draft.sequencesLoading = true;
    draft.sequencesError = "";
    try {
      const result = await vault.callInSession(draft.view.sessionId, () =>
        vault.getAutoTypeSequenceSuggestions(draft.uuid, draft.revision, admitted),
      );
      if (admitted()) draft.sequences = result.sequences;
    } catch {
      if (admitted())
        draft.sequencesError = t(settings.general.language, "sequenceEditor.readFailed");
    } finally {
      if (groupPropertiesDraft === draft && draft.sequencesRequest === request)
        draft.sequencesLoading = false;
    }
  }

  async function saveGroupProperties(
    draft: GroupPropertiesDraft,
    offer: GroupPropertiesOffer,
    patch: GroupPropertiesPatch,
  ): Promise<void> {
    if (
      draft.readOnly ||
      !canMutateGroupIcons() ||
      draft.busy ||
      draft.loading ||
      draft.previewLoading ||
      draft.offer !== offer ||
      !groupPropertiesTargetCurrent(draft)
    )
      return;
    const admitted = (): boolean =>
      !draft.readOnly &&
      canMutateGroupIcons() &&
      draft.offer === offer &&
      groupPropertiesTargetCurrent(draft);
    draft.busy = true;
    draft.error = "";
    try {
      const result = await vault.callInSession(draft.view.sessionId, () =>
        vault.updateGroupProperties(draft.uuid, patch, offer, admitted),
      );
      if (!groupPropertiesOwnerCurrent(draft)) return;
      groupPropertiesDraft = null;
      flash(
        t(
          settings.general.language,
          result.changed ? "groupflow.metaSaved" : "groupmeta.unchanged",
        ),
      );
    } catch {
      if (groupPropertiesOwnerCurrent(draft))
        draft.error = t(settings.general.language, "groupmeta.saveFailed");
    } finally {
      if (groupPropertiesDraft === draft) draft.busy = false;
    }
  }

  async function loadGroupPropertyIconPreviews(draft: GroupPropertiesDraft): Promise<void> {
    if (
      draft.busy ||
      draft.previewLoading ||
      draft.customIcons !== null ||
      !groupPropertiesTargetCurrent(draft)
    )
      return;
    const request = ++draft.previewRequest;
    const admitted = (): boolean =>
      draft.previewRequest === request && groupPropertiesTargetCurrent(draft);
    draft.previewLoading = true;
    draft.previewError = "";
    try {
      const previews = await vault.callInSession(draft.view.sessionId, () =>
        vault.getCustomIconPreviews(draft.revision, admitted),
      );
      if (!admitted()) return;
      draft.customIcons = { ...previews.icons };
      draft.previewUnavailable = previews.unavailable.length;
    } catch {
      if (admitted()) {
        draft.customIcons = null;
        draft.previewError = t(settings.general.language, "entryQuickEdit.iconsUnavailable");
      }
    } finally {
      if (groupPropertiesDraft === draft && draft.previewRequest === request)
        draft.previewLoading = false;
    }
  }

  function groupIconOwnerCurrent(draft: GroupIconDraft): boolean {
    return (
      groupIconDraft === draft &&
      groupIconDialogUuid === draft.uuid &&
      entryTagOwnerCurrent(draft) &&
      !!treeIndex?.groupByUuid.has(draft.uuid)
    );
  }

  function groupIconTargetCurrent(draft: GroupIconDraft): boolean {
    return (
      groupIconOwnerCurrent(draft) &&
      currentVault?.revision === draft.revision &&
      canMutateGroupIcons()
    );
  }

  /** Both built-in and custom choices keep the group target captured at open. */
  function openGroupIconDialog(uuid: string): void {
    if (!canMutateGroupIcons() || isCommandSurfaceOpen()) return;
    const group = treeIndex?.groupByUuid.get(uuid);
    const view = sessionView.capture();
    if (!group || !view || !currentVault) return;
    const icons = buildEntryCustomIconChoices(currentVault.customIcons ?? {});
    groupIconDraft = {
      view,
      epoch: vault.getSessionEpoch(view.sessionId),
      revision: currentVault.revision,
      uuids: [],
      uuid,
      useDefault: false,
      icon: group.customIcon
        ? { kind: "custom", uuid: group.customIcon }
        : { kind: "builtIn", index: group.icon ?? 48 },
      customIcons:
        icons === null ? null : Object.fromEntries(icons.map((icon) => [icon.uuid, icon.url])),
      previewLoading: isTauriRuntime(),
      previewUnavailable: 0,
      previewError: "",
    };
    groupIconDialogUuid = uuid;
    groupIconSaving = false;
    void loadIconPickerPreviews(groupIconDraft, "group");
  }

  function closeGroupIconDialog(draft: GroupIconDraft): void {
    if (groupIconDraft !== draft || groupIconSaving) return;
    groupIconDraft = null;
    groupIconDialogUuid = null;
  }

  function openGroupCustomIcons(draft: GroupIconDraft, icon: EntryIconSelection | null): void {
    if (!isTauriRuntime() || groupIconSaving || !groupIconTargetCurrent(draft)) return;
    groupIconDraft = null;
    groupIconDialogUuid = null;
    customIconDraft = {
      view: draft.view,
      epoch: draft.epoch,
      revision: draft.revision,
      uuids: [],
      groupUuid: draft.uuid,
      returnTo: "group",
      returnDefault: icon === null,
      returnIcon: icon ? { ...icon } : { kind: "builtIn", index: 48 },
      catalog: null,
      customIcons: draft.customIcons ? { ...draft.customIcons } : null,
      previewUnavailable: draft.previewUnavailable,
      loading: false,
      busy: false,
      error: "",
      request: 0,
      selectUuid: null,
    };
    void loadCustomIcons(customIconDraft);
  }

  /** Toggle the group's role as the database's entry-templates group via the
   *  `update_database_settings` patch. The committed snapshot carries the new
   *  `entryTemplatesGroup`, so the group menus and the editor's template
   *  selector react without extra bookkeeping. */
  async function setTemplatesGroup(uuid: string): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    const isCurrent = currentVault?.entryTemplatesGroup === uuid;
    try {
      await vault.callInSession(sessionId, () =>
        vault.updateDatabaseSettings({ entryTemplatesGroup: isCurrent ? null : uuid }),
      );
      if (sessionView.isCurrent(view))
        flash(
          t(settings.general.language, isCurrent ? "page.templatesCleared" : "page.templatesSet"),
        );
    } catch (e) {
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.templatesFailed", { e: String(e) }), "error");
    }
  }

  async function confirmChangeGroupIcon(
    draft: GroupIconDraft,
    icon: EntryIconSelection | null,
  ): Promise<void> {
    if (groupIconSaving || !groupIconTargetCurrent(draft)) return;
    await changeGroupIconFlow(groupFlowHost, {
      view: draft.view,
      sessionId: draft.view.sessionId,
      uuid: draft.uuid,
      pick: icon ? { ...icon } : null,
      revision: draft.revision,
      stillTarget: () => groupIconOwnerCurrent(draft),
      whenCurrent: () => groupIconTargetCurrent(draft),
      closeModal: () => {
        if (groupIconDraft === draft) {
          groupIconDraft = null;
          groupIconDialogUuid = null;
          groupIconSaving = false;
        }
      },
      setBusy: (value) => {
        if (groupIconDraft === draft) groupIconSaving = value;
      },
      resetBusy: () => {
        if (groupIconDraft === draft) groupIconSaving = false;
      },
    });
  }

  function askDeleteGroup(uuid: string, forcePermanent = false): void {
    const inBin = selectedGroupInBin(uuid);
    const group = treeIndex?.groupByUuid.get(uuid);
    const containsBin = group ? collectGroups(group).some((child) => child.isRecycleBin) : false;
    const view = sessionView.capture();
    if (!view) return;
    confirmDeleteGroupFlow(groupFlowHost, {
      view,
      sessionId: view.sessionId,
      uuid,
      inBin,
      permanent: forcePermanent || !recycleBinEnabled || containsBin,
      resetSelectedGroup: () => {
        if (selectedGroup === uuid) {
          entryFilterOwner = {};
          selectedGroup = null;
        }
        if (browseGroup === uuid) {
          entryFilterOwner = {};
          browseGroup = null;
        }
        // The deleted group's entries left the visible tree; drop them from
        // the selection so a later batch action cannot hit invisible rows.
        pruneSelectionToVisible();
      },
    });
  }

  function askEmptyRecycleBin(): void {
    const view = sessionView.capture();
    if (!view) return;
    confirmEmptyRecycleBinFlow(groupFlowHost, { view, sessionId: view.sessionId });
  }

  async function restoreGroup(uuid: string): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    await restoreGroupFlow(groupFlowHost, { view, sessionId: view.sessionId, uuid });
  }

  async function restoreEntry(entry: VaultEntry): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    try {
      await vault.callInSession(sessionId, () => vault.restoreEntry(entry.uuid));
      if (!sessionView.isCurrent(view)) return;
      if (selection.selectedEntry?.uuid === entry.uuid) selection.selectedEntry = null;
      flash(t(settings.general.language, "page.entryRestored"));
    } catch (e) {
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.entryRestoreFailed", { e: String(e) }), "error");
    }
  }

  function askDeleteEntry(entry: VaultEntry, forcePermanent = false): void {
    const permanent = forcePermanent || entryInBin(entry.uuid) || !recycleBinEnabled;
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    confirmState = {
      message: t(
        settings.general.language,
        permanent ? "page.deleteEntryPermAsk" : "page.deleteEntryAsk",
        { title: entry.title || t(settings.general.language, "page.untitled") },
      ),
      onconfirm: async () => {
        if (!sessionView.isCurrent(view)) return;
        try {
          await vault.callInSession(sessionId, () => vault.deleteEntry(entry.uuid, permanent));
          if (!sessionView.isCurrent(view)) return;
          if (selection.selectedEntry?.uuid === entry.uuid) selection.selectedEntry = null;
          if (selection.selectedUuids.has(entry.uuid)) {
            const next = new Set(selection.selectedUuids);
            next.delete(entry.uuid);
            selection.selectedUuids = next;
          }
          flash(
            t(
              settings.general.language,
              permanent ? "page.entryDeletedPerm" : "groupflow.deletedBin",
            ),
          );
        } catch (e) {
          if (sessionView.isCurrent(view))
            flash(
              t(settings.general.language, "groupflow.deleteFailed", { e: String(e) }),
              "error",
            );
        }
      },
    };
  }

  function askDeleteEntries(forcePermanent = false): void {
    const uuids = Array.from(selection.selectedUuids);
    if (uuids.length === 0) return;
    const permanentCount =
      forcePermanent || !recycleBinEnabled
        ? uuids.length
        : uuids.filter((uuid) => entryInBin(uuid)).length;
    const recycledCount = uuids.length - permanentCount;
    const mixed = permanentCount > 0 && recycledCount > 0;
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    confirmState = {
      message: t(
        settings.general.language,
        mixed
          ? "page.deleteSelectedMixedAsk"
          : permanentCount > 0
            ? "page.deleteSelectedPermAsk"
            : "page.deleteSelectedAsk",
        { n: uuids.length, permanent: permanentCount, recycled: recycledCount },
      ),
      onconfirm: async () => {
        if (!sessionView.isCurrent(view)) return;
        try {
          await vault.callInSession(sessionId, () => vault.deleteEntries(uuids, forcePermanent));
          if (!sessionView.isCurrent(view)) return;
          selection.selectedUuids = new Set();
          selection.selectedEntry = null;
          flash(
            t(
              settings.general.language,
              mixed
                ? "page.selectedDeletedMixed"
                : permanentCount > 0
                  ? "page.selectedDeletedPerm"
                  : "page.selectedDeletedBin",
              { permanent: permanentCount, recycled: recycledCount },
            ),
          );
        } catch (e) {
          if (sessionView.isCurrent(view))
            flash(
              t(settings.general.language, "groupflow.deleteFailed", { e: String(e) }),
              "error",
            );
        }
      },
    };
  }

  async function moveEntriesTo(groupUuid: string, uuids: string[]): Promise<void> {
    if (!currentVault || uuids.length === 0) return;
    // Dropping entries back onto their own group is a no-op: skip the IPC so
    // it never bumps revision or lights the dirty flag (issues.md #5).
    const actionable = uuids.filter(
      (uuid) => findEntryByUuid(currentVault, uuid)?.groupUuid !== groupUuid,
    );
    if (actionable.length === 0) return;
    const view = sessionView.capture();
    if (!view) return;
    await moveEntriesFlow(groupFlowHost, {
      view,
      sessionId: view.sessionId,
      groupUuid,
      uuids: actionable,
    });
    // Moved entries left the visible view; drop them from the selection so a
    // later batch delete cannot hit rows the user can no longer see.
    if (sessionView.isCurrent(view)) pruneSelectionToVisible();
  }

  async function moveGroupTo(move: {
    uuid: string;
    parentUuid: string;
    beforeUuid: string | null;
  }): Promise<void> {
    const view = sessionView.capture();
    if (!view || currentVault?.readOnly) return;
    try {
      await vault.callInSession(view.sessionId, () =>
        vault.moveGroup(move.uuid, move.parentUuid, move.beforeUuid),
      );
      if (!sessionView.isCurrent(view)) return;
      if (selectedGroup !== move.uuid) {
        selection.selectedEntry = null;
        selection.selectedUuids = new Set();
        selection.selectionAnchor = null;
      }
      selectedGroup = move.uuid;
      entryFilterOwner = {};
      browseGroup = move.uuid;
      tagView = null;
      expiryView = null;
      entryReportView = null;
      // Force a fresh reveal even when the selected group was already revealed.
      revealGroupUuid = null;
      await tick();
      if (sessionView.isCurrent(view)) revealGroupUuid = move.uuid;
    } catch (e) {
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "groupflow.moveFailed", { e: String(e) }), "error");
    }
  }

  let groupReorderRequest = 0;

  async function reorderGroup(
    uuid: string,
    movement: GroupReorder,
    sourceRoot: VaultGroup,
  ): Promise<void> {
    const view = sessionView.capture();
    const source = currentVault;
    if (
      !view ||
      !source ||
      source.readOnly ||
      source.root !== sourceRoot ||
      !planGroupReorder(sourceRoot, uuid, movement)
    )
      return;
    const epoch = currentVaultEpoch;
    const request = ++groupReorderRequest;
    const whenCurrent = (): boolean =>
      request === groupReorderRequest &&
      sessionView.isCurrent(view) &&
      currentVaultEpoch === epoch &&
      currentVault?.root === sourceRoot &&
      !currentVault.readOnly;
    try {
      const result = await vault.callInSession(view.sessionId, () =>
        vault.reorderGroup(uuid, movement, source.revision, whenCurrent),
      );
      // The page wraps store values in Svelte state proxies; compare the raw
      // publication at the store boundary and retain the page's own root proxy.
      const published = vault.get();
      const publishedRoot = currentVault?.root;
      if (
        result.changed !== 1 ||
        request !== groupReorderRequest ||
        !sessionView.isCurrent(view) ||
        currentVaultEpoch !== epoch ||
        published !== result.state ||
        !publishedRoot ||
        currentVault?.readOnly ||
        selectedGroup !== uuid ||
        browseGroup !== uuid
      )
        return;
      revealGroupUuid = null;
      await tick();
      if (
        request === groupReorderRequest &&
        sessionView.isCurrent(view) &&
        currentVaultEpoch === epoch &&
        vault.get() === published &&
        currentVault?.root === publishedRoot &&
        selectedGroup === uuid &&
        browseGroup === uuid
      )
        revealGroupUuid = uuid;
    } catch (e) {
      if (whenCurrent())
        flash(t(settings.general.language, "groupflow.moveFailed", { e: String(e) }), "error");
    }
  }

  let groupPreviousParentRequest = 0;
  let groupPreviousParentDisposed = false;
  onDestroy(() => {
    groupPreviousParentDisposed = true;
    groupPreviousParentRequest += 1;
  });

  async function moveGroupPreviousParent(uuid: string, sourceRoot: VaultGroup): Promise<void> {
    if (!canMutateGroupIcons() || isCommandSurfaceOpen()) return;
    const view = sessionView.capture();
    const source = currentVault;
    if (
      !view ||
      !source ||
      source.root !== sourceRoot ||
      !planGroupPreviousParent(sourceRoot, uuid)
    )
      return;
    const epoch = currentVaultEpoch;
    const request = ++groupPreviousParentRequest;
    const operation = busyOperations.begin();
    busy = true;
    const whenCurrent = (): boolean =>
      !groupPreviousParentDisposed &&
      request === groupPreviousParentRequest &&
      busyOperations.isCurrent(operation) &&
      sessionView.isCurrent(view) &&
      currentVaultEpoch === epoch &&
      !!currentVault &&
      currentVault.root === sourceRoot &&
      !currentVault.readOnly &&
      currentVault.revision === source.revision &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending();
    try {
      const result = await vault.callInSession(view.sessionId, () =>
        vault.moveGroupPreviousParent(uuid, source.revision, whenCurrent),
      );
      const published = vault.get();
      const publishedRoot = currentVault?.root;
      if (
        groupPreviousParentDisposed ||
        result.changed !== 1 ||
        request !== groupPreviousParentRequest ||
        !busyOperations.isCurrent(operation) ||
        !sessionView.isCurrent(view) ||
        currentVaultEpoch !== epoch ||
        published !== result.state ||
        !publishedRoot ||
        currentVault?.readOnly ||
        selectedGroup !== uuid ||
        browseGroup !== uuid
      )
        return;
      revealGroupUuid = null;
      await tick();
      if (
        !groupPreviousParentDisposed &&
        request === groupPreviousParentRequest &&
        busyOperations.isCurrent(operation) &&
        sessionView.isCurrent(view) &&
        currentVaultEpoch === epoch &&
        vault.get() === published &&
        currentVault?.root === publishedRoot &&
        selectedGroup === uuid &&
        browseGroup === uuid &&
        !currentVault.readOnly &&
        !$fileReloadApplying &&
        !isFileReloadBlocked() &&
        !isVaultClosePending()
      )
        revealGroupUuid = uuid;
    } catch (error) {
      if (whenCurrent())
        flash(t(settings.general.language, "groupflow.moveFailed", { e: String(error) }), "error");
    } finally {
      if (
        !groupPreviousParentDisposed &&
        sessionView.isCurrent(view) &&
        busyOperations.isCurrent(operation)
      )
        busy = false;
    }
  }

  let groupSortRequest = 0;
  let groupSortDisposed = false;
  onDestroy(() => {
    groupSortDisposed = true;
    groupSortRequest += 1;
  });

  async function sortGroups(uuid: string, scope: GroupSort, sourceRoot: VaultGroup): Promise<void> {
    if (!isTauriRuntime() || !canMutateGroupIcons() || isCommandSurfaceOpen()) return;
    const view = sessionView.capture();
    const source = currentVault;
    if (
      !view ||
      !source ||
      source.root !== sourceRoot ||
      !buildGroupReorderContext(sourceRoot).sortAvailable.get(uuid)?.has(scope)
    )
      return;
    const epoch = currentVaultEpoch;
    const request = ++groupSortRequest;
    const operation = busyOperations.begin();
    busy = true;
    const whenCurrent = (): boolean =>
      !groupSortDisposed &&
      request === groupSortRequest &&
      busyOperations.isCurrent(operation) &&
      sessionView.isCurrent(view) &&
      currentVaultEpoch === epoch &&
      !!currentVault &&
      currentVault.root === sourceRoot &&
      !currentVault.readOnly &&
      currentVault.revision === source.revision &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending();
    try {
      const result = await vault.callInSession(view.sessionId, () =>
        vault.sortGroups(uuid, scope, source.revision, whenCurrent),
      );
      if (
        groupSortDisposed ||
        request !== groupSortRequest ||
        !sessionView.isCurrent(view) ||
        currentVaultEpoch !== epoch ||
        vault.get() !== result.state
      )
        return;
      flash(
        t(
          settings.general.language,
          result.changed > 0 ? "groupSorting.done" : "groupSorting.noChange",
          { count: result.changed },
        ),
      );
    } catch (error) {
      if (whenCurrent())
        flash(t(settings.general.language, "groupSorting.failed", { e: String(error) }), "error");
    } finally {
      if (!groupSortDisposed && sessionView.isCurrent(view) && busyOperations.isCurrent(operation))
        busy = false;
    }
  }

  /** Remove selected uuids that are no longer present in the visible rows. */
  function pruneSelectionToVisible(): void {
    selection.reconcileVisibleSelection();
  }

  let groupExpansionRequest = 0;
  let groupExpansionDisposed = false;
  onDestroy(() => {
    groupExpansionDisposed = true;
    groupExpansionRequest += 1;
  });

  async function expandGroupSubtree(
    uuid: string,
    expanded: boolean,
    sourceRoot: VaultGroup,
  ): Promise<GroupExpansionCommit | null> {
    if (!canReadGroupProperties() || isCommandSurfaceOpen() || typeof expanded !== "boolean")
      return null;
    const view = sessionView.capture();
    const source = currentVault;
    if (!view || !source || source.root !== sourceRoot) return null;
    const uuids = planGroupExpansion(sourceRoot, uuid);
    if (!uuids) return null;
    const epoch = currentVaultEpoch;
    const request = ++groupExpansionRequest;
    const whenCurrent = (): boolean =>
      !groupExpansionDisposed &&
      request === groupExpansionRequest &&
      sessionView.isCurrent(view) &&
      currentVaultEpoch === epoch &&
      currentVault?.root === sourceRoot &&
      currentVault.revision === source.revision &&
      currentVault.readOnly === source.readOnly &&
      !busy &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending() &&
      !isCommandSurfaceOpen();
    try {
      const result = await vault.callInSession(view.sessionId, () =>
        vault.setGroupSubtreeExpanded(uuid, expanded, source.revision, whenCurrent),
      );
      if (
        groupExpansionDisposed ||
        request !== groupExpansionRequest ||
        !sessionView.isCurrent(view) ||
        currentVaultEpoch !== epoch ||
        vault.get() !== result.state
      )
        return null;
      const published = result.state;
      await tick();
      if (
        groupExpansionDisposed ||
        request !== groupExpansionRequest ||
        !sessionView.isCurrent(view) ||
        currentVaultEpoch !== epoch ||
        vault.get() !== published ||
        !currentVault ||
        busy ||
        $fileReloadApplying ||
        isFileReloadBlocked() ||
        isVaultClosePending() ||
        isCommandSurfaceOpen()
      )
        return null;
      // The child owns its local expansion Set; it decides whether newer
      // chevron/reveal/toolbar input has superseded this exact completion.
      return { uuids, root: currentVault.root };
    } catch (error) {
      if (whenCurrent())
        flash(
          t(settings.general.language, "groupflow.expandFailed", { e: String(error) }),
          "error",
        );
      return null;
    }
  }

  async function toggleGroupExpanded(uuid: string, expanded: boolean): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    await setGroupExpandedFlow(groupFlowHost, {
      view,
      sessionId: view.sessionId,
      uuid,
      expanded,
    });
  }

  async function toggleGroupsExpanded(uuids: string[], expanded: boolean): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    await setGroupsExpandedFlow(groupFlowHost, {
      view,
      sessionId: view.sessionId,
      uuids,
      expanded,
    });
  }

  async function copyEntryValue(value: string, label: string, sensitive = false): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    try {
      await copyValue(value, sensitive);
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.copiedField", { label }));
    } catch {
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.copyFailed"), "error");
    }
  }

  let entryMenuOccurrenceGeneration = 0;
  let entryMenu = $state<{
    x: number;
    y: number;
    entry: VaultEntry;
    view: SessionViewToken;
    epoch: symbol | undefined;
    revision: number;
    uuids: string[];
    sourceRoot: VaultGroup | null;
    sourceCurrent: () => boolean;
    selectionCurrent: () => boolean;
    duplicateGroup: (() => readonly string[] | null) | null;
    similarGroup: (() => readonly string[] | null) | null;
    databaseOrder: boolean;
    sortCol: string;
    sortDir: "asc" | "desc";
  } | null>(null);
  let blankMenu = $state<{ x: number; y: number } | null>(null);
  let toolbarMenu = $state<{
    x: number;
    y: number;
    orderTarget: EntryDatabaseOrderTarget | null;
    locateTarget: EntryParentNavigationTarget | null;
    expiryTarget: ExpiryFindTarget | null;
    columnsTarget: EntryColumnsTarget | null;
    detailTarget: EntryDetailVisibilityTarget | null;
    toolbarTarget: ToolbarVisibilityTarget | null;
    languageTarget: ViewLanguageTarget | null;
  } | null>(null);

  function openEntryMenu(
    event: MouseEvent,
    entry: VaultEntry,
    point?: ContextMenuPoint,
    occurrenceId?: string,
  ): void {
    event.preventDefault();
    event.stopPropagation();
    const view = sessionView.capture();
    if (!view) return;
    blankMenu = null;
    toolbarMenu = null;
    columnMenu = null;
    const occurrenceGeneration = ++entryMenuOccurrenceGeneration;
    // Right-click updates the selection (so menu actions target this entry)
    // but must not force the detail panel open.
    if (selection.selectedEntry !== entry) layout.suppressNextAutoOpen();
    if (!selection.selectedUuids.has(entry.uuid)) setSingleSelection(entry);
    selection.selectedEntry = entry;
    const source = vault.get();
    const sourceRoot = currentVault?.root ?? null;
    const selected = selection.selectedUuids;
    const selectedIds = [...selected];
    const version = selection.selectionVersion;
    const primaryUuid = entry.uuid;
    const reportOwner = entryReportView;
    const report =
      entryReportViewCurrent && reportOwner?.report.kind === "duplicates"
        ? reportOwner.report
        : null;
    const groupIds = report ? duplicatePasswordGroupIds(report, primaryUuid) : null;
    const similarReport =
      entryReportViewCurrent &&
      reportOwner &&
      (reportOwner.report.kind === "similarPairs" || reportOwner.report.kind === "similarClusters")
        ? reportOwner.report
        : null;
    const occurrences = similarPasswordOccurrences;
    const similarIds =
      similarReport && occurrences && occurrenceId
        ? similarPasswordGroupIds(occurrences, occurrenceId, primaryUuid)
        : null;
    entryMenu = {
      x: point?.x ?? event.clientX,
      y: point?.y ?? event.clientY,
      entry,
      view,
      epoch: vault.getSessionEpoch(view.sessionId),
      revision: currentVault?.revision ?? 0,
      uuids: collectSelectedEntries().map((value) => value.uuid),
      sourceRoot,
      sourceCurrent: () => vault.get() === source && currentVault?.root === sourceRoot,
      selectionCurrent: () =>
        selection.selectionVersion === version &&
        selection.selectedEntry?.uuid === primaryUuid &&
        selection.selectedUuids === selected &&
        selection.selectedUuids.size === selectedIds.length &&
        selectedIds.every((uuid) => selection.selectedUuids.has(uuid)),
      duplicateGroup:
        reportOwner && report && groupIds
          ? () =>
              entryReportView === reportOwner &&
              reportOwner.report === report &&
              entryReportViewCurrent &&
              expirySourceCurrent(reportOwner) &&
              !reportOwner.status?.pending &&
              !reportOwner.status?.error
                ? [...groupIds]
                : null
          : null,
      similarGroup:
        reportOwner && similarReport && occurrences && similarIds
          ? () =>
              occurrenceGeneration === entryMenuOccurrenceGeneration &&
              entryReportView === reportOwner &&
              reportOwner.report === similarReport &&
              similarPasswordOccurrences === occurrences &&
              occurrences.rows === displayRows &&
              entryReportViewCurrent &&
              expirySourceCurrent(reportOwner) &&
              !reportOwner.status?.pending &&
              !reportOwner.status?.error
                ? [...similarIds]
                : null
          : null,
      databaseOrder: databaseOrder && !entryReportView,
      sortCol,
      sortDir,
    };
    openContextMenu("page");
  }

  function openBlankMenu(event: MouseEvent, point?: ContextMenuPoint): void {
    entryMenuOccurrenceGeneration += 1;
    event.preventDefault();
    entryMenu = null;
    toolbarMenu = null;
    columnMenu = null;
    blankMenu = { x: point?.x ?? event.clientX, y: point?.y ?? event.clientY };
    openContextMenu("page");
  }

  function toggleToolbarMenu(event: MouseEvent): void {
    entryMenuOccurrenceGeneration += 1;
    event.stopPropagation();
    if (toolbarMenu) {
      toolbarMenu = null;
      closeContextMenu("page");
      return;
    }
    entryMenu = null;
    blankMenu = null;
    const rect = (event.currentTarget as HTMLButtonElement).getBoundingClientRect();
    const view = sessionView.capture();
    const source = vault.get();
    const root = currentVault?.root;
    const reportOwner = entryReportView;
    toolbarMenu = {
      x: rect.left,
      y: rect.bottom + 4,
      locateTarget: captureEntryParentNavigation(),
      expiryTarget: captureExpiryFindTarget(),
      columnsTarget: captureEntryColumnsTarget(),
      detailTarget: captureEntryDetailVisibilityTarget(),
      toolbarTarget: captureToolbarVisibilityTarget(),
      languageTarget: captureViewLanguageTarget(),
      orderTarget:
        view && root
          ? {
              view,
              epoch: vault.getSessionEpoch(view.sessionId),
              root,
              enabled: entryReportView ? false : databaseOrder,
              sourceCurrent: () =>
                vault.get() === source &&
                currentVault?.root === root &&
                entryReportView === reportOwner,
            }
          : null,
    };
    openContextMenu("page");
  }

  function selectAllEntries(): void {
    selection.selectedUuids = new Set(sortedEntries.map((r) => r.entry.uuid));
    selection.selectionAnchor = null;
    selection.selectedEntry = sortedEntries[0]?.entry ?? null;
  }

  function entryGroupedSourceCurrent(
    target: EntryGroupedActionTarget | null,
    entry: VaultEntry,
  ): boolean {
    return (
      !!target &&
      !entryPreviousParentDisposed &&
      entryTagTargetCurrent(target) &&
      target.sourceRoot === currentVault?.root &&
      target.sourceCurrent() &&
      target.selectionCurrent() &&
      selection.selectedEntry?.uuid === entry.uuid &&
      target.uuids.includes(entry.uuid) &&
      treeIndex?.entryByUuid.get(entry.uuid)?.groupUuid === entry.groupUuid &&
      !busy &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending()
    );
  }

  function entryDuplicateGroupPlan(
    target: EntryGroupedActionTarget | null,
    entry: VaultEntry,
  ): VaultEntry[] | null {
    if (!target?.duplicateGroup || !entryGroupedSourceCurrent(target, entry)) return null;
    const ids = target.duplicateGroup();
    if (!ids || ids.length < 2 || ids.length > 100_000 || !ids.includes(entry.uuid)) return null;
    const visible = new Map(sortedEntries.map((row) => [row.entry.uuid, row.entry]));
    const seen = new Set<string>();
    const entries: VaultEntry[] = [];
    for (const id of ids) {
      const member = visible.get(id);
      if (!member || seen.has(id)) return null;
      seen.add(id);
      entries.push(member);
    }
    return entries;
  }

  function entrySimilarGroupPlan(
    target: EntryGroupedActionTarget | null,
    entry: VaultEntry,
  ): VaultEntry[] | null {
    if (!target?.similarGroup || !entryGroupedSourceCurrent(target, entry)) return null;
    const ids = target.similarGroup();
    if (!ids || ids.length < 2 || ids.length > 2000 || !ids.includes(entry.uuid)) return null;
    const visible = new Map(sortedEntries.map((row) => [row.entry.uuid, row.entry]));
    const seen = new Set<string>();
    const entries: VaultEntry[] = [];
    for (const id of ids) {
      const member = visible.get(id);
      if (!member || seen.has(id)) return null;
      seen.add(id);
      entries.push(member);
    }
    return entries;
  }

  function entryMenuItems(entry: VaultEntry): ContextMenuItem[] {
    return buildEntryMenuItems({
      entry,
      selectedCount: entryMenu?.uuids.length ?? selection.selectedUuids.size,
      tagMenu: entryMenu ? entryTagModel(entryMenu) : null,
      canEditTags: canMutateEntryTags() && !!entryMenu && entryTagTargetCurrent(entryMenu),
      canQuickEdit: canMutateEntryTags() && !!entryMenu && entryTagTargetCurrent(entryMenu),
      canCopyValues: entryGroupedSourceCurrent(entryMenu, entry),
      duplicatePasswordGroupCount: entryDuplicateGroupPlan(entryMenu, entry)?.length ?? 0,
      similarPasswordGroupCount: entrySimilarGroupPlan(entryMenu, entry)?.length ?? 0,
      canTcato: isTauriRuntime() && !isMobile() && entryGroupedSourceCurrent(entryMenu, entry),
      canDuplicate: !currentVault?.readOnly && !busy && !$fileReloadApplying,
      canMovePreviousParent:
        canMutateEntryTags() && !isMobile() && !!entryMenu && !!entryPreviousParentPlan(entryMenu),
      canMoveToGroup:
        canMutateEntryTags() &&
        !isMobile() &&
        !!entryMenu &&
        (entryMoveGroupTargets(entryMenu)?.size ?? 0) > 0,
      canReorderEntries:
        canMutateEntryTags() && !isMobile() && !!entryMenu && entryReorderTargetCurrent(entryMenu),
      entryReorderAvailable: entryMenu?.sourceRoot
        ? availableEntryReorders(entryMenu.sourceRoot, entryMenu.uuids, entryReorderContext)
        : new Set<EntryReorder>(),
      canAutoType:
        entryGroupedSourceCurrent(entryMenu, entry) &&
        isTauriRuntime() &&
        !isMobile() &&
        !busy &&
        !isFileReloadBlocked() &&
        !isVaultClosePending(),
      showAdvAutoTypeCommands: settings.general.showAdvAutoTypeCommands,
      canAutoTypeHotp: !currentVault?.readOnly,
      isDesktop: isTauriRuntime(),
      locale: settings.general.language,
    });
  }

  const blankMenuItems = $derived<ContextMenuItem[]>(
    buildBlankMenuItems({
      hasVisibleEntries: sortedEntries.length > 0,
      canSave:
        !busy &&
        !$fileReloadApplying &&
        canSaveDatabase(currentVault, settings.general.disableSaveIfNotModified),
      locale: settings.general.language,
    }),
  );

  const toolbarMenuItems = $derived<ContextMenuItem[]>(
    buildToolbarMenuItems({
      tagViews: tagViewIndex?.tags ?? [],
      tagViewsUnavailable: Boolean(currentVault) && tagViewIndex === null,
      selectedTag: tagViewCurrent ? (tagView?.name ?? null) : null,
      savedSearches: settings.general.savedSearches,
      canSearch: Boolean(currentVault) && !busy && !$fileReloadApplying && !isVaultClosePending(),
      nativeSearchAvailable: isTauriRuntime(),
      canSearchSelectedGroup: Boolean(selectedGroup && treeIndex?.groupByUuid.has(selectedGroup)),
      canLocateEntryParent: entryParentNavigationCurrent(toolbarMenu?.locateTarget ?? null),
      canFindExpiry:
        !!expiryFindContext && expiryFindTargetCurrent(toolbarMenu?.expiryTarget ?? null),
      selectedExpiryRange: expiryViewCurrent ? (expiryView?.range ?? null) : null,
      canFindLastModified:
        expiryFindTargetCurrent(toolbarMenu?.expiryTarget ?? null) &&
        !!entryMetadataFindContext?.lastModified,
      canFindHistoryEvents:
        expiryFindTargetCurrent(toolbarMenu?.expiryTarget ?? null) && !!historyEventFindContext,
      canFindDatabaseChanges:
        isTauriRuntime() && expiryFindTargetCurrent(toolbarMenu?.expiryTarget ?? null),
      canFindEntriesWithHistory:
        expiryFindTargetCurrent(toolbarMenu?.expiryTarget ?? null) &&
        !!entryMetadataFindContext?.historyCount,
      canFindLargeEntries:
        expiryFindTargetCurrent(toolbarMenu?.expiryTarget ?? null) &&
        !!entryMetadataFindContext?.large,
      canFindDuplicatePasswords:
        expiryFindTargetCurrent(toolbarMenu?.expiryTarget ?? null) &&
        !!duplicatePasswordFindContext,
      canFindPasswordQuality:
        expiryFindTargetCurrent(toolbarMenu?.expiryTarget ?? null) && !!passwordQualityFindContext,
      canFindSimilarPasswords:
        expiryFindTargetCurrent(toolbarMenu?.expiryTarget ?? null) && !!similarPasswordFindContext,
      selectedEntryReport: entryReportViewCurrent ? (entryReportView?.report.kind ?? null) : null,
      canExportKdbx:
        isTauriRuntime() && !isMobile() && !busy && !$fileReloadApplying && !isVaultClosePending(),
      detailVisible: layout.detailVisible,
      detailPanePosition: settings.general.detailPanePosition,
      showDetailOnSelect: settings.general.showDetailOnSelect,
      showToolbar: settings.general.showToolbar,
      canSetToolbarVisibility: Boolean(toolbarMenu?.toolbarTarget?.current()),
      canCreateEntry: Boolean(toolbarMenu?.toolbarTarget?.current()) && !currentVault?.readOnly,
      canSaveEntryChanges:
        Boolean(toolbarMenu?.toolbarTarget?.current()) &&
        canSaveDatabase(currentVault, settings.general.disableSaveIfNotModified),
      canSetDetailVisibility: Boolean(toolbarMenu?.detailTarget?.current()),
      canChangeLanguage: Boolean(toolbarMenu?.languageTarget?.current()),
      canChangeDetailPosition:
        Boolean(currentVault) && !busy && !$fileReloadApplying && !isVaultClosePending(),
      alwaysOnTop: settings.general.alwaysOnTop,
      canSetAlwaysOnTop:
        isTauriRuntime() &&
        !isMobile() &&
        !busy &&
        !$fileReloadApplying &&
        !isFileReloadBlocked() &&
        !isVaultClosePending(),
      canConfigureColumns: Boolean(toolbarMenu?.columnsTarget?.current()),
      entrySortMenu: currentEntrySortMenu(
        !entryReportView && Boolean(toolbarMenu?.columnsTarget?.current()),
      ),
      showEntriesOfSubGroups: settings.general.showEntriesOfSubGroups,
      listGrouping: settings.general.listGrouping,
      databaseOrder: entryReportView ? false : databaseOrder,
      canSetEntryOrder: entryDatabaseOrderTargetCurrent(toolbarMenu?.orderTarget ?? null),
      hidePasswordsMain: settings.security.hidePasswordsMain,
      canShowPasswords:
        Boolean(currentVault) && !busy && !$fileReloadApplying && !isVaultClosePending(),
      busy,
      locale: settings.general.language,
      canManageIcons:
        isTauriRuntime() &&
        Boolean(currentVault) &&
        !$fileReloadApplying &&
        !isFileReloadBlocked() &&
        !isVaultClosePending(),
      canMaintain:
        isTauriRuntime() &&
        Boolean(currentVault) &&
        !currentVault?.readOnly &&
        !$fileReloadApplying &&
        !isVaultClosePending(),
      toolbarItems: settings.general.showToolbar
        ? {
            saveAs: toolbarItems.saveAs,
            toggleDetail: toolbarItems.toggleDetail,
            securityReport: toolbarItems.securityReport,
            similarPasswords: toolbarItems.similarPasswords,
            hibpCheck: toolbarItems.hibpCheck,
            importMenu: toolbarItems.importMenu,
            exportMenu: toolbarItems.exportMenu,
            expiredEntries: toolbarItems.expiredEntries,
            clearHistory: toolbarItems.clearHistory,
            dbSettings: toolbarItems.dbSettings,
            appSettings: toolbarItems.appSettings,
          }
        : undefined,
      toolbarOrder: toolbarFullOrder.length
        ? (toolbarFullOrder as unknown as string[])
        : (toolbarOrder as unknown as string[]),
    }),
  );

  function handleEntryMenuAction(
    id: string,
    entry: VaultEntry,
    tagTarget?: EntryTagTarget,
    previousParentTarget?: EntryPreviousParentTarget,
    reorderTarget?: EntryReorderTarget,
    groupedTarget?: EntryGroupedActionTarget,
  ): void {
    if (id === "select-similar-password-group") {
      if (!groupedTarget || isCommandSurfaceOpen()) return;
      const entries = entrySimilarGroupPlan(groupedTarget, entry);
      if (!entries) return;
      const leaves = buildEntryMenuItems({
        entry,
        selectedCount: groupedTarget.uuids.length,
        isDesktop: isTauriRuntime(),
        locale: settings.general.language,
        similarPasswordGroupCount: entries.length,
      }).filter((item) => item.id === id);
      if (leaves.length !== 1 || leaves[0].disabled || leaves[0].children?.length) return;
      selection.selectedUuids = new Set(entries.map((member) => member.uuid));
      selection.selectedEntry = entry;
      selection.selectionAnchor = null;
      selection.selectionVersion += 1;
      similarSelectionAnchor = null;
      return;
    }
    if (id === "select-duplicate-password-group") {
      if (!groupedTarget || isCommandSurfaceOpen()) return;
      const entries = entryDuplicateGroupPlan(groupedTarget, entry);
      if (!entries) return;
      const leaves = buildEntryMenuItems({
        entry,
        selectedCount: groupedTarget.uuids.length,
        isDesktop: isTauriRuntime(),
        locale: settings.general.language,
        duplicatePasswordGroupCount: entries.length,
      }).filter((item) => item.id === id);
      if (leaves.length !== 1 || leaves[0].disabled || leaves[0].children?.length) return;
      selection.selectedUuids = new Set(entries.map((member) => member.uuid));
      selection.selectedEntry = entry;
      selection.selectionAnchor = null;
      return;
    }
    if (entryGroupedMenuPath(id)) {
      if (
        !groupedTarget ||
        !entryGroupedSourceCurrent(groupedTarget, entry) ||
        isCommandSurfaceOpen()
      )
        return;
      const nativeInput = isTauriRuntime() && !isMobile();
      const items = buildEntryMenuItems({
        entry,
        selectedCount: groupedTarget.uuids.length,
        locale: settings.general.language,
        isDesktop: isTauriRuntime(),
        canCopyValues: true,
        canAutoType: nativeInput,
        canTcato: nativeInput,
        canAutoTypeHotp: nativeInput && !currentVault?.readOnly,
        showAdvAutoTypeCommands: settings.general.showAdvAutoTypeCommands,
      });
      if (!enabledEntryGroupedAction(items, id)) return;
    }
    const movement = resolveEntryReorderAction(id);
    if (id === "entry-move-previous-parent" || id === "entry-move-to-group" || movement) {
      if (!previousParentTarget || !canMutateEntryTags() || isMobile() || isCommandSurfaceOpen())
        return;
      const items = buildEntryMenuItems({
        entry,
        selectedCount: previousParentTarget.uuids.length,
        locale: settings.general.language,
        isDesktop: isTauriRuntime(),
        canMovePreviousParent: !!entryPreviousParentPlan(previousParentTarget),
        canMoveToGroup: (entryMoveGroupTargets(previousParentTarget)?.size ?? 0) > 0,
        canReorderEntries: !!reorderTarget && entryReorderTargetCurrent(reorderTarget),
        entryReorderAvailable: reorderTarget?.sourceRoot
          ? availableEntryReorders(
              reorderTarget.sourceRoot,
              reorderTarget.uuids,
              entryReorderContext,
            )
          : new Set<EntryReorder>(),
      });
      const parents = items.filter((item) => item.id === "entry-rearrange");
      if (parents.length !== 1 || parents[0].disabled) return;
      const leaves = parents[0].children?.filter((item) => item.id === id) ?? [];
      if (leaves.length !== 1 || leaves[0].disabled || leaves[0].children?.length) return;
      if (movement && reorderTarget) void reorderEntries(reorderTarget, movement);
      else if (id === "entry-move-previous-parent")
        void moveEntriesPreviousParent(previousParentTarget);
      else if (id === "entry-move-to-group") openEntryMoveGroup(previousParentTarget);
      return;
    }
    if (id === "entry-icon") {
      if (
        !tagTarget ||
        !canMutateEntryTags() ||
        !entryTagTargetCurrent(tagTarget) ||
        !tagTarget.uuids.length ||
        tagTarget.uuids.length > 10_000
      )
        return;
      const first = allEntries.find((value) => value.uuid === tagTarget.uuids[0]);
      if (!first) return;
      const icons = buildEntryCustomIconChoices(currentVault?.customIcons ?? {});
      entryIconDraft = {
        ...tagTarget,
        uuids: [...tagTarget.uuids],
        icon: first.customIcon
          ? { kind: "custom", uuid: first.customIcon }
          : { kind: "builtIn", index: first.icon ?? 0 },
        customIcons:
          icons === null ? null : Object.fromEntries(icons.map((icon) => [icon.uuid, icon.url])),
        previewLoading: true,
        previewUnavailable: 0,
        previewError: "",
      };
      void loadIconPickerPreviews(entryIconDraft, "entry");
      return;
    }
    if (id === "entry-expire-now" || id === "entry-expire-never") {
      if (tagTarget)
        void runEntryQuickEdit(tagTarget, {
          kind: "expiry",
          action: id === "entry-expire-now" ? "now" : "never",
        });
      return;
    }
    if (id.startsWith("entry-color-")) {
      if (!tagTarget || !canMutateEntryTags() || !entryTagTargetCurrent(tagTarget)) return;
      if (id === "entry-color-custom") {
        entryColorDraft = { ...tagTarget, uuids: [...tagTarget.uuids], color: entry.color ?? "" };
        return;
      }
      const color = resolveEntryColorAction(id);
      if (color !== undefined) void runEntryQuickEdit(tagTarget, { kind: "color", color });
      return;
    }
    if (id.startsWith("entry-tag-") && tagTarget) {
      handleEntryTagMenuAction(id, tagTarget);
      return;
    }
    const otpKind = advancedAutoTypeOtpKind(id);
    if (otpKind !== undefined) {
      if (
        settings.general.showAdvAutoTypeCommands &&
        isTauriRuntime() &&
        !isMobile() &&
        !busy &&
        !isFileReloadBlocked() &&
        !isVaultClosePending() &&
        entry.hasTotp &&
        (otpKind !== "hotp" || !currentVault?.readOnly)
      )
        void runAutoTypeOtp(entry, otpKind);
      return;
    }
    const advancedSequence = advancedAutoTypeSequence(id);
    if (advancedSequence !== undefined) {
      if (
        settings.general.showAdvAutoTypeCommands &&
        isTauriRuntime() &&
        !isMobile() &&
        !busy &&
        !isFileReloadBlocked() &&
        !isVaultClosePending()
      )
        void runAutoType(entry, advancedSequence);
      return;
    }
    if (id === "duplicate") {
      openEntryDuplication(entry);
      return;
    }
    if (id === "edit" || id === "edit-selected") openEditEntry(entry);
    else if (id === "copy-username" && entry.username) void copyEntryUsername(entry);
    else if (id === "copy-password") void copyEntryPassword(entry);
    else if (id === "copy-url" && entry.url)
      void copyEntryValue(entry.url, t(settings.general.language, "page.fieldUrl"));
    else if (id === "exchange-copy-encrypted") void copyEntriesExchange(true);
    else if (id === "exchange-copy") void copyEntriesExchange(false);
    else if (id === "exchange-paste") void pasteEntriesExchange();
    else if (id === "autotype") void runAutoType(entry);
    else if (id === "autotype-password") void runAutoType(entry, AUTOTYPE_PASSWORD_SEQUENCE);
    else if (id === "tcato") void openTcatoOverlay(entry);
    else if (id === "download-favicon") void downloadSelectedFavicons(entry);
    else if (id === "favorite") void toggleFavorite(entry);
    else if (id === "delete") askDeleteEntry(entry);
    else if (id === "delete-selected") askDeleteEntries();
    else if (id === "delete-permanently") askDeleteEntry(entry, true);
    else if (id === "delete-selected-permanently") askDeleteEntries(true);
  }

  /** Password-only variant: fills just the password, no submit. */
  const AUTOTYPE_PASSWORD_SEQUENCE = "{PASSWORD}";

  async function runAutoTypeOtp(entry: VaultEntry, kind: "hotp" | "totp"): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    const epoch = vault.getSessionEpoch(view.sessionId);
    try {
      const status = await vault.callInSession(view.sessionId, () =>
        vault.autoTypeOtp(entry.uuid, kind),
      );
      if (!sessionView.isCurrent(view) || vault.getSessionEpoch(view.sessionId) !== epoch) return;
      if (status === "completed") flash(t(settings.general.language, "page.minimizedHint"));
      else
        flash(
          t(
            settings.general.language,
            status === "cancelled" ? "autoType.otpCancelled" : "autoType.otpFailed",
          ),
          "error",
        );
    } catch {
      if (sessionView.isCurrent(view) && vault.getSessionEpoch(view.sessionId) === epoch)
        flash(t(settings.general.language, "autoType.otpFailed"), "error");
    }
  }

  async function runAutoType(
    entry: VaultEntry,
    sequence?: string,
    requestId?: string,
  ): Promise<void> {
    const view = sessionView.capture();
    if (!view) return;
    const { sessionId } = view;
    try {
      await vault.callInSession(sessionId, () => vault.autoType(entry.uuid, sequence, requestId));
      if (!sessionView.isCurrent(view)) return;
      flash(t(settings.general.language, "page.minimizedHint"));
    } catch (e) {
      if (sessionView.isCurrent(view))
        flash(t(settings.general.language, "page.autotypeFailed", { e: String(e) }), "error");
    }
  }

  /** Open the always-on-top two-channel overlay for manual channel injection. */
  async function openTcatoOverlay(entry: VaultEntry): Promise<void> {
    // Mark the overlay active *synchronously*: focusing it blurs the main
    // window, which would otherwise trip the focus-loss lock before the
    // backend's open event is delivered.
    const focusLockLease = beginTcatoOverlayOpen();
    const view = sessionView.capture();
    const operation = tcatoOperations.begin();
    try {
      if (!view) throw new Error(t(settings.general.language, "error.noOpenDb"));
      await invoke("open_tcato_overlay", { sessionId: view.sessionId, uuid: entry.uuid });
      focusLockLease.confirm();
    } catch (e) {
      if (view && sessionView.isCurrent(view) && tcatoOperations.isCurrent(operation)) {
        flash(t(settings.general.language, "page.tcatoFailed", { e: String(e) }), "error");
      } else if (!view && tcatoOperations.isCurrent(operation)) {
        flash(t(settings.general.language, "page.tcatoFailed", { e: String(e) }), "error");
      }
    } finally {
      focusLockLease.release();
    }
  }

  function handleBlankMenuAction(id: string): void {
    if (id === "new-entry") editor.openCreate();
    else if (id === "new-group") openGroupModal(selectedGroup);
    else if (id === "import-csv") void handleImportCsv();
    else if (id === "import-xml") void handleImportXml();
    else if (id === "import-bitwarden") void handleImportBitwarden();
    else if (id === "import-1password") void handleImportOnePassword();
    else if (id === "import-1pux") void handleImportOnePux();
    else if (id === "select-all") selectAllEntries();
    else if (id === "save") void handleSave();
    else if (id === "save-as") void handleSaveAs();
    else if (id === "save-to-remote") openRemoteUpload();
    else if (id === "similar-passwords") similarOpen = true;
    else if (id === "expired-entries") expiredOpen = true;
    else if (id === "large-entries") largeOpen = true;
    else if (id === "database-changes") void openDatabaseChanges(captureExpiryFindTarget());
    else if (id === "change-timeline") timelineOpen = true;
    else if (id === "hibp-check") hibpOpen = true;
    else if (id === "clear-history") void handleClearHistory();
    else if (id === "lock") void handleLock();
    else if (id === "refresh") void vault.refresh();
    else if (id === "export-csv") void handleExportCsv();
    else if (id === "export-xml") void handleExportXml();
    else if (id === "export-kdbx") handleExportKdbx();
    else if (id === "export-emergency") emergencyExportOpen = true;
    else if (id === "db-settings") dbSettingsOpen = true;
  }

  function openAdvancedSearch(
    profile: SavedSearch | null = null,
    range: SearchProfileRange = "current",
    groupSource?: { uuid: string; root: VaultGroup },
  ): void {
    if (
      !currentVault ||
      busy ||
      $fileReloadApplying ||
      isVaultClosePending() ||
      isCommandSurfaceOpen()
    )
      return;
    const view = sessionView.capture();
    if (!view || view.sessionId !== currentVaultSessionId) return;
    if (
      groupSource &&
      (groupSource.root !== currentVault.root || !treeIndex?.groupByUuid.has(groupSource.uuid))
    )
      return;
    const groupUuid =
      groupSource?.uuid ??
      (selectedGroup && treeIndex?.groupByUuid.has(selectedGroup) ? selectedGroup : null);
    if (range === "selectedGroup" && groupUuid === null) return;
    advancedSearchDraft = {
      view,
      epoch: vault.getSessionEpoch(view.sessionId),
      currentGroupUuid: browseGroup,
      groupUuid,
      range,
      profile: profile
        ? { name: profile.name, query: copySearchProfileQuery(profile.query) }
        : null,
      ...(groupSource ? { sourceRoot: groupSource.root } : {}),
    };
  }

  function advancedSearchDraftCurrent(draft: AdvancedSearchDraft): boolean {
    return (
      advancedSearchDraft === draft &&
      Boolean(currentVault) &&
      currentVaultSessionId === draft.view.sessionId &&
      sessionView.isCurrent(draft.view) &&
      vault.getSessionEpoch(draft.view.sessionId) === draft.epoch &&
      (!draft.sourceRoot || currentVault?.root === draft.sourceRoot)
    );
  }

  $effect(() => {
    const draft = advancedSearchDraft;
    void currentVaultEpoch;
    if (draft && !advancedSearchDraftCurrent(draft)) advancedSearchDraft = null;
  });

  function confirmAdvancedSearch(
    query: AdvancedSearchQuery,
    range: SearchProfileRange,
    draft: AdvancedSearchDraft,
  ): boolean {
    if (!advancedSearchDraftCurrent(draft)) return false;
    return applyAdvancedSearchRange(
      query,
      range,
      range === "current" ? draft.currentGroupUuid : draft.groupUuid,
    );
  }

  function clearAdvancedSearchDraft(draft: AdvancedSearchDraft): boolean {
    if (!advancedSearchDraftCurrent(draft) || busy || $fileReloadApplying || isVaultClosePending())
      return false;
    entryFilterOwner = {};
    search = "";
    advancedQuery = null;
    tagView = null;
    expiryView = null;
    entryReportView = null;
    return true;
  }

  function closeAdvancedSearchDraft(draft: AdvancedSearchDraft): void {
    if (advancedSearchDraft === draft) advancedSearchDraft = null;
  }

  function applyAdvancedSearchRange(
    query: AdvancedSearchQuery,
    range: SearchProfileRange,
    groupUuid: string | null,
  ): boolean {
    if (!currentVault || busy || $fileReloadApplying || isVaultClosePending()) return false;
    if (
      advancedSearchInputError(query) ||
      (!isTauriRuntime() && requiresNativeAdvancedSearch(query))
    )
      return false;
    if (range !== "current" && range !== "database" && range !== "selectedGroup") return false;
    if (
      (range === "selectedGroup" && groupUuid === null) ||
      (range !== "database" && groupUuid !== null && !treeIndex?.groupByUuid.has(groupUuid))
    )
      return false;
    entryFilterOwner = {};
    browseGroup = range === "database" ? null : groupUuid;
    if (range !== "current")
      selectedGroup = browseGroup === currentVault.root.uuid ? null : browseGroup;
    search = "";
    advancedQuery = copySearchProfileQuery(query);
    tagView = null;
    expiryView = null;
    entryReportView = null;
    return true;
  }

  function handleGroupSearch(uuid: string, id: string, context: GroupSearchContext): void {
    if (
      !currentVault ||
      busy ||
      $fileReloadApplying ||
      isFileReloadBlocked() ||
      isVaultClosePending() ||
      isCommandSurfaceOpen() ||
      context.root !== currentVault.root ||
      context.sourceProfiles !== get(appSettings).general.savedSearches ||
      context.locale !== settings.general.language ||
      context.nativeAvailable !== isTauriRuntime() ||
      !treeIndex?.groupByUuid.has(uuid)
    )
      return;
    const action = resolveGroupSearchAction(context, id);
    const view = sessionView.capture();
    if (!action || !view || view.sessionId !== currentVaultSessionId) return;
    if (action.open) {
      openAdvancedSearch(action.profile, action.range, { uuid, root: context.root });
      return;
    }
    if (!action.profile) return;
    const query = copySearchProfileQuery(action.profile.query);
    if (!applyAdvancedSearchRange(query, action.range, uuid)) return;
    appSettings.updateGeneral("lastUsedSearchOptions", normalizeSearchOptions(query));
    const sourceRoot = currentVault.root;
    const epoch = currentVaultEpoch;
    const appliedQuery = advancedQuery;
    const appliedGroup = browseGroup;
    const generation = ++searchFocusGeneration;
    const whenCurrent = (): boolean =>
      generation === searchFocusGeneration &&
      sessionView.isCurrent(view) &&
      currentVaultEpoch === epoch &&
      currentVault?.root === sourceRoot &&
      advancedQuery === appliedQuery &&
      browseGroup === appliedGroup &&
      !search &&
      tagView === null &&
      !$fileReloadApplying &&
      canFocusSearch();
    void tick().then(() => {
      if (whenCurrent()) resultTable?.focusResults(whenCurrent);
    });
  }

  function handleSearchMenuAction(id: string): boolean {
    if (
      id !== "advanced-search" &&
      id !== "clear-search-filters" &&
      !id.startsWith("search-tag:") &&
      !id.startsWith("search-profile-")
    )
      return false;
    if (
      !currentVault ||
      busy ||
      $fileReloadApplying ||
      isVaultClosePending() ||
      isCommandSurfaceOpen()
    )
      return true;
    if (id === "advanced-search") openAdvancedSearch();
    else if (id === "clear-search-filters") {
      entryFilterOwner = {};
      search = "";
      advancedQuery = null;
      tagView = null;
      expiryView = null;
      entryReportView = null;
    } else if (id.startsWith("search-tag:")) {
      const selected = findTagViewAction(tagViewIndex, id);
      const view = sessionView.capture();
      if (!selected || !view || view.sessionId !== currentVaultSessionId) return true;
      const owner = { name: selected.name, view, epoch: currentVaultEpoch };
      entryFilterOwner = {};
      tagView = owner;
      search = "";
      advancedQuery = null;
      browseGroup = null;
      selectedGroup = null;
      selection.selectedEntry = null;
      selection.selectedUuids = new Set();
      selection.selectionAnchor = null;
      const generation = ++searchFocusGeneration;
      const current = (): boolean =>
        tagView === owner &&
        tagViewCurrent &&
        generation === searchFocusGeneration &&
        canFocusSearch();
      void tick().then(() => {
        if (current()) resultTable?.focusResults(current);
      });
    } else {
      const selected = findSearchProfileAction(settings.general.savedSearches, id);
      if (!selected) return true;
      const range: SearchProfileRange =
        selected.action === "findDatabase" || selected.action === "openDatabase"
          ? "database"
          : selected.action === "findGroup" || selected.action === "openGroup"
            ? "selectedGroup"
            : "current";
      if (
        selected.action === "open" ||
        selected.action === "openDatabase" ||
        selected.action === "openGroup"
      )
        openAdvancedSearch(selected.profile, range);
      else {
        const query = copySearchProfileQuery(selected.profile.query);
        if (
          !applyAdvancedSearchRange(query, range, range === "current" ? browseGroup : selectedGroup)
        )
          return true;
        appSettings.updateGeneral("lastUsedSearchOptions", normalizeSearchOptions(query));
      }
    }
    return true;
  }

  function expirySourceCurrent(owner: ExpiryFindSource): boolean {
    return (
      !expiryFindDisposed &&
      sessionView.isCurrent(owner.view) &&
      currentVaultSessionId === owner.view.sessionId &&
      vault.getSessionEpoch(owner.view.sessionId) === owner.epoch &&
      currentVault?.revision === owner.revision &&
      currentVault?.root === owner.root &&
      owner.sourceCurrent() &&
      !busy &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending()
    );
  }

  function captureExpiryFindTarget(): ExpiryFindTarget | null {
    const view = sessionView.capture();
    const source = vault.get();
    const root = currentVault?.root;
    const revision = currentVault?.revision;
    if (
      !view ||
      !source ||
      !root ||
      revision === undefined ||
      !Number.isSafeInteger(revision) ||
      revision < 0
    )
      return null;
    const query = search;
    const advanced = advancedQuery;
    const tag = tagView;
    const browse = browseGroup;
    const group = selectedGroup;
    const expiryOwner = expiryView;
    const reportOwner = entryReportView;
    const filterOwner = entryFilterOwner;
    return {
      view,
      epoch: vault.getSessionEpoch(view.sessionId),
      revision,
      root,
      sourceCurrent: () => vault.get() === source && currentVault?.root === root,
      filterCurrent: () =>
        entryFilterOwner === filterOwner &&
        search === query &&
        advancedQuery === advanced &&
        tagView === tag &&
        browseGroup === browse &&
        selectedGroup === group &&
        expiryView === expiryOwner &&
        entryReportView === reportOwner,
    };
  }

  function expiryFindTargetCurrent(target: ExpiryFindTarget | null): boolean {
    return !!target && expirySourceCurrent(target) && target.filterCurrent();
  }

  function databaseChangesDraftCurrent(draft: DatabaseChangesDraft): boolean {
    return databaseChangesDraft === draft && expiryFindTargetCurrent(draft);
  }

  function closeDatabaseChanges(draft: DatabaseChangesDraft): void {
    if (databaseChangesDraft === draft) databaseChangesDraft = null;
    void vault.cancelAdvancedSearch(draft.requestId).catch(() => undefined);
  }

  $effect(() => {
    const draft = databaseChangesDraft;
    if (draft && !databaseChangesDraftCurrent(draft)) databaseChangesDraft = null;
    return () => {
      if (draft) void vault.cancelAdvancedSearch(draft.requestId).catch(() => undefined);
    };
  });

  async function openDatabaseChanges(target: ExpiryFindTarget | null): Promise<void> {
    if (!target || !expiryFindTargetCurrent(target) || isCommandSurfaceOpen() || !isTauriRuntime())
      return;
    const status = $state({
      rows: [] as DatabaseChangeDisplayRow[],
      pending: true,
      error: false,
    });
    const draft: DatabaseChangesDraft = { ...target, requestId: crypto.randomUUID(), status };
    databaseChangesDraft = draft;
    const current = (): boolean => databaseChangesDraftCurrent(draft);
    try {
      const result = await vault.callInSession(draft.view.sessionId, () =>
        vault.findDatabaseChanges(draft.revision, draft.requestId, current),
      );
      if (!current()) return;
      const rows = databaseChangeDisplayRows(currentVault!.root, result, draft.revision);
      if (!rows) throw new Error("DATABASE_CHANGE_LOG_UNAVAILABLE");
      status.rows = rows;
      status.pending = false;
    } catch {
      if (!current()) return;
      status.rows = [];
      status.pending = false;
      status.error = true;
    }
  }

  function locateDatabaseChange(draft: DatabaseChangesDraft, row: DatabaseChangeDisplayRow): void {
    if (
      !databaseChangesDraftCurrent(draft) ||
      draft.status.pending ||
      draft.status.error ||
      !row.locatable ||
      !draft.status.rows.includes(row)
    )
      return;
    closeDatabaseChanges(draft);
    entryFilterOwner = {};
    search = "";
    advancedQuery = null;
    tagView = null;
    expiryView = null;
    entryReportView = null;
    revealGroupUuid = null;
    if (row.objectType === "entry") {
      const entry = treeIndex?.entryByUuid.get(row.objectId as string);
      if (!entry) return;
      browseGroup = entry.groupUuid;
      selectedGroup = entry.groupUuid === draft.root.uuid ? null : entry.groupUuid;
      setSingleSelection(entry);
      void tick().then(() => {
        if (
          expirySourceCurrent(draft) &&
          databaseChangesDraft === null &&
          selection.selectedEntry === entry
        )
          revealGroupUuid = entry.groupUuid;
      });
    } else if (row.objectType === "group") {
      const group = treeIndex?.groupByUuid.get(row.objectId as string);
      if (!group) return;
      browseGroup = group.uuid;
      selectedGroup = group.uuid === draft.root.uuid ? null : group.uuid;
      setSingleSelection(null);
    }
  }

  function historyEventsDraftCurrent(draft: HistoryEventsDraft): boolean {
    return historyEventsDraft === draft && expiryFindTargetCurrent(draft);
  }

  function closeHistoryEvents(draft: HistoryEventsDraft): void {
    if (historyEventsDraft === draft) historyEventsDraft = null;
    void vault.cancelAdvancedSearch(draft.requestId).catch(() => undefined);
  }

  $effect(() => {
    const draft = historyEventsDraft;
    if (draft && !historyEventsDraftCurrent(draft)) historyEventsDraft = null;
    return () => {
      if (draft) void vault.cancelAdvancedSearch(draft.requestId).catch(() => undefined);
    };
  });
  onDestroy(() => {
    const draft = historyEventsDraft;
    historyEventsDraft = null;
    if (draft) void vault.cancelAdvancedSearch(draft.requestId).catch(() => undefined);
  });

  async function openHistoryEvents(target: ExpiryFindTarget): Promise<void> {
    const context = historyEventFindContext;
    if (
      !context ||
      context.root !== target.root ||
      !expiryFindTargetCurrent(target) ||
      isCommandSurfaceOpen() ||
      !isTauriRuntime()
    )
      return;
    const status = $state({ rows: [] as HistoryEventDisplayRow[], pending: true, error: false });
    const draft: HistoryEventsDraft = {
      ...target,
      context,
      requestId: crypto.randomUUID(),
      status,
    };
    historyEventsDraft = draft;
    const current = (): boolean => historyEventsDraftCurrent(draft);
    try {
      const result = await vault.callInSession(draft.view.sessionId, () =>
        vault.findHistoryEvents(draft.revision, draft.requestId, current),
      );
      if (!current()) return;
      const copy = copyHistoryEventFindResult(draft.root, result, draft.revision, context);
      if (!copy) throw new Error("HISTORY_EVENT_FIND_UNAVAILABLE");
      status.rows = historyEventDisplayRows(context, copy, currentVault?.customIcons ?? {});
      status.pending = false;
    } catch {
      if (!current()) return;
      status.rows = [];
      status.pending = false;
      status.error = true;
    }
  }

  function selectHistoryEvent(draft: HistoryEventsDraft, entryId: string): void {
    if (
      !historyEventsDraftCurrent(draft) ||
      draft.status.pending ||
      draft.status.error ||
      !draft.context.entries.has(entryId) ||
      !draft.status.rows.some((row) => row.event.entryId === entryId)
    )
      return;
    const entry = draft.context.entries.get(entryId)!.entry;
    if (treeIndex?.entryByUuid.get(entryId) !== entry) return;
    closeHistoryEvents(draft);
    const filter = {};
    entryFilterOwner = filter;
    search = "";
    advancedQuery = null;
    tagView = null;
    expiryView = null;
    entryReportView = null;
    browseGroup = entry.groupUuid;
    selectedGroup = entry.groupUuid === draft.root.uuid ? null : entry.groupUuid;
    setSingleSelection(entry);
    revealGroupUuid = null;
    const current = (): boolean =>
      expirySourceCurrent(draft) &&
      historyEventsDraft === null &&
      entryFilterOwner === filter &&
      selection.selectedEntry?.uuid === entryId &&
      selection.selectedUuids.size === 1 &&
      selection.selectedUuids.has(entryId) &&
      browseGroup === entry.groupUuid &&
      !search &&
      !advancedQuery &&
      !tagView &&
      !expiryView &&
      !entryReportView &&
      !isCommandSurfaceOpen();
    void tick().then(() => {
      if (!current()) return;
      revealGroupUuid = entry.groupUuid;
      return resultTable?.focusResults(current);
    });
  }

  async function applyExpiryFind(range: ExpiryFindRange, target: ExpiryFindTarget): Promise<void> {
    if (!expiryFindContext || !expiryFindTargetCurrent(target) || isCommandSurfaceOpen()) return;
    entryFilterOwner = {};
    search = "";
    advancedQuery = null;
    tagView = null;
    expiryView = null;
    entryReportView = null;
    browseGroup = null;
    selectedGroup = null;
    selection.selectedEntry = null;
    selection.selectedUuids = new Set();
    selection.selectionAnchor = null;
    const status = $state({ ids: new Set<string>(), pending: true, error: false });
    const owner: ExpiryFindView = {
      view: target.view,
      epoch: target.epoch,
      revision: target.revision,
      root: target.root,
      sourceCurrent: target.sourceCurrent,
      range,
      requestId: crypto.randomUUID(),
      status,
    };
    expiryView = owner;
    const generation = ++searchFocusGeneration;
    const current = (): boolean =>
      expiryView === owner &&
      expirySourceCurrent(owner) &&
      !search.trim() &&
      !advancedQuery &&
      !tagView;
    try {
      const result = isTauriRuntime()
        ? await vault.callInSession(owner.view.sessionId, () =>
            vault.findExpiry(range, owner.revision, owner.requestId, current),
          )
        : null;
      if (!current()) return;
      const ids = result
        ? copyExpiryFindIds(owner.root, result, owner.revision, expiryFindContext)
        : browserExpiryFindIds(owner.root, range);
      if (!ids) throw new Error("EXPIRY_FIND_UNAVAILABLE");
      owner.status.ids = ids;
      owner.status.pending = false;
      const focusCurrent = (): boolean =>
        current() &&
        generation === searchFocusGeneration &&
        canFocusSearch() &&
        !isCommandSurfaceOpen() &&
        browseGroup === null &&
        selectedGroup === null &&
        selection.selectedEntry === null &&
        selection.selectedUuids.size === 0;
      await tick();
      if (focusCurrent()) resultTable?.focusResults(focusCurrent);
    } catch {
      if (!current()) return;
      owner.status.ids = new Set();
      owner.status.pending = false;
      owner.status.error = true;
      flash(t(settings.general.language, "expiryFind.failed"), "error");
    }
  }

  async function applyEntryMetadataFind(
    kind: EntryMetadataFindKind,
    target: ExpiryFindTarget,
  ): Promise<void> {
    if (!expiryFindTargetCurrent(target) || isCommandSurfaceOpen()) return;
    const context = entryMetadataFindContext;
    const report = context?.[kind];
    if (!report || context?.root !== target.root) return;
    entryFilterOwner = {};
    search = "";
    advancedQuery = null;
    tagView = null;
    expiryView = null;
    entryReportView = null;
    browseGroup = null;
    selectedGroup = null;
    selection.selectedEntry = null;
    selection.selectedUuids = new Set();
    selection.selectionAnchor = null;
    const columnState = $state({
      width: kind === "lastModified" ? 190 : kind === "historyCount" ? 80 : 110,
    });
    const owner: EntryReportView = {
      view: target.view,
      epoch: target.epoch,
      revision: target.revision,
      root: target.root,
      sourceCurrent: target.sourceCurrent,
      report: { kind, entryIds: new Set(report.entryIds), rank: new Map(report.rank) },
      columnState,
    };
    entryReportView = owner;
    const generation = ++searchFocusGeneration;
    const focusCurrent = (): boolean =>
      entryReportView === owner &&
      expirySourceCurrent(owner) &&
      generation === searchFocusGeneration &&
      canFocusSearch() &&
      !isCommandSurfaceOpen() &&
      !search.trim() &&
      !advancedQuery &&
      !tagView &&
      !expiryView &&
      browseGroup === null &&
      selectedGroup === null &&
      selection.selectedEntry === null &&
      selection.selectedUuids.size === 0;
    try {
      await tick();
      if (focusCurrent()) resultTable?.focusResults(focusCurrent);
    } catch {
      /* Optional focus keeps the published report available. */
    }
  }

  async function applyDuplicatePasswordFind(target: ExpiryFindTarget): Promise<void> {
    const context = duplicatePasswordFindContext;
    if (
      !context ||
      context.root !== target.root ||
      !expiryFindTargetCurrent(target) ||
      isCommandSurfaceOpen() ||
      !isTauriRuntime()
    )
      return;
    entryFilterOwner = {};
    search = "";
    advancedQuery = null;
    tagView = null;
    expiryView = null;
    entryReportView = null;
    browseGroup = null;
    selectedGroup = null;
    selection.selectedEntry = null;
    selection.selectedUuids = new Set();
    selection.selectionAnchor = null;
    let report = $state.raw<DuplicatePasswordReport>({
      kind: "duplicates",
      groups: [],
      entryIds: new Set(),
      rank: new Map(),
    });
    const status = $state({ pending: true, error: false });
    const owner: EntryReportView = {
      view: target.view,
      epoch: target.epoch,
      revision: target.revision,
      root: target.root,
      sourceCurrent: target.sourceCurrent,
      requestId: crypto.randomUUID(),
      get report() {
        return report;
      },
      columnState: { width: 110 },
      status,
    };
    entryReportView = owner;
    const generation = ++searchFocusGeneration;
    const current = (): boolean =>
      entryReportView === owner &&
      expirySourceCurrent(owner) &&
      !search.trim() &&
      !advancedQuery &&
      !tagView &&
      !expiryView;
    try {
      const result = await vault.callInSession(owner.view.sessionId, () =>
        vault.findDuplicatePasswords(owner.revision, owner.requestId!, current),
      );
      if (!current()) return;
      const copied = copyDuplicatePasswordFindReport(owner.root, result, owner.revision, context);
      if (!copied) throw new Error("DUPLICATE_PASSWORD_FIND_UNAVAILABLE");
      report = copied;
      status.pending = false;
      const focusCurrent = (): boolean =>
        current() &&
        generation === searchFocusGeneration &&
        canFocusSearch() &&
        !isCommandSurfaceOpen() &&
        browseGroup === null &&
        selectedGroup === null &&
        selection.selectedEntry === null &&
        selection.selectedUuids.size === 0;
      await tick();
      if (focusCurrent()) resultTable?.focusResults(focusCurrent);
    } catch {
      if (!current()) return;
      status.pending = false;
      status.error = true;
      flash(t(settings.general.language, "duplicatePasswordFind.failed"), "error");
    }
  }

  async function applyPasswordQualityFind(target: ExpiryFindTarget): Promise<void> {
    const context = passwordQualityFindContext;
    if (
      !context ||
      context.root !== target.root ||
      !expiryFindTargetCurrent(target) ||
      isCommandSurfaceOpen() ||
      !isTauriRuntime()
    )
      return;
    entryFilterOwner = {};
    search = "";
    advancedQuery = null;
    tagView = null;
    expiryView = null;
    entryReportView = null;
    browseGroup = null;
    selectedGroup = null;
    selection.selectedEntry = null;
    selection.selectedUuids = new Set();
    selection.selectionAnchor = null;
    let report = $state.raw<PasswordQualityReport>({
      kind: "quality",
      qualities: new Map(),
      entryIds: new Set(),
      rank: new Map(),
    });
    const status = $state({ pending: true, error: false });
    const columnState = $state({ width: 140 });
    const owner: EntryReportView = {
      view: target.view,
      epoch: target.epoch,
      revision: target.revision,
      root: target.root,
      sourceCurrent: target.sourceCurrent,
      requestId: crypto.randomUUID(),
      get report() {
        return report;
      },
      columnState,
      status,
    };
    entryReportView = owner;
    const generation = ++searchFocusGeneration;
    const current = (): boolean =>
      entryReportView === owner &&
      expirySourceCurrent(owner) &&
      !search.trim() &&
      !advancedQuery &&
      !tagView &&
      !expiryView;
    try {
      const result = await vault.callInSession(owner.view.sessionId, () =>
        vault.findPasswordQuality(owner.revision, owner.requestId!, current),
      );
      if (!current()) return;
      const copied = copyPasswordQualityFindReport(owner.root, result, owner.revision, context);
      if (!copied) throw new Error("PASSWORD_QUALITY_FIND_UNAVAILABLE");
      report = copied;
      status.pending = false;
      const focusCurrent = (): boolean =>
        current() &&
        generation === searchFocusGeneration &&
        canFocusSearch() &&
        !isCommandSurfaceOpen() &&
        browseGroup === null &&
        selectedGroup === null &&
        selection.selectedEntry === null &&
        selection.selectedUuids.size === 0;
      await tick();
      if (focusCurrent()) resultTable?.focusResults(focusCurrent);
    } catch {
      if (!current()) return;
      status.pending = false;
      status.error = true;
      flash(t(settings.general.language, "passwordQualityFind.failed"), "error");
    }
  }

  async function applySimilarPasswordFind(
    mode: SimilarPasswordFindMode,
    target: ExpiryFindTarget,
  ): Promise<void> {
    const context = similarPasswordFindContext;
    if (
      (mode !== "pairs" && mode !== "clusters") ||
      !context ||
      context.root !== target.root ||
      !expiryFindTargetCurrent(target) ||
      isCommandSurfaceOpen() ||
      !isTauriRuntime()
    )
      return;
    entryFilterOwner = {};
    search = "";
    advancedQuery = null;
    tagView = null;
    expiryView = null;
    entryReportView = null;
    browseGroup = null;
    selectedGroup = null;
    selection.selectedEntry = null;
    selection.selectedUuids = new Set();
    selection.selectionAnchor = null;
    let report = $state.raw<SimilarPasswordReport>({
      kind: mode === "pairs" ? "similarPairs" : "similarClusters",
      result: { revision: target.revision, mode, pairs: [], clusters: [] },
      entryIds: new Set(),
      rank: new Map(),
    });
    const status = $state({ pending: true, error: false });
    const columnState = $state({ width: 110 });
    const owner: EntryReportView = {
      view: target.view,
      epoch: target.epoch,
      revision: target.revision,
      root: target.root,
      sourceCurrent: target.sourceCurrent,
      requestId: crypto.randomUUID(),
      get report() {
        return report;
      },
      columnState,
      status,
    };
    entryReportView = owner;
    const generation = ++searchFocusGeneration;
    const current = (): boolean =>
      entryReportView === owner &&
      expirySourceCurrent(owner) &&
      !search.trim() &&
      !advancedQuery &&
      !tagView &&
      !expiryView;
    try {
      const result = await vault.callInSession(owner.view.sessionId, () =>
        vault.findSimilarPasswords(mode, owner.revision, owner.requestId!, current),
      );
      if (!current()) return;
      const copied = copySimilarPasswordFindReport(
        owner.root,
        result,
        owner.revision,
        mode,
        context,
      );
      if (!copied) throw new Error("SIMILAR_PASSWORD_FIND_UNAVAILABLE");
      report = copied;
      status.pending = false;
      const focusCurrent = (): boolean =>
        current() &&
        generation === searchFocusGeneration &&
        canFocusSearch() &&
        !isCommandSurfaceOpen() &&
        browseGroup === null &&
        selectedGroup === null &&
        selection.selectedEntry === null &&
        selection.selectedUuids.size === 0;
      await tick();
      if (focusCurrent()) resultTable?.focusResults(focusCurrent);
    } catch {
      if (!current()) return;
      status.pending = false;
      status.error = true;
      flash(
        t(
          settings.general.language,
          mode === "pairs"
            ? "similarPasswordFind.pairsFailed"
            : "similarPasswordFind.clustersFailed",
        ),
        "error",
      );
    }
  }

  function entryDatabaseOrderTargetCurrent(target: EntryDatabaseOrderTarget | null): boolean {
    return (
      !entryDatabaseOrderDisposed &&
      !!target &&
      sessionView.isCurrent(target.view) &&
      vault.getSessionEpoch(target.view.sessionId) === target.epoch &&
      currentVault?.root === target.root &&
      target.sourceCurrent() &&
      (entryReportView ? false : databaseOrder) === target.enabled &&
      !busy &&
      !$fileReloadApplying &&
      !isFileReloadBlocked() &&
      !isVaultClosePending()
    );
  }

  function handleToolbarMenuAction(
    id: string,
    orderTarget?: EntryDatabaseOrderTarget | null,
    locateTarget?: EntryParentNavigationTarget | null,
    expiryTarget?: ExpiryFindTarget | null,
    columnsTarget?: EntryColumnsTarget | null,
    detailTarget?: EntryDetailVisibilityTarget | null,
    toolbarTarget?: ToolbarVisibilityTarget | null,
    languageTarget?: ViewLanguageTarget | null,
  ): void {
    if (id === "view-language-zh-CN" || id === "view-language-en") {
      if (!languageTarget?.current()) return;
      const next = viewLanguageMenuAction(
        buildToolbarMenuItems({
          locale: settings.general.language,
          detailVisible: layout.detailVisible,
          canChangeLanguage: true,
          busy,
        }),
        id,
        settings.general.language,
      );
      if (next === null || !languageTarget.current()) return;
      appSettings.updateGeneral("language", next);
      return;
    }
    if (id === "toggle-toolbar" || id === "toolbar-new-entry" || id === "toolbar-save") {
      if (!toolbarTarget?.current()) return;
      const items = buildToolbarMenuItems({
        locale: settings.general.language,
        detailVisible: layout.detailVisible,
        busy,
        showToolbar: settings.general.showToolbar,
        canSetToolbarVisibility: true,
        canCreateEntry: !currentVault?.readOnly,
        canSaveEntryChanges: canSaveDatabase(
          currentVault,
          settings.general.disableSaveIfNotModified,
        ),
      });
      if (id === "toggle-toolbar") {
        const next = toolbarVisibilityMenuAction(items, id);
        if (next !== null && toolbarTarget.current())
          appSettings.updateGeneral("showToolbar", next);
      } else {
        if (settings.general.showToolbar || !toolbarTarget.current()) return;
        const action = collapsedToolbarMenuAction(items, id);
        if (!toolbarTarget.current()) return;
        if (action === "create") editor.openCreate();
        else if (action === "save") void handleSave();
      }
      return;
    }
    if (id === "toggle-detail") {
      if (!detailTarget?.current()) return;
      const next = detailVisibilityMenuAction(
        buildToolbarMenuItems({
          locale: settings.general.language,
          detailVisible: layout.detailVisible,
          showDetailOnSelect: settings.general.showDetailOnSelect,
          canSetDetailVisibility: true,
          busy,
        }),
        id,
      );
      if (next === null || !detailTarget.current()) return;
      appSettings.updateGeneral("showDetailOnSelect", next);
      return;
    }
    if (id.startsWith("entry-sort-")) {
      if (!columnsTarget?.current() || entryReportView || isCommandSurfaceOpen()) return;
      const model = currentEntrySortMenu(true);
      if (!model) return;
      const action = resolveEntrySortMenuAction(
        buildToolbarMenuItems({
          locale: settings.general.language,
          detailVisible: layout.detailVisible,
          entrySortMenu: model,
          databaseOrder,
          busy,
        }),
        id,
      );
      if (!action || !columnsTarget.current() || entryReportView || isCommandSurfaceOpen()) return;
      if ("column" in action) {
        if (databaseOrder || sortCol !== action.column) {
          databaseOrder = false;
          sortCol = action.column;
          sortDir = "asc";
        }
      } else {
        databaseOrder = false;
        sortDir = action.direction;
      }
      return;
    }
    if (id === "configure-columns") {
      if (!columnsTarget?.current() || isCommandSurfaceOpen()) return;
      if (
        !entryColumnsMenuEnabled(
          buildToolbarMenuItems({
            locale: settings.general.language,
            detailVisible: layout.detailVisible,
            canConfigureColumns: true,
            busy,
          }),
          id,
        )
      )
        return;
      openEntryColumnsDialog(columnsTarget);
      return;
    }
    if (id === "toggle-always-on-top") {
      if (
        !isTauriRuntime() ||
        isMobile() ||
        busy ||
        $fileReloadApplying ||
        isFileReloadBlocked() ||
        isVaultClosePending() ||
        isCommandSurfaceOpen()
      )
        return;
      const next = alwaysOnTopMenuAction(
        buildToolbarMenuItems({
          locale: settings.general.language,
          detailVisible: layout.detailVisible,
          alwaysOnTop: settings.general.alwaysOnTop,
          canSetAlwaysOnTop: true,
          busy,
        }),
        id,
      );
      if (next !== null && next !== settings.general.alwaysOnTop)
        appSettings.updateGeneral("alwaysOnTop", next);
      return;
    }
    if (id.startsWith("detail-position-")) {
      if (
        !currentVault ||
        busy ||
        $fileReloadApplying ||
        isFileReloadBlocked() ||
        isVaultClosePending() ||
        isCommandSurfaceOpen()
      )
        return;
      const position = detailPaneMenuAction(
        buildToolbarMenuItems({
          locale: settings.general.language,
          detailVisible: layout.detailVisible,
          detailPanePosition: settings.general.detailPanePosition,
          canChangeDetailPosition: true,
          busy,
        }),
        id,
      );
      if (position && position !== settings.general.detailPanePosition)
        appSettings.updateGeneral("detailPanePosition", position);
      return;
    }
    if (id === "find-similar-password-pairs" || id === "find-similar-password-clusters") {
      if (
        !expiryTarget ||
        !similarPasswordFindContext ||
        similarPasswordFindContext.root !== expiryTarget.root ||
        !expiryFindTargetCurrent(expiryTarget) ||
        isCommandSurfaceOpen()
      )
        return;
      const parents = buildToolbarMenuItems({
        locale: settings.general.language,
        detailVisible: layout.detailVisible,
        busy,
        canSearch: true,
        canFindSimilarPasswords: isTauriRuntime() && !!similarPasswordFindContext,
      }).filter((item) => item.id === "search");
      if (parents.length !== 1 || parents[0].disabled) return;
      const leaves = parents[0].children?.filter((item) => item.id === id) ?? [];
      if (leaves.length !== 1 || leaves[0].disabled || leaves[0].children?.length) return;
      void applySimilarPasswordFind(
        id === "find-similar-password-pairs" ? "pairs" : "clusters",
        expiryTarget,
      );
      return;
    }
    if (id === "find-duplicate-passwords") {
      if (
        !expiryTarget ||
        !duplicatePasswordFindContext ||
        duplicatePasswordFindContext.root !== expiryTarget.root ||
        !expiryFindTargetCurrent(expiryTarget) ||
        isCommandSurfaceOpen()
      )
        return;
      const parents = buildToolbarMenuItems({
        locale: settings.general.language,
        detailVisible: layout.detailVisible,
        busy,
        canSearch: true,
        canFindDuplicatePasswords: isTauriRuntime() && !!duplicatePasswordFindContext,
      }).filter((item) => item.id === "search");
      if (parents.length !== 1 || parents[0].disabled) return;
      const leaves = parents[0].children?.filter((item) => item.id === id) ?? [];
      if (leaves.length !== 1 || leaves[0].disabled || leaves[0].children?.length) return;
      void applyDuplicatePasswordFind(expiryTarget);
      return;
    }
    if (id === "find-history-events") {
      if (
        !expiryTarget ||
        !historyEventFindContext ||
        historyEventFindContext.root !== expiryTarget.root ||
        !expiryFindTargetCurrent(expiryTarget) ||
        isCommandSurfaceOpen()
      )
        return;
      const parents = buildToolbarMenuItems({
        locale: settings.general.language,
        detailVisible: layout.detailVisible,
        busy,
        canSearch: true,
        canFindHistoryEvents: isTauriRuntime() && !!historyEventFindContext,
      }).filter((item) => item.id === "search");
      if (parents.length !== 1 || parents[0].disabled) return;
      const leaves = parents[0].children?.filter((item) => item.id === id) ?? [];
      if (leaves.length !== 1 || leaves[0].disabled || leaves[0].children?.length) return;
      void openHistoryEvents(expiryTarget);
      return;
    }
    if (id === "find-password-quality") {
      if (
        !expiryTarget ||
        !passwordQualityFindContext ||
        passwordQualityFindContext.root !== expiryTarget.root ||
        !expiryFindTargetCurrent(expiryTarget) ||
        isCommandSurfaceOpen()
      )
        return;
      const parents = buildToolbarMenuItems({
        locale: settings.general.language,
        detailVisible: layout.detailVisible,
        busy,
        canSearch: true,
        canFindPasswordQuality: isTauriRuntime() && !!passwordQualityFindContext,
      }).filter((item) => item.id === "search");
      if (parents.length !== 1 || parents[0].disabled) return;
      const leaves = parents[0].children?.filter((item) => item.id === id) ?? [];
      if (leaves.length !== 1 || leaves[0].disabled || leaves[0].children?.length) return;
      void applyPasswordQualityFind(expiryTarget);
      return;
    }
    const reportKind = resolveEntryMetadataFindAction(id);
    if (reportKind) {
      if (!expiryTarget || !expiryFindTargetCurrent(expiryTarget) || isCommandSurfaceOpen()) return;
      const context = entryMetadataFindContext;
      if (!context || context.root !== expiryTarget.root || !context[reportKind]) return;
      const items = buildToolbarMenuItems({
        locale: settings.general.language,
        detailVisible: layout.detailVisible,
        busy,
        canSearch: true,
        canFindLastModified: !!context.lastModified,
        canFindEntriesWithHistory: !!context.historyCount,
        canFindLargeEntries: !!context.large,
      });
      const parents = items.filter((item) => item.id === "search");
      if (parents.length !== 1 || parents[0].disabled) return;
      const leaves = parents[0].children?.filter((item) => item.id === id) ?? [];
      if (leaves.length !== 1 || leaves[0].disabled || leaves[0].children?.length) return;
      void applyEntryMetadataFind(reportKind, expiryTarget);
      return;
    }
    if (id.startsWith("find-expiry-")) {
      const range = resolveExpiryFindAction(id);
      if (
        !range ||
        !expiryFindContext ||
        !expiryTarget ||
        !expiryFindTargetCurrent(expiryTarget) ||
        isCommandSurfaceOpen()
      )
        return;
      const searches = buildToolbarMenuItems({
        detailVisible: layout.detailVisible,
        busy,
        locale: settings.general.language,
        canSearch: !!currentVault && !$fileReloadApplying && !isVaultClosePending(),
        canFindExpiry: !!expiryFindContext && expiryFindTargetCurrent(expiryTarget),
      }).filter((item) => item.id === "search");
      if (searches.length !== 1 || searches[0].disabled) return;
      const ranges = searches[0].children?.filter((item) => item.id === "search-expiry") ?? [];
      if (ranges.length !== 1 || ranges[0].disabled) return;
      const leaves = ranges[0].children?.filter((item) => item.id === id) ?? [];
      if (leaves.length !== 1 || leaves[0].disabled || leaves[0].children?.length) return;
      void applyExpiryFind(range, expiryTarget);
      return;
    }
    if (id === "locate-entry-parent") {
      if (!locateTarget || !entryParentNavigationCurrent(locateTarget) || isCommandSurfaceOpen())
        return;
      const parents = buildToolbarMenuItems({
        detailVisible: layout.detailVisible,
        busy,
        locale: settings.general.language,
        canSearch: !!currentVault && !$fileReloadApplying && !isVaultClosePending(),
        canLocateEntryParent: entryParentNavigationCurrent(locateTarget),
      }).filter((item) => item.id === "search");
      if (parents.length !== 1 || parents[0].disabled) return;
      const leaves = parents[0].children?.filter((item) => item.id === id) ?? [];
      if (leaves.length !== 1 || leaves[0].disabled || leaves[0].children?.length) return;
      locateEntryParentInTree(locateTarget);
      return;
    }
    if (id === "toggle-database-order") {
      if (entryDatabaseOrderTargetCurrent(orderTarget ?? null)) {
        entryFilterOwner = {};
        entryReportView = null;
        databaseOrder = !orderTarget!.enabled;
      }
      return;
    }
    if (handleSearchMenuAction(id)) return;
    if (id === "save-as") void handleSaveAs();
    else if (id === "save-to-remote") openRemoteUpload();
    else if (id === "custom-icons") openStandaloneCustomIcons();
    else if (id === "maintenance-duplicate-entries")
      void openDatabaseMaintenance("duplicateEntries");
    else if (id === "maintenance-empty-groups") void openDatabaseMaintenance("emptyGroups");
    else if (id === "maintenance-unused-icons") void openDatabaseMaintenance("unusedIcons");
    else if (id === "maintenance-repair-tags") void openDatabaseMaintenance("repairTags");
    else if (id === "maintenance-old-history") void openDatabaseMaintenance("oldHistory");
    else if (id === "toggle-hide-passwords") {
      if (currentVault && !busy && !$fileReloadApplying && !isVaultClosePending()) {
        appSettings.updateSecurity("hidePasswordsMain", !settings.security.hidePasswordsMain);
      }
    } else if (id === "toggle-subgroup-entries") {
      entryFilterOwner = {};
      appSettings.updateGeneral("showEntriesOfSubGroups", !settings.general.showEntriesOfSubGroups);
    } else if (id === "list-grouping-auto") appSettings.updateGeneral("listGrouping", "auto");
    else if (id === "list-grouping-on") appSettings.updateGeneral("listGrouping", "on");
    else if (id === "list-grouping-off") appSettings.updateGeneral("listGrouping", "off");
    else if (id === "security-report") void handleOpenReport();
    else if (id === "similar-passwords") similarOpen = true;
    else if (id === "hibp-check") hibpOpen = true;
    else if (id === "import-csv") void handleImportCsv();
    else if (id === "import-xml") void handleImportXml();
    else if (id === "import-bitwarden") void handleImportBitwarden();
    else if (id === "import-1password") void handleImportOnePassword();
    else if (id === "import-1pux") void handleImportOnePux();
    else if (id === "export-csv") void handleExportCsv();
    else if (id === "export-xml") void handleExportXml();
    else if (id === "export-kdbx") handleExportKdbx();
    else if (id === "export-emergency") emergencyExportOpen = true;
    else if (id === "expired-entries") expiredOpen = true;
    else if (id === "large-entries") largeOpen = true;
    else if (id === "database-changes") void openDatabaseChanges(captureExpiryFindTarget());
    else if (id === "clear-history") void handleClearHistory();
    else if (id === "lock") void handleLock();
    else if (id === "db-settings") dbSettingsOpen = true;
    else if (id === "settings") openSettings();
  }
</script>

<svelte:head>
  <title>SecPivot</title>
</svelte:head>

<svelte:window onkeydowncapture={handleShortcutKeydown} onkeydown={handleEscapeKeydown} />

{#if !isTcatoOverlay}<KdfOpenPrompt onready={handleOpenReady} /><FileReloadMonitor />{/if}
{#if !isTcatoOverlay}
  {#each lastPassCsvPrompt ? [lastPassCsvPrompt] : [] as prompt (prompt)}
    <LastPassCsvSettingsDialog
      onconfirm={(decode) => finishLastPassCsvPrompt(decode, prompt)}
      onclose={() => finishLastPassCsvPrompt(null, prompt)}
    />
  {/each}
  {#each bitwardenPrompt ? [bitwardenPrompt] : [] as prompt (prompt)}
    <BitwardenImportSettingsDialog
      onconfirm={(settings) => finishBitwardenPrompt(settings, prompt)}
      onclose={() => finishBitwardenPrompt(null, prompt)}
    />
  {/each}
  {#each xmlExportDraft ? [xmlExportDraft] : [] as draft (draft)}
    <XmlExportDialog
      groupUuid={draft.groupUuid}
      initialScope={draft.sourceCurrent ? "group" : "all"}
      selectedUuids={draft.selectedUuids}
      busy={draft.busy}
      onconfirm={(scope) => void confirmXmlExport(scope, draft)}
      onclose={() => closeXmlExport(draft)}
    />
  {/each}
  {#each kdbxExportDraft ? [kdbxExportDraft] : [] as draft (draft)}
    <KdbxExportDialog
      groupUuid={draft.groupUuid}
      initialScope={draft.sourceCurrent ? "group" : "all"}
      selectedUuids={draft.selectedUuids}
      busy={draft.busy}
      whenCurrent={() => kdbxExportCurrent(draft)}
      onconfirm={(scope, key) => confirmKdbxExport(scope, key, draft)}
      onclose={() => closeKdbxExport(draft)}
    />
  {/each}
  {#each remoteUploadDraft ? [remoteUploadDraft] : [] as draft (draft)}
    <RemoteUploadDialog
      initialProfile={draft.profile}
      suggestedKey={draft.suggestedKey}
      busy={draft.busy}
      error={draft.error}
      conflictKey={draft.conflictKey}
      whenCurrent={() => remoteUploadCurrent(draft)}
      onsubmit={(profile, key, mode, overwrite) =>
        confirmRemoteUpload(profile, key, mode, overwrite, draft)}
      onclose={() => {
        if (remoteUploadDraft === draft && !draft.busy) remoteUploadDraft = null;
      }}
    />
  {/each}
{/if}

{#if isTcatoOverlay}
  <TcatoOverlay />
{:else}
  <main
    class="app-shell compact"
    inert={$fileReloadApplying}
    class:standalone={!currentVault}
    class:mobile={isMobile()}
    class:mobile-nav-open={layout.mobileNavOpen}
    style:--group-gap={`${groupDensity.groupGap}px`}
    style:--group-pad-y={`${groupDensity.groupPaddingY}px`}
    style:--group-indent={`${groupDensity.groupIndent}px`}
    style:--group-radius={`${groupDensity.groupRadius}px`}
    oncontextmenu={(e) => e.preventDefault()}
  >
    {#if currentVault}
      <div class="workspace-header">
        <AppToolbar
          bind:search
          {iconOnlyButtons}
          {toolbarItems}
          {toolbarOrder}
          {toolbarSeparators}
          toolbarFullOrder={toolbarFullOrder as unknown as import("$lib/types/settings").ToolbarButtonId[]}
          toolbarSides={toolbarSides as unknown as Record<
            import("$lib/types/settings").ToolbarButtonId,
            "left" | "right"
          >}
          toolbarFullSeparators={toolbarFullSeparators as unknown as import("$lib/types/settings").ToolbarButtonId[]}
          {showWindowControls}
          {busy}
          dirty={currentVault.dirty}
          readOnly={currentVault.readOnly}
          sessionCount={$databaseTabs.length}
          mobileNavOpen={layout.mobileNavOpen}
          detailVisible={layout.detailVisible}
          showToolbar={settings.general.showToolbar}
          showDetailOnSelect={settings.general.showDetailOnSelect ?? true}
          toolbarMenuOpen={toolbarMenu !== null}
          advancedFilterActive={advancedQuery !== null}
          tagFilterLabel={entryReportViewCurrent && entryReportView
            ? entryReportView.report.kind === "quality"
              ? t(
                  settings.general.language,
                  entryReportView.status?.pending
                    ? "passwordQualityFind.pending"
                    : "passwordQualityFind.title",
                )
              : entryReportView.report.kind === "duplicates"
                ? t(
                    settings.general.language,
                    entryReportView.status?.pending
                      ? "duplicatePasswordFind.pending"
                      : "duplicatePasswordFind.title",
                  )
                : entryReportView.report.kind === "similarPairs"
                  ? t(
                      settings.general.language,
                      entryReportView.status?.pending
                        ? "similarPasswordFind.pairsPending"
                        : "similarPasswordFind.pairsTitle",
                    )
                  : entryReportView.report.kind === "similarClusters"
                    ? t(
                        settings.general.language,
                        entryReportView.status?.pending
                          ? "similarPasswordFind.clustersPending"
                          : "similarPasswordFind.clustersTitle",
                      )
                    : t(
                        settings.general.language,
                        ENTRY_METADATA_FIND_ACTIONS.find(
                          (action) => action.kind === entryReportView?.report.kind,
                        )!.label,
                      )
            : expiryViewCurrent && expiryView
              ? t(
                  settings.general.language,
                  expiryView.status.pending
                    ? "expiryFind.pending"
                    : EXPIRY_FIND_ACTIONS.find((action) => action.id === expiryView?.range)!.label,
                )
              : tagViewCurrent && tagView
                ? t(settings.general.language, "search.tagView", { name: tagView.name })
                : null}
          ontogglenav={() => (layout.mobileNavOpen = !layout.mobileNavOpen)}
          onsave={handleSave}
          onsaveas={() => void handleSaveAs()}
          onclosedatabase={() => void handleCloseDatabase()}
          onlock={handleLock}
          onnewentry={editor.openCreate}
          onclearsearch={() => {
            entryFilterOwner = {};
            search = "";
            tagView = null;
            expiryView = null;
            entryReportView = null;
          }}
          onadvancedsearch={() => openAdvancedSearch()}
          ontoggledetail={() =>
            appSettings.updateGeneral("showDetailOnSelect", !settings.general.showDetailOnSelect)}
          onreport={() => void handleOpenReport()}
          onexportcsv={() => void handleExportCsv()}
          onsettings={openSettings}
          ontogglemenu={toggleToolbarMenu}
          onsimilar={() => (similarOpen = true)}
          onhibp={() => (hibpOpen = true)}
          onexpired={() => (expiredOpen = true)}
          onclearhistory={() => void handleClearHistory()}
          ondbsettings={() => (dbSettingsOpen = true)}
          onimportcsv={() => void handleImportCsv()}
          onsearchsubmit={handleQuickFindSubmit}
          onsearchinput={() => {
            entryFilterOwner = {};
            searchFocusGeneration++;
            tagView = null;
            expiryView = null;
            entryReportView = null;
          }}
          bind:this={toolbarEl}
        />

        <VaultTabs />
      </div>

      <div
        class="main-content"
        class:detail-bottom={layout.detailPosition === "bottom"}
        class:detail-visible={layout.detailVisible}
        bind:this={layout.mainContentElement}
        style={`--group-width: ${layout.groupWidth}px; --detail-width: ${layout.detailVisible ? layout.detailWidth : 0}px; --detail-height: ${layout.detailVisible ? layout.detailHeight : 0}px`}
        data-tauri-drag-region
      >
        {#if layout.mobileNavOpen}
          <button
            class="mobile-drawer-backdrop"
            aria-label={t(settings.general.language, "page.closeGroupPanel")}
            onclick={() => (layout.mobileNavOpen = false)}
          ></button>
        {/if}
        <section class="group-panel">
          {#key currentVaultEpoch}
            <GroupTree
              root={currentVault.root}
              sessionId={currentVaultSessionId}
              readOnly={currentVault.readOnly}
              allowReadOnlyProperties={isTauriRuntime()}
              ondropgroup={(move) => void moveGroupTo(move)}
              onreorder={(uuid, movement, sourceRoot) =>
                void reorderGroup(uuid, movement, sourceRoot)}
              onpreviousparent={(uuid, sourceRoot) =>
                void moveGroupPreviousParent(uuid, sourceRoot)}
              onsearch={handleGroupSearch}
              onexport={isTauriRuntime() && !isMobile() ? handleGroupExport : undefined}
              onduplicate={isTauriRuntime() ? openGroupDuplication : undefined}
              onsort={isTauriRuntime()
                ? (uuid, scope, sourceRoot) => void sortGroups(uuid, scope, sourceRoot)
                : undefined}
              onexpand={expandGroupSubtree}
              selected={selectedGroup}
              reveal={revealGroupUuid}
              customIcons={currentVault.customIcons}
              showIcon={groupDensity.showGroupIcon}
              showChevron={groupDensity.showGroupChevron}
              treeLines={settings.general.groupTreeLines}
              onselect={(uuid: string | null) => {
                entryFilterOwner = {};
                selectedGroup = uuid;
                browseGroup = uuid;
                tagView = null;
                expiryView = null;
                entryReportView = null;
                selection.selectedEntry = null;
                selection.selectedUuids = new Set();
                selection.selectionAnchor = null;
              }}
              onaddsubgroup={openGroupModal}
              onlocate={locateSelectedInTree}
              onrename={(uuid: string, name: string) => void renameGroup(uuid, name)}
              onchangeicon={openGroupIconDialog}
              onautotype={(uuid: string) => openGroupProperties(uuid, "autoType")}
              onmeta={openGroupProperties}
              templatesGroup={currentVault?.entryTemplatesGroup ?? null}
              ontemplates={(uuid: string) => void setTemplatesGroup(uuid)}
              ondelete={askDeleteGroup}
              onrestore={(uuid: string) => void restoreGroup(uuid)}
              onemptybin={askEmptyRecycleBin}
              ontoggle={(uuid: string, expanded: boolean) =>
                void toggleGroupExpanded(uuid, expanded)}
              onsetexpanded={(uuids: string[], expanded: boolean) =>
                void toggleGroupsExpanded(uuids, expanded)}
              ondropentry={(groupUuid: string, uuids: string[]) =>
                void moveEntriesTo(groupUuid, uuids)}
              onclose={() => (layout.mobileNavOpen = false)}
            />
          {/key}
        </section>

        <span
          class="group-resize-handle"
          role="separator"
          aria-orientation="vertical"
          title={t(settings.general.language, "page.resizeGroups")}
          onpointerdown={layout.startGroupResize}
        ></span>

        <section class="entry-panel">
          <EntryTable
            bind:this={resultTable}
            rows={displayRows}
            entryCount={displayEntryCount}
            visibleCols={tableColumns}
            entryGridCols={tableGridCols}
            sortCol={reportColumn === "similarity-score"
              ? null
              : (reportColumn ?? (databaseOrder || entryReportView ? null : sortCol))}
            sortDir={reportColumn === "quality-estimate" ? "asc" : reportColumn ? "desc" : sortDir}
            selectedUuids={selection.selectedUuids}
            {showDescriptions}
            entryRowHeight={groupDensity.entryRowHeight}
            searchActive={Boolean(
              search || advancedQuery || tagView || expiryView || entryReportView,
            )}
            searchPending={quickFindState.pending ||
              nativeAdvancedState.pending ||
              Boolean(expiryViewCurrent && expiryView?.status.pending) ||
              Boolean(entryReportViewCurrent && entryReportView?.status?.pending)}
            mobileColumns={Boolean(reportColumn) || settings.general.mobileColumns}
            separatorColor={settings.general.groupSeparatorColor ?? ""}
            zebra={settings.general.alternatingRowColors}
            zebraColor={settings.general.alternatingRowColor}
            autoResizeColumns={settings.general.entryListAutoResizeColumns}
            columnLayoutOwner={entryReportView}
            {customIconUrl}
            {entryIconName}
            colText={reportColumnText}
            {listValuesContext}
            onlistvalues={(context, ids, cols, requestId, whenCurrent) =>
              vault.entryListValues(
                context.sessionId,
                context.revision,
                ids,
                cols,
                requestId,
                whenCurrent,
              )}
            oncancellistvalues={(requestId) => vault.cancelEntryListValues(requestId)}
            onrevealpassword={revealEntryPassword}
            oncyclesort={cycleSort}
            oncolumnresize={resizeTableColumn}
            oncolumnreorder={columns.applyColumnReorder}
            onsavelayout={layout.saveLayout}
            onrowclick={handleReportRowClick}
            onentrycontextmenu={openEntryMenu}
            oncolumncontextmenu={openColumnMenu}
            onblankcontextmenu={openBlankMenu}
            onselectall={selectAllEntries}
            onselectentry={selectReportEntry}
            onfavorite={(entry) => void toggleFavorite(entry)}
            oncopyusername={(entry) => {
              if (entry.username) void copyEntryUsername(entry);
            }}
            oncopypassword={(entry) => void copyEntryPassword(entry)}
          />
        </section>

        {#if layout.detailVisible}
          <!-- A separator that takes focus becomes an ARIA window splitter
               (aria-valuenow + arrow keys), which is the interaction the
               keyboard handler already implements; the two a11y rules below
               do not model that focusable variant. -->
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (Focusable splitter exposes arrow-key resizing.) -->
          <!-- svelte-ignore a11y_no_noninteractive_element_interactions (Pointer and key handlers are the splitter's whole purpose.) -->
          <span
            class="detail-resize-handle"
            role="separator"
            tabindex="0"
            aria-orientation={layout.detailPosition === "bottom" ? "horizontal" : "vertical"}
            aria-label={t(settings.general.language, "page.resizeDetail")}
            aria-controls="entry-detail-panel"
            aria-valuenow={layout.detailSeparatorValue}
            aria-valuemin={layout.detailSeparatorMin}
            aria-valuemax={layout.detailSeparatorMax}
            title={t(settings.general.language, "page.resizeDetail")}
            onpointerdown={layout.startDetailResize}
            onkeydown={layout.handleDetailResizeKey}
          ></span>

          <section class="detail-panel" id="entry-detail-panel">
            {#if selection.selectedEntry}
              {#key currentVaultEpoch}
                <EntryDetail
                  entry={selection.selectedEntry}
                  groupPath={pathOf(selection.selectedEntry.groupUuid)}
                  inRecycleBin={groupInBin(selection.selectedEntry.groupUuid)}
                  onfavorite={toggleFavorite}
                  onedit={openEditEntry}
                  ondelete={askDeleteEntry}
                  onrestore={(entry: VaultEntry) => void restoreEntry(entry)}
                  oncollapse={() => (layout.detailVisible = false)}
                />
              {/key}
            {:else}
              <div class="detail-empty">
                <AppIcon name="eye" size={22} />
                <p>{t(settings.general.language, "page.selectEntryHint")}</p>
              </div>
            {/if}
          </section>
        {/if}
      </div>

      <footer class="status-bar" role="status" aria-live="polite" data-tauri-drag-region>
        <span class="status-left">
          <span class="result-count">
            {t(settings.general.language, "page.entryCount", {
              n: filteredEntries.length,
            })}
          </span>
          {#if selection.selectedUuids.size > 1}
            <span class="status-group-filter">
              {t(settings.general.language, "page.selectedCount", {
                n: selection.selectedUuids.size,
              })}
            </span>
          {/if}
          {#if browseGroup !== null}
            <span class="status-group-filter" title={pathOf(browseGroup)}>
              {t(settings.general.language, "page.filteredByGroup", {
                path: pathOf(browseGroup),
              })}
            </span>
          {/if}
          {#if tagViewCurrent && tagView}
            <span class="status-group-filter" title={tagView.name}>
              {t(settings.general.language, "search.tagView", { name: tagView.name })}
            </span>
          {/if}
          {#if currentVault.dirty}
            <span class="status-dirty">
              <i></i>{t(settings.general.language, "page.unsavedChanges")}
            </span>
          {/if}
          {#if currentVault.mirrorWarning}
            <span
              class="status-dirty"
              title={currentVault.mirrorWarning}
              aria-label={currentVault.mirrorWarning}
            >
              <i></i>{t(settings.general.language, "page.mirrorWarning")}
            </span>
          {/if}
        </span>
        <span class="status-right">
          {#if currentVault.path}
            <button
              class="status-path"
              title={currentVault.path}
              onclick={() => (dbMetaOpen = true)}
            >
              {currentVault.fileName}
            </button>
          {/if}
        </span>
      </footer>
    {:else if showLockScreen}
      <div class="standalone-bar" data-tauri-drag-region>
        <WindowControls
          variant="chrome"
          showMinimize={toolbarItems.windowMinimize}
          showMaximize={toolbarItems.windowMaximize}
          showClose={toolbarItems.windowClose}
        />
      </div>
      <LockScreen
        remembered={rememberedPath}
        onopened={() => void vault.refresh()}
        onswitch={() => vault.clearRemembered()}
      />
    {:else}
      <div class="standalone-bar" data-tauri-drag-region>
        <WindowControls
          variant="chrome"
          showMinimize={toolbarItems.windowMinimize}
          showMaximize={toolbarItems.windowMaximize}
          showClose={toolbarItems.windowClose}
        />
      </div>
      <VaultWelcome onopened={() => void vault.refresh()} />
    {/if}
  </main>
{/if}

{#if editor.editorOpen}
  <EntryEditorDialog
    mode={editor.editorMode}
    groups={currentVault ? [currentVault.root] : []}
    groupUuid={selectedGroup ?? currentVault?.root.uuid ?? "root"}
    entry={editor.editEntry}
    entries={editor.editEntries}
    templates={templateEntries}
    onclose={editor.close}
    onsaved={(
      input: EntryInput | null,
      patch: EntryPatch | null,
      autotype: EntryAutoTypeConfig | null | undefined,
      flags: EntryFlags | null | undefined,
      websiteRules?: import("$lib/types/vault").WebsiteRulesChange | null,
      linkedFields?: import("$lib/types/vault").LinkedFieldsChange | null,
    ) =>
      editor.handleSave(
        input,
        patch,
        autotype ?? null,
        flags ?? null,
        websiteRules ?? null,
        linkedFields ?? null,
      )}
  />
{/if}

{#if reportOpen && securityReport}
  <SecurityReportDialog
    report={securityReport}
    entries={reportEntries}
    onclose={() => (reportOpen = false)}
  />
{/if}

{#if similarOpen}
  <SimilarPasswordsDialog
    onclose={() => (similarOpen = false)}
    onselect={(uuid: string) => {
      const target = currentVault ? findEntryByUuid(currentVault, uuid) : null;
      if (target) {
        setSingleSelection(target);
        similarOpen = false;
      }
    }}
  />
{/if}

{#if expiredOpen}
  <ExpiredEntriesDialog
    onclose={() => (expiredOpen = false)}
    onselect={(uuid: string) => {
      const target = currentVault ? findEntryByUuid(currentVault, uuid) : null;
      if (target) {
        setSingleSelection(target);
        expiredOpen = false;
      }
    }}
  />
{/if}

{#if largeOpen}
  <LargeEntriesDialog
    entries={allEntries.filter((e) => !entryInBin(e.uuid))}
    {pathOf}
    onclose={() => (largeOpen = false)}
    onselect={(uuid: string) => {
      const target = currentVault ? findEntryByUuid(currentVault, uuid) : null;
      if (target) {
        setSingleSelection(target);
        largeOpen = false;
      }
    }}
  />
{/if}

{#if databaseChangesDraft}
  {@const draft = databaseChangesDraft}
  <DatabaseChangesDialog
    rows={draft.status.rows}
    pending={draft.status.pending}
    error={draft.status.error ? "DATABASE_CHANGE_LOG" : null}
    onclose={() => closeDatabaseChanges(draft)}
    onlocate={(row) => locateDatabaseChange(draft, row)}
  />
{/if}

{#if historyEventsDraft}
  {@const draft = historyEventsDraft}
  <HistoryEventsDialog
    rows={draft.status.rows}
    loading={draft.status.pending}
    failed={draft.status.error}
    onclose={() => closeHistoryEvents(draft)}
    onselect={(entryId) => selectHistoryEvent(draft, entryId)}
  />
{/if}

{#if timelineOpen}
  <ChangeTimelineDialog
    onclose={() => (timelineOpen = false)}
    onselect={(uuid: string) => {
      const target = currentVault ? findEntryByUuid(currentVault, uuid) : null;
      if (target) {
        setSingleSelection(target);
        timelineOpen = false;
      }
    }}
  />
{/if}

{#if hibpOpen}
  <HibpCheckDialog
    uuids={[...selection.selectedUuids]}
    onclose={() => (hibpOpen = false)}
    onselect={(uuid: string) => {
      const target = currentVault ? findEntryByUuid(currentVault, uuid) : null;
      if (target) {
        setSingleSelection(target);
        hibpOpen = false;
      }
    }}
  />
{/if}

{#if dbMetaOpen && currentVault}
  <DbMetaDialog
    name={currentVault.databaseName ?? ""}
    description={currentVault.databaseDescription ?? ""}
    onclose={() => (dbMetaOpen = false)}
  />
{/if}

{#if dbSettingsOpen}
  <DatabaseSettingsDialog onclose={() => (dbSettingsOpen = false)} />
{/if}

{#each advancedSearchDraft ? [advancedSearchDraft] : [] as draft (draft)}
  <AdvancedSearchDialog
    initialQuery={advancedQuery}
    initialProfile={draft.profile}
    initialRange={draft.range}
    selectedGroupName={draft.groupUuid
      ? (treeIndex?.groupByUuid.get(draft.groupUuid)?.name ?? null)
      : null}
    onapply={(query, range) => confirmAdvancedSearch(query, range, draft)}
    onclear={() => clearAdvancedSearchDraft(draft)}
    onclose={() => closeAdvancedSearchDraft(draft)}
  />
{/each}

{#if columnMenu?.kind === "dialog"}
  {@const draft = columnMenu}
  {#key draft}
    <EntryColumnsDialog
      columns={draft.catalog}
      onapply={(value) => applyEntryColumnsDialog(draft, value)}
      onclose={() => closeEntryColumnsDialog(draft)}
    />
  {/key}
{:else if columnMenu}
  <ColumnConfigMenu
    x={columnMenu.x}
    y={columnMenu.y}
    sections={columnMenuSections}
    onclose={() => {
      columnMenu = null;
      closeContextMenu("page");
    }}
    ontoggle={columns.toggleColumn}
  />
{/if}

{#if groupModalOpen}
  <ModalShell
    title={t(settings.general.language, "page.newGroup")}
    description={t(settings.general.language, "page.newGroupDesc", {
      parent: groupModalParent
        ? pathOf(groupModalParent)
        : t(settings.general.language, "page.root"),
    })}
    size="small"
    closeOnEscape
    onclose={() => (groupModalOpen = false)}
  >
    {#snippet icon()}<AppIcon name="folder-plus" size={18} />{/snippet}
    {#snippet children()}
      <TextField
        bind:value={newGroupName}
        placeholder={t(settings.general.language, "page.groupNamePh")}
        onkeydown={(e) => {
          if (e.key === "Enter") void confirmCreateGroup();
          if (e.key === "Escape") groupModalOpen = false;
        }}
      />
      <span class="group-icon-label">{t(settings.general.language, "page.iconLabel")}</span>
      <div class="group-icon-grid">
        {#each KEEPASS_ICON_CHOICES as index}
          <button
            type="button"
            class="icon-option"
            class:selected={groupIconIndex === index}
            onclick={() => (groupIconIndex = groupIconIndex === index ? null : index)}
            title={t(settings.general.language, "page.builtinIcon", { i: index })}
            aria-pressed={groupIconIndex === index}
          >
            <AppIcon name={groupIconName(index)} size={16} />
          </button>
        {/each}
      </div>
    {/snippet}
    {#snippet actions()}
      <Button onclick={() => (groupModalOpen = false)}>
        {t(settings.general.language, "common.cancel")}
      </Button>
      <Button
        variant="primary"
        onclick={() => void confirmCreateGroup()}
        disabled={!newGroupName.trim() || groupCreating}
      >
        {t(settings.general.language, "page.create")}
      </Button>
    {/snippet}
  </ModalShell>
{/if}

{#if groupIconDraft}
  {@const draft = groupIconDraft}
  {#key draft}
    <EntryIconDialog
      count={1}
      initialSelection={draft.icon}
      customIcons={draft.customIcons}
      initialDefault={draft.useDefault}
      title={t(settings.general.language, "page.setGroupIcon")}
      description={t(settings.general.language, "page.setGroupIconDesc")}
      busy={groupIconSaving}
      loading={draft.previewLoading}
      unavailable={draft.previewUnavailable}
      error={draft.previewError}
      onclose={() => closeGroupIconDialog(draft)}
      onreset={() => {
        void confirmChangeGroupIcon(draft, null);
      }}
      onmanage={isTauriRuntime() ? (icon) => openGroupCustomIcons(draft, icon) : undefined}
      onconfirm={(icon) => {
        void confirmChangeGroupIcon(draft, icon);
      }}
    />
  {/key}
{/if}

{#if groupAutoTypeUuid && currentVault}
  {@const group = findGroupIn(currentVault.root, groupAutoTypeUuid)}
  {#if group}
    <GroupAutoTypeDialog {group} onclose={() => (groupAutoTypeUuid = null)} />
  {/if}
{/if}

{#if groupPropertiesDraft}
  {@const draft = groupPropertiesDraft}
  {#key draft}
    {#if draft.offer}
      {@const offer = draft.offer}
      <GroupPropertiesDialog
        {offer}
        readOnly={draft.readOnly}
        initialTab={draft.initialTab}
        busy={draft.busy}
        error={draft.error}
        customIcons={draft.customIcons}
        iconsLoading={draft.previewLoading}
        iconsUnavailable={draft.previewUnavailable}
        iconsError={draft.previewError}
        onrequesticons={() => void loadGroupPropertyIconPreviews(draft)}
        sequences={draft.sequences ?? []}
        sequencesLoading={draft.sequencesLoading}
        sequencesError={draft.sequencesError}
        onrequestsequences={() => void loadGroupSequenceSuggestions(draft)}
        onclose={() => closeGroupProperties(draft)}
        onconfirm={(patch) => saveGroupProperties(draft, offer, patch)}
      />
    {:else}
      <ModalShell
        title={t(settings.general.language, "groupmeta.title")}
        size="medium"
        closeOnEscape
        onclose={() => closeGroupProperties(draft)}
      >
        {#snippet icon()}<AppIcon name="sliders" size={18} />{/snippet}
        {#if draft.loading}
          <p class="settings-note" role="status">
            {t(settings.general.language, "groupmeta.loading")}
          </p>
        {/if}
        {#if draft.error}<p class="settings-note warn" role="alert">{draft.error}</p>{/if}
        {#snippet actions()}
          <Button onclick={() => closeGroupProperties(draft)}>
            {t(settings.general.language, draft.readOnly ? "common.close" : "common.cancel")}
          </Button>
          {#if draft.error}
            <Button
              variant="primary"
              disabled={draft.loading}
              onclick={() => void loadGroupProperties(draft)}
            >
              {t(settings.general.language, "groupmeta.reload")}
            </Button>
          {/if}
        {/snippet}
      </ModalShell>
    {/if}
  {/key}
{/if}

{#if groupMetaUuid && currentVault}
  {@const group = findGroupIn(currentVault.root, groupMetaUuid)}
  {#if group}
    <GroupMetaDialog {group} onclose={() => (groupMetaUuid = null)} onsaved={saveGroupMeta} />
  {/if}
{/if}

{#if emergencyExportOpen}
  <ModalShell
    title={t(settings.general.language, "page.emergencyTitle")}
    description={t(settings.general.language, "page.emergencyDesc")}
    size="small"
    closeOnEscape
    onclose={() => (emergencyExportOpen = false)}
  >
    {#snippet children()}
      <div class="export-warning">
        <p>
          {t(settings.general.language, "page.emergencyPlainWarning")}
        </p>
        <label class="export-check">
          <input type="checkbox" bind:checked={emergencyIncludePasswords} />
          {t(settings.general.language, "page.includePasswords")}
        </label>
      </div>
    {/snippet}
    {#snippet actions()}
      <Button onclick={() => (emergencyExportOpen = false)}>
        {t(settings.general.language, "common.cancel")}
      </Button>
      <Button variant="warning" onclick={() => void confirmExportEmergency()}>
        {t(settings.general.language, "page.export")}
      </Button>
    {/snippet}
  </ModalShell>
{/if}

{#if remoteConflict}
  <ModalShell
    title={t(settings.general.language, "page.remoteChangedTitle")}
    description={t(settings.general.language, "page.remoteChangedDesc")}
    size="small"
    closeOnEscape
    onclose={() => (remoteConflict = null)}
  >
    {#snippet children()}
      <p class="conflict-note">{remoteConflict}</p>
    {/snippet}
    {#snippet actions()}
      <Button onclick={() => (remoteConflict = null)}>
        {t(settings.general.language, "page.keepLocal")}
      </Button>
      <Button onclick={() => void resolveRemoteConflict("merge")}>
        {t(settings.general.language, "page.mergeBoth")}
      </Button>
      <Button onclick={() => void resolveRemoteConflict("download")}>
        {t(settings.general.language, "page.downloadRemote")}
      </Button>
      <Button variant="danger" onclick={() => void resolveRemoteConflict("overwrite")}>
        {t(settings.general.language, "page.overwriteRemote")}
      </Button>
    {/snippet}
  </ModalShell>
{/if}

{#if entryIconDraft}
  {@const draft = entryIconDraft}
  {#key draft}
    <EntryIconDialog
      count={draft.uuids.length}
      initialSelection={draft.icon}
      customIcons={draft.customIcons}
      loading={draft.previewLoading}
      unavailable={draft.previewUnavailable}
      error={draft.previewError}
      onmanage={(icon) => openCustomIcons(draft, icon)}
      onclose={() => {
        if (entryIconDraft === draft) entryIconDraft = null;
      }}
      onconfirm={(icon) => {
        if (entryIconDraft === draft && entryTagTargetCurrent(draft))
          void runEntryQuickEdit(draft, { kind: "icon", selection: { ...icon } });
      }}
    />
  {/key}
{/if}

{#if customIconDraft}
  {@const draft = customIconDraft}
  {#key draft}
    <CustomIconsDialog
      catalog={draft.catalog}
      customIcons={draft.customIcons}
      selectUuid={draft.selectUuid}
      unavailable={draft.previewUnavailable}
      loading={draft.loading}
      busy={draft.busy}
      readOnly={currentVault?.readOnly ?? true}
      error={draft.error}
      onclose={() => closeCustomIcons(draft)}
      onreload={() => {
        if (!draft.busy) void loadCustomIcons(draft);
      }}
      onrename={(source, uuid, name) => {
        void mutateCustomIconDraft(draft, source, { kind: "rename", uuid, name });
      }}
      ondelete={(source, uuids) => {
        void mutateCustomIconDraft(draft, source, { kind: "delete", uuids: [...uuids] });
      }}
      onimport={(source) => {
        void customIconFileDraft(draft, source, { kind: "import" });
      }}
      onexport={(source, uuids) => {
        void customIconFileDraft(draft, source, { kind: "export", uuids: [...uuids] });
      }}
    />
  {/key}
{/if}

{#if entryColorDraft}
  {#key entryColorDraft}
    <EntryColorDialog
      count={entryColorDraft.uuids.length}
      initialColor={entryColorDraft.color}
      onclose={() => (entryColorDraft = null)}
      onconfirm={(color) => {
        const target = entryColorDraft;
        if (target && entryTagTargetCurrent(target))
          void runEntryQuickEdit(target, { kind: "color", color });
      }}
    />
  {/key}
{/if}

{#if entryMoveGroupDraft}
  {@const draft = entryMoveGroupDraft}
  {#key draft}
    <EntryMoveGroupDialog
      groups={draft.groups}
      locale={settings.general.language}
      busy={draft.status.busy}
      error={draft.status.error}
      onclose={() => {
        if (entryMoveGroupDraft === draft && !draft.status.busy) entryMoveGroupDraft = null;
      }}
      onmove={(uuid) => void confirmEntryMoveGroup(draft, uuid)}
    />
  {/key}
{/if}

{#if entryTagDraft}
  {#key entryTagDraft}
    <EntryTagDialog
      count={entryTagDraft.uuids.length}
      onclose={() => (entryTagDraft = null)}
      onconfirm={(tags) => {
        const target = entryTagDraft;
        if (target && entryTagTargetCurrent(target))
          void runEntryTagMutation(target, [...tags], "add");
      }}
    />
  {/key}
{/if}

{#if duplicationDraft}
  <EntryDuplicationDialog
    count={duplicationDraft.uuids.length}
    onclose={() => (duplicationDraft = null)}
    onconfirm={(options) => void confirmEntryDuplication(options)}
  />
{/if}

{#if groupDuplicationDraft}
  {@const draft = groupDuplicationDraft}
  {#key draft}
    <GroupDuplicationDialog
      name={draft.name}
      count={draft.count}
      onclose={() => {
        if (groupDuplicationDraft === draft) {
          groupDuplicationDraft = null;
          groupDuplicationRequest += 1;
        }
      }}
      onconfirm={(options) => void confirmGroupDuplication(draft, options)}
    />
  {/key}
{/if}

{#if confirmState}
  <ModalShell
    title={t(settings.general.language, "page.confirmDeleteTitle")}
    description={confirmState.message}
    ariaLabel={t(settings.general.language, "page.confirmAction")}
    size="confirm"
    tone="danger"
    closeOnEscape
    onclose={() => (confirmState = null)}
  >
    {#snippet icon()}<AppIcon name="trash" size={18} />{/snippet}
    {#snippet actions()}
      <Button onclick={() => (confirmState = null)}>
        {t(settings.general.language, "common.cancel")}
      </Button>
      <Button
        variant="danger"
        onclick={() => {
          const state = confirmState;
          if (!state) return;
          const action = state.onconfirm;
          confirmState = null;
          action();
        }}
      >
        {t(settings.general.language, "common.delete")}
      </Button>
    {/snippet}
  </ModalShell>
{/if}

{#if entryMenu}
  <ContextMenu
    x={entryMenu.x}
    y={entryMenu.y}
    items={entryMenuItems(entryMenu.entry)}
    onclose={() => {
      entryMenuOccurrenceGeneration += 1;
      entryMenu = null;
      closeContextMenu("page");
    }}
    onaction={(id) => {
      const menu = entryMenu;
      entryMenu = null;
      closeContextMenu("page");
      if (
        !menu ||
        !sessionView.isCurrent(menu.view) ||
        vault.getSessionEpoch(menu.view.sessionId) !== menu.epoch
      )
        return;
      handleEntryMenuAction(id, menu.entry, menu, menu, menu, menu);
    }}
  />
{/if}

{#if blankMenu}
  <ContextMenu
    x={blankMenu.x}
    y={blankMenu.y}
    items={blankMenuItems}
    onclose={() => {
      blankMenu = null;
      closeContextMenu("page");
    }}
    onaction={(id) => {
      blankMenu = null;
      closeContextMenu("page");
      handleBlankMenuAction(id);
    }}
  />
{/if}

{#if toolbarMenu}
  <ContextMenu
    x={toolbarMenu.x}
    y={toolbarMenu.y}
    items={toolbarMenuItems}
    onclose={() => {
      toolbarMenu = null;
      closeContextMenu("page");
    }}
    onaction={(id) => {
      const menu = toolbarMenu;
      toolbarMenu = null;
      closeContextMenu("page");
      handleToolbarMenuAction(
        id,
        menu?.orderTarget,
        menu?.locateTarget,
        menu?.expiryTarget,
        menu?.columnsTarget,
        menu?.detailTarget,
        menu?.toolbarTarget,
        menu?.languageTarget,
      );
    }}
  />
{/if}

{#if autotypePick}
  <AutotypePickDialog
    candidates={autotypePick.candidates}
    requestId={autotypePick.requestId}
    onclose={() => (autotypePick = null)}
    onerror={(message) => flash(message, "error")}
  />
{/if}

{#if importStatus}
  <ImportStatusDialog phase={importStatus.phase} />
{/if}

{#if faviconDialog}
  <FaviconProgressDialog
    dialog={faviconDialog}
    onclose={() => (faviconDialog = null)}
    oncancel={() => void cancelFaviconDownload(faviconDialog?.progress.sessionId)}
  />
{/if}

{#if maintenancePrompt}
  <DatabaseMaintenanceDialog
    kind={maintenancePrompt.kind}
    phase={maintenancePrompt.phase}
    count={maintenancePrompt.count}
    historyDays={maintenancePrompt.historyDays}
    busy={maintenancePrompt.busy}
    ready={Boolean(maintenancePrompt.token)}
    error={maintenancePrompt.error}
    onconfirm={(days) => void confirmDatabaseMaintenance(days)}
    onclose={() => {
      if (!maintenancePrompt?.busy || !maintenancePrompt.token) maintenancePrompt = null;
    }}
  />
{/if}

<style>
  .app-shell {
    position: relative;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: auto minmax(0, 1fr) auto;
    width: 100%;
    height: 100vh;
    min-width: 760px;
    overflow: hidden;
    border: 1px solid var(--border-color);
    background: color-mix(in srgb, var(--bg-settings) 98.5%, transparent);
  }

  .app-shell.compact {
    min-width: 680px;
  }

  @media (forced-colors: none) {
    :global(:root[data-theme="light"]) .app-shell {
      background: linear-gradient(
        135deg,
        color-mix(in srgb, var(--surface-bg) 90%, transparent),
        color-mix(in srgb, var(--bg-settings) 82%, transparent) 65%,
        color-mix(in srgb, var(--bg-app) 78%, transparent)
      );
    }
  }

  /* Android WebViews draw edge-to-edge; reserve the system bar insets. The
   * fallback keeps older WebViews (where `env()` is 0) usable, and the 30px
   * desktop drag bar is replaced by the real status bar height. */
  .app-shell.mobile {
    height: 100dvh;
    padding-top: env(safe-area-inset-top, 0px);
    padding-bottom: env(safe-area-inset-bottom, 0px);
    padding-left: env(safe-area-inset-left, 0px);
    padding-right: env(safe-area-inset-right, 0px);
  }

  .app-shell.standalone.mobile {
    height: 100dvh;
    min-height: 100dvh;
    padding-top: env(safe-area-inset-top, 0px);
  }

  .app-shell.mobile .standalone-bar {
    display: none;
  }

  /* Welcome / lock views render in the smaller standalone window. */
  .app-shell.standalone {
    min-width: 0;
    display: flex;
    flex-direction: column;
    align-items: stretch;
    min-height: 100vh;
    height: 100vh;
    padding-top: 30px;
    overflow: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
  }

  .standalone-bar {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 30px;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 0 10px;
    z-index: 20;
  }

  .mobile-drawer-backdrop {
    display: none;
  }

  .workspace-header {
    min-width: 0;
  }

  .main-content {
    display: grid;
    grid-template-columns: var(--group-width, 200px) minmax(0, 1fr) var(--detail-width, 0px);
    grid-template-rows: minmax(0, 1fr);
    min-height: 0;
    min-width: 0;
    position: relative;
  }

  .main-content.detail-bottom {
    grid-template-columns: var(--group-width, 200px) minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr) var(--detail-height, 0px);
  }

  .group-panel {
    grid-column: 1;
    grid-row: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
    overflow: hidden;
    border-right: 1px solid var(--border-subtle);
    background: var(--surface-bg);
  }

  .entry-panel {
    grid-column: 2;
    grid-row: 1;
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
  }

  .detail-panel {
    grid-column: 3;
    grid-row: 1;
    position: relative;
    min-height: 0;
    min-width: 0;
    overflow: hidden;
    z-index: 2;
    border-left: 1px solid var(--border-color);
    background: var(--card-bg);
  }

  .main-content.detail-bottom .group-panel {
    grid-row: 1 / -1;
  }

  .main-content.detail-bottom .detail-panel {
    grid-column: 2;
    grid-row: 2;
    border-left: 0;
    border-top: 1px solid var(--border-color);
  }

  .detail-resize-handle {
    position: absolute;
    top: 0;
    bottom: 0;
    right: calc(var(--detail-width, 300px) - 5px);
    z-index: 3;
    width: 10px;
    cursor: col-resize;
    touch-action: none;
  }

  .main-content.detail-bottom .detail-resize-handle {
    top: auto;
    bottom: calc(var(--detail-height, 220px) - 5px);
    left: var(--group-width, 200px);
    right: 0;
    width: auto;
    height: 10px;
    cursor: row-resize;
  }

  .group-resize-handle {
    position: absolute;
    top: 0;
    bottom: 0;
    left: calc(var(--group-width, 200px) - 5px);
    z-index: 3;
    width: 10px;
    cursor: col-resize;
    touch-action: none;
  }

  .detail-empty {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    height: 100%;
    color: var(--text-faint);
  }

  .detail-empty p {
    margin: 0;
    font-size: var(--font-size-secondary, 11px);
  }

  .status-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 26px;
    padding: 4px 14px;
    border-top: 1px solid var(--border-subtle);
    color: var(--text-faint);
    background: var(--statusbar-bg);
    font-size: var(--font-size-tiny, 10px);
  }

  .status-left,
  .status-right {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .result-count {
    font-variant-numeric: tabular-nums;
  }

  .status-group-filter {
    max-width: 220px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .status-dirty {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    color: var(--warning-color);
  }

  .status-dirty i {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--warning-color);
  }

  .status-path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 220px;
    padding: 1px 6px;
    border: 1px solid transparent;
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-faint);
    background: transparent;
    font: inherit;
    font-size: var(--font-size-tiny, 10px);
    cursor: pointer;
  }

  .status-path:hover {
    color: var(--text-secondary);
    background: var(--hover-bg);
  }

  .group-icon-label {
    display: block;
    margin-top: 12px;
    margin-bottom: 6px;
    color: var(--text-secondary);
    font-size: var(--font-size-secondary, 11px);
  }

  .group-icon-grid {
    display: grid;
    grid-template-columns: repeat(9, 1fr);
    gap: 4px;
  }

  .group-icon-grid .icon-option {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 30px;
    border: 1px solid var(--border-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-muted);
    background: var(--input-bg);
    cursor: pointer;
  }

  .group-icon-grid .icon-option:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  .group-icon-grid .icon-option.selected {
    color: var(--selection-color);
    border-color: color-mix(in srgb, var(--selection-color) 55%, transparent);
    background: color-mix(in srgb, var(--selection-color) 12%, transparent);
  }

  @media (max-width: 720px) {
    .app-shell,
    .app-shell.compact {
      min-width: 0;
      height: 100dvh;
    }

    .main-content,
    .main-content.detail-bottom {
      display: block;
      position: relative;
      min-width: 0;
      min-height: 0;
      height: 100%;
    }

    .mobile-drawer-backdrop {
      position: absolute;
      inset: 0;
      z-index: 5;
      display: block;
      padding: 0;
      border: 0;
      background: color-mix(in srgb, #000 35%, transparent);
    }

    .group-panel {
      position: absolute;
      top: 0;
      bottom: 0;
      /* Slide with `left` instead of `transform`: a transformed ancestor
       * becomes the containing block for position:fixed menus rendered
       * inside the tree, breaking their viewport coordinates. */
      --drawer-width: min(82vw, 320px);
      width: var(--drawer-width);
      left: calc(-1 * var(--drawer-width) - 24px);
      z-index: 6;
      box-shadow: 0 0 24px rgba(0, 0, 0, 0.3);
      border-right: 1px solid var(--border-color);
      transition: left 0.16s ease;
    }

    .app-shell.mobile-nav-open .group-panel {
      left: 0;
    }

    .entry-panel {
      min-width: 0;
      width: 100%;
      height: 100%;
    }

    .group-resize-handle,
    .detail-resize-handle {
      display: none;
    }

    .main-content .detail-panel,
    .main-content.detail-bottom .detail-panel {
      position: absolute;
      top: 0;
      bottom: 0;
      left: 0;
      right: 0;
      width: 100%;
      height: 100%;
      border-left: 1px solid var(--border-color);
      border-top: 0;
    }

    .status-bar {
      flex-wrap: wrap;
      gap: 4px 12px;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .group-panel {
      transition: none;
    }
  }

  :global(body.resizing-column) {
    cursor: col-resize !important;
    user-select: none;
  }

  :global(body.resizing-row) {
    cursor: row-resize !important;
    user-select: none;
  }

  .export-warning p {
    margin: 0 0 10px;
    color: var(--text-secondary);
    font-size: var(--font-size-secondary, 11px);
    line-height: 1.5;
  }

  .export-check {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--danger-color);
    font-size: var(--font-size-secondary, 11px);
    cursor: pointer;
  }

  .conflict-note {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--font-size-secondary, 11px);
    line-height: 1.6;
    white-space: pre-wrap;
  }
</style>
