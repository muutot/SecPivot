import type { AdvancedSearchQuery, SearchFieldScope } from "$lib/utils/entry-search";

/** Only finite field codes and switches; never contains search text or tags. */
export interface LastUsedSearchOptions {
  field: SearchFieldScope;
  regex: boolean;
  caseSensitive: boolean;
  exclude: boolean;
  onlyExpired: boolean;
  excludeExpired: boolean;
  ignoreGroupSearching: boolean;
  onlyFavorites: boolean;
  requireQualityCheck: boolean;
}

export const DEFAULT_SEARCH_OPTIONS: Readonly<LastUsedSearchOptions> = Object.freeze({
  field: "all",
  regex: false,
  caseSensitive: false,
  exclude: false,
  onlyExpired: false,
  excludeExpired: false,
  ignoreGroupSearching: false,
  onlyFavorites: false,
  requireQualityCheck: false,
});

const FIELDS = new Set([
  "all", "title", "username", "url", "notes", "tags", "custom", "uuid", "groupName", "groupPath",
]);

export function normalizeSearchOptions(
  value: unknown,
  fallback: LastUsedSearchOptions = DEFAULT_SEARCH_OPTIONS,
): LastUsedSearchOptions {
  const base =
    fallback === DEFAULT_SEARCH_OPTIONS ? DEFAULT_SEARCH_OPTIONS : normalizeSearchOptions(fallback);
  const source =
    value && typeof value === "object" && !Array.isArray(value)
      ? (value as Record<string, unknown>)
      : {};
  const bool = (key: Exclude<keyof LastUsedSearchOptions, "field">): boolean =>
    typeof source[key] === "boolean" ? (source[key] as boolean) : base[key];
  return {
    field:
      typeof source.field === "string" && FIELDS.has(source.field)
        ? (source.field as SearchFieldScope)
        : base.field,
    regex: bool("regex"),
    caseSensitive: bool("caseSensitive"),
    exclude: bool("exclude"),
    onlyExpired: bool("onlyExpired"),
    excludeExpired: bool("excludeExpired"),
    ignoreGroupSearching: bool("ignoreGroupSearching"),
    onlyFavorites: bool("onlyFavorites"),
    requireQualityCheck: bool("requireQualityCheck"),
  };
}

/** Current view query wins; saved options never automatically activate a filter. */
export function initialSearchQuery(
  current: AdvancedSearchQuery | null,
  saved: LastUsedSearchOptions,
): AdvancedSearchQuery {
  return {
    ...normalizeSearchOptions(current ?? saved),
    text: current?.text ?? "",
    tags: current?.tags ?? "",
  };
}
