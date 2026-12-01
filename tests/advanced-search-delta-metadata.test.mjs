import assert from "node:assert/strict";
import { register } from "node:module";
import { after, test } from "node:test";
import { get } from "svelte/store";
register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
globalThis.window = globalThis;
const source = {
  path: "synthetic-demo.kdbx",
  fileName: "synthetic-demo.kdbx",
  revision: 1,
  dirty: false,
  readOnly: false,
  customIcons: {},
  root: {
    uuid: "root",
    name: "Root",
    children: [],
    entries: [
      {
        uuid: "entry",
        groupUuid: "root",
        title: "Public",
        username: "",
        url: "",
        notes: "",
        stringFieldNames: ["Title", "Password"],
        tagNames: ["Literal,tag"],
      },
    ],
    tagNames: ["Root tag"],
  },
};
const calls = [];
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args = {}) => {
    calls.push(command);
    if (command === "open_vault")
      return { sessionId: "synthetic-session", state: structuredClone(source) };
    if (command === "list_sessions")
      return [
        {
          sessionId: "synthetic-session",
          path: source.path,
          fileName: source.fileName,
          dirty: false,
        },
      ];
    if (command === "toggle_favorite")
      return {
        kind: "favorite",
        revision: 2,
        uuid: args.uuid,
        favorite: true,
        modified: "2026-12-02T00:00:00Z",
        size: 10,
      };
    if (command === "set_group_expanded")
      return { kind: "groupsExpanded", revision: 3, groups: { root: true } };
    throw Error("Unexpected synthetic command " + command);
  },
};
const { vault } = await import("../src/lib/services/vault.ts");
const { appSettings } = await import("../src/lib/services/settings.ts");
after(() => appSettings.destroy());
test("actual backend favorite and expansion deltas retain immutable field-name and literal-tag metadata", async () => {
  await vault.open("synthetic-demo.kdbx", "");
  const before = get(vault);
  const favorited = await vault.toggleFavorite("entry");
  assert.equal(favorited.root.entries[0].favorite, true);
  assert.deepEqual(favorited.root.entries[0].stringFieldNames, ["Title", "Password"]);
  assert.deepEqual(favorited.root.entries[0].tagNames, ["Literal,tag"]);
  assert.deepEqual(favorited.root.tagNames, ["Root tag"]);
  assert.notEqual(favorited.root.entries[0], before.root.entries[0]);
  assert.equal(before.root.entries[0].favorite, undefined);
  const expanded = await vault.setGroupExpanded("root", true);
  assert.equal(expanded.root.isExpanded, true);
  assert.deepEqual(expanded.root.entries[0].stringFieldNames, ["Title", "Password"]);
  assert.deepEqual(expanded.root.entries[0].tagNames, ["Literal,tag"]);
  assert.deepEqual(expanded.root.tagNames, ["Root tag"]);
  assert.deepEqual(calls, ["open_vault", "list_sessions", "toggle_favorite", "set_group_expanded"]);
});
