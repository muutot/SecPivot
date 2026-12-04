import type { FontSizeUnit } from "$lib/types/settings";

export function normalizeFontSizeUnit(
  source: unknown,
  fallback: FontSizeUnit = "px",
): FontSizeUnit {
  return source === "px" || source === "pt" ? source : fallback === "pt" ? "pt" : "px";
}

/** Pixels retain their integer contract; points support fractional local sizes. */
export function isValidFontSize(source: unknown, unit: FontSizeUnit, maxPixels: number): boolean {
  if (typeof source !== "number" || !Number.isFinite(source)) return false;
  if (!Number.isInteger(maxPixels) || maxPixels < 8 || maxPixels > 32) return false;
  if (unit !== "px" && unit !== "pt") return false;
  if (source === 0) return true;
  return unit === "pt"
    ? source >= 6 && source <= maxPixels * 0.75
    : Number.isInteger(source) && source >= 8 && source <= maxPixels;
}

export function fontSizeInPixels(size: number, unit: FontSizeUnit): number {
  if (!isValidFontSize(size, unit, 32)) return 0;
  return unit === "pt" ? (size * 4) / 3 : size;
}

/** Only validated numbers and the two code-owned units reach CSS. */
export function fontSizeCss(size: number, unit: FontSizeUnit): string | undefined {
  return size !== 0 && isValidFontSize(size, unit, 32) ? `${size}${unit}` : undefined;
}

export function convertFontSizeUnit(
  size: number,
  from: FontSizeUnit,
  to: FontSizeUnit,
  maxPixels: number,
): number {
  if (!isValidFontSize(size, from, maxPixels) || (to !== "px" && to !== "pt")) return 0;
  if (size === 0 || from === to) return size;
  if (to === "pt") return size * 0.75;
  return Math.min(maxPixels, Math.max(8, Math.round(fontSizeInPixels(size, from))));
}

/** Explicit Apply accepts a plain decimal, including 0 as the inherited size. */
export function parsePointFontSize(source: unknown, maxPixels: number): number | undefined {
  if (typeof source !== "string" || source.length > 32) return undefined;
  if (/[\u0000-\u001f\u007f-\u009f\u2028\u2029]/u.test(source)) return undefined;
  const text = source.trim();
  if (!/^(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)$/u.test(text)) return undefined;
  const size = Number(text);
  return isValidFontSize(size, "pt", maxPixels) ? size : undefined;
}
