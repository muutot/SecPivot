import type { DisplayRow } from "$lib/utils/display-rows";

export interface AccessibleEntryPage {
  start: number;
  end: number;
  firstEntry: number;
  lastEntry: number;
  /** Group already in effect when a page begins in the middle of its block. */
  groupLabel: string;
}

export const ACCESSIBLE_ENTRY_PAGE_SIZE = 100;

/** Stable entry-counted pages. Separators remain visual rows and never consume
 * a page position. At most100 entries (and their separators) are mounted. */
export function accessibleEntryPages(rows: readonly DisplayRow[]): AccessibleEntryPage[] {
  const pages: AccessibleEntryPage[] = [];
  let start = 0;
  let count = 0;
  let total = 0;
  let groupLabel = "";
  let firstGroupLabel = "";
  for (let index = 0; index < rows.length; index += 1) {
    const row = rows[index];
    if (row.kind === "group") {
      groupLabel = row.label;
      continue;
    }
    if (count === 0) firstGroupLabel = groupLabel;
    count += 1;
    total += 1;
    if (count === ACCESSIBLE_ENTRY_PAGE_SIZE) {
      pages.push({
        start,
        end: index + 1,
        firstEntry: total - count + 1,
        lastEntry: total,
        groupLabel: firstGroupLabel,
      });
      start = index + 1;
      count = 0;
    }
  }
  if (count > 0) {
    pages.push({
      start,
      end: rows.length,
      firstEntry: total - count + 1,
      lastEntry: total,
      groupLabel: firstGroupLabel,
    });
  }
  return pages;
}

/** Binary search in physical row indices; callers clamp the target to `rows`. */
export function accessiblePageForIndex(
  pages: readonly AccessibleEntryPage[],
  index: number,
): number {
  let low = 0;
  let high = pages.length - 1;
  while (low < high) {
    const middle = Math.floor((low + high) / 2);
    if (index >= pages[middle].end) low = middle + 1;
    else high = middle;
  }
  return low;
}
