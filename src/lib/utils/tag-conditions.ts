import { parseEditableTags } from "$lib/utils/editable-tags";

/** Positive exact-tag conditions. Quotes preserve spaces and separators;
 * backslashes and leading hyphens are literal, and an open quote runs to EOF. */
export function parseTagConditions(value: string): string[] | null {
  if (value.length > 4096 || value.includes("\0")) return null;
  const tags: string[] = [];
  let pending = "";
  let quoted = false;
  const push = (): void => {
    if (!pending) return;
    tags.push(pending);
    pending = "";
  };
  for (const char of value) {
    if (char === '"') quoted = !quoted;
    else if (!quoted && " \t\r\n,;，".includes(char)) push();
    else pending += char;
    if (tags.length > 128) return null;
  }
  push();
  return tags.length > 128 ? null : tags;
}

/** Native arrays are authoritative, including empty arrays. Legacy display
 * text can recover only editor-separated tags, never lost native boundaries. */
export function tagConditionNames(value: { tagNames?: string[]; tags?: string }): string[] {
  return Array.isArray(value.tagNames)
    ? value.tagNames.filter((tag): tag is string => typeof tag === "string")
    : parseEditableTags(value.tags ?? "");
}
