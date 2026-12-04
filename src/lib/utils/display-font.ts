import type { DisplayFont } from "$lib/types/settings";
import { dataEditorFontFamily, normalizeDataEditorFont } from "$lib/utils/data-editor-settings";

export const DEFAULT_DISPLAY_FONT: DisplayFont = {
  enabled: false,
  family: "default",
  customFamily: "",
  size: 0,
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
  const saved = normalizeDataEditorFont(fallback, DEFAULT_DISPLAY_FONT);
  const defaultFont: DisplayFont = {
    ...saved,
    size: saved.size <= 20 ? saved.size : 0,
    enabled: typeof fallback.enabled === "boolean" ? fallback.enabled : false,
  };
  const font = normalizeDataEditorFont(value, defaultFont);
  return {
    ...font,
    size: font.size <= 20 ? font.size : defaultFont.size,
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
  const size = standard.enabled && standard.size > 0 ? standard.size : fallbackSize;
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
  set("--font-password-size", password.enabled ? `${password.size || size}px` : undefined);
  set("--font-password-weight", password.enabled ? (password.bold ? "700" : "400") : undefined);
  set(
    "--font-password-style",
    password.enabled ? (password.italic ? "italic" : "normal") : undefined,
  );
  return size;
}
