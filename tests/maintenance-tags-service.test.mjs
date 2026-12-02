import { register } from "node:module";
import { after, test } from "node:test";
import assert from "node:assert/strict";
register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
globalThis.window = globalThis;
const storage = new Map();
globalThis.localStorage = {
  getItem: (key) => storage.get(key) ?? null,
  setItem: (key, value) => storage.set(key, String(value)),
  removeItem: (key) => storage.delete(key),
};
const calls = [];
let sessionId = "synthetic-tags-1",
  pending,
  delay = false;
const makeState = (revision) => ({
  path: "synthetic-tags.kdbx",
  fileName: "synthetic-tags.kdbx",
  revision,
  dirty: revision > 1,
  readOnly: false,
  customIcons: {},
  root: {
    uuid: "root",
    name: "Synthetic",
    parentUuid: null,
    children: [],
    entries: [],
    tagNames: ["repaired.tag"],
  },
});
let state = makeState(1);
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args = {}) => {
    calls.push({ command, args });
    if (command === "open_vault") return { sessionId, state };
    if (command === "list_sessions")
      return state
        ? [{ sessionId, path: state.path, fileName: state.fileName, dirty: state.dirty }]
        : [];
    if (command === "get_vault_state") return state;
    if (command === "get_config") return {};
    if (command === "set_config") return args.config;
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    if (command === "database_maintenance_offer") return { token: "synthetic-token", revision: 1 };
    if (command === "maintain_database") {
      if (delay)
        return new Promise((resolve) => {
          pending = resolve;
        });
      state = makeState(2);
      return { state, deleted: 0, changed: 5 };
    }
    if (command === "close_all_vaults") {
      state = null;
      return;
    }
    throw Error("Unexpected synthetic command " + command);
  },
};
const { vault } = await import("../src/lib/services/vault.ts");
const { appSettings } = await import("../src/lib/services/settings.ts");
after(() => appSettings.destroy());

test("complete service forwards repairTags consent and commits exact changed-list result", async () => {
  await vault.open("synthetic-tags.kdbx", "");
  const offer = await vault.databaseMaintenanceOffer(1);
  assert.deepEqual(offer, { token: "synthetic-token", revision: 1 });
  calls.length = 0;
  const result = await vault.maintainDatabase("repairTags", 1, offer.token);
  assert.equal(result.changed, 5);
  assert.equal(result.deleted, 0);
  assert.equal(vault.get().revision, 2);
  assert.deepEqual(vault.get().root.tagNames, ["repaired.tag"]);
  assert.deepEqual(calls.find(({ command }) => command === "maintain_database").args, {
    sessionId: "synthetic-tags-1",
    kind: "repairTags",
    expectedRevision: 1,
    token: "synthetic-token",
  });
});

test("complete service rejects delayed repair publication after closing its source epoch", async () => {
  delay = true;
  const operation = vault.maintainDatabase("repairTags", 2, "synthetic-token");
  const rejected = assert.rejects(operation);
  for (let i = 0; i < 100 && !pending; i++) await new Promise((resolve) => setTimeout(resolve, 1));
  assert(pending, "actual maintenance IPC reached bounded synthetic worker");
  await vault.closeAll();
  pending({ state: makeState(3), deleted: 0, changed: 7 });
  await rejected;
  assert.equal(vault.get(), null);
  assert.equal(vault.getActiveSessionId(), null);
});
