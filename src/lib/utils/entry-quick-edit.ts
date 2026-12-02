/** KeePass quick-edit choices, independent of application theme settings. */
import type { EntryIconSelection } from "$lib/types/vault";

export const ALL_ENTRY_ICON_INDICES: readonly number[] = Object.freeze(
  Array.from({ length: 69 }, (_, index) => index),
);

export interface EntryCustomIconChoice {
  uuid: string;
  url: string;
}
const PNG_DATA_PREFIX = "data:image/png;base64,";
/** Display only bounded native image data, never remote image addresses. */
export function buildEntryCustomIconChoices(icons: unknown): EntryCustomIconChoice[] | null {
  if (!icons || typeof icons !== "object" || Array.isArray(icons)) return null;
  const values = Object.entries(icons);
  if (values.length > 512) return null;
  let total = 0;
  const ids = new Set<string>();
  for (const [uuid, url] of values) {
    if (
      !/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(uuid) ||
      ids.has(uuid.toLowerCase()) ||
      typeof url !== "string" ||
      url.length > 4_194_304 ||
      (total += url.length) > 16_777_216 ||
      !url.startsWith(PNG_DATA_PREFIX) ||
      url.length === PNG_DATA_PREFIX.length ||
      !/^data:image\/png;base64,(?:[\dA-Za-z+/]{4})*(?:[\dA-Za-z+/]{2}==|[\dA-Za-z+/]{3}=)?$/.test(
        url,
      )
    )
      return null;
    ids.add(uuid.toLowerCase());
  }
  return values.sort(([a], [b]) => a.localeCompare(b)).map(([uuid, url]) => ({ uuid, url }));
}

export function sameEntryIcon(a: EntryIconSelection | null, b: EntryIconSelection): boolean {
  return (
    !!a &&
    (a.kind === "builtIn"
      ? b.kind === "builtIn" && a.index === b.index
      : b.kind === "custom" && a.uuid.toLowerCase() === b.uuid.toLowerCase())
  );
}

/** Pinned KeePass AppDefs.NamedEntryColor RGB values. */
export const QUICK_ENTRY_COLORS = Object.freeze([
  { id: "entry-color-standard", label: "entryQuickEdit.colorStandard", color: null },
  { id: "entry-color-red", label: "entryQuickEdit.colorRed", color: "#FFCCCC" },
  { id: "entry-color-green", label: "entryQuickEdit.colorGreen", color: "#CCFFCC" },
  { id: "entry-color-blue", label: "entryQuickEdit.colorBlue", color: "#99CCFF" },
  { id: "entry-color-yellow", label: "entryQuickEdit.colorYellow", color: "#FFFF99" },
] as const);

export function resolveEntryColorAction(id: string): string | null | undefined {
  return QUICK_ENTRY_COLORS.find((value) => value.id === id)?.color;
}

/** Empty selects the standard color; invalid drafts never become a clear action. */
export function parseEntryColorDraft(value: string): string | null | undefined {
  const color = value.trim();
  if (!color) return null;
  return /^#[\da-f]{6}$/i.test(color) ? color.toUpperCase() : undefined;
}
