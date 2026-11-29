/** Database picker hints only; this never creates or probes a directory. */
export function normalizeDatabaseSaveDirectory(value: unknown): string {
  if (typeof value !== "string" || value.length > 4096 || /[\x00-\x1f\x7f]/.test(value)) return "";
  if (/^[A-Za-z]:[\\/]/.test(value)) return /[<>:"|?*]/.test(value.slice(2)) ? "" : value;
  if (value.startsWith("\\\\") || value.startsWith("//")) {
    const [server, share] = value.slice(2).split(/[\\/]/);
    return Boolean(server && share) &&
      server !== "." &&
      server !== ".." &&
      share !== "." &&
      share !== ".." &&
      !/[<>:"|?*]/.test(value)
      ? value
      : "";
  }
  return value.startsWith("/") ? value : "";
}

export function databaseSaveDefaultPath(directory: unknown, suggestedName: string): string {
  const candidate = suggestedName
    .split(/[\\/]/)
    .pop()
    ?.replace(/[\x00-\x1f\x7f<>:"|?*]/g, "_");
  const name = candidate && candidate !== "." && candidate !== ".." ? candidate : "new-vault.kdbx";
  const location = normalizeDatabaseSaveDirectory(directory);
  if (!location) return name;
  const windows = /^[A-Za-z]:/.test(location) || location.startsWith("\\\\");
  const separator = windows ? "\\" : "/";
  const base = windows ? location.replace(/[\\/]+$/, "") : location.replace(/\/+$/, "");
  return base + separator + name;
}
