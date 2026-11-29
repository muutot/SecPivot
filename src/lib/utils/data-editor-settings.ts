import type { DataEditorFont } from "$lib/types/settings";

export const DEFAULT_DATA_EDITOR_FONT: DataEditorFont = {
  family: "default",
  size: 0,
  bold: false,
  italic: false,
};

export function normalizeDataEditorFont(
  source: unknown,
  fallback: DataEditorFont = DEFAULT_DATA_EDITOR_FONT,
): DataEditorFont {
  const value =
    source && typeof source === "object" && !Array.isArray(source)
      ? (source as Partial<DataEditorFont>)
      : {};
  const family = value.family;
  const size = value.size;
  return {
    family:
      family === "default" || family === "mono" || family === "sans" || family === "serif"
        ? family
        : fallback.family,
    size:
      typeof size === "number" &&
      Number.isInteger(size) &&
      (size === 0 || (size >= 8 && size <= 32))
        ? size
        : fallback.size,
    bold: typeof value.bold === "boolean" ? value.bold : fallback.bold,
    italic: typeof value.italic === "boolean" ? value.italic : fallback.italic,
  };
}

/** Only code-owned CSS values reach the preview; no stored arbitrary CSS/font URL. */
export function dataEditorFontFamily(family: DataEditorFont["family"]): string | undefined {
  switch (family) {
    case "mono":
      return "var(--font-mono)";
    case "sans":
      return "system-ui, sans-serif";
    case "serif":
      return 'Georgia, "Times New Roman", serif';
    default:
      return undefined;
  }
}
