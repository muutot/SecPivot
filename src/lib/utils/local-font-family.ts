/** Nonsecret local font names; never a CSS declaration, URL or font resource. */
export function normalizeLocalFontFamily(source: unknown): string | undefined {
  if (typeof source !== "string" || source.length > 128) return undefined;
  if (/[\u0000-\u001f\u007f-\u009f\u2028\u2029]/u.test(source)) return undefined;
  for (const scalar of source) {
    const code = scalar.codePointAt(0)!;
    if (code >= 0xd800 && code <= 0xdfff) return undefined;
  }
  return source.trim();
}

export function isLocalFontFamilyName(source: unknown): boolean {
  const name = normalizeLocalFontFamily(source);
  return name !== undefined && name !== "";
}

/** Quote the entire name so punctuation cannot introduce other CSS values. */
export function localFontFamilyCss(source: unknown): string | undefined {
  const name = normalizeLocalFontFamily(source);
  if (!name) return undefined;
  const quoted = name.replaceAll("\\", "\\\\").replaceAll('"', '\\"');
  return `"${quoted}", system-ui, sans-serif`;
}
