import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const metadata = await import("../src/lib/utils/entry-metadata-find.ts");
const expiry = await import("../src/lib/utils/expiry-find.ts");
const navigation = await import("../src/lib/utils/entry-parent-navigation.ts");
const previous = await import("../src/lib/utils/entry-previous-parent.ts");
process.env.TZ = "UTC";
const entry = (uuid, groupUuid, extra = {}) => ({
  uuid,
  groupUuid,
  modified: "2026-01-01T00:00:00Z",
  size: 1,
  ...extra,
});
const group = (uuid, parentUuid, entries = [], children = [], extra = {}) => ({
  uuid,
  parentUuid,
  entries,
  children,
  enableSearching: true,
  ...extra,
});
function fixture() {
  return group(
    "Root demo",
    null,
    [entry("ROOT row", "Root demo", { modified: "2026-02-01T00:00:00Z", size: 2 })],
    [
      group(
        "Disabled",
        "Root demo",
        [entry("same A", "Disabled"), entry("same B", "Disabled")],
        [],
        { enableSearching: false },
      ),
      group(
        "Recycle Bin",
        "Root demo",
        [entry("bin", "Recycle Bin", { modified: undefined, size: 0, title: "<TAN>" })],
        [],
        { isRecycleBin: true },
      ),
    ],
  );
}
function order(report) {
  return [...report.entryIds];
}
function secretTraps(root, keys) {
  for (const g of [root, ...root.children])
    for (const e of g.entries)
      for (const key of keys)
        Object.defineProperty(e, key, {
          get() {
            throw new Error("forbidden field " + key);
          },
          enumerable: true,
        });
}
test("metadata includes root disabled bin current entries; descending stable ties and copied ordinal identity", () => {
  const root = fixture();
  secretTraps(root, [
    "title",
    "password",
    "username",
    "url",
    "history",
    "attachments",
    "customFields",
    "totp",
    "expires",
    "previousParentUuid",
  ]);
  const c = metadata.buildEntryMetadataFindContext(root);
  assert.equal(c.root, root);
  assert.deepEqual(order(c.lastModified), ["ROOT row", "same A", "same B", "bin"]);
  assert.deepEqual(order(c.large), ["ROOT row", "same A", "same B", "bin"]);
  assert.deepEqual(
    [...c.lastModified.rank],
    [
      ["ROOT row", 0],
      ["same A", 1],
      ["same B", 2],
      ["bin", 3],
    ],
  );
  root.entries[0].uuid = "changed later";
  assert(c.lastModified.entryIds.has("ROOT row"));
  assert.equal(c.lastModified.entryIds.has("changed later"), false);
});
for (const value of [
  "2999-12-27T23:59:59Z",
  "2999-12-28T00:59:59Z",
  "2999-12-28T23:59:59Z",
  "2999-12-29T00:59:59Z",
  "2999-12-29T23:59:59Z",
  undefined,
])
  test("metadata legacy unknown sorts last " + String(value), () => {
    const root = fixture();
    root.entries[0].modified = value;
    const c = metadata.buildEntryMetadataFindContext(root);
    assert.deepEqual(order(c.lastModified), ["same A", "same B", "ROOT row", "bin"]);
    assert(c.large);
  });
for (const value of [
  "0001-01-01T00:00:00Z",
  "9999-12-31T23:59:59Z",
  "2999-12-27T23:59:58Z",
  "2999-12-28T00:58:59Z",
  "2999-12-29T23:59:58Z",
])
  test("canonical supported modification " + value, () => {
    const root = fixture();
    root.entries[0].modified = value;
    assert(metadata.buildEntryMetadataFindContext(root).lastModified);
  });
for (const value of [
  "0000-01-01T00:00:00Z",
  "+010000-01-01T00:00:00Z",
  "2026-02-29T00:00:00Z",
  "2026-01-01T00:00:00.000Z",
  "2026-01-01T00:00:00+00:00",
  "2026-01-01T24:00:00Z",
  "2026-01-01T00:00:60Z",
  null,
  0,
])
  test("invalid modification disables only modification report " + String(value), () => {
    const root = fixture();
    root.entries[0].modified = value;
    const c = metadata.buildEntryMetadataFindContext(root);
    assert.equal(c.lastModified, null);
    assert(c.large);
  });
for (const value of [undefined, null, -1, 0.5, NaN, Infinity, Number.MAX_SAFE_INTEGER + 1, "2"])
  test("invalid size disables only large report " + String(value), () => {
    const root = fixture();
    root.entries[0].size = value;
    const c = metadata.buildEntryMetadataFindContext(root);
    assert.equal(c.large, null);
    assert(c.lastModified);
  });
test("size accepts zero and maximum safe integer with stable ties", () => {
  const root = fixture();
  root.entries[0].size = Number.MAX_SAFE_INTEGER;
  root.children[0].entries[0].size = Number.MAX_SAFE_INTEGER;
  assert.deepEqual(order(metadata.buildEntryMetadataFindContext(root).large), [
    "ROOT row",
    "same A",
    "same B",
    "bin",
  ]);
});
const mutations = {
  wrongParent: (r) => (r.children[0].entries[0].groupUuid = "Root demo"),
  duplicateEntry: (r) => (r.children[0].entries[0].uuid = "ROOT row"),
  duplicateGroup: (r) => (r.children[1].uuid = "Disabled"),
  wrongGroupParent: (r) => (r.children[0].parentUuid = "other"),
  sparseEntries: (r) => delete r.children[0].entries[0],
  sparseChildren: (r) => delete r.children[0],
  emptyEntry: (r) => (r.entries[0].uuid = ""),
  controlEntry: (r) => (r.entries[0].uuid = "bad\u0000"),
  delEntry: (r) => (r.entries[0].uuid = "bad\u007f"),
  longEntry: (r) => (r.entries[0].uuid = "x".repeat(129)),
  controlGroup: (r) => (r.uuid = "bad\u0001"),
  longGroup: (r) => (r.uuid = "x".repeat(129)),
  cycle: (r) => r.children[0].children.push(r),
  entriesNotArray: (r) => (r.entries = {}),
  childrenNotArray: (r) => (r.children = {}),
};
for (const [name, mutate] of Object.entries(mutations))
  test("all complete contexts refuse malformed ownership " + name, () => {
    const root = fixture();
    mutate(root);
    assert.equal(metadata.buildEntryMetadataFindContext(root), null);
    assert.equal(expiry.buildBrowserExpiryFindContext(root), null);
    assert.equal(navigation.buildBrowserEntryParentNavigationContext(root), null);
  });
test("all complete contexts refuse beyond one hundred thousand entries without partial publication", () => {
  const root = group(
    "Root",
    null,
    Array.from({ length: 100001 }, (_, i) => entry("e" + i, "Root")),
  );
  assert.equal(metadata.buildEntryMetadataFindContext(root), null);
  assert.equal(expiry.buildBrowserExpiryFindContext(root), null);
  assert.equal(navigation.buildBrowserEntryParentNavigationContext(root), null);
});
test("empty database reports empty copied metadata and expiry results", () => {
  const root = group("Root", null);
  const c = metadata.buildEntryMetadataFindContext(root);
  assert.deepEqual(order(c.large), []);
  assert.deepEqual(order(c.lastModified), []);
  assert.deepEqual(
    [...expiry.browserExpiryFindIds(root, "future", Date.parse("2026-01-31T12:00:00Z"))],
    [],
  );
});
test("fixed expiry actions exact identity and nine UTC/calendar limits", () => {
  const now = Date.parse("2024-01-31T12:00:00Z");
  const limits = {
    expired: "2024-01-31T12:00:00Z",
    future: "2024-01-31T12:00:00Z",
    day1: "2024-02-01T23:59:59Z",
    day2: "2024-02-02T23:59:59Z",
    day3: "2024-02-03T23:59:59Z",
    week1: "2024-02-07T23:59:59Z",
    week2: "2024-02-14T23:59:59Z",
    month1: "2024-02-29T23:59:59Z",
    month2: "2024-03-31T23:59:59Z",
  };
  assert.equal(expiry.EXPIRY_FIND_ACTIONS.length, 9);
  for (const { id } of expiry.EXPIRY_FIND_ACTIONS) {
    assert.equal(expiry.resolveExpiryFindAction("find-expiry-" + id), id);
    assert.equal(expiry.expiryFindLimit(id, now), Date.parse(limits[id]), id);
  }
  for (const id of ["expired", "find-expiry-DAY1", "find-expiry-day1-extra", "search-expiry"])
    assert.equal(expiry.resolveExpiryFindAction(id), null);
});
test("non-leap calendar month clamp and year-domain overflow refuse", () => {
  assert.equal(
    expiry.expiryFindLimit("month1", Date.parse("2023-01-31T12:00:00Z")),
    Date.parse("2023-02-28T23:59:59Z"),
  );
  for (const range of ["day1", "day2", "day3", "week1", "week2", "month1", "month2"])
    assert.equal(expiry.expiryFindLimit(range, Date.parse("9999-12-31T12:00:00Z")), null, range);
  for (const value of [NaN, Infinity, Date.parse("0000-01-01T00:00:00Z")])
    assert.equal(expiry.expiryFindLimit("expired", value), null);
  assert.equal(expiry.expiryFindLimit("wrong", 0), null);
});
test("expiry exact now boundaries searching bin and exact current TAN use no secrets", () => {
  const now = Date.parse("2026-01-31T12:00:00Z");
  const root = group(
    "Root",
    null,
    [
      entry("old", "Root", { expires: "2026-01-31T11:59:59Z" }),
      entry("equal", "Root", { expires: "2026-01-31T12:00:00Z" }),
      entry("future", "Root", { expires: "2026-02-01T00:00:00Z" }),
      entry("tan", "Root", { expires: "2026-02-01T00:00:00Z", title: "<TAN>" }),
      entry("case", "Root", { expires: "2026-02-01T00:00:00Z", title: "<tan>" }),
      entry("missing", "Root"),
    ],
    [
      group("Bin", "Root", [entry("bin", "Bin", { expires: "2026-02-01T00:00:00Z" })], [], {
        isRecycleBin: true,
      }),
      group(
        "Disabled",
        "Root",
        [entry("disabled", "Disabled", { expires: "2026-02-01T00:00:00Z" })],
        [],
        { enableSearching: false },
      ),
    ],
  );
  secretTraps(root, [
    "password",
    "username",
    "url",
    "history",
    "attachments",
    "customFields",
    "totp",
    "previousParentUuid",
  ]);
  assert.deepEqual([...expiry.browserExpiryFindIds(root, "expired", now)], ["old", "equal"]);
  assert.deepEqual(
    [...expiry.browserExpiryFindIds(root, "future", now)],
    ["future", "case", "bin"],
  );
});
for (const value of [null, 123, "invalid", "2026-02-01T00:00:00Z\u0000"])
  test("matching expiry context refuses malformed date " + String(value), () => {
    const root = fixture();
    root.entries[0].expires = value;
    assert.equal(
      expiry.browserExpiryFindIds(root, "future", Date.parse("2026-01-01T00:00:00Z")),
      null,
    );
  });
test("browser effective searching boolean is required; navigation and reports remain independent", () => {
  const root = fixture();
  root.enableSearching = undefined;
  assert.equal(expiry.buildBrowserExpiryFindContext(root), null);
  assert(metadata.buildEntryMetadataFindContext(root).lastModified);
  assert(navigation.buildBrowserEntryParentNavigationContext(root));
});
test("expiry membership copies exact valid bounded response; wrong revision sparse unknown duplicate and root refuse", () => {
  const root = fixture(),
    c = expiry.buildBrowserExpiryFindContext(root);
  const response = { revision: 2, entryIds: ["ROOT row", "bin"] };
  const copied = expiry.copyExpiryFindIds(root, response, 2, c);
  assert.deepEqual([...copied], response.entryIds);
  response.entryIds.push("same A");
  assert.equal(copied.has("same A"), false);
  for (const result of [
    { revision: 3, entryIds: [] },
    { revision: 2, entryIds: ["unknown"] },
    { revision: 2, entryIds: ["bin", "bin"] },
    { revision: 2, entryIds: Array(1) },
    { revision: 2, entryIds: null },
  ])
    assert.equal(expiry.copyExpiryFindIds(root, result, 2, c), null);
  assert.equal(expiry.copyExpiryFindIds({ ...root }, response, 2, c), null);
  for (const rev of [-1, 0.5, NaN, Number.MAX_SAFE_INTEGER + 1])
    assert.equal(expiry.copyExpiryFindIds(root, { revision: rev, entryIds: [] }, rev, c), null);
  assert.equal(expiry.copyExpiryFindIds(root, response, 2), null);
});
test("opaque navigation uses only case-sensitive current parent metadata including root bin disabled readonly", () => {
  const root = fixture();
  secretTraps(root, [
    "password",
    "username",
    "url",
    "history",
    "attachments",
    "customFields",
    "totp",
    "previousParentUuid",
    "title",
    "expires",
  ]);
  const c = navigation.buildBrowserEntryParentNavigationContext(root);
  for (const [uuid, parent, selected] of [
    ["ROOT row", "Root demo", null],
    ["same A", "Disabled", "Disabled"],
    ["bin", "Recycle Bin", "Recycle Bin"],
  ])
    assert.deepEqual(navigation.planEntryParentNavigation(root, uuid, c), {
      entryUuid: uuid,
      groupUuid: parent,
      selectedGroupUuid: selected,
    });
  assert.equal(navigation.planEntryParentNavigation(root, "root row", c), null);
  assert.equal(navigation.planEntryParentNavigation(root, "ROOT row"), null);
  assert.equal(previous.buildEntryPreviousParentContext(root), null);
});
test("three metadata actions resolve only literal fixed IDs", () => {
  assert.deepEqual(
    metadata.ENTRY_METADATA_FIND_ACTIONS.map((x) => [x.id, x.kind, x.column]),
    [
      ["find-last-modified", "lastModified", "modified"],
      ["find-entries-with-history", "historyCount", "historyCount"],
      ["find-large-entries", "large", "size"],
    ],
  );
  for (const x of metadata.ENTRY_METADATA_FIND_ACTIONS)
    assert.equal(metadata.resolveEntryMetadataFindAction(x.id), x.kind);
  for (const id of [
    "lastModified",
    "find-last-modified-extra",
    "find-large-entries-extra",
    "FIND-LARGE-ENTRIES",
  ])
    assert.equal(metadata.resolveEntryMetadataFindAction(id), null);
});
