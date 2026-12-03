import type { Language, SavedSearch } from "$lib/types/settings";
import type { VaultGroup } from "$lib/types/vault";
import type { I18nKey } from "$lib/i18n";
import { advancedSearchInputError, requiresNativeAdvancedSearch } from "$lib/utils/entry-search";
import {
  copySearchProfileQuery,
  searchProfileAction,
  sortedSearchProfiles,
} from "$lib/utils/search-profiles";

export interface GroupSearchAction {
  id: string;
  range: "database" | "selectedGroup";
  open: boolean;
  profile: SavedSearch | null;
  disabled: boolean;
}

export interface GroupSearchContext {
  root: VaultGroup;
  /** Raw immutable settings publication, compared at the appSettings boundary. */
  sourceProfiles: readonly SavedSearch[];
  locale: Language;
  nativeAvailable: boolean;
  profiles: readonly {
    name: string;
    leaves: readonly {
      id: string;
      label: I18nKey;
      icon: "search" | "sliders";
      disabled: boolean;
      separatorBefore: boolean;
    }[];
  }[];
  actions: ReadonlyMap<string, GroupSearchAction>;
  profilesUnavailable: boolean;
}

/** Only fixed search commands are admitted; names are JSON-encoded exact identities. */
export function buildGroupSearchContext(
  root: VaultGroup,
  sourceProfiles: readonly SavedSearch[],
  locale: Language,
  nativeAvailable = true,
): GroupSearchContext {
  const actions = new Map<string, GroupSearchAction>([
    [
      "find-in-group",
      {
        id: "find-in-group",
        range: "selectedGroup",
        open: true,
        profile: null,
        disabled: false,
      },
    ],
  ]);
  const context: GroupSearchContext = {
    root,
    sourceProfiles,
    locale,
    nativeAvailable,
    profiles: [],
    actions,
    profilesUnavailable: false,
  };
  // A rejected profile catalog leaves the independent Find command available.
  if (!Array.isArray(sourceProfiles) || sourceProfiles.length > 1_000)
    return { ...context, profilesUnavailable: true };
  const copied: SavedSearch[] = [];
  const names = new Set<string>();
  let bytes = 0;
  try {
    for (let position = 0; position < sourceProfiles.length; position += 1) {
      const profile = sourceProfiles[position];
      if (
        !(position in sourceProfiles) ||
        !profile ||
        typeof profile.name !== "string" ||
        !profile.name ||
        profile.name.length > 4_096 ||
        profile.name.includes("\0") ||
        names.has(profile.name) ||
        !profile.query ||
        typeof profile.query !== "object" ||
        typeof profile.query.text !== "string" ||
        (profile.query.tags !== undefined && typeof profile.query.tags !== "string")
      )
        return { ...context, profilesUnavailable: true };
      const query = copySearchProfileQuery(profile.query);
      const snapshot = { name: profile.name, query };
      const encoded = JSON.stringify(snapshot);
      if (encoded.length > 1_048_576) return { ...context, profilesUnavailable: true };
      bytes += new TextEncoder().encode(encoded).byteLength;
      if (bytes > 1_048_576) return { ...context, profilesUnavailable: true };
      names.add(profile.name);
      copied.push(snapshot);
    }
    const profiles = sortedSearchProfiles(copied, locale).map((profile) => ({
      name: profile.name,
      leaves: (["findDatabase", "findGroup", "openDatabase", "openGroup"] as const).map(
        (command) => {
          const id = searchProfileAction(profile.name, command);
          const open = command === "openDatabase" || command === "openGroup";
          const range =
            command === "findGroup" || command === "openGroup" ? "selectedGroup" : "database";
          const disabled =
            !open &&
            (Boolean(advancedSearchInputError(profile.query)) ||
              (!nativeAvailable && requiresNativeAdvancedSearch(profile.query)));
          actions.set(id, { id, range, open, profile, disabled });
          return {
            id,
            label: `search.${command}` as I18nKey,
            icon: open ? ("sliders" as const) : ("search" as const),
            disabled,
            separatorBefore: command === "openDatabase",
          };
        },
      ),
    }));
    return { ...context, profiles };
  } catch {
    // No partially admitted dynamic commands survive a malformed catalog.
    for (const id of actions.keys()) if (id !== "find-in-group") actions.delete(id);
    return { ...context, profilesUnavailable: true };
  }
}

export function resolveGroupSearchAction(
  context: GroupSearchContext | null,
  id: string,
): GroupSearchAction | null {
  const action = context?.actions.get(id);
  if (!action || action.disabled) return null;
  return {
    ...action,
    profile: action.profile
      ? { name: action.profile.name, query: copySearchProfileQuery(action.profile.query) }
      : null,
  };
}
