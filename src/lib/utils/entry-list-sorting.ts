import type { EntryListSorting } from "$lib/types/settings";

export const DEFAULT_ENTRY_LIST_SORTING: Readonly<EntryListSorting> = Object.freeze({
  column: "title",
  direction: "asc",
  databaseOrder: false,
});
const MAX_COLUMN_UNITS = 2 * 1024 * 1024;
const BUILTIN_SORT_COLUMNS = new Set([
  "title",
  "username",
  "url",
  "notes",
  "tags",
  "created",
  "modified",
  "lastAccessTime",
  "lastPasswordModTime",
  "expires",
  "size",
  "overrideUrl",
  "uuid",
]);

function sortableId(value: unknown): value is string {
  return (
    typeof value === "string" &&
    value.length <= MAX_COLUMN_UNITS &&
    (BUILTIN_SORT_COLUMNS.has(value) || value.startsWith("custom:"))
  );
}

/** Preserve exact custom names and the caller's valid fallback for each malformed field. */
export function normalizeEntryListSorting(
  value: unknown,
  fallback: Readonly<EntryListSorting> = DEFAULT_ENTRY_LIST_SORTING,
): EntryListSorting {
  const base = {
    column: sortableId(fallback.column) ? fallback.column : DEFAULT_ENTRY_LIST_SORTING.column,
    direction:
      fallback.direction === "asc" || fallback.direction === "desc"
        ? fallback.direction
        : DEFAULT_ENTRY_LIST_SORTING.direction,
    databaseOrder:
      typeof fallback.databaseOrder === "boolean"
        ? fallback.databaseOrder
        : DEFAULT_ENTRY_LIST_SORTING.databaseOrder,
  };
  const source =
    value && typeof value === "object" && !Array.isArray(value)
      ? (value as Partial<EntryListSorting>)
      : {};
  return {
    column: sortableId(source.column) ? source.column : base.column,
    direction:
      source.direction === "asc" || source.direction === "desc" ? source.direction : base.direction,
    databaseOrder:
      typeof source.databaseOrder === "boolean" ? source.databaseOrder : base.databaseOrder,
  };
}

export function sameEntryListSorting(
  left: Readonly<EntryListSorting>,
  right: Readonly<EntryListSorting>,
): boolean {
  return (
    left.column === right.column &&
    left.direction === right.direction &&
    left.databaseOrder === right.databaseOrder
  );
}
