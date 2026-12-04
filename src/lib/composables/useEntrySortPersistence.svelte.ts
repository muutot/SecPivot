import { untrack } from "svelte";
import { appSettings } from "$lib/services/settings";
import type { EntryListSorting } from "$lib/types/settings";
import { normalizeEntryListSorting, sameEntryListSorting } from "$lib/utils/entry-list-sorting";

export type EntrySortPersistenceOptions = {
  read: () => EntryListSorting;
  apply: (sorting: EntryListSorting) => void;
};

/** Bind ordinary sort state to settings without publishing startup defaults or stale mirrors. */
export function useEntrySortPersistence(options: EntrySortPersistenceOptions): void {
  let saved = $state.raw<EntryListSorting | null>(null);
  let live = false;
  $effect(() => {
    live = true;
    const unsubscribe = appSettings.subscribe((settings) =>
      untrack(() => {
        if (!live) return;
        const next = normalizeEntryListSorting(settings.general.entryListSorting);
        if (saved && sameEntryListSorting(saved, next)) return;
        saved = next;
        options.apply({ ...next });
      }),
    );
    return () => {
      live = false;
      unsubscribe();
    };
  });
  $effect(() => {
    const current = options.read();
    const baseline = saved;
    if (!live || !baseline) return;
    const next = normalizeEntryListSorting(current, baseline);
    if (!sameEntryListSorting(current, next)) options.apply({ ...next });
    if (!sameEntryListSorting(baseline, next)) appSettings.updateGeneral("entryListSorting", next);
  });
}
