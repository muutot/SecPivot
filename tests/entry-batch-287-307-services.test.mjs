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
    if (["find_duplicate_passwords", "find_password_quality"].includes(command))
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
const methods = [
  {
    command: "find_duplicate_passwords",
    method: "findDuplicatePasswords",
    error: "DUPLICATE_PASSWORD_FIND_STALE",
  },
  {
    command: "find_password_quality",
    method: "findPasswordQuality",
    error: "PASSWORD_QUALITY_FIND_STALE",
  },
];
const reply = (command) =>
  command === "find_duplicate_passwords"
    ? {
        revision: 7,
        groups: [
          [E[0], E[2]],
          [E[1], E[3]],
        ],
      }
    : {
        revision: 7,
        model: "secpivot-pattern-v1",
        rows: [
          { entryId: E[2], quality: 3 },
          { entryId: E[0], quality: 8 },
          { entryId: E[1], quality: 8 },
        ],
      };
test("actual report services send only captured identity and return fresh copied metadata without publication or persistence", async () => {
  for (const item of methods) {
    const sessionId = await fixture(),
      original = vault.get(),
      epoch = vault.getSessionEpoch(sessionId);
    const operation = vault[item.method](7, id(900), () => true),
      p = await waiting(item.command),
      result = reply(item.command);
    assert.deepEqual(p.args, { sessionId, revision: 7, requestId: id(900) });
    p.resolve(result);
    const actual = await operation;
    assert.deepEqual(actual, result);
    if (item.command === "find_duplicate_passwords") {
      result.groups[0].push(E[4]);
      assert.equal(actual.groups[0].length, 2);
    } else {
      result.rows[0].quality = 900;
      assert.equal(actual.rows[0].quality, 3);
    }
    assert.equal(vault.get(), original);
    assert.equal(vault.getSessionEpoch(sessionId), epoch);
    assert.deepEqual(
      calls.map((c) => c.command),
      [item.command],
    );
  }
});
test("actual report services refuse malformed request revision and caller before native access", async () => {
  for (const item of methods)
    for (const [revision, requestId, current] of [
      [-1, id(900), true],
      [0.5, id(900), true],
      [8, id(900), true],
      [7, "bad", true],
      [7, "12345678-1234-1234-8234-123456789abc", true],
      [7, id(900), false],
    ]) {
      await fixture();
      await assert.rejects(vault[item.method](revision, requestId, () => current));
      assert.equal(calls.length, 0);
      assert.equal(pending.length, 0);
    }
});
test("actual service rejects whole malformed duplicate or quality response without replacing raw source", async () => {
  for (const item of methods) {
    const malformed =
      item.command === "find_duplicate_passwords"
        ? [
            { revision: 8, groups: [] },
            { revision: 7, groups: [[E[0], E[0]]] },
            { revision: 7, groups: [[E[2], E[0]]] },
            { revision: 7, groups: [[E[0], "foreign"]] },
            { revision: 7, groups: Array(1) },
          ]
        : [
            { revision: 8, model: "secpivot-pattern-v1", rows: [] },
            { revision: 7, model: "official", rows: [] },
            { revision: 7, model: "secpivot-pattern-v1", rows: [{ entryId: E[0], quality: 3.5 }] },
            {
              revision: 7,
              model: "secpivot-pattern-v1",
              rows: [
                { entryId: E[2], quality: 3 },
                { entryId: E[0], quality: 3 },
              ],
            },
            { revision: 7, model: "secpivot-pattern-v1", rows: Array(1) },
          ];
    for (const result of malformed) {
      await fixture();
      const original = vault.get(),
        operation = vault[item.method](7, id(900));
      const observed = operation.then(
        () => ({ ok: true }),
        (error) => ({ ok: false, error }),
      );
      (await waiting(item.command)).resolve(result);
      assert.equal((await observed).ok, false);
      assert.equal(vault.get(), original);
    }
  }
});
test("actual held service result independently refuses active ABA refresh raw source and caller retirement", async () => {
  for (const item of methods)
    for (const change of ["active", "aba", "refresh", "caller", "close"]) {
      const sessionId = await fixture();
      let other;
      if (change === "active" || change === "aba") {
        await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
        other = vault.getActiveSessionId();
        await vault.setActiveSession(sessionId);
      }
      let current = true;
      const original = vault.get(),
        operation = vault[item.method](7, id(900), () => current);
      const observed = operation.then(
        () => ({ ok: true }),
        (error) => ({ ok: false, error }),
      );
      const p = await waiting(item.command);
      if (change === "active" || change === "aba") {
        await vault.setActiveSession(other);
        if (change === "aba") await vault.setActiveSession(sessionId);
      }
      if (change === "refresh") {
        sessions.set(sessionId, snapshot(sessionId));
        await vault.refresh();
        assert.notEqual(vault.get(), original);
      }
      if (change === "caller") current = false;
      if (change === "close") await vault.closeAll();
      p.resolve(reply(item.command));
      const outcome = await observed;
      assert.equal(outcome.ok, false, item.command + "/" + change);
      assert.equal(outcome.error.message, item.error);
      if (change === "caller") assert.equal(vault.get(), original);
    }
});
test("report cancellation uses the exact existing cancellation command without writing the vault", async () => {
  await fixture();
  const original = vault.get();
  await vault.cancelAdvancedSearch(id(900));
  assert.deepEqual(calls, [{ command: "cancel_advanced_search", args: { requestId: id(900) } }]);
  assert.equal(vault.get(), original);
});
