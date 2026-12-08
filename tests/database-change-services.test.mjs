import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const storage = new Map();
globalThis.localStorage = {
  getItem: (key) => storage.get(key) ?? null,
  setItem: (key, value) => storage.set(key, String(value)),
  removeItem: (key) => storage.delete(key),
};
globalThis.window = globalThis;
const id = (n) => "12345678-1234-4234-8234-" + n.toString(16).padStart(12, "0");
const G = id(1),
  E = Array.from({ length: 5 }, (_, n) => id(100 + n));
function snapshot(sessionId) {
  const entry = (uuid, groupUuid) => ({
    uuid,
    groupUuid,
    title: "Synthetic public",
    qualityCheck: true,
    username: "Synthetic user",
    historyCount: uuid === E[0] ? 2 : 0,
  });
  return {
    path: "C:/synthetic/report.kdbx",
    fileName: sessionId + ".kdbx",
    revision: 7,
    dirty: false,
    readOnly: true,
    root: {
      uuid: "root",
      parentUuid: null,
      name: "Root",
      enableSearching: true,
      entries: [entry(E[0], "root"), entry(E[1], "root")],
      children: [
        {
          uuid: G,
          parentUuid: "root",
          name: "Group",
          enableSearching: true,
          children: [],
          entries: [entry(E[2], G), entry(E[3], G)],
        },
      ],
    },
  };
}
const sessions = new Map(),
  calls = [],
  pending = [];
let active,
  sequence = 0;
globalThis.__TAURI_INTERNALS__ = {
  invoke(command, args = {}) {
    calls.push({ command, args });
    if (command === "open_vault") {
      active = "synthetic-report-" + ++sequence;
      const state = snapshot(active);
      sessions.set(active, state);
      return Promise.resolve({ sessionId: active, state });
    }
    if (command === "close_all_vaults") {
      sessions.clear();
      active = null;
      return Promise.resolve();
    }
    if (command === "list_sessions")
      return Promise.resolve(
        [...sessions.keys()].map((sessionId) => ({
          sessionId,
          path: sessions.get(sessionId).path,
          fileName: sessions.get(sessionId).fileName,
          dirty: false,
        })),
      );
    if (command === "set_active_session") {
      active = args.sessionId;
      return Promise.resolve(sessions.get(active));
    }
    if (command === "get_vault_state") return Promise.resolve(sessions.get(args.sessionId) ?? null);
    if (command === "set_config") return Promise.resolve(args.config);
    if (command === "cancel_advanced_search" || command === "clear_saved_credential")
      return Promise.resolve();
    if (["find_database_changes"].includes(command))
      return new Promise((resolve, reject) =>
        pending.push({ command, args, resolve, reject, used: false }),
      );
    return Promise.reject(Error("Unexpected synthetic command " + command));
  },
};
const { vault } = await import("../src/lib/services/vault.ts");
async function fixture() {
  await vault.closeAll();
  await vault.open("C:/synthetic/report.kdbx", "synthetic-master");
  calls.length = 0;
  pending.length = 0;
  return vault.getActiveSessionId();
}
async function waiting(command) {
  for (let turn = 0; turn < 100; turn++) {
    const current = pending.find((p) => p.command === command && !p.used);
    if (current) {
      current.used = true;
      return current;
    }
    await new Promise((resolve) => setImmediate(resolve));
  }
  assert.fail("Missing held report command " + command);
}

const record = (n, overrides = {}) => ({
  id: id(500 + n),
  batchId: id(900 + n),
  time: "2026-01-01T00:00:0" + n + ".000000000Z",
  objectType: "entry",
  objectId: E[n % E.length],
  name: "Synthetic public",
  action: "modified",
  changes: ["password"],
  ...overrides,
});
const reply = () => ({
  revision: 7,
  records: [record(3), record(2), record(1), record(0)],
});
test("actual journal service sends captured identity and returns the report without vault publication", async () => {
  const sessionId = await fixture(),
    original = vault.get(),
    epoch = vault.getSessionEpoch(sessionId);
  const operation = vault.findDatabaseChanges(7, id(900), () => true),
    p = await waiting("find_database_changes"),
    result = reply();
  assert.deepEqual(p.args, { sessionId, revision: 7, requestId: id(900) });
  p.resolve(result);
  const actual = await operation;
  assert.deepEqual(actual, result);
  assert.equal(vault.get(), original);
  assert.equal(vault.getSessionEpoch(sessionId), epoch);
  assert.deepEqual(
    calls.map((c) => c.command),
    ["find_database_changes"],
  );
});
test("actual journal service rejects invalid callers and mismatched results before any publication", async () => {
  for (const [revision, requestId, current] of [
    [-1, id(900), true],
    [0.5, id(900), true],
    [8, id(900), true],
    [7, "bad", true],
    [7, id(900), false],
  ]) {
    await fixture();
    await assert.rejects(vault.findDatabaseChanges(revision, requestId, () => current));
    assert.equal(calls.length, 0);
    assert.equal(pending.length, 0);
  }
  for (const mutate of [
    (v) => (v.revision = 8),
    (v) => (v.records = "not a list"),
    (v) => delete v.records,
  ]) {
    await fixture();
    const original = vault.get(),
      result = reply();
    mutate(result);
    const operation = vault.findDatabaseChanges(7, id(900));
    const observed = operation.then(
      () => ({ ok: true }),
      (error) => ({ ok: false, error }),
    );
    (await waiting("find_database_changes")).resolve(result);
    assert.equal((await observed).ok, false);
    assert.equal(vault.get(), original);
  }
});
test("actual journal service refuses active ABA and caller retirement at held IPC", async () => {
  for (const change of ["active", "caller"]) {
    const sessionId = await fixture();
    let other;
    if (change === "active") {
      await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
      other = vault.getActiveSessionId();
      await vault.setActiveSession(sessionId);
    }
    let current = true;
    const operation = vault.findDatabaseChanges(7, id(900), () => current);
    const observed = operation.then(
      () => ({ ok: true }),
      (error) => ({ ok: false, error }),
    );
    const p = await waiting("find_database_changes");
    if (change === "active") await vault.setActiveSession(other);
    else current = false;
    p.resolve(reply());
    assert.equal((await observed).ok, false);
    assert.equal(vault.getActiveSessionId(), change === "active" ? other : sessionId);
  }
});
