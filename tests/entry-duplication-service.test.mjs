import assert from "node:assert/strict";
import { register } from "node:module";
import test, { after } from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
const sessions = new Map();
const pending = [],
  calls = [];
let active,
  sequence = 0;
function state(id, revision = 1) {
  return {
    path: `C:/synthetic/${id}.kdbx`,
    fileName: `${id}.kdbx`,
    revision,
    dirty: revision > 1,
    readOnly: false,
    root: { uuid: "root", name: "", entries: [], children: [] },
    customIcons: {},
  };
}
globalThis.__TAURI_INTERNALS__ = {
  invoke(command, args = {}) {
    calls.push({ command, args });
    if (command === "set_config") return Promise.resolve(args.config);
    if (command === "open_vault") {
      active = `synthetic-${++sequence}`;
      const s = state(active);
      sessions.set(active, s);
      return Promise.resolve({ sessionId: active, state: s });
    }
    if (command === "list_sessions")
      return Promise.resolve(
        [...sessions.keys()]
          .sort((a, b) => Number(b === active) - Number(a === active))
          .map((sessionId) => ({
            sessionId,
            path: sessions.get(sessionId).path,
            fileName: sessions.get(sessionId).fileName,
            dirty: false,
          })),
      );
    if (command === "get_vault_state") return Promise.resolve(sessions.get(args.sessionId));
    if (command === "refresh_remote_vault") {
      const s = state(args.sessionId);
      sessions.set(args.sessionId, s);
      return Promise.resolve(s);
    }
    if (command === "close_all_vaults") {
      sessions.clear();
      active = null;
      return Promise.resolve();
    }
    if (command === "get_entry_username") return Promise.resolve("synthetic-resolved");
    if (command === "duplicate_entries")
      return new Promise((resolve) => pending.push({ args, resolve }));
    throw new Error(`Unexpected synthetic command ${command}`);
  },
};
const { vault } = await import("../src/lib/services/vault.ts");
const { appSettings } = await import("../src/lib/services/settings.ts");
const realFlush = appSettings.flush;
after(async () => {
  appSettings.flush = realFlush;
  await vault.closeAll();
  appSettings.destroy();
});
async function fixture() {
  appSettings.flush = realFlush;
  await vault.closeAll();
  await vault.open("C:/synthetic/test.kdbx", "synthetic-master");
  calls.length = 0;
  return vault.getActiveSessionId();
}
test("actual duplication copies targets before yielding, flushes strictly and retains its original owner", async () => {
  const owner = await fixture();
  let release;
  appSettings.flush = (strict) => {
    assert.equal(strict, true);
    return new Promise((resolve) => (release = resolve));
  };
  const ids = ["synthetic-entry"];
  const task = vault.callInSession(owner, () => vault.duplicateEntries(ids));
  ids.push("changed-after-call");
  assert.equal(pending.length, 0);
  appSettings.flush = realFlush;
  await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
  const other = vault.getActiveSessionId();
  release();
  await new Promise((resolve) => setImmediate(resolve));
  const mutation = pending.shift();
  assert.deepEqual(mutation.args, { sessionId: owner, uuids: ["synthetic-entry"] });
  mutation.resolve({ uuids: ["synthetic-copy"], state: state(owner, 2) });
  const result = await task;
  assert.deepEqual(result.uuids, ["synthetic-copy"]);
  assert.equal(vault.getActiveSessionId(), other);
  assert.equal(vault.get().path, state(other).path);
  assert.equal(
    await vault.callInSession(owner, () => vault.getEntryUsername("synthetic-copy")),
    "synthetic-resolved",
  );
  assert.deepEqual(calls.at(-1), {
    command: "get_entry_username",
    args: { sessionId: owner, uuid: "synthetic-copy" },
  });
});
test("actual duplication refuses failed preference persistence and closed or replaced epochs", async () => {
  for (const mode of ["persist-failure", "closed-before", "replaced-before", "replaced-after"]) {
    const owner = await fixture();
    let release;
    appSettings.flush = (strict) => {
      assert.equal(strict, true);
      if (mode === "persist-failure") return Promise.reject(new Error("Synthetic config failure"));
      return new Promise((resolve) => (release = resolve));
    };
    const task = vault.duplicateEntries(["synthetic-entry"]);
    const refusal = assert.rejects(task);
    appSettings.flush = realFlush;
    if (mode === "persist-failure") {
      await refusal;
      assert.equal(pending.length, 0);
      continue;
    }
    if (mode === "closed-before") await vault.closeAll();
    if (mode === "replaced-before") await vault.refreshRemote();
    release();
    await new Promise((resolve) => setImmediate(resolve));
    if (mode === "replaced-after") {
      const mutation = pending.shift();
      assert.equal(mutation.args.sessionId, owner);
      await vault.refreshRemote();
      mutation.resolve({ uuids: ["stale-copy"], state: state(owner, 100) });
    }
    await refusal;
    assert.equal(pending.length, 0);
    if (mode !== "closed-before") assert.equal(vault.get().revision, 1);
  }
});
