import type { ContextMenuItem } from "$lib/components/ContextMenu.svelte";
import type { Language } from "$lib/types/settings";

/** Admit only the fixed, checked language model under one enabled View parent. */
export function viewLanguageMenuAction(
  items: readonly ContextMenuItem[],
  id: string,
  locale: Language,
): Language | null {
  if (id !== "view-language-zh-CN" && id !== "view-language-en") return null;
  if (locale !== "zh-CN" && locale !== "en") return null;
  const views = items.filter((item) => item.id === "view");
  if (views.length !== 1 || views[0].disabled) return null;
  const parents = views[0].children?.filter((item) => item.id === "change-language") ?? [];
  if (parents.length !== 1 || parents[0].disabled) return null;
  const leaves = parents[0].children;
  if (!leaves || leaves.length !== 2) return null;
  const languages = ["zh-CN", "en"] as const;
  for (const [index, language] of languages.entries()) {
    const leaf = leaves[index];
    if (
      leaf.id !== `view-language-${language}` ||
      leaf.disabled ||
      leaf.children?.length ||
      typeof leaf.checked !== "boolean" ||
      leaf.checked !== (locale === language)
    )
      return null;
  }
  const next = id === "view-language-en" ? "en" : "zh-CN";
  return next === locale ? null : next;
}
