/** KeePass FilterFileName substitutions plus native icon-export bounds. */
export function customIconFileStem(name: string, fallback: string): string {
  const encoder = new TextEncoder();
  let stem = "";
  let bytes = 0;
  for (let ch of name) {
    if (ch.codePointAt(0)! < 32 || /["*:?]/.test(ch)) continue;
    if (ch === "/" || ch === "\\" || ch === "|") ch = "-";
    else if (ch === "<") ch = "(";
    else if (ch === ">") ch = ")";
    const length = encoder.encode(ch).byteLength;
    if (bytes + length > 160) break;
    bytes += length;
    stem += ch;
  }
  stem = stem.replace(/[ .]+$/, "");
  if (!stem) return fallback === "Export" ? "Export" : customIconFileStem(fallback, "Export");
  if (/^(?:CON|PRN|AUX|NUL|(?:COM|LPT)[1-9¹²³])$/i.test(stem.split(".")[0])) stem = `_${stem}`;
  return stem;
}
