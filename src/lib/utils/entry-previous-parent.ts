import type { VaultGroup } from "$lib/types/vault";
import { buildGroupPreviousParentContext } from "$lib/utils/group-previous-parent";

export interface EntryPreviousParentMove {
  uuid: string;
  sourceGroupUuid: string;
  parentUuid: string;
}

export interface EntryPreviousParentContext {
  root: VaultGroup;
  groupUuids: ReadonlySet<string>;
  entries: ReadonlyMap<string, { groupUuid: string; previousParentUuid: string | null }>;
  available: ReadonlyMap<string, EntryPreviousParentMove>;
}

const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
const NIL_UUID = "00000000-0000-0000-0000-000000000000";
const validUuid = (value: unknown): value is string =>
  typeof value === "string" && UUID.test(value) && value !== NIL_UUID;

/** Copy only bounded current-entry ownership metadata, never field values. */
export function buildEntryPreviousParentContext(
  root: VaultGroup,
): EntryPreviousParentContext | null {
  const tree = buildGroupPreviousParentContext(root);
  if (!tree) return null;
  const entries = new Map<string, { groupUuid: string; previousParentUuid: string | null }>();
  const available = new Map<string, EntryPreviousParentMove>();
  const groupUuids = new Set<string>();
  const semanticGroups = new Set<string>();
  const semanticEntries = new Set<string>();
  for (const group of tree.groups) {
    if (!(group === root && group.uuid === "root") && !validUuid(group.uuid)) return null;
    const groupId = group.uuid.toLowerCase();
    if (semanticGroups.has(groupId)) return null;
    semanticGroups.add(groupId);
    groupUuids.add(group.uuid);
    if (!Array.isArray(group.entries) || group.entries.length > 100_000) return null;
    for (let position = 0; position < group.entries.length; position += 1) {
      if (!(position in group.entries) || entries.size >= 100_000) return null;
      const entry = group.entries[position];
      if (
        !entry ||
        !validUuid(entry.uuid) ||
        semanticEntries.has(entry.uuid.toLowerCase()) ||
        entry.groupUuid !== group.uuid
      )
        return null;
      semanticEntries.add(entry.uuid.toLowerCase());
      const previous = entry.previousParentUuid;
      const previousParentUuid = typeof previous === "string" ? previous : null;
      entries.set(entry.uuid, { groupUuid: group.uuid, previousParentUuid });
      if (
        previousParentUuid &&
        previousParentUuid !== group.uuid &&
        tree.ranges.has(previousParentUuid) &&
        !tree.recycleBinUuids.has(group.uuid) &&
        !tree.recycleBinUuids.has(previousParentUuid)
      ) {
        available.set(entry.uuid, {
          uuid: entry.uuid,
          sourceGroupUuid: group.uuid,
          parentUuid: previousParentUuid,
        });
      }
    }
  }
  return { root, groupUuids, entries, available };
}

/** A single ineligible member refuses the complete captured selection. */
export function planEntriesPreviousParent(
  root: VaultGroup,
  uuids: readonly string[],
  context: EntryPreviousParentContext | null = buildEntryPreviousParentContext(root),
): EntryPreviousParentMove[] | null {
  if (
    !context ||
    context.root !== root ||
    !Array.isArray(uuids) ||
    !uuids.length ||
    uuids.length > 10_000
  )
    return null;
  const seen = new Set<string>();
  const moves: EntryPreviousParentMove[] = [];
  for (const uuid of uuids) {
    if (!validUuid(uuid)) return null;
    if (seen.has(uuid)) continue;
    const move = context.available.get(uuid);
    if (!move) return null;
    seen.add(uuid);
    moves.push({ ...move });
  }
  return moves;
}
