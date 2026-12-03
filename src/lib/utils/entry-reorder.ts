import type { EntryReorder, VaultGroup } from "$lib/types/vault";
import {
  buildEntryPreviousParentContext,
  type EntryPreviousParentContext,
} from "$lib/utils/entry-previous-parent";
import { buildGroupPreviousParentContext } from "$lib/utils/group-previous-parent";

export const ENTRY_REORDER_MOVEMENTS = ["top", "up", "down", "bottom"] as const;

export interface EntryReorderContext extends EntryPreviousParentContext {
  groups: ReadonlyMap<
    string,
    {
      parentUuid: string | null;
      childUuids: readonly string[];
      entryUuids: readonly string[];
      recycled: boolean;
    }
  >;
}

export interface EntryReorderPlan {
  parentUuid: string;
  selected: string[];
  before: readonly string[];
  order: string[];
  changed: number;
}

/** Capture identity/order/provenance only; entry field values are never read. */
export function buildEntryReorderContext(
  root: VaultGroup,
  membership: EntryPreviousParentContext | null = buildEntryPreviousParentContext(root),
): EntryReorderContext | null {
  if (!membership || membership.root !== root) return null;
  const tree = buildGroupPreviousParentContext(root);
  if (!tree || tree.groups.length !== membership.groupUuids.size) return null;
  const groups = new Map<
    string,
    {
      parentUuid: string | null;
      childUuids: string[];
      entryUuids: string[];
      recycled: boolean;
    }
  >();
  for (const group of tree.groups) {
    if (!membership.groupUuids.has(group.uuid)) return null;
    groups.set(group.uuid, {
      parentUuid: group.parentUuid ?? null,
      childUuids: group.children.map((child) => child.uuid),
      entryUuids: group.entries.map((entry) => entry.uuid),
      recycled: tree.recycleBinUuids.has(group.uuid),
    });
  }
  return { ...membership, groups };
}

export function resolveEntryReorderAction(id: string): EntryReorder | null {
  return ENTRY_REORDER_MOVEMENTS.find((movement) => id === `entry-reorder-${movement}`) ?? null;
}

/** Match KeePass's whole-selection boundary rules and stable source ordering. */
export function planEntriesReorder(
  root: VaultGroup,
  uuids: readonly string[],
  movement: EntryReorder,
  context: EntryReorderContext | null = buildEntryReorderContext(root),
): EntryReorderPlan | null {
  if (
    !context ||
    context.root !== root ||
    !ENTRY_REORDER_MOVEMENTS.includes(movement) ||
    !Array.isArray(uuids) ||
    !uuids.length ||
    uuids.length > 10_000
  )
    return null;
  const selected = new Set<string>();
  let parentUuid: string | null = null;
  for (const uuid of uuids) {
    if (typeof uuid !== "string") return null;
    const owner = context.entries.get(uuid)?.groupUuid;
    if (
      !owner ||
      context.groups.get(owner)?.recycled !== false ||
      (parentUuid !== null && parentUuid !== owner)
    )
      return null;
    parentUuid = owner;
    selected.add(uuid);
  }
  if (parentUuid === null) return null;
  const before = context.groups.get(parentUuid)!.entryUuids;
  const positions: number[] = [];
  const sourceSelection: string[] = [];
  before.forEach((uuid, position) => {
    if (selected.has(uuid)) {
      positions.push(position);
      sourceSelection.push(uuid);
    }
  });
  if (!positions.length || positions.length !== selected.size) return null;
  let order = [...before];
  if (movement === "up" && positions[0] > 0) {
    for (const position of positions) {
      [order[position], order[position - 1]] = [order[position - 1], order[position]];
    }
  } else if (movement === "down" && positions[positions.length - 1] + 1 < before.length) {
    for (let index = positions.length - 1; index >= 0; index -= 1) {
      const position = positions[index];
      [order[position], order[position + 1]] = [order[position + 1], order[position]];
    }
  } else if (movement === "top" || movement === "bottom") {
    const top = movement === "top";
    order = [
      ...before.filter((uuid) => selected.has(uuid) === top),
      ...before.filter((uuid) => selected.has(uuid) !== top),
    ];
  }
  return {
    parentUuid,
    selected: sourceSelection,
    before,
    order,
    changed: order.some((uuid, position) => uuid !== before[position]) ? selected.size : 0,
  };
}

export function availableEntryReorders(
  root: VaultGroup,
  uuids: readonly string[],
  context: EntryReorderContext | null = buildEntryReorderContext(root),
): ReadonlySet<EntryReorder> {
  return new Set(
    ENTRY_REORDER_MOVEMENTS.filter(
      (movement) => (planEntriesReorder(root, uuids, movement, context)?.changed ?? 0) > 0,
    ),
  );
}
