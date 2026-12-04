import type { ContextMenuItem } from "$lib/components/ContextMenu.svelte";

/** A single enabled View leaf may invert the saved details preference. */
export function detailVisibilityMenuAction(
  items: readonly ContextMenuItem[],
  id: string,
): boolean | null {
  if (id !== "toggle-detail") return null;
  const parents = items.filter((item) => item.id === "view");
  if (parents.length !== 1 || parents[0].disabled) return null;
  const leaves = parents[0].children?.filter((item) => item.id === id) ?? [];
  if (
    leaves.length !== 1 ||
    leaves[0].disabled ||
    leaves[0].children?.length ||
    typeof leaves[0].checked !== "boolean"
  )
    return null;
  return !leaves[0].checked;
}
