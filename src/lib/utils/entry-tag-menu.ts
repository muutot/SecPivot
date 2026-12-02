import type { VaultEntry, EntryTagOperation } from "$lib/types/vault";
import type { TagView } from "$lib/utils/tag-views";
import { tagConditionNames } from "$lib/utils/tag-conditions";
import { parseEditableTags } from "$lib/utils/editable-tags";

export interface EntryTagMenuModel {
  tags: readonly TagView[];
  ownedBySome: ReadonlySet<string>;
  ownedByAll: ReadonlySet<string>;
}

export function canAddLiteralTag(name: string): boolean {
  return !!name && name.length <= 4096 && name.trim() === name && !/[\0,;\t]/.test(name);
}

/** Whole-database discovery, but only selected entries' own tags grant removal. */
export function buildEntryTagMenuModel(
  tags: readonly TagView[] | null,
  entries: readonly VaultEntry[],
): EntryTagMenuModel | null {
  if (!tags || tags.length > 512 || !entries.length || entries.length > 10_000) return null;
  const counts = new Map<string, number>();
  const seen = new Set<string>();
  let units = 0;
  let associations = 0;
  for (const entry of entries) {
    if (seen.has(entry.uuid)) continue;
    seen.add(entry.uuid);
    if (Array.isArray(entry.tagNames) && entry.tagNames.length > 4096) return null;
    if (!Array.isArray(entry.tagNames) && (entry.tags?.length ?? 0) > 1_048_576) return null;
    const names = tagConditionNames(entry);
    if (names.length > 4096) return null;
    const own = new Set<string>();
    for (const name of names) {
      units += name.length;
      if (name.length > 4096 || units > 1_048_576 || ++associations > 1_000_000) return null;
      if (name) own.add(name);
    }
    for (const name of own) counts.set(name, (counts.get(name) ?? 0) + 1);
  }
  return {
    tags,
    ownedBySome: new Set(counts.keys()),
    ownedByAll: new Set(
      [...counts].filter(([, count]) => count === seen.size).map(([name]) => name),
    ),
  };
}

export function entryTagAction(operation: EntryTagOperation, name: string): string {
  return `entry-tag-${operation}:${JSON.stringify(name)}`;
}

export function resolveEntryTagAction(
  model: EntryTagMenuModel | null,
  id: string,
): { operation: EntryTagOperation; name: string } | null {
  if (!model) return null;
  const operation = id.startsWith("entry-tag-add:")
    ? "add"
    : id.startsWith("entry-tag-remove:")
      ? "remove"
      : null;
  if (!operation) return null;
  try {
    const name: unknown = JSON.parse(id.slice(`entry-tag-${operation}:`.length));
    if (typeof name !== "string" || !model.tags.some((tag) => tag.name === name)) return null;
    if (
      operation === "add"
        ? !canAddLiteralTag(name) || model.ownedByAll.has(name)
        : !model.ownedBySome.has(name)
    )
      return null;
    return { operation, name };
  } catch {
    return null;
  }
}

/** New Tag accepts the editor's explicit separator conveniences; no query syntax. */
export function parseNewEntryTags(value: string): string[] | null {
  if (value.length > 4096 || /[\0\r\n]/.test(value)) return null;
  const tags = [...new Set(parseEditableTags(value))];
  return !tags.length || tags.length > 128 || tags.some((tag) => !canAddLiteralTag(tag))
    ? null
    : tags;
}
