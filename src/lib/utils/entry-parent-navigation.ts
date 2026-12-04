import type { VaultGroup } from "$lib/types/vault";
import { buildEntryPreviousParentContext } from "$lib/utils/entry-previous-parent";
import { buildGroupExpansionContext } from "$lib/utils/group-expansion";

export interface EntryParentNavigation {
  entryUuid: string;
  groupUuid: string;
  selectedGroupUuid: string | null;
}

export interface EntryParentNavigationContext {
  root: VaultGroup;
  groupUuids: ReadonlySet<string>;
  entries: ReadonlyMap<string, { groupUuid: string }>;
}

/** Browser navigation copies ownership only; opaque demo IDs are case-sensitive. */
export function buildBrowserEntryParentNavigationContext(
  root: VaultGroup,
): EntryParentNavigationContext | null {
  const tree = buildGroupExpansionContext(root);
  if (!tree) return null;
  const validId = (value: unknown): value is string =>
    typeof value === "string" &&
    value.length > 0 &&
    value.length <= 128 &&
    !/[\u0000-\u001f\u007f]/.test(value);
  const groupUuids = new Set<string>();
  const entries = new Map<string, { groupUuid: string }>();
  for (const group of tree.groups) {
    if (!validId(group.uuid) || !Array.isArray(group.entries) || group.entries.length > 100_000)
      return null;
    groupUuids.add(group.uuid);
    for (let index = 0; index < group.entries.length; index += 1) {
      if (!(index in group.entries) || entries.size >= 100_000) return null;
      const entry = group.entries[index];
      if (
        !entry ||
        !validId(entry.uuid) ||
        entries.has(entry.uuid) ||
        entry.groupUuid !== group.uuid
      )
        return null;
      entries.set(entry.uuid, { groupUuid: group.uuid });
    }
  }
  return { root, groupUuids, entries };
}

/** Resolve actual current ownership only; read-only/root/bin navigation is safe. */
export function planEntryParentNavigation(
  root: VaultGroup,
  entryUuid: string,
  context: EntryParentNavigationContext | null = buildEntryPreviousParentContext(root),
): EntryParentNavigation | null {
  if (!context || context.root !== root || typeof entryUuid !== "string") return null;
  const groupUuid = context.entries.get(entryUuid)?.groupUuid;
  if (!groupUuid || !context.groupUuids.has(groupUuid)) return null;
  return {
    entryUuid,
    groupUuid,
    selectedGroupUuid: groupUuid === root.uuid ? null : groupUuid,
  };
}
