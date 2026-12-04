import type {
  SimilarPasswordFindMode,
  SimilarPasswordFindResult,
  VaultGroup,
} from "$lib/types/vault";
import { buildDuplicatePasswordFindContext } from "$lib/utils/duplicate-password-find";
import { buildGroupExpansionContext } from "$lib/utils/group-expansion";
import type { BuiltDisplayRows, DisplayRow, SortedEntryRow } from "$lib/utils/display-rows";

export type SimilarPasswordFindContext = {
  root: VaultGroup;
  positions: ReadonlyMap<string, number>;
  eligible: ReadonlySet<string>;
};

export function buildSimilarPasswordFindContext(
  root: VaultGroup,
): SimilarPasswordFindContext | null {
  const source = buildDuplicatePasswordFindContext(root);
  const tree = source ? buildGroupExpansionContext(root) : null;
  if (!source || !tree) return null;
  const eligible = new Set<string>();
  for (const group of tree.groups) {
    for (const entry of group.entries) {
      if (typeof entry.title !== "string") return null;
      if (source.searchable.has(entry.uuid) && entry.title !== "<TAN>") eligible.add(entry.uuid);
    }
  }
  return { root, positions: source.positions, eligible };
}

const scoreValid = (value: unknown): value is number =>
  typeof value === "number" &&
  Number.isFinite(value) &&
  value >= 0 &&
  value < 1 &&
  Math.fround(value) < 1;

/** Copy only validated metadata; no public field can prove expanded-password emptiness. */
export function copySimilarPasswordFindResult(
  root: VaultGroup,
  result: SimilarPasswordFindResult,
  revision: number,
  mode: SimilarPasswordFindMode,
  context: SimilarPasswordFindContext | null = buildSimilarPasswordFindContext(root),
): SimilarPasswordFindResult | null {
  if (
    !context ||
    context.root !== root ||
    !result ||
    result.revision !== revision ||
    result.mode !== mode ||
    (mode !== "pairs" && mode !== "clusters") ||
    !Number.isSafeInteger(revision) ||
    revision < 0 ||
    !Array.isArray(result.pairs) ||
    !Array.isArray(result.clusters)
  )
    return null;
  const cap = Math.min(1000, Math.max(Math.floor(context.eligible.size / 2), 20));
  const eligible = (id: unknown): id is string =>
    typeof id === "string" && context.eligible.has(id);
  const copied: SimilarPasswordFindResult = { revision, mode, pairs: [], clusters: [] };
  if (mode === "pairs") {
    if (result.clusters.length !== 0 || result.pairs.length > cap) return null;
    const seen = new Set<string>();
    let previous = Infinity;
    let previousA = -1;
    let previousB = -1;
    for (let index = 0; index < result.pairs.length; index += 1) {
      if (!(index in result.pairs)) return null;
      const row = result.pairs[index];
      if (!row || typeof row !== "object" || Array.isArray(row)) return null;
      const { entryA, entryB, similarity } = row;
      if (!eligible(entryA) || !eligible(entryB) || !scoreValid(similarity)) return null;
      const a = context.positions.get(entryA)!;
      const b = context.positions.get(entryB)!;
      const score = Math.fround(similarity);
      const key = `${entryA}/${entryB}`;
      if (
        a >= b ||
        seen.has(key) ||
        score > previous ||
        (score === previous && (a < previousA || (a === previousA && b <= previousB)))
      )
        return null;
      seen.add(key);
      previous = score;
      previousA = a;
      previousB = b;
      copied.pairs.push({ entryA, entryB, similarity });
    }
    return copied;
  }
  if (result.pairs.length !== 0 || result.clusters.length > Math.min(cap, context.eligible.size))
    return null;
  const centers = new Map<string, Map<string, number>>();
  let total = 0;
  let previous = Infinity;
  let previousCenter = -1;
  for (let index = 0; index < result.clusters.length; index += 1) {
    if (!(index in result.clusters)) return null;
    const cluster = result.clusters[index];
    if (!cluster || typeof cluster !== "object" || Array.isArray(cluster)) return null;
    const { centerId, centrality, members, above90, above70, above50 } = cluster;
    if (
      !eligible(centerId) ||
      centers.has(centerId) ||
      typeof centrality !== "number" ||
      !Number.isFinite(centrality) ||
      centrality < 0 ||
      centrality > 8_185_905 ||
      !Array.isArray(members) ||
      members.length < 1 ||
      members.length > 1999
    )
      return null;
    total += members.length;
    if (total > 100_000) return null;
    const weight = Math.fround(centrality);
    const center = context.positions.get(centerId)!;
    if (weight > previous || (weight === previous && center <= previousCenter)) return null;
    previous = weight;
    previousCenter = center;
    const scores = new Map<string, number>();
    const copiedMembers: SimilarPasswordFindResult["clusters"][number]["members"] = [];
    let lastScore = Infinity;
    let lastPosition = -1;
    let count90 = 0;
    let count70 = 0;
    for (let member = 0; member < members.length; member += 1) {
      if (!(member in members)) return null;
      const row = members[member];
      if (!row || typeof row !== "object" || Array.isArray(row)) return null;
      const { entryId, similarity } = row;
      if (
        !eligible(entryId) ||
        entryId === centerId ||
        scores.has(entryId) ||
        !scoreValid(similarity)
      )
        return null;
      const score = Math.fround(similarity);
      const position = context.positions.get(entryId)!;
      if (score <= 0.5 || score > lastScore || (score === lastScore && position <= lastPosition))
        return null;
      scores.set(entryId, score);
      lastScore = score;
      lastPosition = position;
      if (score > Math.fround(0.9)) count90 += 1;
      if (score > Math.fround(0.7)) count70 += 1;
      copiedMembers.push({ entryId, similarity });
    }
    if (above90 !== count90 || above70 !== count70 || above50 !== copiedMembers.length) return null;
    centers.set(centerId, scores);
    copied.clusters.push({
      centerId,
      centrality,
      members: copiedMembers,
      above90,
      above70,
      above50,
    });
  }
  // Returned centers retain their full >50% neighborhoods, so any edge between
  // two returned centers must be present with the same native f32 score both ways.
  for (const [center, members] of centers) {
    for (const [other, score] of members) {
      if (centers.has(other) && centers.get(other)!.get(center) !== score) return null;
    }
  }
  return copied;
}

export type SimilarPasswordReport = {
  kind: "similarPairs" | "similarClusters";
  result: SimilarPasswordFindResult;
  entryIds: ReadonlySet<string>;
  rank: ReadonlyMap<string, number>;
};

/** Unique entry membership follows first occurrence; presentation keeps repeats. */
export function copySimilarPasswordFindReport(
  root: VaultGroup,
  result: SimilarPasswordFindResult,
  revision: number,
  mode: SimilarPasswordFindMode,
  context: SimilarPasswordFindContext | null = buildSimilarPasswordFindContext(root),
): SimilarPasswordReport | null {
  const copy = copySimilarPasswordFindResult(root, result, revision, mode, context);
  if (!copy) return null;
  const entryIds = new Set<string>();
  if (mode === "pairs") {
    for (const pair of copy.pairs) {
      entryIds.add(pair.entryA);
      entryIds.add(pair.entryB);
    }
  } else {
    for (const cluster of copy.clusters) {
      entryIds.add(cluster.centerId);
      for (const member of cluster.members) entryIds.add(member.entryId);
    }
  }
  return {
    kind: mode === "pairs" ? "similarPairs" : "similarClusters",
    result: copy,
    entryIds,
    rank: new Map([...entryIds].map((id, index) => [id, index])),
  };
}

/** Repeated report rows have their own keys, retaining the original entry object. */
export function buildSimilarPasswordDisplayRows(
  report: SimilarPasswordReport,
  entries: readonly SortedEntryRow[],
  pairLabel: (number: number, similarity: number) => string,
  clusterLabel: (number: number, cluster: SimilarPasswordFindResult["clusters"][number]) => string,
  scoreText: (similarity: number | null) => string,
): BuiltDisplayRows {
  const empty: BuiltDisplayRows = { rows: [], entryCount: 0 };
  if (
    entries.length !== report.entryIds.size ||
    (report.kind === "similarPairs") !== (report.result.mode === "pairs")
  )
    return empty;
  const byId = new Map(entries.map((row) => [row.entry.uuid, row.entry]));
  if (byId.size !== entries.length || [...byId.keys()].some((id) => !report.entryIds.has(id)))
    return empty;
  const rows: BuiltDisplayRows["rows"] = [];
  let entryCount = 0;
  const append = (id: string, key: string, similarity: number | null): boolean => {
    const entry = byId.get(id);
    if (!entry) return false;
    rows.push({
      kind: "entry",
      entry,
      id: key,
      reportValue: { column: "similarity-score", text: scoreText(similarity) },
    });
    entryCount += 1;
    return true;
  };
  if (report.kind === "similarPairs") {
    for (let index = 0; index < report.result.pairs.length; index += 1) {
      const pair = report.result.pairs[index];
      const key = `similar-pair-${index}`;
      rows.push({ kind: "group", id: key, label: pairLabel(index + 1, pair.similarity) });
      if (
        !append(pair.entryA, key + "-a", pair.similarity) ||
        !append(pair.entryB, key + "-b", pair.similarity)
      )
        return empty;
    }
  } else {
    for (let index = 0; index < report.result.clusters.length; index += 1) {
      const cluster = report.result.clusters[index];
      const key = `similar-cluster-${index}`;
      rows.push({ kind: "group", id: key, label: clusterLabel(index + 1, cluster) });
      if (!append(cluster.centerId, key + "-center", null)) return empty;
      for (const member of cluster.members) {
        if (!append(member.entryId, key + "-" + member.entryId, member.similarity)) return empty;
      }
    }
  }
  return { rows, entryCount };
}

export type SimilarPasswordOccurrenceContext = {
  rows: readonly DisplayRow[];
  positions: ReadonlyMap<string, number>;
  entries: ReadonlyMap<string, string>;
  groupByOccurrence: ReadonlyMap<string, number>;
  groups: readonly (readonly string[])[];
};

/** Capture the complete repeated presentation, never guess a group from a UUID. */
export function buildSimilarPasswordOccurrenceContext(
  rows: readonly DisplayRow[],
): SimilarPasswordOccurrenceContext | null {
  if (!Array.isArray(rows) || rows.length > 102_000) return null;
  const positions = new Map<string, number>();
  const entries = new Map<string, string>();
  const groupByOccurrence = new Map<string, number>();
  const groups: string[][] = [];
  const groupKeys = new Set<string>();
  let members = new Set<string>();
  for (let index = 0; index < rows.length; index += 1) {
    if (!(index in rows)) return null;
    const row = rows[index];
    if (!row || typeof row.id !== "string" || !row.id) return null;
    if (row.kind === "group") {
      if (groupKeys.has(row.id) || groups.length >= 1000 || (groups.length > 0 && members.size < 2))
        return null;
      groupKeys.add(row.id);
      groups.push([]);
      members = new Set();
      continue;
    }
    if (
      row.kind !== "entry" ||
      !row.entry ||
      typeof row.entry.uuid !== "string" ||
      !row.entry.uuid ||
      !groups.length ||
      positions.has(row.id) ||
      members.has(row.entry.uuid) ||
      members.size >= 2000 ||
      positions.size >= 101_000
    )
      return null;
    positions.set(row.id, index);
    entries.set(row.id, row.entry.uuid);
    groupByOccurrence.set(row.id, groups.length - 1);
    groups[groups.length - 1].push(row.entry.uuid);
    members.add(row.entry.uuid);
  }
  if (groups.length > 0 && members.size < 2) return null;
  return { rows, positions, entries, groupByOccurrence, groups };
}

/** The visual range counts occurrences and returns each actual entry only once. */
export function similarPasswordRangeIds(
  context: SimilarPasswordOccurrenceContext,
  from: string,
  to: string,
): string[] | null {
  const start = context.positions.get(from);
  const end = context.positions.get(to);
  if (start === undefined || end === undefined) return null;
  const ids = new Set<string>();
  for (let index = Math.min(start, end); index <= Math.max(start, end); index += 1) {
    const row = context.rows[index];
    if (row.kind === "entry") ids.add(row.entry.uuid);
  }
  return [...ids];
}

export function similarPasswordGroupIds(
  context: SimilarPasswordOccurrenceContext,
  occurrenceId: string,
  entryId: string,
): string[] | null {
  if (context.entries.get(occurrenceId) !== entryId) return null;
  const group = context.groupByOccurrence.get(occurrenceId);
  return group === undefined ? null : [...context.groups[group]];
}
