import type { VaultGroup } from "$lib/types/vault";
import type { GroupMove } from "$lib/utils/group-drag";
import { buildGroupExpansionContext, type GroupExpansionContext } from "$lib/utils/group-expansion";

export interface GroupPreviousParentContext extends GroupExpansionContext {
  recycleBinUuids: ReadonlySet<string>;
  available: ReadonlyMap<string, string>;
}

/** One bounded metadata walk; descendant rejection uses contiguous preorder ranges. */
export function buildGroupPreviousParentContext(
  root: VaultGroup,
): GroupPreviousParentContext | null {
  const tree = buildGroupExpansionContext(root);
  if (!tree) return null;
  const recycleBinUuids = new Set<string>();
  const available = new Map<string, string>();
  for (const group of tree.groups) {
    if (group.isRecycleBin || (group.parentUuid && recycleBinUuids.has(group.parentUuid)))
      recycleBinUuids.add(group.uuid);
  }
  for (const group of tree.groups) {
    const previous = group.previousParentUuid;
    if (
      group === root ||
      !group.parentUuid ||
      typeof previous !== "string" ||
      !previous ||
      previous.length > 36 ||
      previous === group.parentUuid ||
      recycleBinUuids.has(group.uuid) ||
      recycleBinUuids.has(previous)
    )
      continue;
    const sourceRange = tree.ranges.get(group.uuid)!;
    const targetRange = tree.ranges.get(previous);
    if (!targetRange || (targetRange[0] >= sourceRange[0] && targetRange[0] < sourceRange[1]))
      continue;
    available.set(group.uuid, previous);
  }
  return { ...tree, recycleBinUuids, available };
}

export function planGroupPreviousParent(
  root: VaultGroup,
  uuid: string,
  context: GroupPreviousParentContext | null = buildGroupPreviousParentContext(root),
): GroupMove | null {
  if (!context || context.root !== root) return null;
  const parentUuid = context.available.get(uuid);
  return parentUuid ? { uuid, parentUuid, beforeUuid: null } : null;
}
