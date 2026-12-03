import type { VaultGroup } from "$lib/types/vault";
import {
  buildEntryPreviousParentContext,
  type EntryPreviousParentContext,
} from "$lib/utils/entry-previous-parent";

export interface EntryParentNavigation {
  entryUuid: string;
  groupUuid: string;
  selectedGroupUuid: string | null;
}

/** Resolve actual current ownership only; read-only/root/bin navigation is safe. */
export function planEntryParentNavigation(
  root: VaultGroup,
  entryUuid: string,
  context: EntryPreviousParentContext | null = buildEntryPreviousParentContext(root),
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
