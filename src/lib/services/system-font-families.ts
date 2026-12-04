import { invoke } from "@tauri-apps/api/core";
import { isMobile, isTauriRuntime } from "$lib/services/settings";
import { normalizeLocalFontFamily } from "$lib/utils/local-font-family";

export const SYSTEM_FONT_FAMILY_LIMIT = 4096;

/** Visibility hint only; the native result remains authoritative. */
export function getSystemFontFamiliesSupport(): boolean {
  return (
    isTauriRuntime() &&
    !isMobile() &&
    typeof navigator !== "undefined" &&
    /Windows|Win32|Win64/i.test(`${navigator.userAgent} ${navigator.platform}`)
  );
}

/** Admit the whole names-only catalog; never publish a truncated/invalid list. */
export function normalizeSystemFontFamilies(source: unknown): readonly string[] | null {
  if (source === null) return null;
  if (!Array.isArray(source) || source.length > SYSTEM_FONT_FAMILY_LIMIT) {
    throw new Error("Invalid installed font catalog");
  }
  const names = new Set<string>();
  for (const item of source) {
    const name = normalizeLocalFontFamily(item);
    if (!name || name.startsWith("@")) throw new Error("Invalid installed font catalog");
    names.add(name);
  }
  return Object.freeze([...names].sort());
}

/** Read names on explicit use only; no font files, network or persistent cache. */
export async function loadSystemFontFamilies(): Promise<readonly string[] | null> {
  if (!getSystemFontFamiliesSupport()) return null;
  return normalizeSystemFontFamilies(await invoke<unknown>("list_system_font_families"));
}
