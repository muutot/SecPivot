import type { VaultEntry } from "$lib/types/vault";

export type SearchFieldScope =
  "all" | "title" | "username" | "url" | "notes" | "tags" | "custom" | "uuid" |
  "groupName" | "groupPath";

export const SEARCH_FIELD_SCOPES: readonly SearchFieldScope[] = Object.freeze([
  "all", "title", "username", "url", "notes", "tags", "custom", "uuid", "groupName", "groupPath",
]);
const searchFieldScopes = new Set<string>(SEARCH_FIELD_SCOPES);

/** Undefined keeps the legacy exclusive scope; an empty selection is deliberate. */
export function normalizeSearchFieldSelection(value: unknown): SearchFieldScope[] | undefined {
  if (!Array.isArray(value)) return undefined;
  return [...new Set(value.filter((field): field is SearchFieldScope =>
    typeof field === "string" && field !== "all" && searchFieldScopes.has(field),
  ))];
}

/** Public metadata from the candidate entry's actual parent group. */
export interface SearchGroupContext {
  name: string;
  /** KeePass full path: includes root and uses newline separators. */
  path: string;
}

export interface AdvancedSearchQuery {
  /** Text to match; empty disables the text rule. */
  text: string;
  field: SearchFieldScope;
  /** Optional simultaneous public scopes; overrides field when present. */
  fields?: SearchFieldScope[];
  /** Treat `text` as a regular expression (invalid regex matches nothing). */
  regex: boolean;
  /** KeePass CaseSensitive; defaults to case-insensitive matching. */
  caseSensitive?: boolean;
  /** Invert the text rule (exclude matching entries). */
  exclude: boolean;
  /** Keep only expired entries. */
  onlyExpired?: boolean;
  /** KeePass ExcludeExpired; independent of the Quick Find preference. */
  excludeExpired?: boolean;
  /** Inverse of KeePass RespectEntrySearchingDisabled; explicit advanced search only. */
  ignoreGroupSearching?: boolean;
  /** Keep only favorites. */
  onlyFavorites?: boolean;
  /** Require every listed tag (comma/space separated) to be present. */
  tags?: string;
  /** When true, entries with `qualityCheck === false` are excluded. */
  requireQualityCheck?: boolean;
}

export function matchesAdvancedSearch(
  entry: VaultEntry,
  query: AdvancedSearchQuery,
  group?: SearchGroupContext,
): boolean {
  return prepareAdvancedSearch(query).test(entry, group);
}

/** Pre-compiled form of an advanced-search query: compile once, test many
 *  entries. `regex` compiles one pattern with the saved case mode (an invalid
 *  pattern matches nothing); tag lists and the lowered text are prepared up
 *  front so per-entry work stays proportional to the entry, not the query.
 *  Without this, every search keystroke recompiles the pattern once per
 *  entry — the dominant cost on large vaults now that sort keys and search
 *  text are both memoized. */
export interface PreparedAdvancedSearch {
  readonly needsGroupPath: boolean;
  test(entry: VaultEntry, group?: SearchGroupContext): boolean;
}

export function prepareAdvancedSearch(
  query: AdvancedSearchQuery,
  now: number = Date.now(),
): PreparedAdvancedSearch {
  const fields = normalizeSearchFieldSelection(query.fields) ?? [query.field];
  const requiredTags = splitTags(query.tags);
  const text = query.text.trim();
  const caseSensitive = query.caseSensitive === true;
  const onlyExpired = query.onlyExpired === true;
  const excludeExpired = query.excludeExpired === true;
  let pattern: RegExp | null = null;
  let patternInvalid = false;
  if (query.regex && text.length > 0) {
    try {
      pattern = new RegExp(text, caseSensitive ? "" : "i");
    } catch {
      patternInvalid = true;
    }
  }
  const loweredText = text.toLowerCase();
  const matchesText = (value: string): boolean =>
    pattern
      ? pattern.test(value)
      : caseSensitive
        ? value.includes(text)
        : value.toLowerCase().includes(loweredText);
  return {
    needsGroupPath: fields.includes("groupPath"),
    test(entry: VaultEntry, group?: SearchGroupContext): boolean {
      if (onlyExpired || excludeExpired) {
        const expires = entry.expires ? Date.parse(entry.expires) : NaN;
        const expired = Number.isFinite(expires) ? expires <= now : entry.expired === true;
        if (onlyExpired && !expired) return false;
        if (excludeExpired && expired) return false;
      }
      if (query.onlyFavorites && !entry.favorite) return false;
      if (query.requireQualityCheck && entry.qualityCheck === false) return false;
      if (requiredTags.length > 0) {
        const entryTags = splitTags(entry.tags ?? "");
        if (!requiredTags.every((tag) => entryTags.includes(tag))) return false;
      }
      if (text.length === 0) return true;
      if (patternInvalid) return query.exclude;
      // OR independent candidates, then invert once. Never join selected fields,
      // so anchored patterns and phrases cannot cross their boundaries.
      const matched = fields.some((scope) => {
        const fieldValue = entryFieldText(entry, scope, group);
        if (matchesText(fieldValue)) return true;
        if (scope !== "uuid") return false;
        const compactUuid = fieldValue.replaceAll("-", "");
        return /^[0-9a-f]{32}$/i.test(compactUuid) && matchesText(compactUuid.toUpperCase());
      });
      return query.exclude ? !matched : matched;
    },
  };
}

function entryFieldText(
  entry: VaultEntry,
  scope: SearchFieldScope,
  group?: SearchGroupContext,
): string {
  switch (scope) {
    case "groupName":
      return group?.name ?? "";
    case "groupPath":
      return group?.path ?? "";
    case "uuid":
      return entry.uuid ?? "";
    case "title":
      return entry.title ?? "";
    case "username":
      return entry.username ?? "";
    case "url":
      return entry.url ?? "";
    case "notes":
      return entry.notes ?? "";
    case "tags":
      return entry.tags ?? "";
    case "custom":
      return (entry.customFields ?? []).map((f) => `${f.name}:${f.value}`).join(" ");
    case "all":
    default:
      return [
        entry.title,
        entry.username,
        entry.url,
        entry.notes,
        entry.tags,
        ...(entry.customFields ?? []).map((f) => `${f.name}:${f.value}`),
      ]
        .filter(Boolean)
        .join(" ");
  }
}

function splitTags(value: string | undefined): string[] {
  return (value ?? "")
    .split(/[\s,，]+/)
    .map((tag) => tag.trim())
    .filter(Boolean);
}
