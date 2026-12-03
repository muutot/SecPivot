import type { VaultGroup } from "$lib/types/vault";

export const GROUP_EXPANSION_ACTIONS = [
  { id: "expand", label: "groupnode.expandRecursive", icon: "chevrons-down" },
  { id: "collapse", label: "groupnode.collapseRecursive", icon: "chevrons-right" },
] as const;

export interface GroupExpansionContext {
  root: VaultGroup;
  groups: readonly VaultGroup[];
  ranges: ReadonlyMap<string, readonly [number, number]>;
}

/** Completion carries the page's current proxy root, never a raw store root. */
export interface GroupExpansionCommit {
  uuids: readonly string[];
  root: VaultGroup;
}

export function resolveGroupExpansionAction(id: string): boolean | null {
  if (id === "expand-recursive") return true;
  if (id === "collapse-recursive") return false;
  return null;
}

/** Contiguous preorder ranges avoid storing a descendant list for every row. */
export function buildGroupExpansionContext(root: VaultGroup): GroupExpansionContext | null {
  const groups: VaultGroup[] = [];
  const ranges = new Map<string, readonly [number, number]>();
  const seen = new Set<string>();
  const pending: { group: VaultGroup; parent: string | null; start?: number }[] = [
    { group: root, parent: null },
  ];
  while (pending.length) {
    const item = pending.pop()!;
    const group = item.group;
    if (item.start !== undefined) {
      ranges.set(group.uuid, [item.start, groups.length]);
      continue;
    }
    if (
      !group ||
      typeof group.uuid !== "string" ||
      !group.uuid ||
      (group.parentUuid ?? null) !== item.parent ||
      seen.has(group.uuid) ||
      !Array.isArray(group.children) ||
      groups.length >= 100_000 ||
      group.children.length > 100_000
    )
      return null;
    seen.add(group.uuid);
    const start = groups.length;
    groups.push(group);
    pending.push({ ...item, start });
    for (let position = group.children.length - 1; position >= 0; position -= 1) {
      if (!(position in group.children) || pending.length >= 200_000) return null;
      pending.push({ group: group.children[position], parent: group.uuid });
    }
  }
  return { root, groups, ranges };
}

/** Root stays open; bin membership and leaf expansion flags are otherwise preserved. */
export function planGroupExpansion(
  root: VaultGroup,
  uuid: string,
  context: GroupExpansionContext | null = buildGroupExpansionContext(root),
): string[] | null {
  if (!context || context.root !== root) return null;
  const range = context.ranges.get(uuid === "root" ? root.uuid : uuid);
  if (!range || range[1] - range[0] <= 1) return null;
  return context.groups
    .slice(range[0], range[1])
    .filter((group) => group !== root)
    .map((group) => group.uuid);
}
