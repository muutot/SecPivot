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
    if (["find_history_events"].includes(command))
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

const event = (entryId, ordinal, second) => ({
  entryId,
  ordinal,
  time: "2026-01-01T00:00:0" + second + ".000000000Z",
  created: ordinal === 0,
  changes: [],
});
const reply = () => ({
  revision: 7,
  events: [
    event(E[0], 2, 3),
    event(E[0], 1, 2),
    event(E[0], 0, 1),
    event(E[1], 0, 1),
    event(E[2], 0, 1),
    event(E[3], 0, 1),
  ],
});
test("actual history service sends captured identity and copies the entire report without vault publication", async () => {
  const sessionId = await fixture(),
    original = vault.get(),
    epoch = vault.getSessionEpoch(sessionId);
  const operation = vault.findHistoryEvents(7, id(900), () => true),
    p = await waiting("find_history_events"),
    result = reply();
  assert.deepEqual(p.args, { sessionId, revision: 7, requestId: id(900) });
  p.resolve(result);
  const actual = await operation;
  assert.deepEqual(actual, result);
  result.events[0].time = "changed";
  assert.notEqual(actual.events[0].time, "changed");
  assert.equal(vault.get(), original);
  assert.equal(vault.getSessionEpoch(sessionId), epoch);
  assert.deepEqual(
    calls.map((c) => c.command),
    ["find_history_events"],
  );
});
test("actual history service rejects invalid callers and incomplete results before any publication", async () => {
  for (const [revision, requestId, current] of [
    [-1, id(900), true],
    [0.5, id(900), true],
    [8, id(900), true],
    [7, "bad", true],
    [7, id(900), false],
  ]) {
    await fixture();
    await assert.rejects(vault.findHistoryEvents(revision, requestId, () => current));
    assert.equal(calls.length, 0);
    assert.equal(pending.length, 0);
  }
  for (const mutate of [
    (v) => v.events.pop(),
    (v) => (v.events[0].ordinal = 0),
    (v) => (v.events[0].changes = [{ kind: "password", name: "secret", change: "modified" }]),
    (v) => (v.revision = 8),
  ]) {
    await fixture();
    const original = vault.get(),
      result = reply();
    mutate(result);
    const operation = vault.findHistoryEvents(7, id(900));
    const observed = operation.then(
      () => ({ ok: true }),
      (error) => ({ ok: false, error }),
    );
    (await waiting("find_history_events")).resolve(result);
    assert.equal((await observed).ok, false);
    assert.equal(vault.get(), original);
  }
});
test("actual history service refuses active ABA refresh close and caller retirement at held IPC", async () => {
  for (const change of ["active", "aba", "refresh", "close", "caller"]) {
    const sessionId = await fixture();
    let other;
    if (change === "active" || change === "aba") {
      await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
      other = vault.getActiveSessionId();
      await vault.setActiveSession(sessionId);
    }
    let current = true;
    const operation = vault.findHistoryEvents(7, id(900), () => current);
    const observed = operation.then(
      () => ({ ok: true }),
      (error) => ({ ok: false, error }),
    );
    const p = await waiting("find_history_events");
    if (change === "active" || change === "aba") {
      await vault.setActiveSession(other);
      if (change === "aba") await vault.setActiveSession(sessionId);
    }
    if (change === "refresh") {
      sessions.set(sessionId, snapshot(sessionId));
      await vault.refresh();
    }
    if (change === "close") await vault.closeAll();
    if (change === "caller") current = false;
    p.resolve(reply());
    const outcome = await observed;
    assert.equal(outcome.ok, false, change);
    assert.equal(outcome.error.message, "HISTORY_EVENT_FIND_STALE");
  }
});
