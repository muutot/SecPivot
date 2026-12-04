import type { ContextMenuItem } from "$lib/components/ContextMenu.svelte";

export type EntrySortMenu = {
  columns: { id: string; label: string }[];
  column: string;
  direction: "asc" | "desc";
  enabled: boolean;
};
export type EntrySortAction = { column: string } | { direction: "asc" | "desc" };
export const ENTRY_SORT_PREFIX = "entry-sort-column:";

/** Copy displayed sortable metadata. Refuse a catalog whole rather than truncate. */
export function prepareEntrySortMenu(
  columns: readonly { id: string; label: string; sortable?: boolean }[],
  column: string,
  direction: "asc" | "desc",
  enabled: boolean,
): EntrySortMenu | null {
  if (
    !Array.isArray(columns) ||
    columns.length > 8192 ||
    typeof column !== "string" ||
    (direction !== "asc" && direction !== "desc")
  )
    return null;
  const result: { id: string; label: string }[] = [];
  const ids = new Set<string>();
  let units = 0;
  for (const item of columns) {
    if (
      !item ||
      typeof item.id !== "string" ||
      !item.id ||
      ids.has(item.id) ||
      typeof item.label !== "string" ||
      (item.sortable !== undefined && typeof item.sortable !== "boolean")
    )
      return null;
    ids.add(item.id);
    if (item.sortable === false) continue;
    units += item.id.length + item.label.length;
    if (result.length >= 256 || units > 65536) return null;
    result.push({ id: item.id, label: item.label });
  }
  return { columns: result, column, direction, enabled: Boolean(enabled) };
}

export function entrySortColumnAction(id: string): string {
  return `${ENTRY_SORT_PREFIX}${JSON.stringify(id)}`;
}

/** Only unique enabled terminal leaves in the complete View/Sorting path authorize. */
export function resolveEntrySortMenuAction(
  items: readonly ContextMenuItem[],
  id: string,
): EntrySortAction | null {
  const directions = new Map<string, "asc" | "desc">([
    ["entry-sort-ascending", "asc"],
    ["entry-sort-descending", "desc"],
  ]);
  const direction = directions.get(id);
  let column: string | null = null;
  if (!direction) {
    if (!id.startsWith(ENTRY_SORT_PREFIX)) return null;
    try {
      const parsed: unknown = JSON.parse(id.slice(ENTRY_SORT_PREFIX.length));
      if (typeof parsed !== "string" || !parsed || entrySortColumnAction(parsed) !== id)
        return null;
      column = parsed;
    } catch {
      return null;
    }
  }
  const view = items.filter((item) => item.id === "view");
  if (view.length !== 1 || view[0].disabled) return null;
  const sorting = view[0].children?.filter((item) => item.id === "entry-sorting") ?? [];
  if (sorting.length !== 1 || sorting[0].disabled) return null;
  const leaves = sorting[0].children?.filter((item) => item.id === id) ?? [];
  if (leaves.length !== 1 || leaves[0].disabled || leaves[0].children?.length) return null;
  return direction ? { direction } : column ? { column } : null;
}
