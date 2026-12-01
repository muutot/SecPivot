import type { SavedSearch } from "$lib/types/settings";
import type { AdvancedSearchQuery } from "$lib/utils/entry-search";
import { advancedSearchInputError } from "$lib/utils/entry-search";
import { normalizeSearchOptions } from "$lib/utils/advanced-search-options";

/** Snapshot the complete supported query without sharing a mutable scope array. */
export function copySearchProfileQuery(query: AdvancedSearchQuery): AdvancedSearchQuery {
  return { ...normalizeSearchOptions(query), text: query.text, tags: query.tags ?? "" };
}

/** Names are exact and case-sensitive, like KeePass's FindProfileIndex. */
export function saveSearchProfile(
  searches: readonly SavedSearch[],
  draftName: string,
  query: AdvancedSearchQuery,
): SavedSearch[] | null {
  const name = draftName.trim();
  if (!name || name.length > 128 || name.includes("\0") || advancedSearchInputError(query))
    return null;
  const saved = { name, query: copySearchProfileQuery(query) };
  const index = searches.findIndex((search) => search.name === name);
  if (index < 0) return [...searches, saved];
  return searches.map((search, position) => position === index ? saved : search);
}
