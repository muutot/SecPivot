import type { ListGroupingMode } from "$lib/types/settings";

export function normalizeListGrouping(
  value: unknown,
  legacyShowSeparators: unknown,
  fallback: ListGroupingMode = "auto",
): ListGroupingMode {
  if (value === "auto" || value === "on" || value === "off") return value;
  if (value === undefined && typeof legacyShowSeparators === "boolean") {
    return legacyShowSeparators ? "auto" : "off";
  }
  return fallback;
}

/** KeePass Auto groups virtual views and views that include subgroup entries. */
export function shouldGroupEntries(
  mode: ListGroupingMode,
  virtualView: boolean,
  includeSubgroups: boolean,
): boolean {
  return mode === "on" || (mode === "auto" && (virtualView || includeSubgroups));
}
