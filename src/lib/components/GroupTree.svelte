<script lang="ts">
  import type { GroupReorder, GroupSort, VaultGroup } from "$lib/types/vault";
  import { onDestroy, untrack } from "svelte";
  import { get } from "svelte/store";
  import {
    buildEntryCounts,
    buildVaultTreeIndex,
    findBinGroup,
    orderedChildren,
    totalExcludingBin,
  } from "$lib/utils/tree";
  import { appSettings, isMobile, isTauriRuntime } from "$lib/services/settings";
  import { t } from "$lib/i18n";
  import AppIcon from "$lib/components/AppIcon.svelte";
  import GroupNode from "$lib/components/GroupNode.svelte";
  import ContextMenu, { type ContextMenuItem } from "$lib/components/ContextMenu.svelte";
  import { keepassGroupIconName } from "$lib/utils/keepass-icons";
  import { createLongPressTracker } from "$lib/utils/long-press";
  import {
    buildGroupReorderContext,
    GROUP_SORT_ACTIONS,
    resolveGroupSortAction,
    type GroupReorderContext,
  } from "$lib/utils/group-reorder";
  import {
    GROUP_EXPANSION_ACTIONS,
    buildGroupExpansionContext,
    planGroupExpansion,
    resolveGroupExpansionAction,
    type GroupExpansionCommit,
    type GroupExpansionContext,
  } from "$lib/utils/group-expansion";
  import {
    buildGroupSearchContext,
    resolveGroupSearchAction,
    type GroupSearchContext,
  } from "$lib/utils/group-search-menu";
  import {
    activeContextMenu,
    closeContextMenu,
    openContextMenu,
  } from "$lib/stores/activeContextMenu.svelte";
  import { createGroupDrag, type GroupMove, type GroupPlacement } from "$lib/utils/group-drag";

  interface Props {
    root: VaultGroup;
    sessionId?: string | null;
    readOnly?: boolean;
    allowReadOnlyProperties?: boolean;
    ondropgroup?: (move: GroupMove) => void;
    selected: string | null;
    /** When set, reveal (expand ancestors + scroll into view) this group. */
    reveal?: string | null;
    showIcon?: boolean;
    showChevron?: boolean;
    /** Draw subtle connector lines for nested groups. */
    treeLines?: boolean;
    /** Database custom icons (favicon `data:` URLs) keyed by icon UUID. */
    customIcons?: Record<string, string>;
    onselect: (uuid: string | null) => void;
    onaddsubgroup: (parentUuid: string | null) => void;
    /** Select and reveal the group holding the selected entry (Ctrl+G). */
    onlocate?: () => void;
    onrename: (uuid: string, name: string) => void;
    onchangeicon: (uuid: string) => void;
    onautotype?: (uuid: string) => void;
    onmeta?: (uuid: string) => void;
    onreorder?: (uuid: string, movement: GroupReorder, sourceRoot: VaultGroup) => void;
    onpreviousparent?: (uuid: string, sourceRoot: VaultGroup) => void;
    onduplicate?: (uuid: string) => void;
    onsort?: (uuid: string, scope: GroupSort, sourceRoot: VaultGroup) => void;
    onsearch?: (uuid: string, id: string, context: GroupSearchContext) => void;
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
    /** Persist a group's expand state (calls `set_group_expanded`). */
    ontoggle?: (uuid: string, expanded: boolean) => void;
    /** Persist a bulk expand/collapse in one `set_groups_expanded` call. */
    onsetexpanded: (uuids: string[], expanded: boolean) => void;
    /** Close affordance for the mobile drawer; hidden on desktop. */
    onclose?: () => void;
  }

  let {
    root,
    sessionId = null,
    readOnly = false,
    allowReadOnlyProperties = false,
    ondropgroup,
    selected,
    reveal = null,
    showIcon = true,
    showChevron = true,
    treeLines = false,
    customIcons = {},
    onselect,
    onaddsubgroup,
    onlocate,
    onrename,
    onchangeicon,
    onautotype,
    onmeta,
    onreorder,
    onpreviousparent,
    onduplicate,
    onsort,
    onsearch,
    onexport,
    onexpand,
    templatesGroup = null,
    ontemplates,
    ondelete,
    onrestore,
    onemptybin,
    ondropentry,
    ontoggle,
    onsetexpanded,
    onclose,
  }: Props = $props();

  function collectExpanded(group: VaultGroup, into: Set<string>): void {
    if (group.isExpanded) into.add(group.uuid);
    for (const child of group.children) collectExpanded(child, into);
  }

  const initialRoot = (() => root)();
  // Restore the groups the user had open last session from the persisted
  // `Group.is_expanded` flag; the root itself is never rendered but is kept
  // so a fresh database still has a stable anchor.
  const initialExpanded = (() => {
    const set = new Set<string>();
    collectExpanded(initialRoot, set);
    set.add(initialRoot.uuid);
    return set;
  })();

  let expanded = $state<Set<string>>(initialExpanded);
  let subtreeExpansionRequest = 0;
  let disposed = false;
  let dragTarget = $state<{ uuid: string; placement: GroupPlacement } | null>(null);
  const groupDrag = createGroupDrag({
    root: () => root,
    sessionId: () => sessionId,
    readOnly: () => readOnly || !ondropgroup,
    target: (value) => {
      dragTarget = value;
    },
    move: (move) => ondropgroup?.(move),
  });

  let s = $state($appSettings);
  let searchProfiles = $state.raw(get(appSettings).general.savedSearches);
  $effect(() => {
    const unsubscribe = appSettings.subscribe((value) => {
      s = value;
      searchProfiles = value.general.savedSearches;
    });
    return unsubscribe;
  });

  const lang = $derived(s.general.language);
  const reorderContext = $derived(buildGroupReorderContext(root));
  const expansionContext = $derived(buildGroupExpansionContext(root));
  const searchContext = $derived(
    buildGroupSearchContext(root, searchProfiles, lang, isTauriRuntime()),
  );

  const componentId = $props.id();
  const rootMenuOwner = `group-root-${componentId}`;
  const rootPress = createLongPressTracker();
  let rootPressSource = $state.raw<{
    root: VaultGroup;
    sessionId: string | null;
    readOnly: boolean;
    reorderContext: GroupReorderContext;
    expansionContext: GroupExpansionContext | null;
    expansionSourceRoot: VaultGroup | null;
    searchContext: GroupSearchContext;
    searchSourceRoot: VaultGroup;
    exportSourceRoot: VaultGroup;
    activeOwner: string | null;
  } | null>(null);
  let rootMenu = $state.raw<{
    x: number;
    y: number;
    root: VaultGroup;
    sessionId: string | null;
    readOnly: boolean;
    reorderContext: GroupReorderContext;
    expansionContext: GroupExpansionContext | null;
    expansionSourceRoot: VaultGroup | null;
    searchContext: GroupSearchContext;
    searchSourceRoot: VaultGroup;
    exportSourceRoot: VaultGroup;
  } | null>(null);
  const canExpandRootSubtree = $derived.by(() => {
    const range = expansionContext?.ranges.get(root.uuid);
    return !!range && range[1] - range[0] > 1 && expansionContext?.groups[range[0]] === root;
  });
  const rootExpansionMenuItems: ContextMenuItem[] = $derived(
    GROUP_EXPANSION_ACTIONS.map((action) => ({
      id: `${action.id}-recursive`,
      label: t(lang, action.label),
      icon: action.icon,
      disabled: !onexpand || !canExpandRootSubtree,
    })),
  );
  const rootSortMenuItems: ContextMenuItem[] = $derived(
    GROUP_SORT_ACTIONS.map((action) => ({
      id: `sort-${action.id}`,
      label: t(lang, action.label),
      icon: action.icon,
      disabled: readOnly || !onsort || !reorderContext.sortAvailable.get(root.uuid)?.has(action.id),
    })),
  );
  const rootSearchMenuItems: ContextMenuItem[] = $derived.by(() => {
    const profiles = searchContext.profiles.map<ContextMenuItem>((profile) => {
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
  const rootExportMenuItems: ContextMenuItem[] = $derived.by(() => {
    if (!isTauriRuntime() || isMobile()) return [];
    const disabled = !onexport;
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
  const rootMenuItems: ContextMenuItem[] = $derived.by(() => {
    const items: ContextMenuItem[] = [
      {
        id: "change-icon",
        label: t(lang, "groupnode.changeIcon"),
        icon: "palette",
        disabled: readOnly,
      },
    ];
    if (onmeta)
      items.push({
        id: "meta",
        label: t(lang, "groupmeta.title"),
        icon: "sliders",
        disabled: readOnly && !allowReadOnlyProperties,
      });
    if (onautotype)
      items.push({
        id: "autotype",
        label: t(lang, "groupautotype.title"),
        icon: "keyboard",
        disabled: readOnly && !allowReadOnlyProperties,
      });
    if (onsort)
      items.push({
        id: "sort-groups",
        label: t(lang, "groupnode.sortGroups"),
        icon: "chevrons-down",
        children: rootSortMenuItems,
        disabled: !rootSortMenuItems.some((item) => !item.disabled),
      });
    if (onexpand) items.push(...rootExpansionMenuItems);
    items.push(...rootSearchMenuItems);
    items.push(...rootExportMenuItems);
    return items;
  });
  const canOpenRootMenu = $derived(rootMenuItems.some((item) => !item.disabled));

  function canOpenRootSearch(id: string): boolean {
    if (!onsearch) return false;
    const action = resolveGroupSearchAction(searchContext, id);
    if (!action) return false;
    if (!action.profile)
      return (
        id === "find-in-group" &&
        rootMenuItems.some((item) => item.id === id && !item.disabled && !item.children?.length)
      );
    const parent = rootMenuItems.find((item) => item.id === "search-profiles");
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

  function canOpenRootExport(id: string): boolean {
    if (
      (id !== "export-xml" && id !== "export-kdbx") ||
      !onexport ||
      !isTauriRuntime() ||
      isMobile()
    )
      return false;
    const parent = rootMenuItems.find((item) => item.id === "export");
    return (
      !!parent &&
      !parent.disabled &&
      !!parent.children?.some((item) => item.id === id && !item.disabled && !item.children?.length)
    );
  }

  function closeRootMenu(): void {
    rootMenu = null;
    closeContextMenu(rootMenuOwner);
  }

  function openRootMenu(x: number, y: number): void {
    if (!canOpenRootMenu) return;
    onselect(null);
    rootMenu = {
      x,
      y,
      root,
      sessionId,
      readOnly,
      reorderContext,
      expansionContext,
      expansionSourceRoot: expansionContext?.root ?? null,
      searchContext,
      searchSourceRoot: searchContext.root,
      exportSourceRoot: root,
    };
    openContextMenu(rootMenuOwner);
  }

  function startRootPress(event: PointerEvent): void {
    if (event.button !== 0 || !event.isPrimary || !canOpenRootMenu) return;
    const source = {
      root,
      sessionId,
      readOnly,
      reorderContext,
      expansionContext,
      expansionSourceRoot: expansionContext?.root ?? null,
      searchContext,
      searchSourceRoot: searchContext.root,
      exportSourceRoot: root,
      activeOwner: $activeContextMenu,
    };
    const row = event.currentTarget as HTMLElement;
    rootPressSource = source;
    rootPress.start(event.pointerType, { x: event.clientX, y: event.clientY }, (point) => {
      if (
        rootPressSource !== source ||
        source.root !== root ||
        source.sessionId !== sessionId ||
        source.activeOwner !== $activeContextMenu ||
        source.readOnly !== readOnly ||
        source.reorderContext !== reorderContext ||
        source.expansionContext !== expansionContext ||
        source.expansionSourceRoot !== (expansionContext?.root ?? null) ||
        source.searchContext !== searchContext ||
        source.searchSourceRoot !== searchContext.root ||
        source.exportSourceRoot !== root ||
        !canOpenRootMenu ||
        !row.isConnected
      )
        return;
      openRootMenu(point.x, point.y);
    });
  }

  function cancelRootPress(): void {
    rootPress.cancel();
    rootPressSource = null;
  }

  $effect(() => {
    if (
      rootPressSource &&
      (rootPressSource.readOnly !== readOnly ||
        !canOpenRootMenu ||
        rootPressSource.root !== root ||
        rootPressSource.reorderContext !== reorderContext ||
        rootPressSource.expansionContext !== expansionContext ||
        rootPressSource.expansionSourceRoot !== (expansionContext?.root ?? null) ||
        rootPressSource.searchContext !== searchContext ||
        rootPressSource.searchSourceRoot !== searchContext.root ||
        rootPressSource.exportSourceRoot !== root ||
        rootPressSource.sessionId !== sessionId ||
        rootPressSource.activeOwner !== $activeContextMenu)
    )
      cancelRootPress();
  });

  function rootMenuAction(id: string): void {
    const target = rootMenu;
    const ownsMenu = $activeContextMenu === rootMenuOwner;
    closeRootMenu();
    if (
      !target ||
      !ownsMenu ||
      target.readOnly !== readOnly ||
      target.reorderContext !== reorderContext ||
      target.expansionContext !== expansionContext ||
      target.expansionSourceRoot !== (expansionContext?.root ?? null) ||
      target.searchContext !== searchContext ||
      target.searchSourceRoot !== searchContext.root ||
      target.exportSourceRoot !== root ||
      target.root !== root ||
      target.sessionId !== sessionId
    )
      return;
    if (id === "export-xml" || id === "export-kdbx") {
      if (!onexport || !canOpenRootExport(id)) return;
      onexport(target.root.uuid, id === "export-xml" ? "xml" : "kdbx", target.exportSourceRoot);
      return;
    }
    if (resolveGroupSearchAction(target.searchContext, id)) {
      if (!onsearch || target.searchSourceRoot !== target.root || !canOpenRootSearch(id)) return;
      onsearch(target.root.uuid, id, target.searchContext);
      return;
    }
    const expand = resolveGroupExpansionAction(id);
    if (expand !== null) {
      if (
        !onexpand ||
        !canExpandRootSubtree ||
        !target.expansionContext ||
        !target.expansionSourceRoot ||
        !rootMenuItems.some((item) => item.id === id && !item.disabled && !item.children?.length)
      )
        return;
      void applySubtreeExpansion(target.root.uuid, expand, target.expansionSourceRoot);
      return;
    }
    const scope = resolveGroupSortAction(id);
    if (scope) {
      const parent = rootMenuItems.find((item) => item.id === "sort-groups");
      if (
        !onsort ||
        readOnly ||
        target.root.isRecycleBin ||
        target.reorderContext.root !== target.root ||
        !target.reorderContext.sortAvailable.get(target.root.uuid)?.has(scope) ||
        !parent ||
        parent.disabled ||
        !parent.children?.some((item) => item.id === id && !item.disabled && !item.children?.length)
      )
        return;
      onsort(target.root.uuid, scope, target.root);
      return;
    }
    // Root properties remain enabled top-level leaves, never arbitrary descendants.
    if (!rootMenuItems.some((item) => item.id === id && !item.disabled && !item.children?.length))
      return;
    if (id === "change-icon") onchangeicon(target.root.uuid);
    else if (id === "meta") onmeta?.(target.root.uuid);
    else if (id === "autotype") onautotype?.(target.root.uuid);
  }

  $effect(() => {
    if (
      rootMenu &&
      (rootMenu.readOnly !== readOnly ||
        !canOpenRootMenu ||
        rootMenu.root !== root ||
        rootMenu.reorderContext !== reorderContext ||
        rootMenu.expansionContext !== expansionContext ||
        rootMenu.expansionSourceRoot !== (expansionContext?.root ?? null) ||
        rootMenu.searchContext !== searchContext ||
        rootMenu.searchSourceRoot !== searchContext.root ||
        rootMenu.exportSourceRoot !== root ||
        rootMenu.sessionId !== sessionId ||
        $activeContextMenu !== rootMenuOwner)
    )
      closeRootMenu();
  });

  onDestroy(() => {
    disposed = true;
    subtreeExpansionRequest += 1;
    cancelRootPress();
    closeContextMenu(rootMenuOwner);
  });

  async function applySubtreeExpansion(
    uuid: string,
    expand: boolean,
    sourceRoot: VaultGroup,
  ): Promise<GroupExpansionCommit | null> {
    if (
      disposed ||
      !onexpand ||
      sourceRoot !== root ||
      !planGroupExpansion(sourceRoot, uuid, expansionContext)
    )
      return null;
    const capturedRoot = root;
    const capturedSession = sessionId;
    const capturedExpanded = expanded;
    const request = ++subtreeExpansionRequest;
    let result: GroupExpansionCommit | null;
    try {
      result = await onexpand(uuid, expand, capturedRoot);
    } catch {
      return null;
    }
    // The page returns its newly published proxy root after tick. A later local
    // toggle/reveal/toolbar replacement owns the Set and must not be overwritten.
    if (
      !result ||
      disposed ||
      request !== subtreeExpansionRequest ||
      sessionId !== capturedSession ||
      expanded !== capturedExpanded ||
      result.root !== root
    )
      return null;
    const next = new Set(expanded);
    for (const id of result.uuids) {
      if (expand) next.add(id);
      else next.delete(id);
    }
    next.add(root.uuid);
    expanded = next;
    return result;
  }

  // Collapsed groups already exist too; only genuinely new UUIDs auto-expand.
  let knownUuids = new Set(buildVaultTreeIndex(initialRoot).groupByUuid.keys());

  function toggleGroup(uuid: string): void {
    const next = new Set(expanded);
    const nowExpanded = !next.has(uuid);
    if (nowExpanded) next.add(uuid);
    else next.delete(uuid);
    expanded = next;
    ontoggle?.(uuid, nowExpanded);
  }

  /** One depth-first walk per `root`, supplying the full uuid set and the
   *  child→parent map that the new-group diff, the reveal effect, and
   *  `allExpanded` share. Recomputing any of them by re-walking the tree on
   *  every snapshot is the O(N)/O(N²) churn this memoization removes. */
  const treeWalk = $derived.by(() => {
    const uuids = new Set<string>();
    const parentByGroupUuid = new Map<string, string>();
    const visit = (group: VaultGroup, parentUuid: string | null) => {
      uuids.add(group.uuid);
      if (parentUuid) parentByGroupUuid.set(group.uuid, parentUuid);
      for (const child of group.children) visit(child, group.uuid);
    };
    visit(root, null);
    return { uuids, parentByGroupUuid };
  });

  $effect(() => {
    const { uuids, parentByGroupUuid } = treeWalk;
    untrack(() => {
      // A brand-new database (no overlapping uuids) also starts collapsed.
      let overlaps = false;
      for (const uuid of uuids) {
        if (knownUuids.has(uuid)) {
          overlaps = true;
          break;
        }
      }
      if (uuids.size > 0 && !overlaps) {
        expanded = new Set([root.uuid]);
        return;
      }
      let next: Set<string> | null = null;
      for (const uuid of uuids) {
        if (!knownUuids.has(uuid)) {
          next ??= new Set(expanded);
          next.add(uuid);
          const parent = parentByGroupUuid.get(uuid);
          if (parent) next.add(parent);
        }
      }
      if (next) expanded = next;
    });
    knownUuids = uuids;
  });

  /** Subtree entry counts per group, computed once per `root` change (a
   *  bottom-up walk) instead of re-walking the tree for every rendered node. */
  const counts = $derived(buildEntryCounts(root));
  const total = $derived.by(() => {
    const bin = findBinGroup(root);
    return totalExcludingBin(counts, root.uuid, bin?.uuid ?? null);
  });

  /** Ancestor chain (excluding the target itself, root-adjacent last) of a uuid. */
  function ancestorsOf(uuid: string): string[] {
    const chain: string[] = [];
    let cursor = treeWalk.parentByGroupUuid.get(uuid);
    while (cursor) {
      chain.push(cursor);
      cursor = treeWalk.parentByGroupUuid.get(cursor);
    }
    return chain;
  }

  /** Reveal the requested group by expanding every ancestor so its row is
   *  rendered, then let the matched `GroupNode` scroll itself into view.
   *  `expanded` is read via `untrack` so writing it does not self-trigger. */
  $effect(() => {
    const target = reveal;
    if (!target) return;
    untrack(() => {
      const next = new Set(expanded);
      for (const anc of ancestorsOf(target)) next.add(anc);
      expanded = next;
    });
  });

  /** Expand every group (keep the root itself; it is not rendered). */
  function expandAll(): void {
    const next = new Set(treeWalk.uuids);
    expanded = next;
    const uuids = [...next].filter((uuid) => uuid !== root.uuid);
    if (uuids.length > 0) onsetexpanded(uuids, true);
  }

  /** Collapse every group (keep only the root). */
  function collapseAll(): void {
    expanded = new Set([root.uuid]);
    const uuids = [...treeWalk.uuids].filter((uuid) => uuid !== root.uuid);
    if (uuids.length > 0) onsetexpanded(uuids, false);
  }

  /** Every renderable group (the root itself is never shown) is expanded. */
  const allExpanded = $derived.by(() => {
    if (treeWalk.uuids.size <= 1) return false;
    for (const uuid of treeWalk.uuids) {
      if (uuid !== root.uuid && !expanded.has(uuid)) return false;
    }
    return true;
  });

  /** Single expand/collapse-all toggle: collapse when everything is open. */
  function toggleExpandAll(): void {
    if (allExpanded) collapseAll();
    else expandAll();
  }
</script>

<div class="group-tree" class:tree-lines={treeLines}>
  <div class="tree-head">
    <span class="tree-label">{t(lang, "toolbar.groups")}</span>
    <div class="tree-tools">
      {#if onclose}
        <button
          class="tool-btn drawer-close"
          title={t(lang, "group.closePanel")}
          aria-label={t(lang, "group.closePanel")}
          onclick={onclose}
        >
          <AppIcon name="x" size={13} />
        </button>
      {/if}
      {#if onlocate}
        <button
          class="tool-btn"
          title={t(lang, "shortcuts.locate-in-tree.label")}
          aria-label={t(lang, "shortcuts.locate-in-tree.label")}
          onclick={onlocate}
        >
          <AppIcon name="locate" size={13} />
        </button>
      {/if}
      <button
        class="tool-btn"
        title={t(lang, "menu.newGroup")}
        aria-label={t(lang, "group.newUnder")}
        onclick={() => onaddsubgroup(selected)}
      >
        <AppIcon name="folder-plus" size={13} />
      </button>
      <button
        class="tool-btn"
        title={allExpanded ? t(lang, "group.collapseAll") : t(lang, "group.expandAll")}
        aria-label={allExpanded ? t(lang, "group.collapseAll") : t(lang, "group.expandAll")}
        onclick={toggleExpandAll}
      >
        <AppIcon name={allExpanded ? "chevrons-right" : "chevrons-down"} size={13} />
      </button>
    </div>
  </div>

  <div class="tree-list">
    <button
      class="all-row"
      class:selected={selected === null}
      class:drop-target={dragTarget?.uuid === root.uuid}
      onclick={(event) => {
        if (rootPress.consumeSuppressedClick()) {
          event.preventDefault();
          event.stopPropagation();
          return;
        }
        onselect(null);
      }}
      onpointerdown={startRootPress}
      onpointermove={(event) => rootPress.move({ x: event.clientX, y: event.clientY })}
      onpointerup={cancelRootPress}
      onpointercancel={cancelRootPress}
      onpointerleave={cancelRootPress}
      aria-haspopup={canOpenRootMenu ? "menu" : undefined}
      aria-expanded={rootMenu !== null}
      oncontextmenu={(event) => {
        event.preventDefault();
        cancelRootPress();
        const rect = event.currentTarget.getBoundingClientRect();
        openRootMenu(
          event.clientX || event.clientY ? event.clientX : (rootMenu?.x ?? rect.left),
          event.clientX || event.clientY ? event.clientY : (rootMenu?.y ?? rect.bottom),
        );
      }}
      onkeydown={(event) => {
        if (event.key !== "ContextMenu" && !(event.shiftKey && event.key === "F10")) return;
        event.preventDefault();
        const rect = event.currentTarget.getBoundingClientRect();
        openRootMenu(rect.left, rect.bottom);
      }}
      ondragover={(e) => groupDrag.over(root.uuid, "inside", e)}
      ondragleave={() => {
        dragTarget = null;
      }}
      ondrop={(e) => groupDrag.drop(root.uuid, "inside", e)}
    >
      {#if root.customIcon && customIcons[root.customIcon]}
        <img src={customIcons[root.customIcon]} alt="" width="13" height="13" draggable="false" />
      {:else}
        <AppIcon
          name={root.icon !== undefined || root.customIcon
            ? keepassGroupIconName(root.icon)
            : "grid"}
          size={13}
        />
      {/if}
      <span class="all-name">{t(lang, "group.allEntries")}</span>
      <span class="all-count">{total}</span>
    </button>
    {#each orderedChildren(root) as child (child.uuid)}
      <GroupNode
        group={child}
        depth={0}
        {selected}
        {reveal}
        {expanded}
        {showIcon}
        {showChevron}
        {treeLines}
        {customIcons}
        {counts}
        {groupDrag}
        {dragTarget}
        {readOnly}
        {allowReadOnlyProperties}
        onselect={(uuid: string) => onselect(uuid)}
        ontoggle={toggleGroup}
        onaddsubgroup={(parentUuid: string) => onaddsubgroup(parentUuid)}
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
        exportSourceRoot={root}
        {onexport}
        onexpand={onexpand ? applySubtreeExpansion : undefined}
        {templatesGroup}
        {ontemplates}
        {ondelete}
        {onrestore}
        {onemptybin}
        {ondropentry}
      />
    {/each}
  </div>
</div>

{#if rootMenu}
  <ContextMenu
    x={rootMenu.x}
    y={rootMenu.y}
    items={rootMenuItems}
    onclose={closeRootMenu}
    onaction={rootMenuAction}
  />
{/if}

<style>
  .group-tree {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
  }

  .tree-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px 6px;
  }

  .tree-label {
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    letter-spacing: 0.08em;
    text-transform: uppercase;
  }

  .tree-tools {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .tool-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 20px;
    height: 20px;
    padding: 0;
    border: none;
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-faint);
    background: transparent;
    cursor: pointer;
  }

  .tool-btn:hover {
    color: var(--text-primary);
    background: var(--hover-bg);
  }

  /* Drawer close affordance exists only in the mobile overlay. */
  .drawer-close {
    display: none;
  }

  @media (max-width: 720px) {
    .drawer-close {
      display: inline-flex;
    }
  }

  .tree-list {
    flex: 1;
    min-height: 0;
    overflow: auto;
    padding: 0 4px 12px;
    scrollbar-width: thin;
    scrollbar-color: var(--scrollbar-color) transparent;
  }

  .all-row {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    height: 28px;
    padding: 0 10px;
    margin-bottom: 4px;
    border: 1px solid transparent;
    border-radius: var(--settings-control-radius, 6px);
    color: var(--text-secondary);
    background: transparent;
    font-size: var(--font-size-secondary, 11px);
    text-align: left;
    cursor: pointer;
  }

  .all-row:hover {
    background: var(--hover-bg);
  }

  .all-row.selected,
  .all-row.drop-target {
    border-color: color-mix(in srgb, var(--selection-color) 40%, transparent);
    color: var(--text-primary);
    background: color-mix(in srgb, var(--selection-color) 15%, var(--hover-bg));
  }

  .all-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .all-count {
    color: var(--text-faint);
    font-size: var(--font-size-tiny, 10px);
    font-variant-numeric: tabular-nums;
  }
</style>
