import type { EntryInput, EntryPatch, VaultEntry } from "$lib/types/vault";

export type EntryInputIconUpdate =
  | { kind: "keep" }
  | { kind: "default" }
  | { kind: "builtIn"; index: number }
  | { kind: "custom"; uuid: string; fallback?: number | null };

/** Browser preview admission; native commands resolve against their own catalog. */
export function resolveEntryInputIcon(
  input: Pick<EntryInput, "icon" | "customIcon" | "customIconFallback">,
  catalog: Record<string, string> | undefined,
): EntryInputIconUpdate {
  if (input.customIcon !== undefined) {
    if (
      input.icon !== undefined ||
      typeof input.customIcon !== "string" ||
      !/^[\da-f]{8}-[\da-f]{4}-[\da-f]{4}-[\da-f]{4}-[\da-f]{12}$/i.test(input.customIcon)
    )
      throw new Error("invalid custom icon selection");
    const uuid = input.customIcon.toLowerCase();
    const matches = Object.entries(catalog ?? {}).filter(([key]) => key.toLowerCase() === uuid);
    if (matches.length !== 1 || typeof matches[0][1] !== "string" || !matches[0][1])
      throw new Error("custom icon not found");
    const fallback = input.customIconFallback;
    if (
      fallback !== undefined &&
      fallback !== null &&
      (!Number.isInteger(fallback) || fallback < 0 || fallback > 68)
    )
      throw new Error("invalid custom icon fallback");
    return { kind: "custom", uuid, ...(fallback !== undefined ? { fallback } : {}) };
  }
  if (input.customIconFallback !== undefined)
    throw new Error("custom icon fallback requires custom icon");
  if (input.icon === undefined) return { kind: "keep" };
  if (input.icon === null) return { kind: "default" };
  if (!Number.isInteger(input.icon) || input.icon < 0 || input.icon > 68)
    throw new Error("invalid built-in icon selection");
  return { kind: "builtIn", index: input.icon };
}

/** Batch custom selection preserves every target's independent fallback. */
export function resolveEntryPatchIcon(
  patch: Pick<EntryPatch, "icon" | "customIcon" | "clearIcon">,
  catalog: Record<string, string> | undefined,
): EntryInputIconUpdate {
  return resolveEntryInputIcon(
    {
      ...(patch.clearIcon ? { icon: null } : patch.icon !== undefined ? { icon: patch.icon } : {}),
      ...(patch.customIcon !== undefined ? { customIcon: patch.customIcon } : {}),
    },
    catalog,
  );
}

export function applyEntryInputIcon(entry: VaultEntry, update: EntryInputIconUpdate): void {
  switch (update.kind) {
    case "keep":
      return;
    case "custom":
      entry.customIcon = update.uuid;
      if (update.fallback === null) delete entry.icon;
      else if (update.fallback !== undefined) entry.icon = update.fallback;
      return;
    case "default":
      delete entry.icon;
      delete entry.customIcon;
      return;
    case "builtIn":
      entry.icon = update.index;
      delete entry.customIcon;
  }
}
