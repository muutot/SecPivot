//! Pure builders for the main window's context menus (entry right-click,
//! blank-area right-click, toolbar overflow). They turn state flags into
//! `ContextMenuItem[]` data — no component, store, or IPC access — so the
//! item/label/disabled matrix is unit-testable and the page only keeps the
//! action dispatchers. Extracted from `+page.svelte`.

import type { ContextMenuItem } from "$lib/components/ContextMenu.svelte";
import type { GroupReorder, VaultEntry } from "$lib/types/vault";
import type {
  DetailPanePosition,
  Language,
  ListGroupingMode,
  SavedSearch,
} from "$lib/types/settings";
import { advancedSearchInputError, requiresNativeAdvancedSearch } from "$lib/utils/entry-search";
import { searchProfileAction, sortedSearchProfiles } from "$lib/utils/search-profiles";
import { sortedTagViews, tagViewAction, type TagView } from "$lib/utils/tag-views";
import {
  canAddLiteralTag,
  entryTagAction,
  type EntryTagMenuModel,
} from "$lib/utils/entry-tag-menu";
import { QUICK_ENTRY_COLORS } from "$lib/utils/entry-quick-edit";
import { GROUP_REORDER_ACTIONS } from "$lib/utils/group-reorder";
import { EXPIRY_FIND_ACTIONS, type ExpiryFindRange } from "$lib/utils/expiry-find";
import { t } from "$lib/i18n";
import { entrySortColumnAction, type EntrySortMenu } from "$lib/utils/entry-sort-menu";
import {
  ADVANCED_AUTOTYPE_COMMANDS,
  ADVANCED_AUTOTYPE_OTP_COMMANDS,
  advancedAutoTypeOtpKind,
} from "$lib/utils/autotype-commands";

/** Options for {@link buildEntryMenuItems}. */
export type EntryMenuInput = {
  entry: Pick<VaultEntry, "username" | "password" | "url" | "favorite"> &
    Partial<Pick<VaultEntry, "hasTotp">>;
  /** Number of currently selected rows (>1 switches to multi-select items). */
  selectedCount: number;
  /** Current duplicate-report group size; omitted or invalid counts hide selection. */
  duplicatePasswordGroupCount?: number;
  /** Complete pair/cluster occurrence size; invalid counts hide group selection. */
  similarPasswordGroupCount?: number;
  /** Whether the real desktop backend is available (Tauri runtime). */
  isDesktop: boolean;
  /** The complete selected batch has an admitted previous-parent move plan. */
  canMovePreviousParent?: boolean;
  canMoveToGroup?: boolean;
  entryReorderAvailable?: ReadonlySet<GroupReorder>;
  canReorderEntries?: boolean;
  /** Refuse duplication for readonly or busy sessions. */
  canDuplicate?: boolean;
  canEditTags?: boolean;
  canQuickEdit?: boolean;
  tagMenu?: EntryTagMenuModel | null;
  /** Current captured source admits copying; defaults to true for existing callers. */
  canCopyValues?: boolean;
  canAutoType?: boolean;
  canAutoTypeHotp?: boolean;
  /** Current desktop/source state admits TCATO independently of ordinary Auto-Type. */
  canTcato?: boolean;
  showAdvAutoTypeCommands?: boolean;
  /** UI locale for labels. */
  locale: Language;
};

/** Right-click on an entry row: multi-select actions first when several rows
 *  are selected, then per-entry actions. */
export function buildEntryMenuItems({
  entry,
  selectedCount,
  duplicatePasswordGroupCount = 0,
  similarPasswordGroupCount = 0,
  isDesktop,
  canMovePreviousParent = false,
  canMoveToGroup = false,
  entryReorderAvailable = new Set<GroupReorder>(),
  canReorderEntries = false,
  canDuplicate = true,
  canEditTags = false,
  canQuickEdit = false,
  tagMenu = null,
  canCopyValues = true,
  canAutoType = isDesktop,
  canAutoTypeHotp = canAutoType,
  canTcato = isDesktop,
  showAdvAutoTypeCommands = false,
  locale,
}: EntryMenuInput): ContextMenuItem[] {
  const multi = selectedCount > 1;
  const hasDuplicatePasswordGroup =
    Number.isSafeInteger(duplicatePasswordGroupCount) &&
    duplicatePasswordGroupCount >= 2 &&
    duplicatePasswordGroupCount <= 100000;
  const hasSimilarPasswordGroup =
    Number.isSafeInteger(similarPasswordGroupCount) &&
    similarPasswordGroupCount >= 2 &&
    similarPasswordGroupCount <= 2000;
  const copyItems: ContextMenuItem[] = [
    {
      id: "copy-username",
      label: t(locale, "menu.copyUsername"),
      icon: "user",
      disabled: !canCopyValues || !entry.username,
    },
    {
      id: "copy-password",
      label: t(locale, "menu.copyPassword"),
      icon: "copy",
      disabled: !canCopyValues || (!isDesktop && !entry.password),
    },
    {
      id: "copy-url",
      label: t(locale, "menu.copyUrl"),
      icon: "link",
      disabled: !canCopyValues || !entry.url,
    },
  ];
  const autoTypeItems: ContextMenuItem[] = [
    {
      id: "autotype",
      label: t(locale, "menu.autotypeDefault"),
      icon: "keyboard",
      disabled: !canAutoType,
    },
    {
      id: "autotype-password",
      label: t(locale, "menu.autotypePassword"),
      icon: "key",
      disabled: !canAutoType,
    },
    ...(showAdvAutoTypeCommands
      ? [
          {
            id: "autotype-advanced",
            label: t(locale, "autoType.advancedMenu"),
            icon: "keyboard" as const,
            disabled: !canAutoType,
            children: [...ADVANCED_AUTOTYPE_COMMANDS, ...ADVANCED_AUTOTYPE_OTP_COMMANDS].map(
              (command) => ({
                id: command.id,
                label: t(locale, command.label),
                icon: "keyboard" as const,
                disabled:
                  !canAutoType ||
                  (!!advancedAutoTypeOtpKind(command.id) &&
                    (!entry.hasTotp ||
                      (advancedAutoTypeOtpKind(command.id) === "hotp" && !canAutoTypeHotp))),
              }),
            ),
          },
        ]
      : []),
    {
      id: "tcato",
      label: t(locale, "menu.tcato"),
      icon: "shield",
      disabled: !isDesktop || !canTcato,
    },
  ];
  const rearrangeItems: ContextMenuItem[] = [
    ...GROUP_REORDER_ACTIONS.map<ContextMenuItem>((action) => ({
      id: `entry-reorder-${action.id}`,
      label: t(locale, action.label),
      icon: action.icon,
      disabled: !isDesktop || !canReorderEntries || !entryReorderAvailable.has(action.id),
    })),
    {
      id: "entry-move-previous-parent",
      label: t(locale, "groupnode.movePreviousParent"),
      icon: "folder",
      separatorBefore: true,
      disabled: !isDesktop || !canMovePreviousParent,
    },
    {
      id: "entry-move-to-group",
      label: t(locale, "entryMoveGroup.title"),
      icon: "folder",
      disabled: !isDesktop || !canMoveToGroup,
    },
  ];
  const items: ContextMenuItem[] = [
    ...(multi
      ? [
          {
            id: "edit-selected",
            label: t(locale, "menu.editSelected", { count: selectedCount }),
            icon: "edit" as const,
          },
          {
            id: "delete-selected",
            label: t(locale, "menu.deleteSelected", { count: selectedCount }),
            icon: "trash" as const,
            destructive: true,
          },
          {
            id: "delete-selected-permanently",
            label: t(locale, "menu.deleteSelectedPerm", { count: selectedCount }),
            icon: "trash" as const,
            destructive: true,
          },
        ]
      : []),
    { id: "edit", label: t(locale, "menu.editEntry"), icon: "edit" },
    {
      id: "entry-quick-edit",
      label: t(locale, "entryQuickEdit.menu"),
      icon: "edit",
      disabled: !canQuickEdit,
      children: [
        {
          id: "entry-icon",
          label: t(locale, "entryQuickEdit.icon"),
          icon: "grid",
          disabled: !canQuickEdit,
        },
        {
          id: "entry-color",
          label: t(locale, "entryQuickEdit.color"),
          icon: "palette",
          disabled: !canQuickEdit,
          children: [
            ...QUICK_ENTRY_COLORS.map<ContextMenuItem>((color, index) => ({
              id: color.id,
              label: t(locale, color.label),
              icon: "palette",
              disabled: !canQuickEdit,
              separatorBefore: index === 1,
            })),
            {
              id: "entry-color-custom",
              label: t(locale, "entryQuickEdit.colorCustom"),
              icon: "palette",
              separatorBefore: true,
              disabled: !canQuickEdit,
            },
          ],
        },
        {
          id: "entry-expire-now",
          label: t(locale, "entryQuickEdit.expireNow"),
          icon: "clock",
          disabled: !canQuickEdit,
          separatorBefore: true,
        },
        {
          id: "entry-expire-never",
          label: t(locale, "entryQuickEdit.expireNever"),
          icon: "clock",
          disabled: !canQuickEdit,
        },
      ],
    },
    {
      id: "entry-tags",
      label: t(locale, "entryTags.menu"),
      icon: "filter",
      disabled: !canEditTags,
      children: [
        {
          id: "entry-tag-add",
          label: t(locale, "entryTags.add"),
          icon: "filter",
          children: [
            {
              id: "entry-tag-new",
              label: t(locale, "entryTags.new"),
              icon: "plus",
              disabled: !canEditTags,
            },
            ...(tagMenu?.tags.length
              ? sortedTagViews(tagMenu.tags, locale).map<ContextMenuItem>((tag, index) => ({
                  id: entryTagAction("add", tag.name),
                  label: tag.name,
                  icon: "filter",
                  separatorBefore: index === 0,
                  disabled:
                    !canEditTags || tagMenu.ownedByAll.has(tag.name) || !canAddLiteralTag(tag.name),
                }))
              : [
                  {
                    id: "entry-tags-unavailable",
                    label: t(locale, tagMenu ? "search.noTags" : "search.tagsUnavailable"),
                    icon: "filter" as const,
                    disabled: true,
                  },
                ]),
          ],
        },
        {
          id: "entry-tag-remove",
          label: t(locale, "entryTags.remove"),
          icon: "filter",
          children: tagMenu?.tags.length
            ? sortedTagViews(tagMenu.tags, locale).map((tag) => ({
                id: entryTagAction("remove", tag.name),
                label: tag.name,
                icon: "filter" as const,
                disabled: !canEditTags || !tagMenu.ownedBySome.has(tag.name),
              }))
            : [
                {
                  id: "entry-tags-empty",
                  label: t(locale, tagMenu ? "search.noTags" : "search.tagsUnavailable"),
                  icon: "filter" as const,
                  disabled: true,
                },
              ],
        },
      ],
    },
    {
      id: "entry-copy-values",
      label: t(locale, "menu.copyValues"),
      icon: "copy",
      children: copyItems,
      disabled: copyItems.every((item) => item.disabled),
    },
    {
      id: "entry-autotype-menu",
      label: t(locale, "menu.autotype"),
      icon: "keyboard",
      children: autoTypeItems,
      disabled: autoTypeItems.every((item) => item.disabled),
    },
    {
      id: "download-favicon",
      label: multi
        ? t(locale, "menu.downloadFaviconSelected", { count: selectedCount })
        : t(locale, "menu.downloadFavicon"),
      icon: "globe",
      disabled: !isDesktop || (!multi && !entry.url),
    },
    {
      id: "favorite",
      label: entry.favorite ? t(locale, "menu.unfavorite") : t(locale, "menu.favorite"),
      icon: "star",
    },
    // KeePass `Entry → Data Exchange`. The payload is binary and always
    // plaintext-bearing, so the copy is not a text clipboard write and the paste
    // needs a target group — both are desktop-only and handled by the backend.
    {
      id: "data-exchange",
      label: t(locale, "menu.dataExchange"),
      icon: "copy",
      children: [
        {
          id: "exchange-copy-encrypted",
          label: t(locale, "menu.exchangeCopyEncrypted"),
          icon: "lock",
        },
        { id: "exchange-copy", label: t(locale, "menu.exchangeCopy"), icon: "copy" },
        { id: "exchange-paste", label: t(locale, "menu.exchangePaste"), icon: "file" },
      ],
      disabled: !isDesktop,
    },
    {
      id: "entry-rearrange",
      label: t(locale, "groupnode.rearrange"),
      icon: "chevrons-down",
      children: rearrangeItems,
      disabled: !rearrangeItems.some((item) => !item.disabled),
    },
    ...(hasDuplicatePasswordGroup
      ? [
          {
            id: "select-duplicate-password-group",
            label: t(locale, "duplicatePasswordFind.selectGroup", {
              count: duplicatePasswordGroupCount,
            }),
            icon: "check" as const,
          },
        ]
      : []),
    ...(hasSimilarPasswordGroup
      ? [
          {
            id: "select-similar-password-group",
            label: t(locale, "menu.selectSimilarPasswordGroup", {
              count: similarPasswordGroupCount,
            }),
            icon: "check" as const,
          },
        ]
      : []),
    {
      id: "duplicate",
      label: multi
        ? t(locale, "menu.duplicateSelected", { count: selectedCount })
        : t(locale, "menu.duplicateEntry"),
      icon: "copy",
      disabled: !isDesktop || !canDuplicate,
    },
    { id: "delete", label: t(locale, "menu.deleteEntry"), icon: "trash", destructive: true },
    {
      id: "delete-permanently",
      label: t(locale, "menu.deleteEntryPerm"),
      icon: "trash",
      destructive: true,
    },
  ];
  return items;
}

/** Options for {@link buildBlankMenuItems}. */
export type BlankMenuInput = {
  /** Whether any row is visible (select-all needs content). */
  hasVisibleEntries: boolean;
  /** Writable/current-operation state and the clean-save preference gate Save. */
  canSave: boolean;
  /** UI locale for labels. */
  locale: Language;
};

/** Right-click on blank list space: creation and quick database actions.
 *  Import/export and maintenance live in the toolbar ⋯ menu. */
export function buildBlankMenuItems({
  hasVisibleEntries,
  canSave,
  locale,
}: BlankMenuInput): ContextMenuItem[] {
  return [
    { id: "new-entry", label: t(locale, "menu.newEntry"), icon: "plus" },
    { id: "new-group", label: t(locale, "menu.newGroup"), icon: "folder-plus" },
    {
      id: "select-all",
      label: t(locale, "menu.selectAll"),
      icon: "check",
      disabled: !hasVisibleEntries,
    },
    {
      id: "save",
      label: t(locale, "menu.save"),
      icon: "save",
      disabled: !canSave,
    },
    { id: "save-as", label: t(locale, "menu.saveAs"), icon: "copy" },
    { id: "save-to-remote", label: t(locale, "menu.saveToRemote"), icon: "cloud" },
    { id: "change-timeline", label: t(locale, "menu.timeline"), icon: "undo" },
    { id: "hibp-check", label: t(locale, "menu.hibp"), icon: "globe" },
    { id: "refresh", label: t(locale, "menu.refresh"), icon: "refresh" },
    { id: "db-settings", label: t(locale, "menu.dbSettings"), icon: "settings" },
  ];
}

/** Options for {@link buildToolbarMenuItems}. */
export type ToolbarMenuInput = {
  tagViews?: readonly TagView[];
  tagViewsUnavailable?: boolean;
  selectedTag?: string | null;
  savedSearches?: readonly SavedSearch[];
  canSearch?: boolean;
  nativeSearchAvailable?: boolean;
  canSearchSelectedGroup?: boolean;
  canLocateEntryParent?: boolean;
  canFindExpiry?: boolean;
  selectedExpiryRange?: ExpiryFindRange | null;
  canFindLastModified?: boolean;
  canFindEntriesWithHistory?: boolean;
  canFindHistoryEvents?: boolean;
  /** A database change journal needs a native session (encrypted in-database log). */
  canFindDatabaseChanges?: boolean;
  canFindLargeEntries?: boolean;
  canFindDuplicatePasswords?: boolean;
  canFindPasswordQuality?: boolean;
  canFindSimilarPasswords?: boolean;
  selectedEntryReport?:
    | "lastModified"
    | "historyCount"
    | "large"
    | "duplicates"
    | "quality"
    | "similarPairs"
    | "similarClusters"
    | null;
  /** Encrypted native export is available only in the desktop window. */
  canExportKdbx?: boolean;
  /** Current panel visibility; retained for existing menu callers. */
  detailVisible: boolean;
  /** Persisted selection preference, independent of temporary panel visibility. */
  showDetailOnSelect?: boolean;
  canSetDetailVisibility?: boolean;
  showToolbar?: boolean;
  canSetToolbarVisibility?: boolean;
  /** Folded toolbar recovery actions use independently captured Page capabilities. */
  canCreateEntry?: boolean;
  canSaveEntryChanges?: boolean;
  canChangeLanguage?: boolean;
  detailPanePosition?: DetailPanePosition;
  canChangeDetailPosition?: boolean;
  /** Main-window preference; independent of database writability. */
  alwaysOnTop?: boolean;
  canSetAlwaysOnTop?: boolean;
  canConfigureColumns?: boolean;
  entrySortMenu?: EntrySortMenu | null;
  /** KeePass View → Show Entries of Subgroups, ordinary browsing only. */
  showEntriesOfSubGroups?: boolean;
  listGrouping?: ListGroupingMode;
  /** Display entries in their saved KDBX order without replacing column sorting. */
  databaseOrder?: boolean;
  canSetEntryOrder?: boolean;
  hidePasswordsMain?: boolean;
  canShowPasswords?: boolean;
  /** Whether a long operation is running (disables the security report). */
  busy: boolean;
  /** Native maintenance requires a writable current database. */
  canMaintain?: boolean;
  /** Native icon metadata/export also works with a read-only database. */
  canManageIcons?: boolean;
  /** UI locale for labels. */
  locale: Language;
  /** Hide pinned top-level overflow actions; View preferences remain available. */
  toolbarItems?: {
    saveAs: boolean;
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
  };
  /** Optional order for the right toolbar group; overflow items that are still hidden follow this order. */
  toolbarOrder?: string[];
};

/** Import sources as a cascade child list of the toolbar ⋯ menu. */
function importItems(locale: Language): ContextMenuItem[] {
  return [
    { id: "import-csv", label: t(locale, "menu.importCsv"), icon: "upload" },
    { id: "import-xml", label: t(locale, "menu.importXml"), icon: "upload" },
    { id: "import-bitwarden", label: t(locale, "menu.importBitwarden"), icon: "upload" },
    { id: "import-1password", label: t(locale, "menu.import1password"), icon: "upload" },
    { id: "import-1pux", label: t(locale, "menu.import1pux"), icon: "upload" },
  ];
}

/** Export targets as a cascade child list of the toolbar ⋯ menu. */
function exportItems(locale: Language, canExportKdbx: boolean): ContextMenuItem[] {
  return [
    { id: "export-csv", label: t(locale, "menu.exportCsv"), icon: "download" },
    { id: "export-xml", label: t(locale, "menu.exportXml"), icon: "download" },
    {
      id: "export-kdbx",
      label: t(locale, "menu.exportKdbx"),
      icon: "lock",
      disabled: !canExportKdbx,
    },
    { id: "export-emergency", label: t(locale, "menu.exportEmergency"), icon: "download" },
  ];
}

/** Toolbar overflow menu (⋯): Search/View, report, import/export cascades,
 *  maintenance and settings. When `toolbarItems` is provided, items pinned
 *  to the toolbar (true) are omitted from the top level; View children remain. */
export function buildToolbarMenuItems({
  tagViews = [],
  tagViewsUnavailable = false,
  selectedTag = null,
  savedSearches = [],
  canSearch = false,
  nativeSearchAvailable = false,
  canSearchSelectedGroup = false,
  canLocateEntryParent = false,
  canFindExpiry = false,
  selectedExpiryRange = null,
  canFindLastModified = false,
  canFindEntriesWithHistory = false,
  canFindHistoryEvents = false,
  canFindDatabaseChanges = false,
  canFindLargeEntries = false,
  canFindDuplicatePasswords = false,
  canFindPasswordQuality = false,
  canFindSimilarPasswords = false,
  selectedEntryReport = null,
  canExportKdbx = false,
  showDetailOnSelect = true,
  canSetDetailVisibility = false,
  showToolbar = true,
  canSetToolbarVisibility = false,
  canCreateEntry = false,
  canSaveEntryChanges = false,
  canChangeLanguage = false,
  detailPanePosition = "right",
  canChangeDetailPosition = false,
  alwaysOnTop = false,
  canSetAlwaysOnTop = false,
  canConfigureColumns = false,
  entrySortMenu = null,
  showEntriesOfSubGroups = false,
  listGrouping = "auto",
  databaseOrder = false,
  canSetEntryOrder = false,
  hidePasswordsMain = true,
  canShowPasswords = false,
  busy,
  canMaintain = false,
  canManageIcons = false,
  locale,
  toolbarItems,
  toolbarOrder,
}: ToolbarMenuInput): ContextMenuItem[] {
  const all: ContextMenuItem[] = [
    {
      id: "search",
      label: t(locale, "search.title"),
      icon: "search",
      disabled: !canSearch || busy,
      children: [
        {
          id: "advanced-search",
          label: t(locale, "search.openDialog"),
          icon: "sliders",
          disabled: !canSearch || busy,
        },
        {
          id: "clear-search-filters",
          label: t(locale, "search.clear"),
          icon: "x",
          disabled: !canSearch || busy,
        },
        {
          id: "locate-entry-parent",
          label: t(locale, "shortcuts.locate-in-tree.label"),
          icon: "folder",
          disabled: !canSearch || busy || !canLocateEntryParent,
        },
        {
          id: "search-expiry",
          label: t(locale, "expiryFind.menu"),
          icon: "clock",
          separatorBefore: true,
          disabled: !canSearch || busy || !canFindExpiry,
          children: EXPIRY_FIND_ACTIONS.map<ContextMenuItem>((action) => ({
            id: `find-expiry-${action.id}`,
            label: t(locale, action.label),
            icon: "clock",
            checked: action.id === selectedExpiryRange,
            disabled: !canSearch || busy || !canFindExpiry,
          })),
        },
        {
          id: "find-last-modified",
          label: t(locale, "entryReportFind.lastModified"),
          icon: selectedEntryReport === "lastModified" ? "check" : "clock",
          disabled: !canSearch || busy || !canFindLastModified,
          checked: selectedEntryReport === "lastModified",
        },
        {
          id: "find-history-events",
          label: t(locale, "historyEvents.title"),
          icon: "clock",
          disabled: !canSearch || busy || !canFindHistoryEvents,
        },
        {
          id: "find-entries-with-history",
          label: t(locale, "entryReportFind.withHistory"),
          icon: selectedEntryReport === "historyCount" ? "check" : "clock",
          disabled: !canSearch || busy || !canFindEntriesWithHistory,
          checked: selectedEntryReport === "historyCount",
        },
        {
          id: "find-large-entries",
          label: t(locale, "entryReportFind.large"),
          icon: selectedEntryReport === "large" ? "check" : "database",
          disabled: !canSearch || busy || !canFindLargeEntries,
          checked: selectedEntryReport === "large",
        },
        {
          id: "find-duplicate-passwords",
          label: t(locale, "duplicatePasswordFind.title"),
          icon: selectedEntryReport === "duplicates" ? "check" : "copy",
          disabled: !canSearch || busy || !canFindDuplicatePasswords,
          checked: selectedEntryReport === "duplicates",
        },
        {
          id: "find-password-quality",
          label: t(locale, "passwordQualityFind.menu"),
          icon: selectedEntryReport === "quality" ? "check" : "shield",
          disabled: !canSearch || busy || !canFindPasswordQuality,
          checked: selectedEntryReport === "quality",
        },
        {
          id: "find-similar-password-pairs",
          label: t(locale, "similarPasswordFind.pairsTitle"),
          icon: selectedEntryReport === "similarPairs" ? "check" : "copy",
          disabled: !canSearch || busy || !canFindSimilarPasswords,
          checked: selectedEntryReport === "similarPairs",
        },
        {
          id: "find-similar-password-clusters",
          label: t(locale, "similarPasswordFind.clustersTitle"),
          icon: selectedEntryReport === "similarClusters" ? "check" : "shield",
          disabled: !canSearch || busy || !canFindSimilarPasswords,
          checked: selectedEntryReport === "similarClusters",
        },
        {
          id: "search-tags",
          label: t(locale, "search.findByTag"),
          icon: "filter",
          disabled: !canSearch || busy,
          separatorBefore: true,
          children:
            tagViews.length && !tagViewsUnavailable
              ? sortedTagViews(tagViews, locale).map<ContextMenuItem>((tag) => ({
                  id: tagViewAction(tag.name),
                  label: t(locale, "search.tagCount", { name: tag.name, count: tag.count }),
                  icon: "filter",
                  checked: selectedTag === tag.name,
                  disabled: !canSearch || busy,
                }))
              : [
                  {
                    id: "search-tags-empty",
                    label: t(
                      locale,
                      tagViewsUnavailable ? "search.tagsUnavailable" : "search.noTags",
                    ),
                    icon: "filter",
                    disabled: true,
                  },
                ],
        },
        ...(savedSearches.length
          ? sortedSearchProfiles(savedSearches, locale).map<ContextMenuItem>((profile) => ({
              id: `search-profile-menu:${JSON.stringify(profile.name)}`,
              label: profile.name,
              icon: "search",
              disabled: !canSearch || busy,
              children: (["findDatabase", "findGroup", "openDatabase", "openGroup"] as const).map(
                (action) => {
                  const opening = action === "openDatabase" || action === "openGroup";
                  const inGroup = action === "findGroup" || action === "openGroup";
                  return {
                    id: searchProfileAction(profile.name, action),
                    label: t(locale, `search.${action}`),
                    icon: opening ? "sliders" : "search",
                    separatorBefore: action === "openDatabase",
                    disabled:
                      !canSearch ||
                      busy ||
                      (inGroup && !canSearchSelectedGroup) ||
                      (!opening &&
                        (Boolean(advancedSearchInputError(profile.query)) ||
                          (!nativeSearchAvailable && requiresNativeAdvancedSearch(profile.query)))),
                  };
                },
              ),
            }))
          : [
              {
                id: "search-no-profiles",
                label: t(locale, "search.noSaved"),
                icon: "search" as const,
                disabled: true,
              },
            ]),
      ],
    },
    {
      id: "view",
      label: t(locale, "menu.view"),
      icon: "eye",
      children: [
        {
          id: "change-language",
          label: t(locale, "menu.changeLanguage"),
          icon: "globe",
          disabled: busy || !canChangeLanguage,
          children: (["zh-CN", "en"] as const).map<ContextMenuItem>((language) => ({
            id: `view-language-${language}`,
            label: t(
              locale,
              language === "zh-CN" ? "settings.language.zh" : "settings.language.en",
            ),
            icon: locale === language ? "check" : "globe",
            checked: locale === language,
            disabled: busy || !canChangeLanguage,
          })),
        },
        {
          id: "toggle-toolbar",
          label: t(locale, "menu.showToolbar"),
          icon: showToolbar ? "check" : "grid",
          checked: showToolbar,
          disabled: busy || !canSetToolbarVisibility,
          separatorBefore: true,
        },
        {
          id: "toggle-detail",
          label: t(locale, "menu.showDetail"),
          icon: showDetailOnSelect ? "check" : "eye",
          checked: showDetailOnSelect,
          disabled: busy || !canSetDetailVisibility,
        },
        {
          id: "detail-position",
          label: t(locale, "general.detailPanePosition"),
          icon: "grid",
          disabled: !canChangeDetailPosition || busy,
          children: (["right", "bottom"] as const).map<ContextMenuItem>((position) => ({
            id: `detail-position-${position}`,
            label: t(
              locale,
              position === "right" ? "general.detailPaneRight" : "general.detailPaneBottom",
            ),
            icon: position === detailPanePosition ? "check" : "grid",
            checked: position === detailPanePosition,
            disabled: !canChangeDetailPosition || busy,
          })),
        },
        {
          id: "toggle-always-on-top",
          label: t(locale, "settings.alwaysOnTop"),
          icon: alwaysOnTop ? "check" : "eye",
          checked: alwaysOnTop,
          disabled: !canSetAlwaysOnTop || busy,
          separatorBefore: true,
        },
        {
          id: "configure-columns",
          label: t(locale, "colconfig.title"),
          icon: "sliders",
          disabled: !canConfigureColumns || busy,
          separatorBefore: true,
        },
        {
          id: "entry-sorting",
          label: t(locale, "menu.sorting"),
          icon: "sliders",
          disabled: busy || !entrySortMenu?.enabled || !entrySortMenu.columns.length,
          children: [
            ...(entrySortMenu?.columns ?? []).map<ContextMenuItem>((column) => ({
              id: entrySortColumnAction(column.id),
              label: column.label,
              icon: !databaseOrder && entrySortMenu?.column === column.id ? "check" : "grid",
              checked: !databaseOrder && entrySortMenu?.column === column.id,
              disabled: busy || !entrySortMenu?.enabled,
            })),
            ...(["asc", "desc"] as const).map<ContextMenuItem>((direction) => ({
              id: direction === "asc" ? "entry-sort-ascending" : "entry-sort-descending",
              label: t(locale, direction === "asc" ? "menu.sortAscending" : "menu.sortDescending"),
              icon: !databaseOrder && entrySortMenu?.direction === direction ? "check" : "sliders",
              checked: !databaseOrder && entrySortMenu?.direction === direction,
              separatorBefore: direction === "asc",
              disabled:
                busy ||
                !entrySortMenu?.enabled ||
                !entrySortMenu.columns.some((column) => column.id === entrySortMenu.column),
            })),
          ],
        },
        {
          id: "list-grouping",
          label: t(locale, "settings.listGrouping"),
          icon: "grid",
          children: (["auto", "on", "off"] as const).map<ContextMenuItem>((mode) => ({
            id: `list-grouping-${mode}`,
            label: t(
              locale,
              mode === "auto"
                ? "settings.listGroupingAuto"
                : mode === "on"
                  ? "settings.listGroupingOn"
                  : "settings.listGroupingOff",
            ),
            checked: listGrouping === mode,
            icon: listGrouping === mode ? "check" : "grid",
          })),
        },
        {
          id: "toggle-subgroup-entries",
          label: t(locale, "menu.showSubgroupEntries"),
          checked: showEntriesOfSubGroups,
          icon: showEntriesOfSubGroups ? "check" : "folder",
          separatorBefore: true,
        },
        {
          id: "toggle-hide-passwords",
          label: t(locale, "security.hidePasswordsMain"),
          checked: hidePasswordsMain,
          disabled: !canShowPasswords,
          icon: hidePasswordsMain ? "eye-off" : "eye",
          separatorBefore: true,
        },
        {
          id: "toggle-database-order",
          label: t(locale, "menu.databaseOrder"),
          icon: "database",
          checked: databaseOrder,
          disabled: !canSetEntryOrder || busy,
        },
      ],
    },
    ...(!showToolbar
      ? [
          {
            id: "toolbar-new-entry",
            label: t(locale, "menu.newEntry"),
            icon: "plus" as const,
            disabled: busy || !canCreateEntry,
          },
          {
            id: "toolbar-save",
            label: t(locale, "menu.save"),
            icon: "save" as const,
            disabled: busy || !canSaveEntryChanges,
          },
        ]
      : []),
    { id: "save-as", label: t(locale, "menu.saveAs"), icon: "copy" },
    { id: "save-to-remote", label: t(locale, "menu.saveToRemote"), icon: "cloud" },
    {
      id: "security-report",
      label: t(locale, "menu.securityReport"),
      icon: "shield",
      disabled: busy,
    },
    { id: "similar-passwords", label: t(locale, "menu.similarPasswords"), icon: "shield" },
    { id: "hibp-check", label: t(locale, "menu.hibp"), icon: "globe" },
    {
      id: "import",
      label: t(locale, "menu.import"),
      icon: "upload",
      children: importItems(locale),
    },
    {
      id: "export",
      label: t(locale, "menu.export"),
      icon: "download",
      children: exportItems(locale, canExportKdbx),
    },
    { id: "expired-entries", label: t(locale, "menu.expired"), icon: "clock" },
    { id: "large-entries", label: t(locale, "menu.largeEntries"), icon: "database" },
    {
      id: "database-changes",
      label: t(locale, "databaseChanges.title"),
      icon: "clock",
      disabled: busy || !canFindDatabaseChanges,
    },
    { id: "clear-history", label: t(locale, "menu.clearHistory"), icon: "trash" },
    {
      id: "custom-icons",
      label: t(locale, "customIcons.manage"),
      icon: "grid",
      disabled: busy || !canManageIcons,
    },
    {
      id: "database-maintenance",
      label: t(locale, "maintenance.title"),
      icon: "database",
      disabled: busy || !canMaintain,
      children: [
        {
          id: "maintenance-duplicate-entries",
          label: t(locale, "maintenance.duplicateEntries"),
          icon: "copy",
          disabled: busy || !canMaintain,
        },
        {
          id: "maintenance-old-history",
          label: t(locale, "maintenance.oldHistory"),
          icon: "clock",
          disabled: busy || !canMaintain,
        },
        {
          id: "maintenance-empty-groups",
          label: t(locale, "maintenance.emptyGroups"),
          icon: "folder",
          disabled: busy || !canMaintain,
        },
        {
          id: "maintenance-unused-icons",
          label: t(locale, "maintenance.unusedIcons"),
          icon: "palette",
          disabled: busy || !canMaintain,
        },
        {
          id: "maintenance-repair-tags",
          label: t(locale, "maintenance.repairTags"),
          icon: "edit",
          separatorBefore: true,
          disabled: busy || !canMaintain,
        },
      ],
    },
    { id: "lock", label: t(locale, "menu.lock"), icon: "lock" },
    { id: "db-settings", label: t(locale, "menu.dbSettings"), icon: "settings" },
    { id: "settings", label: t(locale, "menu.settings"), icon: "settings" },
  ];
  if (!toolbarItems) return all;
  const map: Record<string, keyof NonNullable<ToolbarMenuInput["toolbarItems"]>> = {
    "save-as": "saveAs",
    "toggle-detail": "toggleDetail",
    "security-report": "securityReport",
    "similar-passwords": "similarPasswords",
    "hibp-check": "hibpCheck",
    import: "importMenu",
    export: "exportMenu",
    "expired-entries": "expiredEntries",
    "clear-history": "clearHistory",
    "db-settings": "dbSettings",
    settings: "appSettings",
  };
  const filtered = all.filter((item) => {
    const key = map[item.id];
    if (!key) return true;
    return !toolbarItems[key];
  });
  if (!toolbarOrder || toolbarOrder.length === 0) return filtered;
  const orderMap = new Map<string, number>();
  toolbarOrder.forEach((id, idx) => {
    const menuId =
      id === "toggleDetail"
        ? "toggle-detail"
        : id === "securityReport"
          ? "security-report"
          : id === "similarPasswords"
            ? "similar-passwords"
            : id === "hibpCheck"
              ? "hibp-check"
              : id === "importMenu"
                ? "import"
                : id === "exportMenu"
                  ? "export"
                  : id === "expiredEntries"
                    ? "expired-entries"
                    : id === "clearHistory"
                      ? "clear-history"
                      : id === "dbSettings"
                        ? "db-settings"
                        : id === "appSettings"
                          ? "settings"
                          : id;
    orderMap.set(menuId, idx);
  });
  const anchor = new Map<string, number>([
    ["save-as", -1],
    ["lock", 100],
  ]);
  return [...filtered].sort((a, b) => {
    const ai = anchor.has(a.id) ? anchor.get(a.id)! : (orderMap.get(a.id) ?? 50);
    const bi = anchor.has(b.id) ? anchor.get(b.id)! : (orderMap.get(b.id) ?? 50);
    return ai - bi;
  });
}
