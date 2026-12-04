import type { DataEditorFont } from "$lib/types/settings";
import { localFontFamilyCss, normalizeLocalFontFamily } from "$lib/utils/local-font-family";
import { isValidFontSize, normalizeFontSizeUnit } from "$lib/utils/font-size";

export const DEFAULT_DATA_EDITOR_FONT: DataEditorFont = {
  family: "default",
  customFamily: "",
  size: 0,
  sizeUnit: "px",
  bold: false,
  italic: false,
  underline: false,
  strikeout: false,
};

type FontPresentation = Pick<
  DataEditorFont,
  "family" | "customFamily" | "size" | "sizeUnit" | "bold" | "italic"
>;

/** Common family/size/weight fields; each font normalizes its own decoration flags. */
export function normalizeFontPresentation(
  source: unknown,
  fallback: FontPresentation = DEFAULT_DATA_EDITOR_FONT,
): FontPresentation {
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
  const defaultUnit = normalizeFontSizeUnit(fallback.sizeUnit);
  const defaultSize = isValidFontSize(fallback.size, defaultUnit, 32) ? fallback.size : 0;
  const unit = normalizeFontSizeUnit(value.sizeUnit, defaultUnit);
  const validSize = isValidFontSize(size, unit, 32);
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
    size: validSize ? size! : defaultSize,
    sizeUnit: validSize ? unit : defaultUnit,
    bold: typeof value.bold === "boolean" ? value.bold : fallback.bold === true,
    italic: typeof value.italic === "boolean" ? value.italic : fallback.italic === true,
  };
}

export function normalizeDataEditorFont(
  source: unknown,
  fallback: DataEditorFont = DEFAULT_DATA_EDITOR_FONT,
): DataEditorFont {
  const value =
    source && typeof source === "object" && !Array.isArray(source)
      ? (source as Partial<DataEditorFont>)
      : {};
  return {
    ...normalizeFontPresentation(source, fallback),
    underline: typeof value.underline === "boolean" ? value.underline : fallback.underline === true,
    strikeout: typeof value.strikeout === "boolean" ? value.strikeout : fallback.strikeout === true,
  };
}

/** Only code-owned style keywords reach the text preview. */
export function dataEditorTextDecoration(
  font: Pick<DataEditorFont, "underline" | "strikeout">,
): string {
  if (font.underline === true && font.strikeout === true) return "underline line-through";
  if (font.underline === true) return "underline";
  return font.strikeout === true ? "line-through" : "none";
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
