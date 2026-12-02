import type { VaultGroup } from "$lib/types/vault";
import { tagConditionNames } from "$lib/utils/tag-conditions";

export interface TagView {
  name: string;
  count: number;
}

export interface TagViewIndex {
  tags: readonly TagView[];
  entryIds: ReadonlyMap<string, ReadonlySet<string>>;
}

/** Finite metadata work; an exhausted index never publishes a partial menu. */
export const TAG_VIEW_LIMITS = Object.freeze({
  objects: 2_000_000,
  tags: 512,
  tagsPerList: 4096,
  tagUnits: 4096,
  totalTagUnits: 1_048_576,
  associations: 1_000_000,
});

const indexes = new WeakMap<VaultGroup, TagViewIndex | null>();

/** Current entry and ancestor tags, including empty groups and recycle-bin
 * contents. History contributes no labels or matches. Snapshot identity owns
 * the cache; only public tag metadata and entry IDs are retained. */
export function buildTagViewIndex(root: VaultGroup): TagViewIndex | null {
  if (indexes.has(root)) return indexes.get(root) ?? null;
  const entryIds = new Map<string, Set<string>>();
  const inherited = new Map<string, number>();
  const visited = new Set<VaultGroup>();
  const stack: { group: VaultGroup; leaving?: readonly string[] }[] = [{ group: root }];
  let objects = 0;
  let units = 0;
  let associations = 0;
  let refused = false;
  const readTags = (value: { tagNames?: string[]; tags?: string }): Set<string> => {
    if (Array.isArray(value.tagNames) && value.tagNames.length > TAG_VIEW_LIMITS.tagsPerList) {
      refused = true;
      return new Set();
    }
    // Bound legacy display parsing before it creates a recovered array.
    if (
      !Array.isArray(value.tagNames) &&
      (value.tags?.length ?? 0) > TAG_VIEW_LIMITS.totalTagUnits
    ) {
      refused = true;
      return new Set();
    }
    const tags = tagConditionNames(value);
    if (tags.length > TAG_VIEW_LIMITS.tagsPerList) refused = true;
    const own = new Set<string>();
    for (const name of tags) {
      units += name.length;
      if (name.length > TAG_VIEW_LIMITS.tagUnits || units > TAG_VIEW_LIMITS.totalTagUnits) {
        refused = true;
        break;
      }
      if (!name) continue;
      if (!entryIds.has(name)) entryIds.set(name, new Set());
      if (entryIds.size > TAG_VIEW_LIMITS.tags) {
        refused = true;
        break;
      }
      own.add(name);
    }
    return own;
  };
  while (stack.length && !refused) {
    const frame = stack.pop()!;
    if (frame.leaving) {
      for (const name of frame.leaving) {
        const remaining = (inherited.get(name) ?? 1) - 1;
        if (remaining) inherited.set(name, remaining);
        else inherited.delete(name);
      }
      continue;
    }
    const group = frame.group;
    if (visited.has(group) || ++objects > TAG_VIEW_LIMITS.objects) {
      refused = true;
      break;
    }
    visited.add(group);
    const own = readTags(group);
    if (refused) break;
    for (const name of own) inherited.set(name, (inherited.get(name) ?? 0) + 1);
    for (const entry of group.entries) {
      if (++objects > TAG_VIEW_LIMITS.objects) {
        refused = true;
        break;
      }
      const names = readTags(entry);
      if (refused) break;
      for (const name of inherited.keys()) names.add(name);
      for (const name of names) {
        if (++associations > TAG_VIEW_LIMITS.associations) {
          refused = true;
          break;
        }
        entryIds.get(name)!.add(entry.uuid);
      }
      if (refused) break;
    }
    if (refused || stack.length + group.children.length + 1 > TAG_VIEW_LIMITS.objects) {
      refused = true;
      break;
    }
    stack.push({ group, leaving: [...own] });
    for (let index = group.children.length - 1; index >= 0; index--)
      stack.push({ group: group.children[index] });
  }
  const result: TagViewIndex | null = refused
    ? null
    : {
        tags: [...entryIds].map(([name, ids]) => ({ name, count: ids.size })),
        entryIds,
      };
  indexes.set(root, result);
  return result;
}

export function sortedTagViews(tags: readonly TagView[], locale: string): TagView[] {
  const collator = new Intl.Collator(locale, { numeric: true });
  return [...tags].sort((a, b) => collator.compare(a.name, b.name));
}

/** Keep arbitrary quotes/separators as literal identity, outside query syntax. */
export function tagViewAction(name: string): string {
  return `search-tag:${JSON.stringify(name)}`;
}

export function findTagViewAction(index: TagViewIndex | null, id: string): TagView | null {
  if (!index || !id.startsWith("search-tag:")) return null;
  try {
    const name: unknown = JSON.parse(id.slice("search-tag:".length));
    if (typeof name !== "string" || !name || !index.entryIds.has(name)) return null;
    return index.tags.find((tag) => tag.name === name) ?? null;
  } catch {
    return null;
  }
}
