import assert from "node:assert/strict";
import { register } from "node:module";
import { test } from "node:test";
register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const storage = new Map();
globalThis.localStorage = {
  getItem: (key) => storage.get(key) ?? null,
  setItem: (key, value) => storage.set(key, String(value)),
  removeItem: (key) => storage.delete(key),
};
globalThis.window = globalThis;
const { vault } = await import("../src/lib/services/vault.ts");
const { searchTagNames, prepareAdvancedSearch } = await import("../src/lib/utils/entry-search.ts");
const { collectGroups } = await import("../src/lib/utils/tree.ts");
const root = () => ({
  uuid: "root",
  name: "Root",
  parentUuid: null,
  tagNames: ["old-root"],
  tags: "old display",
  enableSearching: true,
  children: [],
  entries: [
    {
      uuid: "entry",
      groupUuid: "root",
      title: "Public",
      username: "",
      url: "",
      notes: "",
      tagNames: ["old-entry"],
      tags: "old display",
      stringFieldNames: ["Title", "UserName", "URL", "Notes"],
    },
  ],
});
async function load() {
  storage.set(
    "secpivot-browser-vault",
    JSON.stringify({
      path: "synthetic-demo.kdbx",
      fileName: "synthetic-demo.kdbx",
      revision: 0,
      dirty: false,
      readOnly: false,
      customIcons: {},
      root: root(),
    }),
  );
  return vault.open("synthetic-demo.kdbx", "");
}
test("actual browser entry and batch edits drop stale literal tag hints before publication", async () => {
  try {
    let state = await load();
    state = await vault.updateEntry("entry", {
      groupUuid: "root",
      title: "Public changed",
      username: "",
      url: "",
      notes: "",
      tags: "New,two words",
    });
    assert.equal(Object.hasOwn(state.root.entries[0], "tagNames"), false);
    assert.deepEqual(searchTagNames(state.root.entries[0]), ["New", "two words"]);
    assert.equal(
      prepareAdvancedSearch({
        text: "old-entry",
        field: "tags",
        regex: false,
        exclude: false,
      }).test(state.root.entries[0]),
      false,
    );
    state = await load();
    state = await vault.updateEntries(["entry"], { notes: "Unrelated" });
    assert.deepEqual(state.root.entries[0].tagNames, ["old-entry"]);
    state = await vault.updateEntries(["entry"], { tags: "" });
    assert.equal(Object.hasOwn(state.root.entries[0], "tagNames"), false);
    assert.deepEqual(searchTagNames(state.root.entries[0]), []);
  } finally {
    await vault.closeAll();
  }
});
test("actual browser group tag edits drop stale hints and leave unrelated metadata intact", async () => {
  try {
    let state = await load();
    state = await vault.updateGroupMeta("root", { notes: "Public note" });
    assert.deepEqual(state.root.tagNames, ["old-root"]);
    state = await vault.updateGroupMeta("root", { tags: "New root,Parent" });
    const group = collectGroups(state.root)[0];
    assert.equal(Object.hasOwn(group, "tagNames"), false);
    assert.deepEqual(searchTagNames(group), ["New root", "Parent"]);
    assert.deepEqual(group.entries[0].stringFieldNames, ["Title", "UserName", "URL", "Notes"]);
  } finally {
    await vault.closeAll();
  }
});
