/** Automatic display floors, independent of saved widths and cell values.
 * Date/time and byte columns need room for their ordinary formatted values;
 * text columns retain useful context before the existing ellipsis takes over. */
const READABLE_COLUMN_WIDTHS = new Map<string, number>([
  ["title", 140],
  ["username", 110],
  ["password", 100],
  ["url", 160],
  ["totp", 96],
  ["notes", 140],
  ["tags", 120],
  ["created", 190],
  ["modified", 190],
  ["lastAccessTime", 190],
  ["lastPasswordModTime", 190],
  ["expires", 190],
  ["size", 110],
  ["historyCount", 80],
  ["attachment", 140],
  ["attachmentCount", 80],
  ["autoTypeEnabled", 100],
  ["autoTypeSequences", 160],
  ["overrideUrl", 160],
  ["path", 160],
  ["uuid", 240],
]);

/** Keep automatic columns as equal as their readable floors allow. The fixed
 * icon/actions columns and one-pixel reserve match the existing grid. When
 * the floors exceed the viewport, the table's shared scroller owns overflow. */
export function readableAutoEntryGrid(
  columns: readonly { id: string }[],
  clientWidth: number,
): string | null {
  if (columns.length === 0 || !Number.isFinite(clientWidth) || clientWidth <= 0) return null;

  const minimums = columns.map((column) => READABLE_COLUMN_WIDTHS.get(column.id) ?? 140);
  const minimumTotal = minimums.reduce((sum, width) => sum + width, 0);
  let remaining = Math.max(minimumTotal, Math.floor(clientWidth) - 105);
  let pending = minimums.map((_, index) => index);
  const widths = Array<number>(columns.length).fill(0);

  while (pending.length > 0) {
    const share = Math.floor(remaining / pending.length);
    const constrained = pending.filter((index) => minimums[index] > share);
    if (constrained.length === 0) {
      for (const index of pending) widths[index] = share;
      widths[pending[0]] += remaining - share * pending.length;
      break;
    }
    for (const index of constrained) {
      widths[index] = minimums[index];
      remaining -= minimums[index];
    }
    pending = pending.filter((index) => minimums[index] <= share);
  }

  return ["34px", ...widths.map((width) => `${width}px`), "70px"].join(" ");
}
