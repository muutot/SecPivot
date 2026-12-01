import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime } from "$lib/services/settings";
import type { AdvancedSearchQuery } from "$lib/utils/entry-search";
import { copySearchProfileQuery } from "$lib/utils/search-profiles";

export type NativeSearchValidationError = "regex" | "query" | "unavailable";

/** A syntax-only native check. It cannot resolve fields or open/read a vault. */
export async function validateNativeAdvancedSearch(
  query: AdvancedSearchQuery,
): Promise<NativeSearchValidationError | null> {
  if (!isTauriRuntime()) return "unavailable";
  let timer: ReturnType<typeof setTimeout> | undefined;
  try {
    await Promise.race([
      invoke("validate_advanced_search_query", { query: copySearchProfileQuery(query) }),
      new Promise<never>((_, reject) => {
        timer = setTimeout(() => reject(new Error("ADVANCED_SEARCH_UNAVAILABLE")), 1500);
      }),
    ]);
    return null;
  } catch (error) {
    const message = String(error);
    if (message.includes("ADVANCED_SEARCH_REGEX_INVALID")) return "regex";
    if (
      message.includes("ADVANCED_SEARCH_LIMIT") ||
      message.includes("ADVANCED_SEARCH_INVALID_QUERY")
    )
      return "query";
    return "unavailable";
  } finally {
    if (timer !== undefined) clearTimeout(timer);
  }
}
