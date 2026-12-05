<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { registerFileReloadBlocker } from "$lib/services/file-reload";
  import type { GroupReorder, GroupSort, VaultGroup } from "$lib/types/vault";
  import { countEntries, orderedChildren } from "$lib/utils/tree";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import CustomIconPreview, { ownCustomIconUrl } from "$lib/components/CustomIconPreview.svelte";
  import { keepassGroupIconName } from "$lib/utils/keepass-icons";
  import { createLongPressTracker } from "$lib/utils/long-press";
  import {
    GROUP_REORDER_ACTIONS,
    GROUP_SORT_ACTIONS,
    resolveGroupReorderAction,
    resolveGroupSortAction,
    type GroupReorderContext,
  } from "$lib/utils/group-reorder";
  import {
    GROUP_EXPANSION_ACTIONS,
    resolveGroupExpansionAction,
    type GroupExpansionCommit,
    type GroupExpansionContext,
  } from "$lib/utils/group-expansion";
  import { resolveGroupSearchAction, type GroupSearchContext } from "$lib/utils/group-search-menu";
  import ContextMenu, { type ContextMenuItem } from "$lib/components/ContextMenu.svelte";
  import GroupNode from "$lib/components/GroupNode.svelte";
  import {
    activeContextMenu,
    closeContextMenu,
    openContextMenu,
  } from "$lib/stores/activeContextMenu.svelte";
  import { appSettings, isMobile, isTauriRuntime } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import {
    GROUP_DRAG_MIME,
    groupDropPlacement,
    type GroupDrag,
    type GroupPlacement,
  } from "$lib/utils/group-drag";

  interface Props {
    group: VaultGroup;
    depth: number;
    selected: string | null;
    /** When set and matching this node, scroll the row into view. */
    reveal?: string | null;
    expanded: Set<string>;
    showIcon?: boolean;
    showChevron?: boolean;
    /** Draw subtle connector lines for nested groups. */
    treeLines?: boolean;
    /** Database custom icons (favicon `data:` URLs) keyed by icon UUID. */
    customIcons?: Record<string, string>;
    /** Precomputed subtree entry counts keyed by group uuid (avoid the O(N²)
     *  per-node `countEntries` walk); falls back to a local walk when absent. */
    counts?: Map<string, number> | null;
    inRecycleBin?: boolean;
    onselect: (uuid: string) => void;
    ontoggle: (uuid: string) => void;
    onaddsubgroup: (parentUuid: string) => void;
    onrename: (uuid: string, name: string) => void;
    onchangeicon: (uuid: string) => void;
    onautotype?: (uuid: string) => void;
    onmeta?: (uuid: string) => void;
    reorderContext?: GroupReorderContext | null;
    onreorder?: (uuid: string, movement: GroupReorder, sourceRoot: VaultGroup) => void;
    onpreviousparent?: (uuid: string, sourceRoot: VaultGroup) => void;
    onduplicate?: (uuid: string) => void;
    onsort?: (uuid: string, scope: GroupSort, sourceRoot: VaultGroup) => void;
    expansionContext?: GroupExpansionContext | null;
    searchContext?: GroupSearchContext | null;
    onsearch?: (uuid: string, id: string, context: GroupSearchContext) => void;
    exportSourceRoot?: VaultGroup | null;
    onexport?: (uuid: string, format: "xml" | "kdbx", sourceRoot: VaultGroup) => void;
    onexpand?: (
      uuid: string,
      expanded: boolean,
      sourceRoot: VaultGroup,
    ) => Promise<GroupExpansionCommit | null>;
    /** UUID of the database's configured entry-templates group, if any. */
    templatesGroup?: string | null;
    ontemplates?: (uuid: string) => void;
    ondelete: (uuid: string, permanent?: boolean) => void;
    onrestore?: (uuid: string) => void;
    onemptybin?: () => void;
    ondropentry?: (groupUuid: string, uuids: string[]) => void;
    groupDrag?: GroupDrag;
    dragTarget?: { uuid: string; placement: GroupPlacement } | null;
    readOnly?: boolean;
    allowReadOnlyProperties?: boolean;
  }

  let {
    group,
    depth,
    selected,
    reveal = null,
    expanded,
    showIcon = true,
    showChevron = true,
    treeLines = false,
    customIcons = {},
    counts = null,
    inRecycleBin = false,
    onselect,
    ontoggle,
    onaddsubgroup,
    onrename,
    onchangeicon,
    onautotype,
    onmeta,
    reorderContext = null,
    onreorder,
    onpreviousparent,
    onduplicate,
    onsort,
    expansionContext = null,
    searchContext = null,
    onsearch,
    exportSourceRoot = null,
    onexport,
    onexpand,
    templatesGroup = null,
    ontemplates,
    ondelete,
    onrestore,
    onemptybin,
    ondropentry,
    groupDrag,
    dragTarget = null,
    readOnly = false,
    allowReadOnlyProperties = false,
  }: Props = $props();

  let renaming = $state(false);
  onMount(() => registerFileReloadBlocker(() => renaming));
  let nameInput = $state<string>("");
  let inputEl: HTMLInputElement | undefined = $state();
  let nodeEl: HTMLDivElement | undefined = $state();
  const componentId = $props.id();
  const menuOwner = `group-${componentId}`;
  const groupPress = createLongPressTracker();
  let groupPressSource = $state.raw<{
    group: VaultGroup;
    readOnly: boolean;
    reorderContext: GroupReorderContext | null;
    sourceRoot: VaultGroup | null;
    expansionContext: GroupExpansionContext | null;
    expansionSourceRoot: VaultGroup | null;
    searchContext: GroupSearchContext | null;
    searchSourceRoot: VaultGroup | null;
    exportSourceRoot: VaultGroup | null;
    activeOwner: string | null;
  } | null>(null);
  let menu = $state.raw<{
    x: number;
    y: number;
    group: VaultGroup;
    readOnly: boolean;
    reorderContext: GroupReorderContext | null;
    sourceRoot: VaultGroup | null;
    expansionContext: GroupExpansionContext | null;
    expansionSourceRoot: VaultGroup | null;
    searchContext: GroupSearchContext | null;
    searchSourceRoot: VaultGroup | null;
    exportSourceRoot: VaultGroup | null;
  } | null>(null);
  onDestroy(() => {
    cancelGroupPress();
    closeContextMenu(menuOwner);
  });
  let dragActive = $state(false);

  $effect(() => {
    if (reveal !== group.uuid) return;
    // Reveal this row by scrolling only the tree's own scroll container
    // (`.tree-list`); `scrollIntoView` would also scroll outer/viewport
    // ancestors and can lock the panel. The target may mount or shift as its
    // ancestors expand a few paints after this effect runs, so retry on
    // successive frames until the row is actually visible, or abort.
    const vpad = 8;
    let frames = 0;
    let rafId = 0;
    function attempt(): void {
      const el = nodeEl;
      const scroller = el?.closest(".tree-list");
      if (!el || !scroller) {
        // The row may not be mounted inside the tree yet; keep retrying within
        // the same paint budget instead of silently aborting the reveal.
        if (frames < 10) {
          frames += 1;
          rafId = requestAnimationFrame(attempt);
        }
        return;
      }
      const elRect = el.getBoundingClientRect();
      const scrRect = scroller.getBoundingClientRect();
      if (
        scrRect.height > vpad &&
        elRect.top >= scrRect.top + vpad &&
        elRect.bottom <= scrRect.bottom - vpad
      ) {
        return; // already fully within the visible area
      }
      let target = scroller.scrollTop;
      if (elRect.top < scrRect.top) {
        target += elRect.top - scrRect.top - vpad;
      } else if (elRect.bottom > scrRect.bottom) {
        target += elRect.bottom - scrRect.bottom + vpad;
      }
      scroller.scrollTop = Math.max(0, target);
      if (frames < 10) {
        frames += 1;
        rafId = requestAnimationFrame(attempt);
      }
    }
    rafId = requestAnimationFrame(attempt);
    return () => cancelAnimationFrame(rafId);
  });

  const groupName = $derived(group.name);

  let s = $state($appSettings);
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      s = value;
    });
    return unsubscribe;
  });

  const lang = $derived(s.general.language);

  $effect(() => {
    nameInput = groupName;
  });

  const count = $derived(counts ? (counts.get(group.uuid) ?? 0) : countEntries(group));
  const isExpanded = $derived(expanded.has(group.uuid));
  const hasChildren = $derived(group.children.length > 0);
  const isBin = $derived(group.isRecycleBin);
  const isRoot = $derived(reorderContext?.root.uuid === group.uuid);
  const iconName = $derived(keepassGroupIconName(group.icon));

  const DRAG_MIME = "application/x-secpivot-entries";

  const reorderMenuItems: ContextMenuItem[] = $derived([
    ...GROUP_REORDER_ACTIONS.map((action) => ({
      id: `reorder-${action.id}`,
      label: t(lang, action.label),
      icon: action.icon,
      disabled:
        readOnly || !onreorder || !reorderContext?.available.get(group.uuid)?.has(action.id),
    })),
    {
      id: "move-previous-parent",
      label: t(lang, "groupnode.movePreviousParent"),
      icon: "undo" as const,
      disabled: readOnly || !onpreviousparent || !reorderContext?.previousParents.get(group.uuid),
    },
  ]);

  const sortMenuItems: ContextMenuItem[] = $derived(
    GROUP_SORT_ACTIONS.map((action) => ({
      id: `sort-${action.id}`,
      label: t(lang, action.label),
      icon: action.icon,
      disabled:
        readOnly || !onsort || !reorderContext?.sortAvailable.get(group.uuid)?.has(action.id),
    })),
  );

  const canExpandSubtree = $derived.by(() => {
    const range = expansionContext?.ranges.get(group.uuid);
    return !!range && range[1] - range[0] > 1 && expansionContext?.groups[range[0]] === group;
  });
  const expansionMenuItems: ContextMenuItem[] = $derived(
    GROUP_EXPANSION_ACTIONS.map((action) => ({
      id: `${action.id}-recursive`,
      label: t(lang, action.label),
      icon: action.icon,
      disabled: !onexpand || !canExpandSubtree,
    })),
  );

  const searchMenuItems: ContextMenuItem[] = $derived.by(() => {
    const profiles = (searchContext?.profiles ?? []).map<ContextMenuItem>((profile) => {
      const children = profile.leaves.map<ContextMenuItem>((leaf) => ({
        ...leaf,
        label: t(lang, leaf.label),
        disabled: !onsearch || leaf.disabled,
      }));
      return {
        id: `group-search-profile:${JSON.stringify(profile.name)}`,
        label: profile.name,
        icon: "search",
        children,
        disabled: !children.some((item) => !item.disabled),
      };
    });
    return [
      {
        id: "find-in-group",
        label: t(lang, "groupnode.findInGroup"),
        icon: "search",
        separatorBefore: true,
        disabled: !onsearch || !resolveGroupSearchAction(searchContext, "find-in-group"),
      },
      {
        id: "search-profiles",
        label: t(lang, "search.savedTitle"),
        icon: "search",
        children: profiles,
        disabled: !profiles.some((item) => !item.disabled),
      },
    ];
  });

  const exportMenuItems: ContextMenuItem[] = $derived.by(() => {
    if (!isTauriRuntime() || isMobile()) return [];
    const disabled = !onexport || !exportSourceRoot;
    return [
      {
        id: "export",
        label: t(lang, "menu.export"),
        icon: "download",
        disabled,
        children: [
          { id: "export-xml", label: t(lang, "menu.exportXml"), icon: "download", disabled },
          { id: "export-kdbx", label: t(lang, "menu.exportKdbx"), icon: "lock", disabled },
        ],
      },
    ];
  });

  const menuItems: ContextMenuItem[] = $derived(
    isBin
      ? [
          ...(count > 0 || hasChildren
            ? [
                {
                  id: "empty-bin",
                  label: t(lang, "groupnode.emptyBin"),
                  icon: "trash" as const,
                  destructive: true,
                },
              ]
            : []),
          {
            id: "delete-permanently",
            label: t(lang, "groupnode.deletePerm"),
            icon: "trash",
            destructive: true,
          },
        ]
      : inRecycleBin
        ? [
            { id: "restore", label: t(lang, "groupnode.restore"), icon: "undo" },
            {
              id: "delete",
              label: t(lang, "groupnode.deletePerm"),
              icon: "trash",
              destructive: true,
            },
          ]
        : [
            { id: "add-subgroup", label: t(lang, "groupnode.addSubgroup"), icon: "folder-plus" },
            { id: "rename", label: t(lang, "groupnode.rename"), icon: "edit" },
            ...(onduplicate && !isRoot
              ? [
                  {
                    id: "duplicate",
                    label: t(lang, "groupnode.duplicate"),
                    icon: "copy" as const,
                    disabled: readOnly || !reorderContext?.duplicateEligible.has(group.uuid),
                  },
                ]
              : []),
            { id: "change-icon", label: t(lang, "groupnode.changeIcon"), icon: "palette" },
            { id: "autotype", label: t(lang, "groupnode.autotype"), icon: "keyboard" },
            { id: "meta", label: t(lang, "groupnode.meta"), icon: "sliders" },
            ...(!isRoot
              ? [
                  {
                    id: "rearrange",
                    label: t(lang, "groupnode.rearrange"),
                    icon: "chevrons-down" as const,
                    children: reorderMenuItems,
                    disabled: !reorderMenuItems.some((item) => !item.disabled),
                  },
                ]
              : []),
            ...(onsort
              ? [
                  {
                    id: "sort-groups",
                    label: t(lang, "groupnode.sortGroups"),
                    icon: "chevrons-down" as const,
                    children: sortMenuItems,
                    disabled: !sortMenuItems.some((item) => !item.disabled),
                  },
                ]
              : []),
            {
              id: "templates",
              label: t(
                lang,
                templatesGroup === group.uuid
                  ? "groupnode.unsetTemplates"
                  : "groupnode.setTemplates",
              ),
              icon: "copy",
            },
            {
              id: "delete",
              label: t(lang, "groupnode.deleteGroup"),
              icon: "trash",
              destructive: true,
            },
            {
              id: "delete-permanently",
              label: t(lang, "groupnode.deletePerm"),
              icon: "trash",
              destructive: true,
            },
          ],
  );

  function canOpenGroupProperty(id: string): boolean {
    return (
      (!readOnly || allowReadOnlyProperties) &&
      ((id === "meta" && !!onmeta) || (id === "autotype" && !!onautotype))
    );
  }

  function canOpenGroupExpansion(id: string): boolean {
    return resolveGroupExpansionAction(id) !== null && !!onexpand && canExpandSubtree;
  }

  function canOpenGroupSearch(id: string, items: ContextMenuItem[]): boolean {
    if (!onsearch || !searchContext) return false;
    const action = resolveGroupSearchAction(searchContext, id);
    if (!action) return false;
    if (!action.profile)
      return (
        id === "find-in-group" &&
        items.some((item) => item.id === id && !item.disabled && !item.children?.length)
      );
    const parent = items.find((item) => item.id === "search-profiles");
    const profile = parent?.children?.find(
      (item) => item.id === `group-search-profile:${JSON.stringify(action.profile?.name)}`,
    );
    return (
      !!parent &&
      !parent.disabled &&
      !!profile &&
      !profile.disabled &&
      !!profile.children?.some((item) => item.id === id && !item.disabled && !item.children?.length)
    );
  }

  function canOpenGroupExport(id: string, items: ContextMenuItem[]): boolean {
    if (
      (id !== "export-xml" && id !== "export-kdbx") ||
      !onexport ||
      !exportSourceRoot ||
      !isTauriRuntime() ||
      isMobile()
    )
      return false;
    const parent = items.find((item) => item.id === "export");
    return (
      !!parent &&
      !parent.disabled &&
      !!parent.children?.some((item) => item.id === id && !item.disabled && !item.children?.length)
    );
  }

  const displayedMenuItems = $derived.by(() => {
    const items: ContextMenuItem[] = [...menuItems];
    if (allowReadOnlyProperties && (isBin || inRecycleBin)) {
      if (onmeta) items.push({ id: "meta", label: t(lang, "groupnode.meta"), icon: "sliders" });
      if (onautotype)
        items.push({ id: "autotype", label: t(lang, "groupnode.autotype"), icon: "keyboard" });
    }
    if (onexpand) items.push(...expansionMenuItems);
    items.push(...searchMenuItems);
    items.push(...exportMenuItems);
    return items.map((item) => ({
      ...item,
      disabled:
        item.disabled ||
        (item.id === "meta" || item.id === "autotype"
          ? !canOpenGroupProperty(item.id)
          : resolveGroupExpansionAction(item.id) !== null
            ? !canOpenGroupExpansion(item.id)
            : item.id === "find-in-group" || item.id === "search-profiles" || item.id === "export"
              ? false
              : readOnly),
    }));
  });

  $effect(() => {
    if (renaming) inputEl?.focus();
  });

  function handleRowClick(event: MouseEvent): void {
    if (groupPress.consumeSuppressedClick()) {
      event.preventDefault();
      event.stopPropagation();
      return;
    }
    // The chevron is decorative markup inside the row button (no nested
    // interactive element); detect clicks on it here and toggle expansion
    // instead of selecting, restoring the pre-merge chevron behavior.
    const target = event.target as HTMLElement | null;
    if (hasChildren && target?.closest(".chevron")) {
      ontoggle(group.uuid);
      return;
    }
    onselect(group.uuid);
  }

  function handleMiddleClick(event: MouseEvent): void {
    if (event.button !== 1) return;
    event.preventDefault();
    if (hasChildren) ontoggle(group.uuid);
  }

  function openMenuAt(x: number, y: number): void {
    onselect(group.uuid);
    menu = {
      x,
      y,
      group,
      readOnly,
      reorderContext,
      sourceRoot: reorderContext?.root ?? null,
      expansionContext,
      expansionSourceRoot: expansionContext?.root ?? null,
      searchContext,
      searchSourceRoot: searchContext?.root ?? null,
      exportSourceRoot,
    };
    openContextMenu(menuOwner);
  }

  function startGroupPress(event: PointerEvent): void {
    if (event.button !== 0 || !event.isPrimary || renaming) return;
    const source = {
      group,
      readOnly,
      reorderContext,
      sourceRoot: reorderContext?.root ?? null,
      expansionContext,
      expansionSourceRoot: expansionContext?.root ?? null,
      searchContext,
      searchSourceRoot: searchContext?.root ?? null,
      exportSourceRoot,
      activeOwner: $activeContextMenu,
    };
    const row = event.currentTarget as HTMLElement;
    groupPressSource = source;
    groupPress.start(event.pointerType, { x: event.clientX, y: event.clientY }, (point) => {
      if (
        groupPressSource !== source ||
        source.group !== group ||
        source.readOnly !== readOnly ||
        source.reorderContext !== reorderContext ||
        source.sourceRoot !== (reorderContext?.root ?? null) ||
        source.expansionContext !== expansionContext ||
        source.expansionSourceRoot !== (expansionContext?.root ?? null) ||
        source.searchContext !== searchContext ||
        source.searchSourceRoot !== (searchContext?.root ?? null) ||
        source.exportSourceRoot !== exportSourceRoot ||
        source.activeOwner !== $activeContextMenu ||
        renaming ||
        !row.isConnected
      )
        return;
      openMenuAt(point.x, point.y);
    });
  }

  function cancelGroupPress(): void {
    groupPress.cancel();
    groupPressSource = null;
  }

  $effect(() => {
    if (
      groupPressSource &&
      (renaming ||
        groupPressSource.group !== group ||
        groupPressSource.readOnly !== readOnly ||
        groupPressSource.reorderContext !== reorderContext ||
        groupPressSource.sourceRoot !== (reorderContext?.root ?? null) ||
        groupPressSource.expansionContext !== expansionContext ||
        groupPressSource.expansionSourceRoot !== (expansionContext?.root ?? null) ||
        groupPressSource.searchContext !== searchContext ||
        groupPressSource.searchSourceRoot !== (searchContext?.root ?? null) ||
        groupPressSource.exportSourceRoot !== exportSourceRoot ||
        groupPressSource.activeOwner !== $activeContextMenu)
    )
      cancelGroupPress();
  });

  function openMenu(event: MouseEvent): void {
    event.preventDefault();
    cancelGroupPress();
    const rect =
      event.currentTarget instanceof HTMLElement
        ? event.currentTarget.getBoundingClientRect()
        : null;
    openMenuAt(
      event.clientX || event.clientY ? event.clientX : (menu?.x ?? rect?.left ?? 0),
      event.clientX || event.clientY ? event.clientY : (menu?.y ?? rect?.bottom ?? 0),
    );
  }

  function openKeyboardMenu(event: KeyboardEvent): void {
    if (event.key !== "ContextMenu" && !(event.shiftKey && event.key === "F10")) return;
    event.preventDefault();
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    cancelGroupPress();
    openMenuAt(rect.left, rect.bottom);
  }

  function closeMenu(): void {
    menu = null;
    closeContextMenu(menuOwner);
  }

  // Every node owns a distinct menu; replacement retires its captured source.
  $effect(() => {
    if (
      menu &&
      ($activeContextMenu !== menuOwner ||
        menu.group !== group ||
        menu.readOnly !== readOnly ||
        menu.reorderContext !== reorderContext ||
        menu.sourceRoot !== (reorderContext?.root ?? null) ||
        menu.expansionContext !== expansionContext ||
        menu.expansionSourceRoot !== (expansionContext?.root ?? null) ||
        menu.searchContext !== searchContext ||
        menu.searchSourceRoot !== (searchContext?.root ?? null) ||
        menu.exportSourceRoot !== exportSourceRoot)
    )
      closeMenu();
  });

  function handleMenuAction(id: string): void {
    const target = menu;
    const ownsMenu = $activeContextMenu === menuOwner;
    closeMenu();
    if (
      !target ||
      !ownsMenu ||
      (readOnly &&
        !canOpenGroupProperty(id) &&
        !canOpenGroupExpansion(id) &&
        !canOpenGroupSearch(id, displayedMenuItems) &&
        !canOpenGroupExport(id, displayedMenuItems)) ||
      target.group !== group ||
      target.readOnly !== readOnly ||
      target.reorderContext !== reorderContext ||
      target.sourceRoot !== (reorderContext?.root ?? null) ||
      target.expansionContext !== expansionContext ||
      target.expansionSourceRoot !== (expansionContext?.root ?? null) ||
      target.searchContext !== searchContext ||
      target.searchSourceRoot !== (searchContext?.root ?? null) ||
      target.exportSourceRoot !== exportSourceRoot
    )
      return;
    const uuid = target.group.uuid;
    if (id === "export-xml" || id === "export-kdbx") {
      if (!onexport || !target.exportSourceRoot || !canOpenGroupExport(id, displayedMenuItems))
        return;
      onexport(uuid, id === "export-xml" ? "xml" : "kdbx", target.exportSourceRoot);
      return;
    }
    if (resolveGroupSearchAction(target.searchContext, id)) {
      if (
        !onsearch ||
        !target.searchContext ||
        !target.searchSourceRoot ||
        !canOpenGroupSearch(id, displayedMenuItems)
      )
        return;
      onsearch(uuid, id, target.searchContext);
      return;
    }
    const expand = resolveGroupExpansionAction(id);
    if (expand !== null) {
      if (
        !onexpand ||
        !canExpandSubtree ||
        !target.expansionContext ||
        !target.expansionSourceRoot ||
        !displayedMenuItems.some(
          (item) => item.id === id && !item.disabled && !item.children?.length,
        )
      )
        return;
      void onexpand(uuid, expand, target.expansionSourceRoot);
      return;
    }
    if (id === "move-previous-parent") {
      const parent = displayedMenuItems.find((item) => item.id === "rearrange");
      if (
        !onpreviousparent ||
        readOnly ||
        isBin ||
        inRecycleBin ||
        !target.reorderContext ||
        !target.sourceRoot ||
        uuid === target.sourceRoot.uuid ||
        !target.reorderContext.previousParents.get(uuid) ||
        !parent ||
        parent.disabled ||
        !parent.children?.some((item) => item.id === id && !item.disabled && !item.children?.length)
      )
        return;
      onpreviousparent(uuid, target.sourceRoot);
      return;
    }
    const movement = resolveGroupReorderAction(id);
    if (movement) {
      const parent = displayedMenuItems.find((item) => item.id === "rearrange");
      if (
        !onreorder ||
        isBin ||
        inRecycleBin ||
        !target.reorderContext ||
        !target.sourceRoot ||
        uuid === target.sourceRoot.uuid ||
        !target.reorderContext.available.get(uuid)?.has(movement) ||
        !parent ||
        parent.disabled ||
        !parent.children?.some((item) => item.id === id && !item.disabled && !item.children?.length)
      )
        return;
      onreorder(uuid, movement, target.sourceRoot);
      return;
    }
    const scope = resolveGroupSortAction(id);
    if (scope) {
      const parent = displayedMenuItems.find((item) => item.id === "sort-groups");
      if (
        !onsort ||
        isBin ||
        inRecycleBin ||
        !target.reorderContext ||
        !target.sourceRoot ||
        !target.reorderContext.sortAvailable.get(uuid)?.has(scope) ||
        !parent ||
        parent.disabled ||
        !parent.children?.some((item) => item.id === id && !item.disabled && !item.children?.length)
      )
        return;
      onsort(uuid, scope, target.sourceRoot);
      return;
    }
    // Only fixed export/search/previous-parent/reorder/sort scopes admit nested leaves.
    // Existing mutation/property actions must remain enabled top-level leaves.
    if (
      !displayedMenuItems.some((item) => item.id === id && !item.disabled && !item.children?.length)
    )
      return;
    if (id === "add-subgroup") onaddsubgroup(uuid);
    else if (id === "rename") renaming = true;
    else if (id === "duplicate") {
      if (
        !onduplicate ||
        isBin ||
        inRecycleBin ||
        !target.reorderContext ||
        !target.sourceRoot ||
        uuid === target.sourceRoot.uuid ||
        !target.reorderContext.duplicateEligible.has(uuid)
      )
        return;
      onduplicate(uuid);
    } else if (id === "change-icon") onchangeicon(uuid);
    else if (id === "autotype") onautotype?.(uuid);
    else if (id === "meta") onmeta?.(uuid);
    else if (id === "templates") ontemplates?.(uuid);
    else if (id === "delete") ondelete(uuid);
    else if (id === "delete-permanently") ondelete(uuid, true);
    else if (id === "restore") onrestore?.(uuid);
    else if (id === "empty-bin") onemptybin?.();
  }

  function commitRename(): void {
    // Escape removes the input before its ensuing blur is delivered. Only a
    // still-active edit may commit; cancellation and Enter must not commit twice.
    if (!renaming) return;
    const value = nameInput.trim();
    renaming = false;
    if (value && value !== group.name) onrename(group.uuid, value);
  }
</script>

<div
  class="group-node"
  class:selected={selected === group.uuid}
  class:tree-line={treeLines && depth > 0}
  style:padding-left={`calc(var(--group-indent, 14px) * ${depth})`}
  bind:this={nodeEl}
>
  {#if renaming}
    <div class="rename-row">
      <input
        class="rename-input"
        type="text"
        bind:value={nameInput}
        onkeydown={(e) => {
          if (e.key === "Enter") commitRename();
          if (e.key === "Escape") {
            e.preventDefault();
            renaming = false;
          }
        }}
        onblur={commitRename}
        bind:this={inputEl}
      />
      <button
        class="mini-btn"
        onmousedown={(e) => e.preventDefault()}
        onclick={() => (renaming = false)}
        aria-label={t(lang, "common.cancel")}
      >
        <AppIcon name="x" size={13} />
      </button>
    </div>
  {:else}
    <div class="group-row">
      <button
        class="group-select"
        class:no-icon={!showIcon}
        class:drop-target={dragActive}
        class:drop-inside={dragTarget?.uuid === group.uuid && dragTarget.placement === "inside"}
        class:drop-before={dragTarget?.uuid === group.uuid && dragTarget.placement === "before"}
        class:drop-after={dragTarget?.uuid === group.uuid && dragTarget.placement === "after"}
        draggable={!!groupDrag && !readOnly && !isBin && !inRecycleBin}
        ondragstart={(e) => groupDrag?.start(group.uuid, e)}
        ondragend={() => groupDrag?.end()}
        onclick={handleRowClick}
        onpointerdown={startGroupPress}
        onpointermove={(event) => groupPress.move({ x: event.clientX, y: event.clientY })}
        onpointerup={cancelGroupPress}
        onpointercancel={cancelGroupPress}
        onpointerleave={cancelGroupPress}
        onauxclick={handleMiddleClick}
        oncontextmenu={openMenu}
        onkeydown={openKeyboardMenu}
        title={group.name}
        ondragover={(e) => {
          const transfer = e.dataTransfer;
          if (transfer?.types.includes(GROUP_DRAG_MIME)) {
            groupDrag?.over(group.uuid, groupDropPlacement(e), e);
            return;
          }
          if (!isBin && transfer?.types.includes(DRAG_MIME)) {
            e.preventDefault();
            transfer.dropEffect = "move";
            dragActive = true;
          }
        }}
        ondragleave={(e) => {
          if ((e.currentTarget as HTMLElement).contains(e.relatedTarget as Node | null)) return;
          dragActive = false;
          groupDrag?.leave();
        }}
        ondrop={(e) => {
          dragActive = false;
          if (e.dataTransfer?.types.includes(GROUP_DRAG_MIME)) {
            groupDrag?.drop(group.uuid, groupDropPlacement(e), e);
            return;
          }
          if (isBin || !e.dataTransfer) return;
          e.preventDefault();
          const raw = e.dataTransfer.getData(DRAG_MIME);
          if (!raw) return;
          try {
            const uuids = JSON.parse(raw) as unknown;
            if (Array.isArray(uuids) && uuids.every((u) => typeof u === "string")) {
              ondropentry?.(group.uuid, uuids);
            }
          } catch {
            // Foreign drag payload: ignore instead of throwing inside the handler.
          }
        }}
      >
        {#if showChevron}
          {#if hasChildren}
            <span class="chevron" class:open={isExpanded} aria-hidden="true">
              <AppIcon name="chevron-right" size={13} />
            </span>
          {:else}
            <span class="leaf-dot" aria-hidden="true"></span>
          {/if}
        {/if}
        {#if showIcon}
          <span class="group-icon-img">
            <CustomIconPreview
              imageUrl={ownCustomIconUrl(customIcons, group.customIcon)}
              fallback={isBin ? "trash" : iconName}
              size={16}
              imageRadius={2}
            />
          </span>
        {/if}
        <span class="group-name">{group.name}</span>
        {#if count > 0}
          <span class="group-count">{count}</span>
        {/if}
      </button>
    </div>
  {/if}
</div>

{#if isExpanded}
  {#each orderedChildren(group) as child (child.uuid)}
    <GroupNode
      group={child}
      depth={depth + 1}
      {treeLines}
      {selected}
      {reveal}
      {expanded}
      {showIcon}
      {showChevron}
      {customIcons}
      {counts}
      inRecycleBin={isBin || inRecycleBin}
      {onselect}
      {ontoggle}
      {onaddsubgroup}
      {onrename}
      {onchangeicon}
      {onautotype}
      {onmeta}
      {reorderContext}
      {onreorder}
      {onpreviousparent}
      {onduplicate}
      {onsort}
      {expansionContext}
      {searchContext}
      {onsearch}
      {exportSourceRoot}
      {onexport}
      {onexpand}
      {templatesGroup}
      {ontemplates}
      {ondelete}
      {onrestore}
      {onemptybin}
      {ondropentry}
      {groupDrag}
      {dragTarget}
      {readOnly}
      {allowReadOnlyProperties}
    />
  {/each}
{/if}

{#if menu}
  <ContextMenu
    x={menu.x}
    y={menu.y}
    items={displayedMenuItems}
    onclose={closeMenu}
    onaction={handleMenuAction}
  />
{/if}

<style>
  .group-node {
    display: flex;
    flex-direction: column;
    margin-bottom: var(--group-gap, 0px);
  }

  .group-row {
    display: flex;
    align-items: center;
    gap: 0;
    min-width: 0;
    padding-right: 4px;
  }

  .chevron {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    width: 16px;
    height: 16px;
    margin-right: -4px;
    color: var(--text-faint);
    cursor: pointer;
    transition: transform 0.15s ease;
  }

  .group-select:hover .chevron,
  .group-select:focus-visible .chevron {
    color: var(--text-primary);
  }

  .chevron.open {
    transform: rotate(90deg);
  }

  /* Optional KeePass-style tree connectors; single existing border token. */
  .group-node.tree-line {
    box-shadow: inset 1px 0 0 var(--border-subtle);
  }

  .leaf-dot {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    width: 16px;
    height: 16px;
    margin-right: -4px;
  }

  .leaf-dot::before {
    content: "";
    width: 4px;
    height: 4px;
    border-radius: 999px;
    background: var(--text-faint);
  }

  .group-select {
    position: relative;
    display: flex;
    align-items: center;
    gap: 6px;
    flex: 1;
    min-width: 0;
    padding: var(--group-pad-y, 6px) 6px;
    border: 1px solid transparent;
    border-radius: var(--group-radius, var(--settings-control-radius, 6px));
    color: var(--text-secondary);
    background: transparent;
    font-size: var(--font-size-secondary, 11px);
    line-height: 1;
    text-align: left;
    cursor: pointer;
  }

  .group-node.selected .group-select {
    border-color: color-mix(in srgb, var(--selection-color) 40%, transparent);
    color: var(--text-primary);
    background: color-mix(in srgb, var(--selection-color) 15%, var(--hover-bg));
  }

  .group-select:hover {
    background: var(--hover-bg);
  }

  .group-select.drop-target,
  .group-select.drop-inside {
    border-color: color-mix(in srgb, var(--selection-color) 60%, transparent);
    background: color-mix(in srgb, var(--selection-color) 15%, var(--hover-bg));
  }

  .group-select.drop-before::before,
  .group-select.drop-after::after {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    height: 2px;
    background: var(--selection-color);
    pointer-events: none;
  }

  .group-select.drop-before::before {
    top: -1px;
  }
  .group-select.drop-after::after {
    bottom: -1px;
  }

  .group-select.no-icon {
    padding-left: 0;
  }

  .group-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .group-icon-img {
    width: 16px;
    height: 16px;
    display: block;
    border-radius: 2px;
    object-fit: contain;
  }

  .group-count {
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    font-variant-numeric: tabular-nums;
  }

  .rename-row {
    display: flex;
    align-items: center;
    gap: 4px;
    padding-right: 4px;
  }

  .rename-input {
    width: 100%;
    height: 26px;
    padding: 0 8px;
    border: 1px solid var(--selection-color);
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-primary);
    background: var(--input-bg);
    font-size: var(--font-size-secondary, 11px);
  }
</style>
