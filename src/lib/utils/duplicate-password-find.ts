import type { DuplicatePasswordFindResult, VaultGroup } from "$lib/types/vault";
import { buildEntryPreviousParentContext } from "$lib/utils/entry-previous-parent";
import { buildGroupExpansionContext } from "$lib/utils/group-expansion";
import type { BuiltDisplayRows, SortedEntryRow } from "$lib/utils/display-rows";

export type DuplicatePasswordFindContext = {
  root: VaultGroup;
  positions: ReadonlyMap<string, number>;
  searchable: ReadonlySet<string>;
};

export type DuplicatePasswordReport = {
  kind: "duplicates";
  groups: readonly (readonly string[])[];
  entryIds: ReadonlySet<string>;
  rank: ReadonlyMap<string, number>;
};

/** Capture only bounded native identity, stored order and searching metadata. */
export function buildDuplicatePasswordFindContext(
  root: VaultGroup,
): DuplicatePasswordFindContext | null {
  const ownership = buildEntryPreviousParentContext(root);
  const tree = ownership ? buildGroupExpansionContext(root) : null;
  if (!ownership || !tree) return null;
  const positions = new Map<string, number>();
  const searchable = new Set<string>();
  for (const group of tree.groups) {
    if (typeof group.enableSearching !== "boolean") return null;
    for (const entry of group.entries) {
      if (!ownership.entries.has(entry.uuid)) return null;
      positions.set(entry.uuid, positions.size);
      if (group.enableSearching) searchable.add(entry.uuid);
    }
  }
  return { root, positions, searchable };
}

/** Refuse a malformed member, group, order or revision before any publication. */
export function copyDuplicatePasswordFindReport(
  root: VaultGroup,
  result: DuplicatePasswordFindResult,
  revision: number,
  context: DuplicatePasswordFindContext | null = buildDuplicatePasswordFindContext(root),
): DuplicatePasswordReport | null {
  if (
    !context ||
    context.root !== root ||
    !result ||
    result.revision !== revision ||
    !Number.isSafeInteger(revision) ||
    revision < 0 ||
    !Array.isArray(result.groups) ||
    result.groups.length > 50_000
  )
    return null;
  const groups: string[][] = [];
  const entryIds = new Set<string>();
  let previousSize = Infinity;
  let previousFirst = -1;
  for (let index = 0; index < result.groups.length; index += 1) {
    if (!(index in result.groups)) return null;
    const group = result.groups[index];
    if (
      !Array.isArray(group) ||
      group.length < 2 ||
      group.length > previousSize ||
      group.length > 100_000 - entryIds.size
    )
      return null;
    const copy: string[] = [];
    let lastPosition = -1;
    for (let member = 0; member < group.length; member += 1) {
      if (!(member in group)) return null;
      const id = group[member];
      const position = typeof id === "string" ? context.positions.get(id) : undefined;
      if (
        position === undefined ||
        position <= lastPosition ||
        entryIds.has(id) ||
        !context.searchable.has(id)
      )
        return null;
      copy.push(id);
      entryIds.add(id);
      lastPosition = position;
    }
    const first = context.positions.get(copy[0])!;
    if (copy.length === previousSize && first <= previousFirst) return null;
    previousSize = copy.length;
    previousFirst = first;
    groups.push(copy);
  }
  return {
    kind: "duplicates",
    groups,
    entryIds,
    rank: new Map([...entryIds].map((id, position) => [id, position])),
  };
}

/** Reuse existing compact group rows; the labels contain no password data. */
export function buildDuplicatePasswordDisplayRows(
  report: DuplicatePasswordReport,
  entries: readonly SortedEntryRow[],
  groupLabel: (number: number, count: number) => string,
): BuiltDisplayRows {
  const empty: BuiltDisplayRows = { rows: [], entryCount: 0 };
  if (entries.length !== report.entryIds.size) return empty;
  const byId = new Map(entries.map((row) => [row.entry.uuid, row.entry]));
  if (byId.size !== entries.length) return empty;
  const rows: BuiltDisplayRows["rows"] = [];
  for (let index = 0; index < report.groups.length; index += 1) {
    const group = report.groups[index];
    rows.push({
      kind: "group",
      id: `duplicate-password-${index}`,
      label: groupLabel(index + 1, group.length),
    });
    for (const id of group) {
      const entry = byId.get(id);
      if (!entry) return empty;
      rows.push({ kind: "entry", entry });
    }
  }
  return { rows, entryCount: entries.length };
}

/** Copy the unique admitted group for an entry without resolving any value. */
export function duplicatePasswordGroupIds(
  report: DuplicatePasswordReport,
  entryId: string,
): string[] | null {
  if (!report.entryIds.has(entryId) || report.groups.length > 50_000) return null;
  let selected: readonly string[] | null = null;
  for (const group of report.groups) {
    if (!group.includes(entryId)) continue;
    if (selected || group.length < 2 || group.length > 100_000) return null;
    selected = group;
  }
  if (!selected) return null;
  const ids = new Set<string>();
  for (const id of selected) {
    if (typeof id !== "string" || !report.entryIds.has(id) || ids.has(id)) return null;
    ids.add(id);
  }
  return [...ids];
}
