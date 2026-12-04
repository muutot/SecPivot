import type { NativeAdvancedSearchResult, VaultGroup } from "$lib/types/vault";
import { buildEntryPreviousParentContext } from "$lib/utils/entry-previous-parent";
import { buildGroupExpansionContext, type GroupExpansionContext } from "$lib/utils/group-expansion";

export type ExpiryFindMembership = {
  root: VaultGroup;
  entries: ReadonlyMap<string, { groupUuid: string }>;
};

/** Read-only demo identifiers are opaque; native mutation UUID admission stays strict. */
export function buildBrowserExpiryFindContext(
  root: VaultGroup,
): (GroupExpansionContext & ExpiryFindMembership) | null {
  const tree = buildGroupExpansionContext(root);
  if (!tree) return null;
  const validId = (value: unknown): value is string =>
    typeof value === "string" &&
    value.length > 0 &&
    value.length <= 128 &&
    !/[\u0000-\u001f\u007f]/.test(value);
  const entries = new Map<string, { groupUuid: string }>();
  for (const group of tree.groups) {
    if (
      !validId(group.uuid) ||
      typeof group.enableSearching !== "boolean" ||
      !Array.isArray(group.entries) ||
      group.entries.length > 100_000
    )
      return null;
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
  return { ...tree, entries };
}

export const EXPIRY_FIND_ACTIONS = [
  { id: "expired", label: "expiryFind.expired" },
  { id: "day1", label: "expiryFind.day1" },
  { id: "day2", label: "expiryFind.day2" },
  { id: "day3", label: "expiryFind.day3" },
  { id: "week1", label: "expiryFind.week1" },
  { id: "week2", label: "expiryFind.week2" },
  { id: "month1", label: "expiryFind.month1" },
  { id: "month2", label: "expiryFind.month2" },
  { id: "future", label: "expiryFind.future" },
] as const;

export type ExpiryFindRange = (typeof EXPIRY_FIND_ACTIONS)[number]["id"];

export function resolveExpiryFindAction(id: string): ExpiryFindRange | null {
  return EXPIRY_FIND_ACTIONS.find((action) => id === `find-expiry-${action.id}`)?.id ?? null;
}

/** Preserve all-or-nothing membership and duplicate refusal before publication. */
export function copyExpiryFindIds(
  root: VaultGroup,
  result: NativeAdvancedSearchResult,
  revision: number,
  context: ExpiryFindMembership | null = buildEntryPreviousParentContext(root),
): Set<string> | null {
  if (
    !context ||
    context.root !== root ||
    !result ||
    result.revision !== revision ||
    !Number.isSafeInteger(revision) ||
    revision < 0 ||
    !Array.isArray(result.entryIds) ||
    result.entryIds.length > 100_000
  )
    return null;
  const ids = new Set<string>();
  for (let index = 0; index < result.entryIds.length; index += 1) {
    if (!(index in result.entryIds)) return null;
    const id = result.entryIds[index];
    if (typeof id !== "string" || !context.entries.has(id) || ids.has(id)) return null;
    ids.add(id);
  }
  return ids;
}

/** Browser demo only: UTC calendar arithmetic followed by local day end. */
export function expiryFindLimit(range: ExpiryFindRange, now: number): number | null {
  if (!Number.isFinite(now) || !EXPIRY_FIND_ACTIONS.some((action) => action.id === range))
    return null;
  const target = new Date(now);
  if (
    !Number.isFinite(target.getTime()) ||
    target.getUTCFullYear() < 1 ||
    target.getUTCFullYear() > 9999
  )
    return null;
  if (range === "expired" || range === "future") return now;
  if (range === "month1" || range === "month2") {
    const day = target.getUTCDate();
    target.setUTCDate(1);
    target.setUTCMonth(target.getUTCMonth() + (range === "month1" ? 1 : 2));
    const last = new Date(target.getTime());
    last.setUTCMonth(last.getUTCMonth() + 1);
    last.setUTCDate(0);
    target.setUTCDate(Math.min(day, last.getUTCDate()));
  } else {
    const days = { day1: 1, day2: 2, day3: 3, week1: 7, week2: 14 }[range];
    target.setTime(now + days * 86_400_000);
  }
  if (!Number.isFinite(target.getTime()) || target.getUTCFullYear() > 9999) return null;
  target.setHours(23, 59, 59, 0);
  return Number.isFinite(target.getTime()) &&
    target.getFullYear() >= 1 &&
    target.getFullYear() <= 9999 &&
    target.getUTCFullYear() >= 1 &&
    target.getUTCFullYear() <= 9999
    ? target.getTime()
    : null;
}

/** No password, reference, history, custom-value or OTP resolution. */
export function browserExpiryFindIds(
  root: VaultGroup,
  range: ExpiryFindRange,
  now = Date.now(),
): Set<string> | null {
  const limit = expiryFindLimit(range, now);
  const context = buildBrowserExpiryFindContext(root);
  if (limit === null || !context) return null;
  const ids = new Set<string>();
  for (const group of context.groups) {
    if (!group.enableSearching) continue;
    for (const entry of group.entries) {
      if (entry.expires === undefined) continue;
      if (
        typeof entry.expires !== "string" ||
        entry.expires.length > 128 ||
        entry.expires.includes("\0")
      )
        return null;
      const expiry = Date.parse(entry.expires);
      if (!Number.isFinite(expiry)) return null;
      const matches =
        range === "expired"
          ? expiry <= now
          : expiry > now && (range === "future" || expiry <= limit);
      if (matches && entry.title !== "<TAN>") ids.add(entry.uuid);
    }
  }
  return ids;
}
