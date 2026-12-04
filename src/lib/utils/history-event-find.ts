import type {
  HistoryEventChange,
  HistoryEventFindEvent,
  HistoryEventFindResult,
  VaultEntry,
  VaultGroup,
} from "$lib/types/vault";
import { buildEntryPreviousParentContext } from "$lib/utils/entry-previous-parent";
import { buildGroupExpansionContext } from "$lib/utils/group-expansion";

export type HistoryEventDisplayRow = {
  event: HistoryEventFindEvent;
  entry: VaultEntry;
  groupName: string;
  iconUrl?: string;
};
export type HistoryEventFindContext = {
  root: VaultGroup;
  entries: ReadonlyMap<
    string,
    { entry: VaultEntry; position: number; count: number; groupName: string }
  >;
  total: number;
};
const KINDS: readonly HistoryEventChange["kind"][] = [
  "title",
  "username",
  "password",
  "url",
  "notes",
  "icon",
  "qualityCheck",
  "expires",
  "customField",
  "attachment",
  "foregroundColor",
  "backgroundColor",
  "tags",
  "overrideUrl",
  "uuid",
  "customData",
  "autoType",
  "organization",
];
const NAMED = new Set(["customField", "attachment", "customData"]);
const MAX_EVENTS = 100_000;

/** Current identity, count and display metadata only; no historical/value reads. */
export function buildHistoryEventFindContext(root: VaultGroup): HistoryEventFindContext | null {
  const ownership = buildEntryPreviousParentContext(root);
  const tree = ownership ? buildGroupExpansionContext(root) : null;
  if (!ownership || !tree) return null;
  const paths = new Map<string, string>();
  const entries = new Map<
    string,
    { entry: VaultEntry; position: number; count: number; groupName: string }
  >();
  let total = 0;
  let pathBytes = 0;
  for (const group of tree.groups) {
    if (typeof group.name !== "string") return null;
    const parent = group === root ? "" : paths.get(group.parentUuid!);
    if (parent === undefined) return null;
    const groupName = parent ? `${parent} / ${group.name}` : group.name;
    pathBytes += groupName.length;
    if (pathBytes > 2_000_000) return null;
    paths.set(group.uuid, groupName);
    for (const entry of group.entries) {
      const count = entry.historyCount;
      if (
        !ownership.entries.has(entry.uuid) ||
        typeof entry.title !== "string" ||
        typeof entry.username !== "string" ||
        !Number.isSafeInteger(count) ||
        count === undefined ||
        count < 0 ||
        count > 0xffffffff ||
        count + 1 > MAX_EVENTS - total
      )
        return null;
      total += count + 1;
      entries.set(entry.uuid, { entry, count, position: entries.size, groupName });
    }
  }
  return { root, entries, total };
}

/** Fixed-width native UTC retains sub-millisecond ordering. Legacy unknowns are past. */
function timeKey(value: unknown): string | null {
  if (typeof value !== "string" || !/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{9}Z$/.test(value))
    return null;
  const date = new Date(value);
  if (
    !Number.isFinite(date.getTime()) ||
    date.getUTCFullYear() < 1 ||
    date.toISOString().slice(0, 19) !== value.slice(0, 19)
  )
    return null;
  if (
    value >= "2999-12-27T23:59:59.000000000Z" &&
    value <= "2999-12-29T23:59:59.000000000Z" &&
    date.getUTCMinutes() === 59 &&
    date.getUTCSeconds() === 59
  )
    return "0";
  return value;
}

/** Admit only a complete, ordered report. Copy known names/flags before publishing. */
export function copyHistoryEventFindResult(
  root: VaultGroup,
  result: HistoryEventFindResult,
  revision: number,
  context: HistoryEventFindContext | null = buildHistoryEventFindContext(root),
): HistoryEventFindResult | null {
  if (
    !context ||
    context.root !== root ||
    !result ||
    result.revision !== revision ||
    !Number.isSafeInteger(revision) ||
    revision < 0 ||
    !Array.isArray(result.events) ||
    result.events.length !== context.total ||
    result.events.length > MAX_EVENTS
  )
    return null;
  const seen = new Map<string, Set<number>>();
  const events: HistoryEventFindEvent[] = [];
  let previousTime: string | null = null;
  let previousPosition = -1;
  let previousOrdinal = Infinity;
  let namesSize = 0;
  for (let index = 0; index < result.events.length; index += 1) {
    if (!(index in result.events)) return null;
    const event = result.events[index];
    if (!event || typeof event !== "object" || Array.isArray(event)) return null;
    const source = context.entries.get(event.entryId);
    const time = timeKey(event.time);
    if (
      !source ||
      time === null ||
      !Number.isSafeInteger(event.ordinal) ||
      event.ordinal < 0 ||
      event.ordinal > source.count ||
      event.created !== (event.ordinal === 0) ||
      !Array.isArray(event.changes) ||
      event.changes.length > 100_000 ||
      (event.created && event.changes.length !== 0) ||
      (previousTime !== null && time > previousTime) ||
      (time === previousTime &&
        (source.position < previousPosition ||
          (source.position === previousPosition && event.ordinal >= previousOrdinal)))
    )
      return null;
    const ordinals = seen.get(event.entryId) ?? new Set<number>();
    if (ordinals.has(event.ordinal)) return null;
    ordinals.add(event.ordinal);
    seen.set(event.entryId, ordinals);
    const changes: HistoryEventChange[] = [];
    const identities = new Set<string>();
    let previousKind = -1;
    for (let i = 0; i < event.changes.length; i += 1) {
      if (!(i in event.changes)) return null;
      const item = event.changes[i];
      if (!item || typeof item !== "object" || Array.isArray(item)) return null;
      const order = KINDS.indexOf(item.kind);
      const named = NAMED.has(item.kind);
      if (
        order < 0 ||
        order < previousKind ||
        (named ? typeof item.name !== "string" || !item.name : item.name !== null) ||
        !["added", "removed", "modified"].includes(item.change) ||
        (item.kind === "organization" && event.changes.length !== 1)
      )
        return null;
      const identity = `${item.kind}:${item.name ?? ""}`;
      if (identities.has(identity)) return null;
      identities.add(identity);
      namesSize += item.name?.length ?? 0;
      if (namesSize > 64 * 1024 * 1024) return null;
      changes.push({ kind: item.kind, name: item.name, change: item.change });
      previousKind = order;
    }
    events.push({
      entryId: event.entryId,
      ordinal: event.ordinal,
      time: event.time,
      created: event.created,
      changes,
    });
    previousTime = time;
    previousPosition = source.position;
    previousOrdinal = event.ordinal;
  }
  for (const [id, source] of context.entries) {
    if (seen.get(id)?.size !== source.count + 1) return null;
  }
  return { revision, events };
}

export function historyEventDisplayRows(
  context: HistoryEventFindContext,
  result: HistoryEventFindResult,
  icons: Readonly<Record<string, string>> = {},
): HistoryEventDisplayRow[] {
  return result.events.map((event) => {
    const source = context.entries.get(event.entryId)!;
    const uuid = source.entry.customIcon;
    const image = uuid && Object.hasOwn(icons, uuid) ? icons[uuid] : undefined;
    return {
      event,
      entry: source.entry,
      groupName: source.groupName,
      iconUrl: typeof image === "string" && image ? image : undefined,
    };
  });
}
