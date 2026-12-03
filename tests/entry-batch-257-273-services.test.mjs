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
    if (command === "clear_saved_credential") return Promise.resolve();
    if (
      !["set_config", "entry_quick_edit_offer", "export_xml", "export_kdbx", ...commands].includes(
        command,
      )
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
test("complete entry services submit captured IDs destination order token and strict settings before publication", async () => {
  for (const command of commands) {
    const sessionId = await fixture(),
      selected =
        command === "reorder_entries"
          ? [E[4], E[2], E[2]]
          : command === "move_entries_previous_parent"
            ? [E[6], E[2], E[1]]
            : [E[6], E[4], E[1], E[4], E[0]],
      operation = begin(command, () => true, selected);
    selected.splice(0, selected.length, E[7]);
    (await waiting("entry_quick_edit_offer")).resolve({ revision: 1, token });
    const p = await waiting(command);
    assert.equal(p.args.sessionId, sessionId);
    assert.equal(p.args.expectedRevision, 1);
    assert.equal(p.args.token, token);
    assert.deepEqual(
      p.args.uuids,
      command === "reorder_entries"
        ? [E[2], E[4]]
        : command === "move_entries_previous_parent"
          ? [E[6], E[2], E[1]]
          : [E[6], E[4], E[1], E[0]],
    );
    if (command === "move_entries_to_group") assert.equal(p.args.groupUuid, B);
    if (command === "reorder_entries") assert.equal(p.args.movement, "top");
    assert(
      calls.findIndex((c) => c.command === "set_config") <
        calls.findIndex((c) => c.command === command),
    );
    p.resolve(reply(command, sessionId));
    const result = await operation;
    assert.equal(result.state, vault.get());
    assert.equal(result.state.revision, 2);
  }
});
test("reorder and move no-op preserve dirty revision and exact raw result", async () => {
  for (const command of ["reorder_entries", "move_entries_to_group"]) {
    const sessionId = await fixture(),
      operation = begin(command, () => true, command === "reorder_entries" ? [E[1]] : [E[6]]);
    (await waiting("entry_quick_edit_offer")).resolve({ revision: 1, token });
    (await waiting(command)).resolve(reply(command, sessionId, true));
    const result = await operation;
    assert.equal(result.changed, 0);
    assert.equal(result.state, vault.get());
    assert.equal(result.state.revision, 1);
    assert.equal(result.state.dirty, false);
  }
});
test("every offer settings and mutation yield rejects caller active ABA epoch and close without late publication", async () => {
  for (const command of commands)
    for (const boundary of ["offer", "settings", "mutation"])
      for (const change of ["caller", "active", "aba", "epoch", "close"]) {
        const sessionId = await fixture();
        let otherSessionId,
          transition,
          transitionReply;
        if (change === "active" || change === "aba") {
          await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
          otherSessionId = vault.getActiveSessionId();
          await vault.setActiveSession(sessionId);
          assert.notEqual(otherSessionId, sessionId);
          assert.equal(vault.getActiveSessionId(), sessionId);
        }
        if (change === "epoch" || change === "close") {
          // Let the transition's actual strict flush finish before holding the
          // mutation ACK. Its native reply alone waits for the selected yield.
          delayRefresh = change === "epoch";
          delayClose = change === "close";
          transition = change === "epoch" ? vault.refreshRemote() : vault.closeAll();
          transitionReply = await waiting(
            change === "epoch" ? "refresh_remote_vault" : "close_all_vaults",
          );
          delayRefresh = false;
          delayClose = false;
          assert.equal(vault.getActiveSessionId(), sessionId);
          assert.equal(active, sessionId);
          assert.equal(sessions.has(sessionId), true);
          if (change === "epoch") assert.equal(transitionReply.args.sessionId, sessionId);
          const transitionCommand =
            change === "epoch" ? "refresh_remote_vault" : "close_all_vaults";
          const flushCall = calls.findIndex((call) => call.command === "set_config");
          assert(flushCall >= 0);
          assert(flushCall < calls.findIndex((call) => call.command === transitionCommand));
        }
        // Queue a nonsecret, same-value snapshot after transition preparation.
        appSettings.updateGeneral("showDescriptions", true);
        delayConfig = true;
        let current = true;
        const settled = Promise.allSettled([begin(command, () => current)]);
        let p = await waiting("entry_quick_edit_offer");
        if (boundary !== "offer") {
          p.resolve({ revision: 1, token });
          p = await waiting("set_config");
        }
        if (boundary === "mutation") {
          p.resolve(p.args.config);
          p = await waiting(command);
        }
        if (change === "caller") current = false;
        if (change === "active" || change === "aba") {
          await vault.setActiveSession(otherSessionId);
          assert.equal(vault.getActiveSessionId(), otherSessionId);
          if (change === "aba") await vault.setActiveSession(sessionId);
          if (change === "aba") assert.equal(vault.getActiveSessionId(), sessionId);
        }
        if (transitionReply) {
          transitionReply.resolve();
          await transition;
          if (change === "close") {
            assert.equal(vault.getActiveSessionId(), null);
            assert.equal(vault.get(), null);
            assert.equal(sessions.size, 0);
          } else {
            assert.equal(vault.getActiveSessionId(), sessionId);
            assert.equal(vault.get().databaseName, "Synthetic replacement");
          }
        }
        p.resolve(
          boundary === "offer"
            ? { revision: 1, token }
            : boundary === "settings"
              ? p.args.config
              : reply(command, sessionId),
        );
        assert.equal(
          (await settledStrict(settled, command + "/" + boundary + "/" + change))[0].status,
          "rejected",
        );
        assert.notEqual(vault.get()?.revision, 2);
      }
});
test("invalid selection readonly revision token and strict settings fail before mutation IPC", async () => {
  for (const command of commands) {
    await fixture();
    await assert.rejects(begin(command, () => true, []));
    assert.equal(
      calls.some((c) => commands.includes(c.command)),
      false,
    );
    await fixture();
    delayConfig = true;
    const settled = Promise.allSettled([begin(command)]);
    (await waiting("entry_quick_edit_offer")).resolve({ revision: 1, token });
    (await waiting("set_config")).reject(Error("synthetic settings refusal"));
    assert.equal((await settledStrict(settled, command))[0].status, "rejected");
    assert.equal(
      calls.some((c) => c.command === command),
      false,
    );
    await fixture();
    const tokenSettled = Promise.allSettled([begin(command)]);
    (await waiting("entry_quick_edit_offer")).resolve({ revision: 9, token });
    assert.equal((await settledStrict(tokenSettled, command))[0].status, "rejected");
  }
});
test("malformed count revision membership provenance and reordered collection replies never publish", async () => {
  for (const command of commands)
    for (const change of [
      "null",
      "count",
      "revision",
      "readonly",
      "membership",
      "provenance",
      "order",
    ]) {
      if (command === "move_entries_previous_parent" && change === "order") continue;
      const sessionId = await fixture(),
        settled = Promise.allSettled([begin(command)]);
      (await waiting("entry_quick_edit_offer")).resolve({ revision: 1, token });
      let result = reply(command, sessionId);
      if (change === "null") result = null;
      else if (change === "count") result.changed = 99;
      else if (change === "revision") result.state.revision = 9;
      else if (change === "readonly") result.state.readOnly = true;
      else if (change === "membership") result.state.root.children[0].entries.push(e(id(999), A));
      else if (change === "provenance")
        result.state.root.children[0].entries[0].previousParentUuid = id(998);
      else if (change === "order") result.state.root.children[0].entries.reverse();
      (await waiting(command)).resolve(result);
      assert.equal((await settledStrict(settled, command + "/" + change))[0].status, "rejected");
      assert.equal(vault.get().revision, 1);
    }
});
test("XML and KDBX export source topology guards reject ABA during strict settings and native replies", async () => {
  for (const kind of ["xml", "kdbx"])
    for (const boundary of ["settings", "native"]) {
      const sessionId = await fixture();
      await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
      const otherSessionId = vault.getActiveSessionId();
      await vault.setActiveSession(sessionId);
      assert.notEqual(otherSessionId, sessionId);
      assert.equal(vault.getActiveSessionId(), sessionId);
      appSettings.updateGeneral("showDescriptions", true);
      delayConfig = true;
      const command = kind === "xml" ? "export_xml" : "export_kdbx";
      const scope = { kind: "entries", uuids: [E[1]], parentGroups: true },
        key = { password: "synthetic-output-only", keyfile: "C:/synthetic/output.key" };
      const settled = Promise.allSettled([
        kind === "xml"
          ? vault.exportText("xml", "C:/synthetic/output.xml", false, () => true, scope)
          : vault.exportKdbx("C:/synthetic/output.kdbx", scope, key, () => true),
      ]);
      scope.uuids.push(E[7]);
      key.password = "caller changed";
      let p = await waiting("set_config");
      if (boundary === "native") {
        p.resolve(p.args.config);
        p = await waiting(command);
        assert.deepEqual(p.args.scope.uuids, [E[1]]);
        if (kind === "kdbx") {
          assert.equal(p.args.key.password, "synthetic-output-only");
          assert.notEqual(p.args.key, key);
        }
      }
      await vault.setActiveSession(otherSessionId);
      assert.equal(vault.getActiveSessionId(), otherSessionId);
      await vault.setActiveSession(sessionId);
      assert.equal(vault.getActiveSessionId(), sessionId);
      p.resolve(boundary === "settings" ? p.args.config : { postActionFailed: false });
      assert.equal((await settledStrict(settled, kind + "/" + boundary))[0].status, "rejected");
      if (boundary === "native" && kind === "kdbx") {
        assert.equal(p.args.key.password, "");
        assert.equal(p.args.key.keyfile, null);
      }
      assert.equal(key.password, "caller changed");
    }
});
test("exports preserve scopes and only owned output key is cleared on success and refusal", async () => {
  for (const kind of ["xml", "kdbx"])
    for (const refused of [false, true]) {
      await fixture();
      const command = kind === "xml" ? "export_xml" : "export_kdbx",
        scope = { kind: "group", uuid: A, parentGroups: false },
        key = { password: "synthetic-output-only", keyfile: null };
      const settled = Promise.allSettled([
        kind === "xml"
          ? vault.exportText("xml", "C:/synthetic/output.xml", false, () => true, scope)
          : vault.exportKdbx("C:/synthetic/output.kdbx", scope, key, () => true),
      ]);
      scope.uuid = B;
      const p = await waiting(command);
      assert.equal(p.args.scope.uuid, A);
      if (refused) p.reject(Error("synthetic export refusal"));
      else p.resolve({ postActionFailed: true });
      const result = (await settled)[0];
      assert.equal(result.status, refused ? "rejected" : "fulfilled");
      if (!refused) assert.equal(result.value.postActionFailed, true);
      if (kind === "kdbx") {
        assert.equal(p.args.key.password, "");
        assert.equal(p.args.key.keyfile, null);
        assert.equal(key.password, "synthetic-output-only");
      }
    }
});
