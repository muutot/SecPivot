import { register } from "node:module";
import test from "node:test";
import assert from "node:assert/strict";
register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const storage = new Map();
globalThis.localStorage = {
  getItem: (key) => storage.get(key) ?? null,
  setItem: (key, value) => storage.set(key, String(value)),
  removeItem: (key) => storage.delete(key),
};
globalThis.window = globalThis;
const { vault } = await import("../src/lib/services/vault.ts");

async function fixture() {
  await vault.closeAll();
  storage.set(
    "secpivot-browser-vault",
    JSON.stringify({
      path: "synthetic-tags.kdbx",
      fileName: "synthetic-tags.kdbx",
      revision: 1,
      dirty: false,
      readOnly: false,
      customIcons: {},
      root: {
        uuid: "root",
        name: "Synthetic",
        parentUuid: null,
        children: [],
        tags: "group display",
        tagNames: ["group literal"],
        entries: [
          {
            uuid: "first",
            groupUuid: "root",
            title: "first",
            username: "",
            password: "",
            url: "",
            notes: "",
            tags: "old display",
            tagNames: ["old literal"],
            customFields: [],
          },
          {
            uuid: "second",
            groupUuid: "root",
            title: "second",
            username: "",
            password: "",
            url: "",
            notes: "",
            tags: "old display",
            tagNames: ["old literal"],
            customFields: [],
          },
        ],
      },
    }),
  );
  await vault.open("synthetic-tags.kdbx", "");
}
const input = (tags = " two words ;Case,Case\t中， last ") => ({
  groupUuid: "root",
  title: "synthetic",
  username: "",
  password: "",
  url: "",
  notes: "",
  customFields: [],
  tags,
});
const row = (state, id = "first") => state.root.entries.find((entry) => entry.uuid === id);

test("actual browser create/import paths split all editor delimiters and preserve duplicate order", async () => {
  await fixture();
  try {
    const created = await vault.addEntry(input());
    assert.equal(created.root.entries.at(-1).tags, "two words, Case, Case, 中, last");
    const imported = await vault.addEntries([input("x;y\tz，x"), input("")]);
    assert.equal(imported.root.entries.at(-2).tags, "x, y, z, x");
    assert.equal(imported.root.entries.at(-1).tags, undefined);
    assert.equal(imported.root.entries.at(-2).tagNames, undefined);
  } finally {
    await vault.closeAll();
  }
});

test("actual browser full edit treats absent/undefined/clear separately and retires native hints on edits", async () => {
  for (const kind of ["absent", "undefined", "clear", "mixed"]) {
    await fixture();
    try {
      const edit = input();
      if (kind === "absent") delete edit.tags;
      if (kind === "undefined") edit.tags = undefined;
      if (kind === "clear") edit.tags = "";
      const result = await vault.updateEntry("first", edit);
      const entry = row(result);
      if (kind === "absent" || kind === "undefined") {
        assert.equal(entry.tags, "old display");
        assert.deepEqual(entry.tagNames, ["old literal"]);
      } else {
        assert.equal(entry.tags, kind === "clear" ? undefined : "two words, Case, Case, 中, last");
        assert.equal(entry.tagNames, undefined);
      }
    } finally {
      await vault.closeAll();
    }
  }
});

test("actual browser batch/group edits preserve omitted hints and clear or replace exact tag display", async () => {
  await fixture();
  try {
    let result = await vault.updateEntries(["first", "second"], { notes: "synthetic" });
    assert.deepEqual(row(result).tagNames, ["old literal"]);
    result = await vault.updateEntries(["first", "second"], { tags: "A;A\t two words，B" });
    for (const entry of result.root.entries) {
      assert.equal(entry.tags, "A, A, two words, B");
      assert.equal(entry.tagNames, undefined);
    }
    result = await vault.updateEntries(["first"], { tags: "" });
    assert.equal(row(result).tags, undefined);
    result = await vault.updateGroupMeta("root", { tags: undefined });
    assert.deepEqual(result.root.tagNames, ["group literal"]);
    result = await vault.updateGroupMeta("root", { tags: "Root;Root\t two words，中" });
    assert.equal(result.root.tags, "Root, Root, two words, 中");
    assert.equal(result.root.tagNames, undefined);
    result = await vault.updateGroupMeta("root", { tags: "" });
    assert.equal(result.root.tags, undefined);
  } finally {
    await vault.closeAll();
  }
});
