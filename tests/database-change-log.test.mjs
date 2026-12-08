import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { databaseChangeDisplayRows, DATABASE_CHANGE_KINDS } =
  await import("../src/lib/utils/database-change-log.ts");
const id = (n) => "12345678-1234-4234-8234-" + n.toString(16).padStart(12, "0");
const G = id(1),
  E = [id(100), id(101)];
const root = {
  uuid: "root",
  parentUuid: null,
  name: "Root",
  enableSearching: true,
  entries: [{ uuid: E[0], groupUuid: "root", title: "A" }],
  children: [
    {
      uuid: G,
      parentUuid: "root",
      name: "Group",
      enableSearching: true,
      children: [],
      entries: [{ uuid: E[1], groupUuid: G, title: "B" }],
    },
  ],
};
const record = (n, overrides = {}) => ({
  id: id(500 + n),
  batchId: id(900),
  time: "2026-01-01T00:00:0" + n + ".000000000Z",
  objectType: "entry",
  objectId: E[0],
  name: "A",
  action: "modified",
  changes: ["password"],
  ...overrides,
});
const log = (records) => ({ revision: 4, records });

test("change rows mark locatable entries, groups and the database from the current tree", () => {
  const rows = databaseChangeDisplayRows(
    root,
    log([
      record(3, { objectType: "entry", objectId: E[1] }),
      record(2, { objectType: "group", objectId: G }),
      record(1, { objectType: "database", objectId: null, name: "", changes: ["kdf"] }),
      record(0, { objectType: "icon", objectId: id(77) }),
    ]),
    4,
  );
  assert.deepEqual(
    rows.map((row) => row.locatable),
    [true, true, true, false],
  );
  assert.deepEqual(
    rows.map((row) => row.objectType),
    ["entry", "group", "database", "icon"],
  );
});

test("change rows copy admitted names only and never carry unexpected properties", () => {
  const extra = { ...record(0), leaked: "synthetic-secret" };
  const [row] = databaseChangeDisplayRows(root, log([extra]), 4);
  assert.equal(row.leaked, undefined);
  assert.deepEqual(Object.keys(row).sort(), [
    "action",
    "batchId",
    "changes",
    "id",
    "locatable",
    "name",
    "objectId",
    "objectType",
    "time",
  ]);
  assert.deepEqual(row.changes, ["password"]);
});

test("incomplete, unordered, duplicated or unknown-name reports are refused whole", () => {
  const bad = [
    [record(1), record(2)],
    [record(1), record(1)],
    [record(1), { ...record(0), changes: ["notAKind"] }],
    [{ ...record(1), changes: ["password", "password"] }],
    [{ ...record(1), time: "2026-01-01T00:00:01Z" }],
    [{ ...record(1), objectType: "database" }],
    [{ ...record(1), objectType: "entry", objectId: null }],
    [{ ...record(1), name: "x".repeat(4097) }],
  ];
  for (const records of bad) assert.equal(databaseChangeDisplayRows(root, log(records), 4), null);
  assert.equal(databaseChangeDisplayRows(root, log([record(1)]), 5), null);
  assert.equal(databaseChangeDisplayRows(root, { revision: 4 }, 4), null);
  assert.ok(databaseChangeDisplayRows(root, log([]), 4));
});

test("the admitted change-kind list mirrors the backend names-only contract", () => {
  assert.ok(DATABASE_CHANGE_KINDS.includes("password"));
  assert.ok(DATABASE_CHANGE_KINDS.includes("masterKey"));
  assert.ok(!DATABASE_CHANGE_KINDS.some((kind) => /value|secret|seed|otp/i.test(kind)));
  assert.equal(new Set(DATABASE_CHANGE_KINDS).size, DATABASE_CHANGE_KINDS.length);
});
