import type { ContextMenuItem } from "$lib/components/ContextMenu.svelte";
import type { DetailPanePosition } from "$lib/types/settings";

/** Only the two exact enabled View/position leaves can change placement. */
export function detailPaneMenuAction(
  items: readonly ContextMenuItem[],
  id: string,
): DetailPanePosition | null {
  const position = id === "detail-position-right" ? "right" :
    id === "detail-position-bottom" ? "bottom" : null;
  if (!position) return null;
  let current = items;
  const path = ["view", "detail-position", id];
  for (let index = 0; index < path.length; index += 1) {
    const matches = current.filter((item) => item.id === path[index]);
    if (matches.length !== 1 || matches[0].disabled) return null;
    const children = matches[0].children;
    if (index === path.length - 1) return children?.length ? null : position;
    if (!children?.length) return null;
    current = children;
  }
  return null;
}
