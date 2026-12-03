import type { GroupReorder, VaultGroup } from "$lib/types/vault";
import { buildVaultTreeIndex } from "$lib/utils/tree";
import { validateGroupMove, type GroupMove } from "$lib/utils/group-drag";

export const GROUP_REORDER_ACTIONS = [
  { id: "top", label: "groupnode.moveTop", icon: "upload" },
  { id: "up", label: "groupnode.moveUp", icon: "upload" },
  { id: "down", label: "groupnode.moveDown", icon: "download" },
  { id: "bottom", label: "groupnode.moveBottom", icon: "download" },
] as const;

export interface GroupReorderContext {
  root: VaultGroup;
  available: ReadonlyMap<string, ReadonlySet<GroupReorder>>;
}

/** Build once per root snapshot, rather than walking the full tree per row. */
export function buildGroupReorderContext(root: VaultGroup): GroupReorderContext {
  const index = buildVaultTreeIndex(root);
  const available = new Map<string, ReadonlySet<GroupReorder>>();
  for (const parent of index.groups) {
    if (index.recycleBinUuids.has(parent.uuid)) continue;
    const siblings = parent.children.filter((child) => !index.recycleBinUuids.has(child.uuid));
    for (let position = 0; position < siblings.length; position += 1) {
      const child = siblings[position];
      if (child.parentUuid !== parent.uuid) continue;
      const actions = new Set<GroupReorder>();
      if (position > 0) { actions.add("top"); actions.add("up"); }
      if (position + 1 < siblings.length) { actions.add("down"); actions.add("bottom"); }
      available.set(child.uuid, actions);
    }
  }
  return { root, available };
}

export function resolveGroupReorderAction(id: string): GroupReorder | null {
  return GROUP_REORDER_ACTIONS.find((action) => `reorder-${action.id}` === id)?.id ?? null;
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
  if (!source || source === root || !parent || index.recycleBinUuids.has(uuid)
    || index.recycleBinUuids.has(parent.uuid)) return null;
  const siblings = parent.children.filter((child) => !index.recycleBinUuids.has(child.uuid));
  const position = siblings.findIndex((child) => child === source);
  if (position < 0) return null;
  const destination = movement === "top" ? 0 : movement === "up" ? Math.max(0, position - 1)
    : movement === "down" ? Math.min(siblings.length - 1, position + 1) : siblings.length - 1;
  if (destination === position) return null;
  const remaining = siblings.filter((child) => child !== source);
  const move = { uuid, parentUuid: parent.uuid, beforeUuid: remaining[destination]?.uuid ?? null };
  return validateGroupMove(root, move) ? move : null;
}
