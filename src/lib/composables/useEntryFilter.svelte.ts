//! Search/filter pipeline for the main window's entry list: lazy search text
//! memoization per snapshot entry and group-subtree filtering with
//! advanced-query support. Sorting (keys via `columns.svelte.ts`, direction
//! state, favorite-first collation) stays page-side; this composable owns
//! only what turns a subtree + query into the filtered row list.
//!
//! Every input arrives as a getter closure so the `$derived` computation here
//! tracks the page's runes. Extracted from `+page.svelte`.

import type { AdvancedSearchQuery } from "$lib/utils/entry-search";
import { prepareAdvancedSearch, requiresNativeAdvancedSearch } from "$lib/utils/entry-search";
import { buildSearchGroupPathIndex, buildSearchGroupTagIndex } from "$lib/utils/tree";
import type { VaultEntry, VaultGroup, VaultState } from "$lib/types/vault";

export type EntryFilterOptions = {
  /** Active vault snapshot (or `null` when closed). */
  currentVault: () => VaultState | null;
  /** Groups whose entries contribute to the result (selected subtree). */
  selectedSubtree: () => VaultGroup[];
  /** Concrete group selection; null/omitted is the virtual All entries view. */
  selectedGroup?: () => string | null;
  /** Include descendant groups only in ordinary browsing; default off. */
  showEntriesOfSubGroups?: () => boolean;
  /** Free-text query (trimmed downstream). */
  search: () => string;
  /** Structured advanced-search filter, or `null`. */
  advancedQuery: () => AdvancedSearchQuery | null;
  /** Explicit tag view is exclusive; null is inactive and an empty set matches none. */
  tagEntryIds?: () => ReadonlySet<string> | null;
  /** Explicit fixed expiry view is exclusive and already respects searching policy. */
  expiryEntryIds?: () => ReadonlySet<string> | null;
  /** Applies only to nonempty quick search, never ordinary/advanced browsing. */
  quickFindExcludeExpired?: () => boolean;
  /** Native Quick Find only supplies IDs; null selects the public demo filter. */
  quickFindEntryIds?: () => ReadonlySet<string> | null;
  /** Native extensions supply IDs; absent/pending/unsupported always match none. */
  advancedEntryIds?: () => ReadonlySet<string> | null;
};

export type EntryFilter = {
  readonly filteredEntries: { entry: VaultEntry }[];
};

export function useEntryFilter(options: EntryFilterOptions): EntryFilter {
  /** Entry objects are immutable within a vault snapshot, so search text can
   *  be normalized lazily on the first non-empty query and reused for each
   *  following keystroke. Replaced snapshots naturally release old entries. */
  const entrySearchTextCache = new WeakMap<VaultEntry, string>();
  function searchTextFor(entry: VaultEntry): string {
    const cached = entrySearchTextCache.get(entry);
    if (cached !== undefined) return cached;
    const text = [entry.title, entry.username, entry.url, entry.notes, entry.tags]
      .join(" ")
      .toLowerCase();
    entrySearchTextCache.set(entry, text);
    return text;
  }

  const filteredEntries = $derived.by((): { entry: VaultEntry }[] => {
    const snapshot = options.currentVault();
    if (!snapshot) return [];
    const expiryIds = options.expiryEntryIds?.() ?? null;
    if (expiryIds !== null) {
      return options
        .selectedSubtree()
        .flatMap((group) =>
          group.entries.filter((entry) => expiryIds.has(entry.uuid)).map((entry) => ({ entry })),
        );
    }
    const tagIds = options.tagEntryIds?.() ?? null;
    if (tagIds !== null) {
      // KeePass's explicit tag view includes disabled-search and recycle-bin
      // groups. It neither reuses keyword options nor parses a tag as a query.
      return options
        .selectedSubtree()
        .flatMap((group) =>
          group.entries.filter((entry) => tagIds.has(entry.uuid)).map((entry) => ({ entry })),
        );
    }
    const query = options.search().trim().toLowerCase();
    const advancedQuery = options.advancedQuery();
    const nativeAdvanced = advancedQuery && requiresNativeAdvancedSearch(advancedQuery);
    const advancedIds = nativeAdvanced ? options.advancedEntryIds?.() : null;
    if (nativeAdvanced && !advancedIds) return [];
    const nativeIds = query && !advancedQuery ? options.quickFindEntryIds?.() : null;
    const excludeExpired = Boolean(query && !advancedQuery && options.quickFindExcludeExpired?.());
    const now = excludeExpired ? Date.now() : 0;
    const searching = Boolean(query || advancedQuery);
    const subtree = options.selectedSubtree();
    const directGroup =
      !searching && !options.showEntriesOfSubGroups?.() ? options.selectedGroup?.() : null;
    const result: { entry: VaultEntry }[] = [];
    // Compile the advanced query once per derivation, not once per entry.
    const preparedAdvanced =
      advancedQuery && !nativeAdvanced ? prepareAdvancedSearch(advancedQuery) : null;
    const groupPaths = preparedAdvanced?.needsGroupPath
      ? buildSearchGroupPathIndex(snapshot.root)
      : null;
    const groupTags = preparedAdvanced?.needsGroupTags
      ? buildSearchGroupTagIndex(snapshot.root)
      : null;
    for (const group of subtree) {
      if (directGroup && group.uuid !== directGroup) continue;
      // The snapshot resolves inheritance over the whole tree. Scope only
      // selects candidate groups and must not reinterpret explicit settings.
      if (searching && !group.enableSearching && advancedQuery?.ignoreGroupSearching !== true)
        continue;
      const groupContext = preparedAdvanced
        ? {
            name: group.name,
            path: groupPaths?.get(group.uuid) ?? "",
            tags: groupTags?.get(group.uuid),
          }
        : undefined;
      for (const entry of group.entries) {
        if (nativeAdvanced && !advancedIds?.has(entry.uuid)) continue;
        if (excludeExpired) {
          const expires = entry.expires ? Date.parse(entry.expires) : NaN;
          if (Number.isFinite(expires) ? expires <= now : entry.expired === true) continue;
        }
        if (
          query &&
          (nativeIds ? !nativeIds.has(entry.uuid) : !searchTextFor(entry).includes(query))
        )
          continue;
        if (preparedAdvanced && !preparedAdvanced.test(entry, groupContext)) continue;
        result.push({ entry });
      }
    }
    return result;
  });

  return {
    get filteredEntries() {
      return filteredEntries;
    },
  };
}
