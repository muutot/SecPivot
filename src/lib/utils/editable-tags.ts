/** Keep browser editing aligned with native serialize::parse_tags.
 * Ordinary interior spaces remain part of a tag; order and duplicates survive. */
export function parseEditableTags(value: string): string[] {
  return value
    .split(/[,;\t，]/)
    .map((tag) => tag.trim())
    .filter(Boolean);
}

/** Canonical existing display representation; absent or cleared text has no tags. */
export function editableTagDisplay(value: string | undefined): string | undefined {
  return value === undefined ? undefined : parseEditableTags(value).join(", ") || undefined;
}
