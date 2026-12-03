import type { VaultGroup } from "$lib/types/vault";
import { buildEntryReorderContext, type EntryReorderContext } from "$lib/utils/entry-reorder";

export interface EntryMoveGroupChoice {
  uuid: string;
  name: string;
  path: string;
}

export interface EntryMoveGroupPlan {
  selected: string[];
  targetUuid: string;
  moves: { uuid: string; sourceGroupUuid: string; parentUuid: string }[];
  orders: ReadonlyMap<string, readonly string[]>;
  changed: number;
}

/** Plan identity, saved membership/order and provenance without reading fields. */
export function planEntriesMoveToGroup(
  root: VaultGroup,
  uuids: readonly string[],
  targetUuid: string,
  context: EntryReorderContext | null = buildEntryReorderContext(root),
): EntryMoveGroupPlan | null {
  if (
    !context ||
    context.root !== root ||
    !Array.isArray(uuids) ||
    !uuids.length ||
    uuids.length > 10_000 ||
    typeof targetUuid !== "string" ||
    context.groups.get(targetUuid)?.recycled !== false
  )
    return null;
  const selected: string[] = [];
  const seen = new Set<string>();
  const moves: EntryMoveGroupPlan["moves"] = [];
  const sourceGroups = new Set<string>();
  for (const uuid of uuids) {
    if (typeof uuid !== "string") return null;
    const source = context.entries.get(uuid)?.groupUuid;
    if (!source || context.groups.get(source)?.recycled !== false) return null;
    if (seen.has(uuid)) continue;
    seen.add(uuid);
    selected.push(uuid);
    if (source !== targetUuid) {
      moves.push({ uuid, sourceGroupUuid: source, parentUuid: targetUuid });
      sourceGroups.add(source);
    }
  }
  const moved = new Set(moves.map((move) => move.uuid));
  const orders = new Map<string, readonly string[]>();
  for (const uuid of sourceGroups) {
    orders.set(
      uuid,
      context.groups.get(uuid)!.entryUuids.filter((entry) => !moved.has(entry)),
    );
  }
  if (moves.length) {
    orders.set(targetUuid, [
      ...context.groups.get(targetUuid)!.entryUuids,
      ...moves.map((move) => move.uuid),
    ]);
  }
  return { selected, targetUuid, moves, orders, changed: moves.length };
}

/** Validate every selected source before offering any destination. */
export function availableEntryMoveGroupTargets(
  root: VaultGroup,
  uuids: readonly string[],
  context: EntryReorderContext | null = buildEntryReorderContext(root),
): ReadonlySet<string> | null {
  if (
    !context ||
    context.root !== root ||
    !Array.isArray(uuids) ||
    !uuids.length ||
    uuids.length > 10_000
  )
    return null;
  const sources = new Set<string>();
  for (const uuid of uuids) {
    if (typeof uuid !== "string") return null;
    const source = context.entries.get(uuid)?.groupUuid;
    if (!source || context.groups.get(source)?.recycled !== false) return null;
    sources.add(source);
  }
  return new Set(
    [...context.groups]
      .filter(([uuid, group]) => !group.recycled && (sources.size > 1 || !sources.has(uuid)))
      .map(([uuid]) => uuid),
  );
}

/** Capture bounded display metadata once, with complete root-to-target paths. */
export function buildEntryMoveGroupChoices(
  root: VaultGroup,
  uuids: readonly string[],
  rootLabel: string,
  unnamedLabel: string,
  context: EntryReorderContext | null = buildEntryReorderContext(root),
): EntryMoveGroupChoice[] | null {
  const available = availableEntryMoveGroupTargets(root, uuids, context);
  if (!available || !context) return null;
  const encoder = new TextEncoder();
  const bytes = (value: string): number => encoder.encode(value).length;
  const valid = (value: unknown): value is string =>
    typeof value === "string" &&
    value.length <= 16_384 &&
    !value.includes("\0") &&
    !/[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/u.test(value);
  if (
    !valid(rootLabel) ||
    !valid(unnamedLabel) ||
    bytes(rootLabel) > 4096 ||
    bytes(unnamedLabel) > 4096
  )
    return null;
  const paths = new Map<string, string>();
  const choices: EntryMoveGroupChoice[] = [];
  const pending = [root];
  let total = 0;
  let count = 0;
  while (pending.length) {
    const group = pending.pop()!;
    if (++count > 100_000 || !valid(group.name) || bytes(group.name) > 4096) return null;
    const metadata = context.groups.get(group.uuid);
    if (!metadata || paths.has(group.uuid)) return null;
    const name = group === root ? group.name || rootLabel : group.name || unnamedLabel;
    const parent = metadata.parentUuid === null ? null : paths.get(metadata.parentUuid);
    if (metadata.parentUuid !== null && parent === undefined) return null;
    const path = parent === null ? name : `${parent} / ${name}`;
    if (!valid(path) || bytes(path) > 16_384) return null;
    total += bytes(name) + bytes(path) + bytes(group.uuid);
    if (total > 8 * 1024 * 1024) return null;
    paths.set(group.uuid, path);
    if (available.has(group.uuid)) choices.push({ uuid: group.uuid, name, path });
    for (let position = group.children.length - 1; position >= 0; position -= 1) {
      pending.push(group.children[position]);
    }
  }
  return count === context.groups.size ? choices : null;
}
