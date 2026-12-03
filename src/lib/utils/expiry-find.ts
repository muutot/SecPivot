import type { NativeAdvancedSearchResult, VaultGroup } from "$lib/types/vault";
import { buildEntryPreviousParentContext, type EntryPreviousParentContext } from "$lib/utils/entry-previous-parent";
import { buildGroupPreviousParentContext } from "$lib/utils/group-previous-parent";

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
  context: EntryPreviousParentContext | null = buildEntryPreviousParentContext(root),
): Set<string> | null {
  if (!context || context.root !== root || !result || result.revision !== revision
    || !Number.isSafeInteger(revision) || revision < 0 || !Array.isArray(result.entryIds)
    || result.entryIds.length > 100_000) return null;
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
  if (!Number.isFinite(now) || !EXPIRY_FIND_ACTIONS.some((action) => action.id === range)) return null;
  const target = new Date(now);
  if (!Number.isFinite(target.getTime()) || target.getUTCFullYear() < 1
    || target.getUTCFullYear() > 9999) return null;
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
  return Number.isFinite(target.getTime()) ? target.getTime() : null;
}

/** No password, reference, history, custom-value or OTP resolution. */
export function browserExpiryFindIds(
  root: VaultGroup,
  range: ExpiryFindRange,
  now = Date.now(),
): Set<string> | null {
  const limit = expiryFindLimit(range, now);
  const context = buildEntryPreviousParentContext(root);
  const tree = buildGroupPreviousParentContext(root);
  if (limit === null || !context || !tree) return null;
  const ids = new Set<string>();
  for (const group of tree.groups) {
    if (!group.enableSearching) continue;
    for (const entry of group.entries) {
      if (entry.expires === undefined) continue;
      if (typeof entry.expires !== "string" || entry.expires.length > 128
        || entry.expires.includes("\0")) return null;
      const expiry = Date.parse(entry.expires);
      if (!Number.isFinite(expiry)) return null;
      const matches = range === "expired" ? expiry <= now
        : expiry > now && (range === "future" || expiry <= limit);
      if (matches && entry.title !== "<TAN>") ids.add(entry.uuid);
    }
  }
  return ids;
}
