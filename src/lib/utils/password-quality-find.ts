import type { PasswordQualityFindResult, VaultGroup } from "$lib/types/vault";
import { buildDuplicatePasswordFindContext } from "$lib/utils/duplicate-password-find";
import { buildGroupExpansionContext } from "$lib/utils/group-expansion";

export const PASSWORD_QUALITY_MODEL = "secpivot-pattern-v1" as const;
export type PasswordQualityFindContext = {
  root: VaultGroup;
  positions: ReadonlyMap<string, number>;
  eligible: ReadonlySet<string>;
};
export type PasswordQualityReport = {
  kind: "quality";
  entryIds: ReadonlySet<string>;
  rank: ReadonlyMap<string, number>;
  qualities: ReadonlyMap<string, number>;
};

/** Capture native topology and public eligibility without reading any password. */
export function buildPasswordQualityFindContext(
  root: VaultGroup,
): PasswordQualityFindContext | null {
  const source = buildDuplicatePasswordFindContext(root);
  const tree = source ? buildGroupExpansionContext(root) : null;
  if (!source || !tree) return null;
  const eligible = new Set<string>();
  for (const group of tree.groups) {
    for (const entry of group.entries) {
      if (
        typeof entry.title !== "string" ||
        (entry.qualityCheck !== undefined && typeof entry.qualityCheck !== "boolean")
      )
        return null;
      if (
        source.searchable.has(entry.uuid) &&
        entry.qualityCheck !== false &&
        entry.title !== "<TAN>"
      )
        eligible.add(entry.uuid);
    }
  }
  return { root, positions: source.positions, eligible };
}

/** Reject unknown models, malformed scores, membership and order as a whole. */
export function copyPasswordQualityFindReport(
  root: VaultGroup,
  result: PasswordQualityFindResult,
  revision: number,
  context: PasswordQualityFindContext | null = buildPasswordQualityFindContext(root),
): PasswordQualityReport | null {
  if (
    !context ||
    context.root !== root ||
    !result ||
    result.revision !== revision ||
    result.model !== PASSWORD_QUALITY_MODEL ||
    !Number.isSafeInteger(revision) ||
    revision < 0 ||
    !Array.isArray(result.rows) ||
    result.rows.length > 100_000
  )
    return null;
  const entryIds = new Set<string>();
  const qualities = new Map<string, number>();
  let previousQuality = -1;
  let previousPosition = -1;
  for (let index = 0; index < result.rows.length; index += 1) {
    if (!(index in result.rows)) return null;
    const row = result.rows[index];
    if (
      !row ||
      typeof row !== "object" ||
      Array.isArray(row) ||
      typeof row.entryId !== "string" ||
      !Number.isSafeInteger(row.quality) ||
      row.quality < 0 ||
      row.quality > 4096 ||
      row.quality < previousQuality ||
      entryIds.has(row.entryId) ||
      !context.eligible.has(row.entryId)
    )
      return null;
    const position = context.positions.get(row.entryId);
    if (position === undefined || (row.quality === previousQuality && position <= previousPosition))
      return null;
    entryIds.add(row.entryId);
    qualities.set(row.entryId, row.quality);
    previousQuality = row.quality;
    previousPosition = position;
  }
  return {
    kind: "quality",
    entryIds,
    qualities,
    rank: new Map([...entryIds].map((id, position) => [id, position])),
  };
}
