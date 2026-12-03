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
const sessions = new Map(),
  calls = [],
  pending = [];
let active = null,
  sequence = 0,
  delayConfig = false;
const uuid = "12345678-1234-1234-1234-123456789abc";
const other = "12345678-1234-1234-1234-123456789abd";
const token = "12345678-1234-1234-1234-123456789abe";
const origin = () => ({ revision: 1, token });
const png = "data:image/png;base64,AQID";
function snapshot(id, revision = 1) {
  return {
    path: `C:/synthetic/${id}.kdbx`,
    fileName: `${id}.kdbx`,
    revision,
    dirty: revision > 1,
    readOnly: false,
    customIcons: {},
    root: {
      uuid: "root",
      name: "",
      children: [{ uuid, name: "Synthetic group", children: [], entries: [] }],
      entries: [],
    },
  };
}
globalThis.__TAURI_INTERNALS__ = {
  invoke(command, args = {}) {
    calls.push({ command, args });
    switch (command) {
      case "open_vault": {
        active = `synthetic-icon-${++sequence}`;
        const state = snapshot(active);
        sessions.set(active, state);
        return Promise.resolve({ sessionId: active, state });
      }
      case "close_all_vaults":
        sessions.clear();
        active = null;
        return Promise.resolve();
      case "list_sessions":
        return Promise.resolve(
          [...sessions.keys()]
            .sort((a, b) => Number(b === active) - Number(a === active))
            .map((id) => ({
              sessionId: id,
              path: sessions.get(id).path,
              fileName: sessions.get(id).fileName,
              dirty: false,
            })),
        );
      case "set_active_session":
        active = args.sessionId;
        return Promise.resolve(sessions.get(active));
      case "get_vault_state":
        return Promise.resolve(sessions.get(args.sessionId) ?? null);
      case "refresh_remote_vault": {
        const state = snapshot(args.sessionId);
        state.databaseName = "Synthetic replacement";
        sessions.set(args.sessionId, state);
        return Promise.resolve(state);
      }
      case "set_config":
        if (!delayConfig) return Promise.resolve(args.config);
        break;
      case "clear_saved_credential":
        return Promise.resolve();
      case "get_custom_icon_catalog":
      case "get_custom_icon_previews":
      case "rename_custom_icon":
      case "delete_custom_icons":
      case "import_custom_icons":
      case "export_custom_icons":
      case "entry_quick_edit_offer":
      case "set_group_icon_selection":
      case "reorder_group":
        break;
      default:
        return Promise.reject(new Error(`Unexpected synthetic command: ${command}`));
    }
    return new Promise((resolve, reject) => pending.push({ command, args, resolve, reject }));
  },
};
const { vault } = await import("../src/lib/services/vault.ts");
async function fixture() {
  delayConfig = false;
  await vault.closeAll();
  await vault.open("C:/synthetic/open.kdbx", "synthetic-master");
  calls.length = 0;
  pending.length = 0;
  return vault.getActiveSessionId();
}
async function waiting(command) {
  for (let i = 0; i < 100; i++) {
    const p = pending.find((p) => p.command === command && !p.used);
    if (p) {
      p.used = true;
      return p;
    }
    await new Promise((resolve) => setImmediate(resolve));
  }
  assert.fail(`No pending synthetic ${command}`);
}

async function boundedSettlement(settled, label) {
  let outcome,
    unexpectedMutation = false;
  settled.then((value) => {
    outcome = value;
  });
  for (let turn = 0; turn < 100; turn++) {
    for (const p of pending.filter((p) => p.command === "reorder_group" && !p.used)) {
      unexpectedMutation = true;
      p.used = true;
      p.reject(Error(`Unexpected stale-source mutation: ${label}`));
    }
    if (outcome) {
      assert.equal(unexpectedMutation, false, `Unexpected stale-source mutation: ${label}`);
      return outcome;
    }
    await new Promise((resolve) => setImmediate(resolve));
  }
  for (const p of pending.filter((p) => !p.used)) {
    p.used = true;
    p.reject(Error(`Synthetic settlement timeout: ${label}`));
  }
  assert.fail(`Synthetic settlement timeout: ${label}`);
}

test("all four real reorder service paths capture offers flush and publish raw state at the exact revision", async () => {
  for (const movement of ["top", "up", "down", "bottom"]) {
    const id = await fixture(),
      operation = vault.reorderGroup(uuid, movement, 1);
    (await waiting("entry_quick_edit_offer")).resolve(origin());
    const p = await waiting("reorder_group");
    assert.deepEqual(p.args, { uuid, movement, expectedRevision: 1, token, sessionId: id });
    const raw = snapshot(id, 2);
    p.resolve({ changed: 1, state: raw });
    const result = await operation;
    assert.equal(result.state, vault.get());
    assert.equal(result.state.revision, 2);
    assert(
      calls.findIndex((c) => c.command === "set_config") <
        calls.findIndex((c) => c.command === "reorder_group"),
    );
  }
});
test("bad inputs offers config and result shapes never publish a reorder", async () => {
  for (const [id, mode, revision] of [
    ["", "up", 1],
    ["x".repeat(37), "up", 1],
    [uuid, "delete", 1],
    [uuid, "up", -1],
    [uuid, "up", 1.5],
  ]) {
    await fixture();
    await assert.rejects(vault.reorderGroup(id, mode, revision));
    assert.equal(calls.length, 0);
  }
  for (const stage of ["offer", "token", "config", "result", "revision", "null"]) {
    const id = await fixture();
    delayConfig = stage === "config";
    const settled = Promise.allSettled([vault.reorderGroup(uuid, "up", 1)]);
    const p = await waiting("entry_quick_edit_offer");
    p.resolve(
      stage === "offer"
        ? { ...origin(), revision: 2 }
        : stage === "token"
          ? { ...origin(), token: "bad" }
          : origin(),
    );
    if (stage === "config") (await waiting("set_config")).reject(Error("synthetic refusal"));
    if (["result", "revision", "null"].includes(stage))
      (await waiting("reorder_group")).resolve(
        stage === "null"
          ? null
          : {
              changed: stage === "result" ? 2 : 1,
              state: snapshot(id, stage === "revision" ? 9 : 2),
            },
      );
    assert.equal((await boundedSettlement(settled, stage))[0].status, "rejected");
    assert.equal(vault.get().revision, 1);
  }
});
test("offer and mutation await refuse caller loss active ABA epoch replacement and close", async () => {
  for (const boundary of ["offer", "mutation"])
    for (const stage of ["guard", "active", "aba", "epoch", "closed"]) {
      const id = await fixture();
      let current = true;
      const settled = Promise.allSettled([vault.reorderGroup(uuid, "up", 1, () => current)]);
      const offer = await waiting("entry_quick_edit_offer");
      let p = offer;
      if (boundary === "mutation") {
        offer.resolve(origin());
        p = await waiting("reorder_group");
      }
      if (stage === "guard") current = false;
      if (stage === "active" || stage === "aba") {
        await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
        if (stage === "aba") await vault.setActiveSession(id);
      }
      if (stage === "epoch") await vault.refreshRemote();
      if (stage === "closed") await vault.closeAll();
      p.resolve(boundary === "offer" ? origin() : { changed: 1, state: snapshot(id, 2) });
      assert.equal(
        (await boundedSettlement(settled, boundary + stage))[0].status,
        "rejected",
        boundary + stage,
      );
      assert.notEqual(vault.get()?.revision, 2);
    }
});
test("no-op native reply preserves the revision while still publishing the admitted snapshot", async () => {
  const id = await fixture(),
    operation = vault.reorderGroup(uuid, "top", 1);
  (await waiting("entry_quick_edit_offer")).resolve(origin());
  (await waiting("reorder_group")).resolve({ changed: 0, state: snapshot(id, 1) });
  const result = await operation;
  assert.equal(result.changed, 0);
  assert.equal(result.state, vault.get());
  assert.equal(vault.get().revision, 1);
});
