/** Pinned KeePass AppDefs.NamedEntryColor RGB values, independent of UI themes. */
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
