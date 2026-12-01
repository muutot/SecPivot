import type { AdvancedSearchQuery, SearchFieldScope } from "$lib/utils/entry-search";
import { SEARCH_FIELD_SCOPES, normalizeSearchFieldSelection } from "$lib/utils/entry-search";

/** Only finite field codes and switches; never contains search text or tags. */
export interface LastUsedSearchOptions {
  field: SearchFieldScope;
  fields?: SearchFieldScope[];
  regex: boolean;
  matchAllTerms: boolean;
  caseSensitive: boolean;
  exclude: boolean;
  onlyExpired: boolean;
  excludeExpired: boolean;
  ignoreGroupSearching: boolean;
  searchInHistory: boolean;
  derefData: boolean;
  onlyFavorites: boolean;
  requireQualityCheck: boolean;
}

export const DEFAULT_SEARCH_OPTIONS: Readonly<LastUsedSearchOptions> = Object.freeze({
  field: "all",
  regex: false,
  matchAllTerms: false,
  caseSensitive: false,
  exclude: false,
  onlyExpired: false,
  excludeExpired: false,
  ignoreGroupSearching: false,
  searchInHistory: false,
  derefData: false,
  onlyFavorites: false,
  requireQualityCheck: false,
});

const FIELDS = new Set<string>(SEARCH_FIELD_SCOPES);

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
  const hasField = typeof source.field === "string" && FIELDS.has(source.field);
  const fields = Object.hasOwn(source, "fields")
    ? normalizeSearchFieldSelection(source.fields)
    : hasField ? undefined : normalizeSearchFieldSelection(base.fields);
  const bool = (key: Exclude<keyof LastUsedSearchOptions, "field" | "fields">): boolean =>
    typeof source[key] === "boolean" ? (source[key] as boolean) : base[key];
  return {
    field:
      hasField
        ? (source.field as SearchFieldScope)
        : base.field,
    ...(fields === undefined ? {} : { fields }),
    regex: bool("regex"),
    matchAllTerms: bool("matchAllTerms"),
    caseSensitive: bool("caseSensitive"),
    exclude: bool("exclude"),
    onlyExpired: bool("onlyExpired"),
    excludeExpired: bool("excludeExpired"),
    ignoreGroupSearching: bool("ignoreGroupSearching"),
    searchInHistory: bool("searchInHistory"),
    derefData: bool("derefData"),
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
