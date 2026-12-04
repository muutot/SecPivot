import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const metadata = await import("../src/lib/utils/entry-metadata-find.ts");
const menus = await import("../src/lib/utils/menu-items.ts");

const entry = (uuid, groupUuid, historyCount) => ({
  uuid,
  groupUuid,
  modified: "2026-01-01T00:00:00Z",
  size: 1,
  historyCount,
});
function fixture() {
  return {
    uuid: "Root",
    parentUuid: null,
    entries: [entry("root", "Root", 2), entry("empty", "Root", 0)],
    children: [
      {
        uuid: "Disabled",
        parentUuid: "Root",
        enableSearching: false,
        entries: [entry("many", "Disabled", 8), entry("tie", "Disabled", 2)],
        children: [],
      },
      {
        uuid: "Bin",
        parentUuid: "Root",
        isRecycleBin: true,
        entries: [entry("bin", "Bin", 8)],
        children: [],
      },
    ],
  };
}

test("history finder uses only complete counts and copies stable global membership", () => {
  const root = fixture();
  for (const group of [root, ...root.children])
    for (const entry of group.entries)
      for (const key of [
        "title",
        "password",
        "username",
        "url",
        "notes",
        "history",
        "customFields",
        "attachments",
        "totp",
        "expires",
      ])
        Object.defineProperty(entry, key, {
          get() {
            throw Error("forbidden metadata read");
          },
        });
  const report = metadata.buildEntryMetadataFindContext(root).historyCount;
  assert.equal(report.kind, "historyCount");
  assert.deepEqual([...report.entryIds], ["many", "bin", "root", "tie"]);
  assert.deepEqual(
    [...report.rank],
    [
      ["many", 0],
      ["bin", 1],
      ["root", 2],
      ["tie", 3],
    ],
  );
  root.children[0].entries[0].uuid = "replaced";
  root.entries[0].historyCount = 0;
  assert(report.entryIds.has("many"));
  assert(report.entryIds.has("root"));
  assert(!report.entryIds.has("empty"));
  assert(!report.entryIds.has("replaced"));
});

test("malformed or missing history counts refuse only the history capability", () => {
  for (const count of [
    undefined,
    null,
    -1,
    0.5,
    "1",
    NaN,
    Infinity,
    0x100000000,
    Number.MAX_SAFE_INTEGER,
  ]) {
    const root = fixture();
    root.entries[0].historyCount = count;
    const context = metadata.buildEntryMetadataFindContext(root);
    assert.equal(context.historyCount, null);
    assert(context.lastModified);
    assert(context.large);
  }
  const root = fixture();
  root.entries[0].historyCount = 0xffffffff;
  root.entries[0].modified = "invalid";
  root.entries[0].size = undefined;
  const context = metadata.buildEntryMetadataFindContext(root);
  assert.equal(context.lastModified, null);
  assert.equal(context.large, null);
  assert.deepEqual([...context.historyCount.entryIds], ["root", "many", "bin", "tie"]);
  const empty = metadata.buildEntryMetadataFindContext({
    uuid: "Root",
    parentUuid: null,
    entries: [],
    children: [],
  });
  assert.deepEqual([...empty.historyCount.entryIds], []);
});

test("history menu leaf keeps independent capabilities checked state and exact identity", () => {
  for (const locale of ["en", "zh"])
    for (const busy of [false, true])
      for (const canSearch of [false, true])
        for (const canFindEntriesWithHistory of [undefined, false, true])
          for (const selectedEntryReport of [null, "lastModified", "historyCount"]) {
            const root = menus
              .buildToolbarMenuItems({
                locale,
                detailVisible: false,
                busy,
                canSearch,
                canFindEntriesWithHistory,
                selectedEntryReport,
              })
              .filter((item) => item.id === "search");
            assert.equal(root.length, 1);
            const leaves = root[0].children.filter(
              (item) => item.id === "find-entries-with-history",
            );
            assert.equal(leaves.length, 1);
            assert.equal(leaves[0].disabled, busy || !canSearch || !canFindEntriesWithHistory);
            assert.equal(leaves[0].checked, selectedEntryReport === "historyCount");
            assert.equal(
              leaves[0].icon,
              selectedEntryReport === "historyCount" ? "check" : "clock",
            );
            assert.equal(leaves[0].children, undefined);
            assert.notEqual(leaves[0].label, "entryReportFind.withHistory");
          }
  for (const id of ["historyCount", "FIND-ENTRIES-WITH-HISTORY", "find-entries-with-history-extra"])
    assert.equal(metadata.resolveEntryMetadataFindAction(id), null);
  assert.equal(
    metadata.resolveEntryMetadataFindAction("find-entries-with-history"),
    "historyCount",
  );
});
