import type { Language, SavedSearch } from "$lib/types/settings";
import type { AdvancedSearchQuery } from "$lib/utils/entry-search";
import { advancedSearchInputError } from "$lib/utils/entry-search";
import { normalizeSearchOptions } from "$lib/utils/advanced-search-options";

/** Search range is transient page state, never part of a persisted profile. */
export type SearchProfileRange = "current" | "database" | "selectedGroup";
export type SearchProfileCommand =
  "run" | "open" | "findDatabase" | "findGroup" | "openDatabase" | "openGroup";

/** Snapshot the complete supported query without sharing a mutable scope array. */
export function copySearchProfileQuery(query: AdvancedSearchQuery): AdvancedSearchQuery {
  return { ...normalizeSearchOptions(query), text: query.text, tags: query.tags ?? "" };
}

/** Sort display copies naturally; persisted order and exact identities stay intact. */
export function sortedSearchProfiles(
  searches: readonly SavedSearch[],
  locale: Language,
): SavedSearch[] {
  const collator = new Intl.Collator(locale, { numeric: true, sensitivity: "base" });
  return [...searches].sort(
    (left, right) =>
      collator.compare(left.name, right.name) ||
      (left.name < right.name ? -1 : left.name > right.name ? 1 : 0),
  );
}

/** Menu actions bind the exact name, never a shifting array position. */
export function searchProfileAction(name: string, action: SearchProfileCommand): string {
  // Names from legacy JSON can include lone UTF-16 surrogates. JSON retains
  // their exact identity without encodeURIComponent's URIError boundary.
  return `search-profile-${action}:${JSON.stringify(name)}`;
}

export function findSearchProfileAction(
  searches: readonly SavedSearch[],
  id: string,
): {
  action: SearchProfileCommand;
  profile: SavedSearch;
} | null {
  for (const action of [
    "run",
    "open",
    "findDatabase",
    "findGroup",
    "openDatabase",
    "openGroup",
  ] as const) {
    if (!id.startsWith(`search-profile-${action}:`)) continue;
    const profile = searches.find((search) => searchProfileAction(search.name, action) === id);
    return profile ? { action, profile } : null;
  }
  return null;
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
  return searches.map((search, position) => (position === index ? saved : search));
}
