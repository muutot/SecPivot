import type { ContextMenuItem } from "$lib/components/ContextMenu.svelte";
import { advancedAutoTypeOtpKind, advancedAutoTypeSequence } from "$lib/utils/autotype-commands";

/** Fixed action paths; a parent or similarly named arbitrary ID is never executable. */
export function entryGroupedMenuPath(id: string): readonly string[] | null {
  if (["copy-username", "copy-password", "copy-url"].includes(id)) {
    return ["entry-copy-values", id];
  }
  if (["autotype", "autotype-password", "tcato"].includes(id)) {
    return ["entry-autotype-menu", id];
  }
  if (advancedAutoTypeSequence(id) !== undefined || advancedAutoTypeOtpKind(id) !== undefined) {
    return ["entry-autotype-menu", "autotype-advanced", id];
  }
  return null;
}

/** Reauthorize every unique direct ancestor and the enabled terminal leaf. */
export function enabledEntryGroupedAction(items: readonly ContextMenuItem[], id: string): boolean {
  const path = entryGroupedMenuPath(id);
  if (!path) return false;
  let current = items;
  for (let index = 0; index < path.length; index += 1) {
    const matches = current.filter((item) => item.id === path[index]);
    if (matches.length !== 1 || matches[0].disabled) return false;
    const children = matches[0].children;
    if (index === path.length - 1) return !children?.length;
    if (!children?.length) return false;
    current = children;
  }
  return false;
}
