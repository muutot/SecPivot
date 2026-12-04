import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const storage = new Map();
globalThis.localStorage = {
  getItem: (k) => storage.get(k) ?? null,
  setItem: (k, v) => storage.set(k, String(v)),
  removeItem: (k) => storage.delete(k),
};
globalThis.window = globalThis;
const id = (n) => "12345678-1234-4234-8234-" + n.toString(16).padStart(12, "0");
const A = id(1),
  B = id(2),
  BIN = id(3),
  E = [0, 1, 2, 3, 4, 5, 6, 7].map((n) => id(100 + n)),
  token = id(900);
const e = (uuid, groupUuid, previousParentUuid = null) => ({
  uuid,
  groupUuid,
  previousParentUuid,
  favorite: false,
});
const g = (uuid, parentUuid, entries = [], children = [], extra = {}) => ({
  uuid,
  parentUuid,
  name: uuid,
  entries,
  children,
  ...extra,
});
function snapshot(sessionId, revision = 1) {
  return {
    path: "C:/synthetic/" + sessionId + ".kdbx",
    fileName: sessionId + ".kdbx",
    revision,
    dirty: revision > 1,
    readOnly: false,
    customIcons: {},
    root: g(
      "root",
      null,
      [e(E[0], "root", A)],
      [
        g(A, "root", [e(E[1], A, B), e(E[2], A, "root"), e(E[3], A, A), e(E[4], A), e(E[5], A)]),
        g(B, "root", [e(E[6], B, A)]),
        g(BIN, "root", [e(E[7], BIN, A)], [], { isRecycleBin: true }),
      ],
    ),
  };
}
const sessions = new Map(),
  calls = [],
  pending = [];
let active = null,
  sequence = 0,
  delayConfig = false,
  delayRefresh = false,
  delayClose = false;
const commands = ["reorder_entries", "move_entries_previous_parent", "move_entries_to_group"];
globalThis.__TAURI_INTERNALS__ = {
  invoke(command, args = {}) {
    calls.push({ command, args });
    if (command === "open_vault") {
      active = "synthetic-entry-" + ++sequence;
      const state = snapshot(active);
      sessions.set(active, state);
      return Promise.resolve({ sessionId: active, state });
    }
    if (command === "close_all_vaults") {
      if (delayClose)
        return new Promise((resolve, reject) =>
          pending.push({
            command,
            args,
            resolve: () => {
              sessions.clear();
              active = null;
              resolve();
            },
            reject,
            used: false,
          }),
        );
      sessions.clear();
      active = null;
      return Promise.resolve();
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
    if (command === "set_active_session") {
      active = args.sessionId;
      return Promise.resolve(sessions.get(active));
    }
    if (command === "get_vault_state") return Promise.resolve(sessions.get(args.sessionId) ?? null);
    if (command === "refresh_remote_vault") {
      const state = snapshot(args.sessionId);
      state.databaseName = "Synthetic replacement";
      if (delayRefresh)
        return new Promise((resolve, reject) =>
          pending.push({
            command,
            args,
            resolve: () => {
              sessions.set(args.sessionId, state);
              resolve(state);
            },
            reject,
            used: false,
          }),
        );
      sessions.set(args.sessionId, state);
      return Promise.resolve(state);
    }
    if (command === "set_config" && !delayConfig) return Promise.resolve(args.config);
    if (command === "cancel_advanced_search") return Promise.resolve();
    if (command === "clear_saved_credential") return Promise.resolve();
    if (
      ![
        "set_config",
        "entry_quick_edit_offer",
        "export_xml",
        "export_kdbx",
        "find_expiry_entries",
        ...commands,
      ].includes(command)
    )
      return Promise.reject(Error("Unexpected synthetic command " + command));
    return new Promise((resolve, reject) =>
      pending.push({ command, args, resolve, reject, used: false }),
    );
  },
};
const { vault } = await import("../src/lib/services/vault.ts");
const { appSettings } = await import("../src/lib/services/settings.ts");
async function fixture() {
  delayConfig = false;
  delayRefresh = false;
  delayClose = false;
  await vault.closeAll();
  await vault.open("C:/synthetic/open.kdbx", "synthetic-master");
  calls.length = 0;
  pending.length = 0;
  return vault.getActiveSessionId();
}
async function waiting(command) {
  for (let turn = 0; turn < 100; turn++) {
    const p = pending.find((p) => p.command === command && !p.used);
    if (p) {
      p.used = true;
      return p;
    }
    await new Promise((resolve) => setImmediate(resolve));
  }
  assert.fail("No pending synthetic " + command);
}
function begin(command, guard = () => true, selected) {
  if (command === "reorder_entries")
    return vault.reorderEntries(selected ?? [E[4], E[2], E[2]], "top", 1, guard);
  if (command === "move_entries_previous_parent")
    return vault.moveEntriesPreviousParent(selected ?? [E[6], E[2], E[1]], 1, guard);
  return vault.moveEntriesToGroup(selected ?? [E[6], E[4], E[1], E[4], E[0]], B, 1, guard);
}
function reply(command, sessionId, noOp = false) {
  const state = snapshot(sessionId, noOp ? 1 : 2);
  if (noOp) return { changed: 0, state };
  const root = state.root,
    a = root.children[0],
    b = root.children[1];
  if (command === "reorder_entries") {
    a.entries = [a.entries[1], a.entries[3], a.entries[0], a.entries[2], a.entries[4]];
    return { changed: 2, state };
  }
  if (command === "move_entries_previous_parent") {
    const e6 = b.entries.pop(),
      e2 = a.entries[1],
      e1 = a.entries[0];
    a.entries = a.entries.slice(2);
    e6.groupUuid = A;
    e6.previousParentUuid = B;
    a.entries.push(e6);
    e2.groupUuid = "root";
    e2.previousParentUuid = A;
    root.entries.push(e2);
    e1.groupUuid = B;
    e1.previousParentUuid = A;
    b.entries.push(e1);
    return { changed: 3, state };
  }
  const e4 = a.entries[3],
    e1 = a.entries[0],
    e0 = root.entries[0];
  a.entries = [a.entries[1], a.entries[2], a.entries[4]];
  root.entries = [];
  for (const item of [e4, e1, e0]) {
    item.previousParentUuid = item.groupUuid;
    item.groupUuid = B;
    b.entries.push(item);
  }
  return { changed: 3, state };
}
async function settledStrict(settled, label) {
  let outcome,
    unexpected = false;
  settled.then((v) => (outcome = v));
  for (let turn = 0; turn < 100; turn++) {
    for (const p of pending.filter(
      (p) => [...commands, "export_xml", "export_kdbx"].includes(p.command) && !p.used,
    )) {
      unexpected = true;
      p.used = true;
      p.reject(Error("Unexpected stale native operation " + label));
    }
    if (outcome) {
      assert.equal(unexpected, false, label);
      return outcome;
    }
    await new Promise((resolve) => setImmediate(resolve));
  }
  for (const p of pending.filter((p) => !p.used)) {
    p.used = true;
    p.reject(Error("Synthetic settlement timeout"));
  }
  assert.fail("Synthetic settlement timeout " + label);
}

test("actual service validates nine ranges and strict source request before IPC without settings or mutation", async () => {
  for (const range of [
    "expired",
    "day1",
    "day2",
    "day3",
    "week1",
    "week2",
    "month1",
    "month2",
    "future",
  ]) {
    const sessionId = await fixture(),
      original = vault.get(),
      epoch = vault.getSessionEpoch(sessionId);
    original.readOnly = true;
    const requestId = id(900);
    const operation = vault.findExpiry(range, 1, requestId, () => true);
    const p = await waiting("find_expiry_entries");
    assert.deepEqual(p.args, { sessionId, range, revision: 1, requestId });
    p.resolve({ revision: 1, entryIds: [E[6], E[0], E[7]] });
    const result = await operation;
    assert.deepEqual(result, { revision: 1, entryIds: [E[6], E[0], E[7]] });
    assert.equal(vault.get(), original);
    assert.equal(vault.getSessionEpoch(sessionId), epoch);
    assert.equal(calls.filter((c) => c.command === "set_config").length, 0);
    assert.equal(calls.filter((c) => commands.includes(c.command)).length, 0);
  }
});
test("actual service rejects invalid range revision UUID request or caller before native access", async () => {
  for (const [range, revision, requestId, guard] of [
    ["wrong", 1, id(900), () => true],
    ["DAY1", 1, id(900), () => true],
    ["expired", -1, id(900), () => true],
    ["expired", 0.5, id(900), () => true],
    ["expired", Number.MAX_SAFE_INTEGER + 1, id(900), () => true],
    ["expired", 1, "bad", () => true],
    ["expired", 1, "12345678-1234-1234-8234-123456789abc", () => true],
    ["expired", 1, id(900), () => false],
    ["expired", 2, id(900), () => true],
  ]) {
    await fixture();
    await assert.rejects(vault.findExpiry(range, revision, requestId, guard));
    assert.equal(pending.length, 0);
    assert.equal(calls.length, 0);
  }
});
test("actual service response rejects unknown duplicate sparse wrong revision and malformed membership without mutation", async () => {
  for (const result of [
    { revision: 2, entryIds: [] },
    { revision: 1, entryIds: ["unknown"] },
    { revision: 1, entryIds: [E[1], E[1]] },
    { revision: 1, entryIds: Array(1) },
    { revision: 1, entryIds: null },
    { revision: 1, entryIds: [1] },
  ]) {
    await fixture();
    const original = vault.get(),
      operation = vault.findExpiry("future", 1, id(900));
    const settled = operation.then(
      () => ({ ok: true }),
      (error) => ({ ok: false, error }),
    );
    (await waiting("find_expiry_entries")).resolve(result);
    assert.equal((await settled).ok, false);
    assert.equal(vault.get(), original);
  }
});
test("held real service IPC refuses active away-back refresh epoch and caller changes", async () => {
  for (const change of ["active", "aba", "refresh", "close", "caller"]) {
    const sessionId = await fixture();
    let other;
    if (change === "active" || change === "aba") {
      await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
      other = vault.getActiveSessionId();
      await vault.setActiveSession(sessionId);
    }
    let current = true;
    calls.length = 0;
    const original = vault.get(),
      operation = vault.findExpiry("future", 1, id(900), () => current),
      settled = operation.then(
        () => ({ ok: true }),
        (error) => ({ ok: false, error }),
      );
    const p = await waiting("find_expiry_entries");
    if (change === "active" || change === "aba") {
      await vault.setActiveSession(other);
      if (change === "aba") await vault.setActiveSession(sessionId);
    }
    if (change === "refresh") {
      sessions.set(sessionId, snapshot(sessionId));
      await vault.refresh();
      assert.notEqual(vault.get(), original, "refresh must publish a replacement raw state");
    }
    if (change === "close") await vault.closeAll();
    if (change === "caller") current = false;
    p.resolve({ revision: 1, entryIds: [E[1]] });
    const result = await settled;
    assert.equal(result.ok, false, change);
    assert.equal(result.error.message, "EXPIRY_FIND_STALE", change);
    if (change === "caller" || change === "aba") assert.equal(vault.get(), original);
  }
});
test("actual service copied expiry results and cancellation leave publication untouched", async () => {
  await fixture();
  const original = vault.get(),
    ids = [E[1]],
    operation = vault.findExpiry("future", 1, id(900));
  (await waiting("find_expiry_entries")).resolve({ revision: 1, entryIds: ids });
  const result = await operation;
  ids.push(E[2]);
  assert.deepEqual(result.entryIds, [E[1]]);
  await vault.cancelAdvancedSearch(id(900));
  assert.deepEqual(calls.at(-1), {
    command: "cancel_advanced_search",
    args: { requestId: id(900) },
  });
  assert.equal(vault.get(), original);
});
