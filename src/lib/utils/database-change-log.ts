import type {
  DatabaseChangeDisplayRow,
  DatabaseChangeLog,
  DatabaseChangeRecord,
  VaultGroup,
} from "$lib/types/vault";
import { buildVaultTreeIndex } from "$lib/utils/tree";

const OBJECTS: readonly DatabaseChangeRecord["objectType"][] = [
  "entry",
  "group",
  "database",
  "icon",
];
const ACTIONS: readonly DatabaseChangeRecord["action"][] = [
  "created",
  "modified",
  "moved",
  "deleted",
  "restored",
];
/** Mirrors the backend `CHANGE_KINDS`: names of what changed, never values. */
export const DATABASE_CHANGE_KINDS: readonly string[] = [
  "title",
  "username",
  "password",
  "url",
  "notes",
  "customFields",
  "attachments",
  "icon",
  "tags",
  "autoType",
  "overrideUrl",
  "qualityCheck",
  "expires",
  "dates",
  "history",
  "location",
  "customData",
  "name",
  "searching",
  "entryOrder",
  "groupOrder",
  "kdf",
  "cipher",
  "compression",
  "format",
  "memoryProtection",
  "defaultUsername",
  "historySettings",
  "recycleBin",
  "templates",
  "masterKey",
  "databaseColor",
  "deletedObjects",
  "favorite",
  "websiteRules",
  "linkedFields",
];
const KINDS = new Set(DATABASE_CHANGE_KINDS);
const UUID = /^[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i;
/** Fixed-width `YYYY-MM-DDThh:mm:ss.nnnnnnnnnZ`, lexical == chronological. */
const TIME = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{9}Z$/;
const MAX_RECORDS = 100_000;
const MAX_LABEL = 4096;

function record(value: unknown): DatabaseChangeRecord | null {
  if (!value || typeof value !== "object" || Array.isArray(value)) return null;
  const row = value as Record<string, unknown>;
  if (
    typeof row.id !== "string" ||
    !UUID.test(row.id) ||
    typeof row.batchId !== "string" ||
    !UUID.test(row.batchId) ||
    typeof row.time !== "string" ||
    !TIME.test(row.time) ||
    Number.isNaN(Date.parse(row.time)) ||
    !OBJECTS.includes(row.objectType as DatabaseChangeRecord["objectType"]) ||
    !ACTIONS.includes(row.action as DatabaseChangeRecord["action"]) ||
    typeof row.name !== "string" ||
    row.name.length > MAX_LABEL ||
    // Control characters never reach a label; the backend clears them.
    [...row.name].some((char) => char.charCodeAt(0) < 32)
  )
    return null;
  if (row.objectType === "database") {
    if (row.objectId !== null) return null;
  } else if (typeof row.objectId !== "string" || !UUID.test(row.objectId)) return null;
  if (
    !Array.isArray(row.changes) ||
    row.changes.length > DATABASE_CHANGE_KINDS.length ||
    new Set(row.changes).size !== row.changes.length ||
    row.changes.some((kind) => typeof kind !== "string" || !KINDS.has(kind))
  )
    return null;
  // Copy only admitted names so no unexpected property crosses into the page.
  return {
    id: row.id,
    batchId: row.batchId,
    time: row.time,
    objectType: row.objectType as DatabaseChangeRecord["objectType"],
    objectId: row.objectId as string | null,
    name: row.name,
    action: row.action as DatabaseChangeRecord["action"],
    changes: [...(row.changes as string[])],
  };
}

/** Admit a complete newest-first log and mark which rows the current tree can locate. */
export function databaseChangeDisplayRows(
  root: VaultGroup,
  result: DatabaseChangeLog,
  revision: number,
): DatabaseChangeDisplayRow[] | null {
  if (
    !result ||
    result.revision !== revision ||
    !Number.isSafeInteger(revision) ||
    revision < 0 ||
    !Array.isArray(result.records) ||
    result.records.length > MAX_RECORDS
  )
    return null;
  const index = buildVaultTreeIndex(root);
  const ids = new Set<string>();
  const rows: DatabaseChangeDisplayRow[] = [];
  let previous: string | null = null;
  for (const value of result.records) {
    const copied = record(value);
    if (!copied || ids.has(copied.id)) return null;
    if (previous !== null && copied.time > previous) return null;
    previous = copied.time;
    ids.add(copied.id);
    const locatable =
      copied.objectType === "entry"
        ? index.entryByUuid.has(copied.objectId as string)
        : copied.objectType === "group"
          ? index.groupByUuid.has(copied.objectId as string)
          : copied.objectType === "database";
    rows.push({ ...copied, locatable });
  }
  return rows;
}
