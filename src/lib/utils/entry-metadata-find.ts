import type { VaultGroup } from "$lib/types/vault";
import { buildGroupExpansionContext } from "$lib/utils/group-expansion";

export const ENTRY_METADATA_FIND_ACTIONS = [
  {
    id: "find-last-modified",
    kind: "lastModified",
    label: "entryReportFind.lastModified",
    column: "modified",
  },
  {
    id: "find-entries-with-history",
    kind: "historyCount",
    label: "entryReportFind.withHistory",
    column: "historyCount",
  },
  { id: "find-large-entries", kind: "large", label: "entryReportFind.large", column: "size" },
] as const;
export type EntryMetadataFindKind = (typeof ENTRY_METADATA_FIND_ACTIONS)[number]["kind"];

export type EntryMetadataReport = {
  kind: EntryMetadataFindKind;
  entryIds: ReadonlySet<string>;
  rank: ReadonlyMap<string, number>;
};
export type EntryMetadataFindContext = {
  root: VaultGroup;
  lastModified: EntryMetadataReport | null;
  large: EntryMetadataReport | null;
  historyCount: EntryMetadataReport | null;
};

export function resolveEntryMetadataFindAction(id: string): EntryMetadataFindKind | null {
  return ENTRY_METADATA_FIND_ACTIONS.find((action) => action.id === id)?.kind ?? null;
}

/** Native snapshots publish whole UTC seconds; missing/KeePass1 unknown is last. */
function modificationTime(value: unknown): number | null | false {
  if (value === undefined) return null;
  if (
    typeof value !== "string" ||
    !/^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$/.test(value)
  )
    return false;
  const date = new Date(value);
  const time = date.getTime();
  if (
    !Number.isFinite(time) ||
    date.getUTCFullYear() < 1 ||
    date.getUTCFullYear() > 9999 ||
    date.toISOString().replace(".000Z", "Z") !== value
  )
    return false;
  // KeePass TimeUtil.Compare(..., true) treats this corruptible legacy sentinel as past.
  if (
    value >= "2999-12-27T23:59:59Z" &&
    value <= "2999-12-29T23:59:59Z" &&
    date.getUTCMinutes() === 59 &&
    date.getUTCSeconds() === 59
  )
    return null;
  return time;
}

/** Complete current-entry metadata only; no field values or history traversal. */
export function buildEntryMetadataFindContext(root: VaultGroup): EntryMetadataFindContext | null {
  const tree = buildGroupExpansionContext(root);
  if (!tree) return null;
  const validId = (value: unknown): value is string =>
    typeof value === "string" &&
    value.length > 0 &&
    value.length <= 128 &&
    !/[\u0000-\u001f\u007f]/.test(value);
  const ids = new Set<string>();
  const rows: {
    id: string;
    position: number;
    modified: number | null;
    size: number;
    historyCount: number;
  }[] = [];
  let modificationValid = true;
  let sizeValid = true;
  let historyValid = true;
  for (const group of tree.groups) {
    if (!validId(group.uuid) || !Array.isArray(group.entries) || group.entries.length > 100_000)
      return null;
    for (let index = 0; index < group.entries.length; index += 1) {
      if (!(index in group.entries) || rows.length >= 100_000) return null;
      const entry = group.entries[index];
      if (!entry || !validId(entry.uuid) || ids.has(entry.uuid) || entry.groupUuid !== group.uuid)
        return null;
      ids.add(entry.uuid);
      const modified = modificationTime(entry.modified);
      const size = entry.size;
      const historyCount = entry.historyCount;
      if (modified === false) modificationValid = false;
      if (!Number.isSafeInteger(size) || (size ?? -1) < 0) sizeValid = false;
      if (
        !Number.isSafeInteger(historyCount) ||
        (historyCount ?? -1) < 0 ||
        (historyCount ?? 0) > 0xffffffff
      )
        historyValid = false;
      rows.push({
        id: entry.uuid,
        position: rows.length,
        modified: modified === false ? null : modified,
        size: size ?? 0,
        historyCount: historyCount ?? 0,
      });
    }
  }
  const report = (kind: EntryMetadataFindKind): EntryMetadataReport => {
    const candidates = kind === "historyCount" ? rows.filter((row) => row.historyCount > 0) : rows;
    const ordered = [...candidates].sort((a, b) => {
      const left =
        kind === "lastModified" ? a.modified : kind === "historyCount" ? a.historyCount : a.size;
      const right =
        kind === "lastModified" ? b.modified : kind === "historyCount" ? b.historyCount : b.size;
      if (left === null || right === null) {
        if (left !== right) return left === null ? 1 : -1;
      } else if (left !== right) return left > right ? -1 : 1;
      return a.position - b.position;
    });
    return {
      kind,
      entryIds: new Set(ordered.map((row) => row.id)),
      rank: new Map(ordered.map((row, position) => [row.id, position])),
    };
  };
  return {
    root,
    lastModified: modificationValid ? report("lastModified") : null,
    large: sizeValid ? report("large") : null,
    historyCount: historyValid ? report("historyCount") : null,
  };
}
