import type { DisplayFont } from "$lib/types/settings";
import { dataEditorFontFamily, normalizeFontPresentation } from "$lib/utils/data-editor-settings";
import { fontSizeCss, fontSizeInPixels, isValidFontSize } from "$lib/utils/font-size";

export const DEFAULT_DISPLAY_FONT: DisplayFont = {
  enabled: false,
  family: "default",
  customFamily: "",
  size: 0,
  sizeUnit: "px",
  bold: false,
  italic: false,
};

export function normalizeDisplayFont(
  source: unknown,
  fallback: DisplayFont = DEFAULT_DISPLAY_FONT,
): DisplayFont {
  const value =
    source && typeof source === "object" && !Array.isArray(source)
      ? (source as Partial<DisplayFont>)
      : {};
  const saved = normalizeFontPresentation(fallback, DEFAULT_DISPLAY_FONT);
  const defaultFont: DisplayFont = {
    ...saved,
    size: isValidFontSize(saved.size, saved.sizeUnit, 20) ? saved.size : 0,
    enabled: typeof fallback.enabled === "boolean" ? fallback.enabled : false,
  };
  const font = normalizeFontPresentation(value, defaultFont);
  const validSize = isValidFontSize(font.size, font.sizeUnit, 20);
  return {
    ...font,
    size: validSize ? font.size : defaultFont.size,
    sizeUnit: validSize ? font.sizeUnit : defaultFont.sizeUnit,
    enabled: typeof value.enabled === "boolean" ? value.enabled : defaultFont.enabled,
  };
}

/** Family values are preset stacks or a quoted local name; no font resource loads. */
export const displayFontFamily = dataEditorFontFamily;

/** Apply nonsecret presentation settings and remove every disabled override. */
export function applyDisplayFonts(
  root: HTMLElement,
  standard: DisplayFont,
  password: DisplayFont,
  baseSize: number,
): number {
  standard = normalizeDisplayFont(standard);
  password = normalizeDisplayFont(password);
  const fallbackSize =
    Number.isInteger(baseSize) && baseSize >= 11 && baseSize <= 20 ? baseSize : 14;
  const size = standard.enabled && standard.size > 0
    ? fontSizeInPixels(standard.size, standard.sizeUnit)
    : fallbackSize;
  const set = (key: string, value: string | undefined): void => {
    if (value === undefined) root.style.removeProperty(key);
    else root.style.setProperty(key, value);
  };
  set(
    "--font-standard",
    standard.enabled ? displayFontFamily(standard.family, standard.customFamily) : undefined,
  );
  root.style.fontWeight = standard.enabled ? (standard.bold ? "700" : "400") : "";
  root.style.fontStyle = standard.enabled ? (standard.italic ? "italic" : "normal") : "";
  root.dataset.passwordFont = String(password.enabled);
  set(
    "--font-password",
    password.enabled ? displayFontFamily(password.family, password.customFamily) : undefined,
  );
  set(
    "--font-password-size",
    password.enabled ? fontSizeCss(password.size, password.sizeUnit) ?? `${size}px` : undefined,
  );
  set("--font-password-weight", password.enabled ? (password.bold ? "700" : "400") : undefined);
  set(
    "--font-password-style",
    password.enabled ? (password.italic ? "italic" : "normal") : undefined,
  );
  return size;
}
