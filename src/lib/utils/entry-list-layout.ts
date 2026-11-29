import type { DisplayRow } from "$lib/utils/display-rows";

/** KeePass's default auto-resize distributes equal units to visible columns.
 * Reserve SecPivot's icon/actions columns and keep the existing minimum width
 * so a crowded narrow grid scrolls instead of collapsing its cells. */
export function autoEntryGrid(columnCount: number, clientWidth: number): string | null {
  if (
    !Number.isInteger(columnCount) ||
    columnCount <= 0 ||
    !Number.isFinite(clientWidth) ||
    clientWidth <= 0
  )
    return null;
  const available = Math.max(30 * columnCount, Math.floor(clientWidth) - 105);
  const width = Math.floor(available / columnCount);
  const widths = Array.from(
    { length: columnCount },
    (_, index) => `${width + (index === 0 ? available - width * columnCount : 0)}px`,
  );
  return ["34px", ...widths, "70px"].join(" ");
}

/** Stable entry parity across virtual slices; each visible group starts even. */
export function zebraRowIndices(rows: readonly DisplayRow[]): Set<number> {
  const odd = new Set<number>();
  let ordinal = 0;
  rows.forEach((row, index) => {
    if (row.kind === "group") ordinal = 0;
    else {
      if (ordinal % 2 === 1) odd.add(index);
      ordinal += 1;
    }
  });
  return odd;
}
