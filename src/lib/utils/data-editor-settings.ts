import type { DataEditorFont } from "$lib/types/settings";
import { localFontFamilyCss, normalizeLocalFontFamily } from "$lib/utils/local-font-family";

export const DEFAULT_DATA_EDITOR_FONT: DataEditorFont = {
  family: "default",
  customFamily: "",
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
  const defaultFamily =
    fallback.family === "default" ||
    fallback.family === "mono" ||
    fallback.family === "sans" ||
    fallback.family === "serif" ||
    fallback.family === "custom"
      ? fallback.family
      : "default";
  const defaultName = normalizeLocalFontFamily(fallback.customFamily) ?? "";
  return {
    family:
      family === "default" ||
      family === "mono" ||
      family === "sans" ||
      family === "serif" ||
      family === "custom"
        ? family
        : defaultFamily,
    customFamily: normalizeLocalFontFamily(value.customFamily) ?? defaultName,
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

/** Preset stacks or one quoted local name; saved input cannot load a font URL. */
export function dataEditorFontFamily(
  family: DataEditorFont["family"],
  customFamily = "",
): string | undefined {
  switch (family) {
    case "mono":
      return "var(--font-mono)";
    case "sans":
      return "system-ui, sans-serif";
    case "serif":
      return 'Georgia, "Times New Roman", serif';
    case "custom":
      return localFontFamilyCss(customFamily);
    default:
      return undefined;
  }
}
