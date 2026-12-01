import type { VaultEntry } from "$lib/types/vault";
import { parseTagConditions, tagConditionNames } from "$lib/utils/tag-conditions";

export type SearchFieldScope =
  | "all"
  | "title"
  | "username"
  | "url"
  | "notes"
  | "tags"
  | "custom"
  | "uuid"
  | "groupName"
  | "groupPath"
  | "fieldNames"
  | "password";

export const SEARCH_FIELD_SCOPES: readonly SearchFieldScope[] = Object.freeze([
  "all",
  "title",
  "username",
  "url",
  "notes",
  "tags",
  "custom",
  "uuid",
  "groupName",
  "groupPath",
  "fieldNames",
  "password",
]);
const searchFieldScopes = new Set<string>(SEARCH_FIELD_SCOPES);
export const DEFAULT_PUBLIC_SEARCH_FIELDS: readonly SearchFieldScope[] = Object.freeze([
  "title",
  "username",
  "url",
  "notes",
  "tags",
  "custom",
]);

/** Undefined keeps the legacy exclusive scope; an empty selection is deliberate. */
export function normalizeSearchFieldSelection(value: unknown): SearchFieldScope[] | undefined {
  if (!Array.isArray(value)) return undefined;
  return [
    ...new Set(
      value.filter(
        (field): field is SearchFieldScope =>
          typeof field === "string" && field !== "all" && searchFieldScopes.has(field),
      ),
    ),
  ];
}

export interface AdvancedSearchTerm {
  text: string;
  negative: boolean;
}

/** KeePass simple-term separators/quotes, bounded for interactive public search. */
export function parseAdvancedSearchTerms(value: string): AdvancedSearchTerm[] | null {
  if (value.length > 4096 || value.includes("\0")) return null;
  const terms: AdvancedSearchTerm[] = [];
  let text = "";
  let quoted = false;
  const push = (): void => {
    if (!text) return;
    const negative = text.length >= 2 && text.startsWith("-");
    terms.push({ text: negative ? text.slice(1) : text, negative });
    text = "";
  };
  for (const char of value) {
    if (char === '"') quoted = !quoted;
    else if (!quoted && (char === " " || char === "\t" || char === "\r" || char === "\n")) push();
    else text += char;
    if (terms.length > 128) return null;
  }
  push();
  return terms.length > 128 ? null : terms;
}

/** Public metadata from the candidate entry's actual parent group. */
export interface SearchGroupContext {
  name: string;
  /** KeePass full path: includes root and uses newline separators. */
  path: string;
  /** Individual tags of the parent group and its ancestors. */
  tags?: readonly string[];
}

export interface AdvancedSearchQuery {
  /** Text to match; empty disables the text rule. */
  text: string;
  field: SearchFieldScope;
  /** Optional simultaneous public scopes; overrides field when present. */
  fields?: SearchFieldScope[];
  /** Treat `text` as a regular expression (invalid regex matches nothing). */
  regex: boolean;
  /** Opt-in KeePass simple terms; regex always keeps its whole-pattern behavior. */
  matchAllTerms?: boolean;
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
  /** Native session-only history values; never read from the masked snapshot. */
  searchInHistory?: boolean;
  /** Read-only native standard/custom/URL/REF expansion, including indirect passwords. */
  derefData?: boolean;
  /** Keep only favorites. */
  onlyFavorites?: boolean;
  /** Require every exact own tag; quotes preserve multiword tags and separators. */
  tags?: string;
  /** When true, entries with `qualityCheck === false` are excluded. */
  requireQualityCheck?: boolean;
}

/** Extensions require native matching even for an empty keyword. */
export function requiresNativeAdvancedSearch(query: AdvancedSearchQuery): boolean {
  return (
    query.searchInHistory === true ||
    query.derefData === true ||
    (normalizeSearchFieldSelection(query.fields) ?? [query.field]).includes("password")
  );
}

export type AdvancedSearchInputError = "limit" | "terms" | "tags" | "regex";

/** Validate the draft before Apply; native regex has an additional engine gate. */
export function advancedSearchInputError(
  query: Pick<AdvancedSearchQuery, "text" | "tags" | "regex" | "matchAllTerms" | "caseSensitive">,
): AdvancedSearchInputError | null {
  const tags = query.tags ?? "";
  if (
    query.text.length > 4096 ||
    query.text.includes("\0") ||
    tags.length > 4096 ||
    tags.includes("\0")
  )
    return "limit";
  if (parseTagConditions(tags) === null) return "tags";
  if (query.matchAllTerms === true && !query.regex && parseAdvancedSearchTerms(query.text) === null)
    return "terms";
  if (query.regex && query.text.trim()) {
    try {
      new RegExp(query.text.trim(), query.caseSensitive === true ? "" : "i");
    } catch {
      return "regex";
    }
  }
  return null;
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
  readonly needsGroupTags: boolean;
  test(entry: VaultEntry, group?: SearchGroupContext): boolean;
}

export function prepareAdvancedSearch(
  query: AdvancedSearchQuery,
  now: number = Date.now(),
): PreparedAdvancedSearch {
  const useTerms = query.matchAllTerms === true && !query.regex;
  const nativeOnly = requiresNativeAdvancedSearch(query);
  const inputLimitInvalid =
    query.text.length > 4096 ||
    query.text.includes("\0") ||
    (query.tags ?? "").length > 4096 ||
    (query.tags ?? "").includes("\0");
  const fields: readonly SearchFieldScope[] =
    normalizeSearchFieldSelection(query.fields) ??
    (useTerms && query.field === "all" ? DEFAULT_PUBLIC_SEARCH_FIELDS : [query.field]);
  const parsedTerms = useTerms ? parseAdvancedSearchTerms(query.text) : null;
  const requiredTags = parseTagConditions(query.tags ?? "");
  const text = query.text.trim();
  const caseSensitive = query.caseSensitive === true;
  const terms = parsedTerms
    ?.map((term) => ({
      ...term,
      text: caseSensitive ? term.text : term.text.toLowerCase(),
    }))
    .sort((left, right) => right.text.length - left.text.length);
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
    needsGroupTags: fields.includes("tags"),
    test(entry: VaultEntry, group?: SearchGroupContext): boolean {
      // Unsupported preview must fail closed, including an inverted query.
      if (nativeOnly) return false;
      if (inputLimitInvalid || patternInvalid || requiredTags === null) return false;
      if (onlyExpired || excludeExpired) {
        const expires = entry.expires ? Date.parse(entry.expires) : NaN;
        const expired = Number.isFinite(expires) ? expires <= now : entry.expired === true;
        if (onlyExpired && !expired) return false;
        if (excludeExpired && expired) return false;
      }
      if (query.onlyFavorites && !entry.favorite) return false;
      if (query.requireQualityCheck && entry.qualityCheck === false) return false;
      if (requiredTags.length > 0) {
        const entryTags = new Set(tagConditionNames(entry));
        if (!requiredTags.every((tag) => entryTags.has(tag))) return false;
      }
      if (useTerms) {
        if (!terms) return false; // Budget/invalid-input refusal is never inverted.
        if (terms.length === 0) return true;
        const candidates: string[] = [];
        for (const scope of fields) {
          for (const value of entryFieldCandidates(entry, scope, group)) {
            candidates.push(caseSensitive ? value : value.toLowerCase());
          }
        }
        const matched = terms.every(
          (term) => candidates.some((value) => value.includes(term.text)) !== term.negative,
        );
        return query.exclude ? !matched : matched;
      }
      if (text.length === 0) return true;
      // OR independent candidates, then invert once. Never join selected fields,
      // so anchored patterns and phrases cannot cross their boundaries.
      const matched = fields.some((scope) =>
        entryFieldCandidates(entry, scope, group).some(matchesText),
      );
      return query.exclude ? !matched : matched;
    },
  };
}

/** Keep native tag boundaries and normalize search copies like KeePass tags. */
export function searchTagNames(value: { tagNames?: string[]; tags?: string }): string[] {
  const source = Array.isArray(value.tagNames)
    ? value.tagNames.filter((tag): tag is string => typeof tag === "string")
    : (value.tags ?? "").split(/[,，]+/);
  return [...new Set(source.map((tag) => tag.trim().replace(/[,;]/g, ".")).filter(Boolean))];
}

/** Explicit scopes match independent values, including anchored patterns. */
function entryFieldCandidates(
  entry: VaultEntry,
  scope: SearchFieldScope,
  group?: SearchGroupContext,
): string[] {
  if (scope === "fieldNames") return entryStringFieldNames(entry);
  if (scope === "tags") return [...searchTagNames(entry), ...(group?.tags ?? [])];
  if (scope === "custom") {
    return (entry.customFields ?? [])
      .filter(
        (field) =>
          field.protected !== true &&
          !entry.linkedFields?.links.some((link) => link.name === field.name),
      )
      .map((field) => field.value);
  }
  const value = entryFieldText(entry, scope, group);
  if (scope !== "uuid") return [value];
  const compact = value.replaceAll("-", "");
  return /^[0-9a-f]{32}$/i.test(compact) ? [value, compact.toUpperCase()] : [value];
}

/** Legacy browser snapshots can only infer names of their existing public keys. */
function entryStringFieldNames(entry: VaultEntry): string[] {
  if (Array.isArray(entry.stringFieldNames)) {
    return entry.stringFieldNames.filter((name): name is string => typeof name === "string");
  }
  const names = [
    ...(Object.hasOwn(entry, "title") ? ["Title"] : []),
    ...(Object.hasOwn(entry, "username") ? ["UserName"] : []),
    ...(Object.hasOwn(entry, "password") ? ["Password"] : []),
    ...(Object.hasOwn(entry, "url") ? ["URL"] : []),
    ...(Object.hasOwn(entry, "notes") ? ["Notes"] : []),
    ...(entry.customFields ?? [])
      .map((field) => field.name)
      .filter((name) => typeof name === "string" && name.length > 0),
  ];
  return [...new Set(names)];
}

function entryFieldText(
  entry: VaultEntry,
  scope: SearchFieldScope,
  group?: SearchGroupContext,
): string {
  switch (scope) {
    case "password":
      return "";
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

