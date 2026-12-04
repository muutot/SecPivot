import type { ContextMenuItem } from "$lib/components/ContextMenu.svelte";
import type { EntryColumnState } from "$lib/types/settings";

export type EntryColumnChoice = EntryColumnState & { label: string };
const MAX_COLUMNS = 8192;
const MAX_LABEL_UNITS = 2 * 1024 * 1024;

function copyState(value: unknown): EntryColumnState | null {
  if (!value || typeof value !== "object") return null;
  const column = value as Partial<EntryColumnState>;
  if (
    typeof column.id !== "string" ||
    !column.id ||
    typeof column.visible !== "boolean" ||
    typeof column.width !== "number" ||
    !Number.isInteger(column.width) ||
    !((column.id === "title" && column.width === 0) || (column.width >= 30 && column.width <= 400))
  )
    return null;
  return { id: column.id, visible: column.visible, width: column.width };
}

/** Capture only names and saved configuration, preserving unknown saved IDs. */
export function prepareEntryColumnChoices(
  saved: readonly EntryColumnState[],
  builtins: readonly { id: string; label: string }[],
  customNames: readonly string[],
): EntryColumnChoice[] | null {
  if (
    !Array.isArray(saved) ||
    !Array.isArray(builtins) ||
    !Array.isArray(customNames) ||
    saved.length + builtins.length + customNames.length > MAX_COLUMNS * 3
  )
    return null;
  const labels = new Map<string, string>();
  for (const column of builtins) {
    if (
      !column ||
      typeof column.id !== "string" ||
      !column.id ||
      typeof column.label !== "string" ||
      labels.has(column.id)
    )
      return null;
    labels.set(column.id, column.label);
  }
  const choices: EntryColumnChoice[] = [];
  const seen = new Set<string>();
  let units = 0;
  const append = (column: EntryColumnState): boolean => {
    const label =
      labels.get(column.id) ??
      (column.id.startsWith("custom:") ? column.id.slice("custom:".length) : column.id);
    units += column.id.length + label.length;
    if (units > MAX_LABEL_UNITS || choices.length >= MAX_COLUMNS) return false;
    choices.push({ ...column, label });
    seen.add(column.id);
    return true;
  };
  for (const raw of saved) {
    const column = copyState(raw);
    if (!column || seen.has(column.id) || !append(column)) return null;
  }
  for (const column of builtins) {
    if (
      !seen.has(column.id) &&
      !append({ id: column.id, visible: false, width: column.id === "title" ? 0 : 140 })
    )
      return null;
  }
  for (const name of customNames) {
    if (typeof name !== "string") return null;
    const id = `custom:${name}`;
    if (!seen.has(id) && !append({ id, visible: false, width: 140 })) return null;
  }
  return choices.length ? choices : null;
}

/** Only a complete permutation of the captured catalog may be applied. */
export function copyEntryColumnChoiceResult(
  choices: readonly EntryColumnChoice[],
  value: unknown,
): EntryColumnState[] | null {
  if (
    !Array.isArray(value) ||
    value.length !== choices.length ||
    value.length === 0 ||
    value.length > MAX_COLUMNS
  )
    return null;
  const ids = new Set(choices.map((column) => column.id));
  if (ids.size !== choices.length) return null;
  const result: EntryColumnState[] = [];
  for (const raw of value) {
    const column = copyState(raw);
    if (!column || !ids.delete(column.id)) return null;
    result.push(column);
  }
  return ids.size ? null : result;
}

export function sameEntryColumnChoices(
  left: readonly EntryColumnState[],
  right: readonly EntryColumnState[],
): boolean {
  return (
    left.length === right.length &&
    left.every(
      (column, index) =>
        column.id === right[index].id &&
        column.visible === right[index].visible &&
        column.width === right[index].width,
    )
  );
}

export function entryColumnsMenuEnabled(items: readonly ContextMenuItem[], id: string): boolean {
  if (id !== "configure-columns") return false;
  const parents = items.filter((item) => item.id === "view");
  if (parents.length !== 1 || parents[0].disabled) return false;
  const leaves = parents[0].children?.filter((item) => item.id === id) ?? [];
  return leaves.length === 1 && !leaves[0].disabled && !leaves[0].children?.length;
}
