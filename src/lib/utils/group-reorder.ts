import type { GroupReorder, GroupSort, VaultGroup } from "$lib/types/vault";
import { buildVaultTreeIndex } from "$lib/utils/tree";
import { buildGroupPreviousParentContext } from "$lib/utils/group-previous-parent";
import { validateGroupMove, type GroupMove } from "$lib/utils/group-drag";

export const GROUP_REORDER_ACTIONS = [
  { id: "top", label: "groupnode.moveTop", icon: "upload" },
  { id: "up", label: "groupnode.moveUp", icon: "upload" },
  { id: "down", label: "groupnode.moveDown", icon: "download" },
  { id: "bottom", label: "groupnode.moveBottom", icon: "download" },
] as const;

export const GROUP_SORT_ACTIONS = [
  { id: "children", label: "groupnode.sortChildren", icon: "chevrons-down" },
  { id: "recursive", label: "groupnode.sortRecursive", icon: "chevrons-down" },
] as const;

export interface GroupReorderContext {
  root: VaultGroup;
  available: ReadonlyMap<string, ReadonlySet<GroupReorder>>;
  duplicateEligible: ReadonlySet<string>;
  sortAvailable: ReadonlyMap<string, ReadonlySet<GroupSort>>;
  previousParents: ReadonlyMap<string, string>;
}

/** Build once per root snapshot, rather than walking the full tree per row. */
export function buildGroupReorderContext(root: VaultGroup): GroupReorderContext {
  const index = buildGroupPreviousParentContext(root);
  const available = new Map<string, ReadonlySet<GroupReorder>>();
  const duplicateEligible = new Set<string>();
  const containsBin = new Set<string>();
  const sortAvailable = new Map<string, ReadonlySet<GroupSort>>();
  const previousParents = index?.available ?? new Map<string, string>();
  if (!index) return { root, available, duplicateEligible, sortAvailable, previousParents };
  // Reverse preorder aggregates bin ancestry in one pass, without rescanning
  // every subtree for each row. A malformed parent fails closed for that row.
  for (let position = index.groups.length - 1; position >= 0; position -= 1) {
    const group = index.groups[position];
    if (
      index.recycleBinUuids.has(group.uuid) ||
      group.children.some((child) => containsBin.has(child.uuid))
    )
      containsBin.add(group.uuid);
    if (!index.recycleBinUuids.has(group.uuid)) {
      const children = group.children.filter((child) => !index.recycleBinUuids.has(child.uuid));
      const actions = new Set<GroupSort>();
      if (children.length >= 2) actions.add("children");
      if (
        actions.has("children") ||
        children.some((child) => sortAvailable.get(child.uuid)?.has("recursive"))
      )
        actions.add("recursive");
      sortAvailable.set(group.uuid, actions);
    }
  }
  for (const parent of index.groups) {
    if (index.recycleBinUuids.has(parent.uuid)) continue;
    const siblings = parent.children.filter((child) => !index.recycleBinUuids.has(child.uuid));
    for (let position = 0; position < siblings.length; position += 1) {
      const child = siblings[position];
      if (child.parentUuid !== parent.uuid) continue;
      if (!containsBin.has(child.uuid)) duplicateEligible.add(child.uuid);
      const actions = new Set<GroupReorder>();
      if (position > 0) {
        actions.add("top");
        actions.add("up");
      }
      if (position + 1 < siblings.length) {
        actions.add("down");
        actions.add("bottom");
      }
      available.set(child.uuid, actions);
    }
  }
  return { root, available, duplicateEligible, sortAvailable, previousParents };
}

export function resolveGroupReorderAction(id: string): GroupReorder | null {
  return GROUP_REORDER_ACTIONS.find((action) => `reorder-${action.id}` === id)?.id ?? null;
}

export function resolveGroupSortAction(id: string): GroupSort | null {
  return GROUP_SORT_ACTIONS.find((action) => `sort-${action.id}` === id)?.id ?? null;
}

/** Match the native sibling policy; boundary actions are harmless no-ops. */
export function planGroupReorder(
  root: VaultGroup,
  uuid: string,
  movement: GroupReorder,
): GroupMove | null {
  if (!GROUP_REORDER_ACTIONS.some((action) => action.id === movement)) return null;
  const index = buildVaultTreeIndex(root);
  const source = index.groupByUuid.get(uuid);
  const parent = source?.parentUuid ? index.groupByUuid.get(source.parentUuid) : null;
  if (
    !source ||
    source === root ||
    !parent ||
    index.recycleBinUuids.has(uuid) ||
    index.recycleBinUuids.has(parent.uuid)
  )
    return null;
  const siblings = parent.children.filter((child) => !index.recycleBinUuids.has(child.uuid));
  const position = siblings.findIndex((child) => child === source);
  if (position < 0) return null;
  const destination =
    movement === "top"
      ? 0
      : movement === "up"
        ? Math.max(0, position - 1)
        : movement === "down"
          ? Math.min(siblings.length - 1, position + 1)
          : siblings.length - 1;
  if (destination === position) return null;
  const remaining = siblings.filter((child) => child !== source);
  const move = { uuid, parentUuid: parent.uuid, beforeUuid: remaining[destination]?.uuid ?? null };
  return validateGroupMove(root, move) ? move : null;
}
