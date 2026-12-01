import assert from "node:assert/strict";
import { register } from "node:module";
import { after, test } from "node:test";
import { get } from "svelte/store";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
globalThis.localStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
const sessions = new Map(),
  calls = [];
let active = null,
  next = 0,
  listGate,
  closeGate,
  pendingMutation;
const snapshot = (id, revision = 1) => ({
  path: `C:/synthetic/${id}.kdbx`,
  fileName: `${id}.kdbx`,
  revision,
  statusRevision: 1,
  dirty: false,
  readOnly: false,
  customIcons: {},
  root: { uuid: "synthetic-root", name: "Synthetic", entries: [], children: [] },
});
const listing = () =>
  [...sessions]
    .sort(([a], [b]) => Number(b === active) - Number(a === active))
    .map(([sessionId, state]) => ({
      sessionId,
      path: state.path,
      fileName: state.fileName,
      dirty: state.dirty,
    }));
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args = {}) => {
    calls.push({ command, args });
    if (command === "set_config") return structuredClone(args.config);
    if (command === "open_vault") {
      active = `synthetic-${++next}`;
      const state = snapshot(active);
      sessions.set(active, state);
      return { sessionId: active, state: structuredClone(state) };
    }
    if (command === "list_sessions") {
      const list = listing();
      if (listGate) await listGate;
      return list;
    }
    if (command === "get_vault_state")
      return structuredClone(sessions.get(args.sessionId ?? active) ?? null);
    if (command === "set_active_session") {
      active = args.sessionId;
      return structuredClone(sessions.get(active));
    }
    if (command === "add_entry")
      return new Promise((resolve) => {
        pendingMutation = resolve;
      });
    if (command === "get_entry_password") return "synthetic-value";
    if (command === "clear_saved_credential" || command === "cleanup_attachment_temp") return;
    if (command === "close_all_vaults") {
      if (closeGate) await closeGate;
      sessions.clear();
      active = null;
      return;
    }
    throw new Error(`Unexpected synthetic command: ${command}`);
  },
};
const { appSettings } = await import("../src/lib/services/settings.ts");
const {
  vault,
  vaultClosePending,
  isVaultClosePending,
  setNativeVaultClosePending,
  reconcileNativeWorkspace,
} = await import("../src/lib/services/vault.ts");
after(() => appSettings.destroy());
const settle = async () => {
  for (let i = 0; i < 20; i++) await Promise.resolve();
};
async function fixture() {
  listGate = undefined;
  closeGate = undefined;
  pendingMutation = undefined;
  await vault.closeAll();
  calls.length = 0;
  appSettings.updateSecurity("rememberPassword", false);
  appSettings.updateSecurity("autoLockMinutes", 0);
  await vault.open("synthetic.kdbx", "synthetic-master");
  return active;
}

test("native close tokens and renderer close each retain the pending observable until their own completion", async () => {
  await fixture();
  let release;
  closeGate = new Promise((resolve) => {
    release = resolve;
  });
  setNativeVaultClosePending("synthetic-native-a", true);
  setNativeVaultClosePending("synthetic-native-b", true);
  const closing = vault.closeAll();
  await settle();
  assert.equal(isVaultClosePending(), true);
  assert.equal(get(vaultClosePending), true);
  setNativeVaultClosePending("synthetic-native-a", false);
  release();
  await closing;
  assert.equal(isVaultClosePending(), true);
  assert.equal(get(vaultClosePending), true);
  setNativeVaultClosePending("synthetic-native-b", false);
  assert.equal(isVaultClosePending(), false);
  assert.equal(get(vaultClosePending), false);
});

test("native close immediately removes only wiped lifetime caches and refuses their late mutation", async () => {
  const old = await fixture();
  const mutation = vault.addEntry({
    groupUuid: "synthetic-root",
    title: "Synthetic",
    username: "",
    password: "",
    url: "",
    notes: "",
  });
  await settle();
  assert.equal(typeof pendingMutation, "function");
  await vault.open("synthetic-second.kdbx", "synthetic-master");
  const fresh = active;
  sessions.delete(old);
  let release;
  listGate = new Promise((resolve) => {
    release = resolve;
  });
  const reconciliation = reconcileNativeWorkspace([old]);
  assert.equal(vault.getSessionEpoch(old), undefined);
  assert.equal(
    get(vault.tabs).some((tab) => tab.sessionId === old),
    false,
  );
  assert.equal(vault.getActiveSessionId(), fresh);
  const rejected = assert.rejects(mutation);
  pendingMutation(snapshot(old, 99));
  await rejected;
  assert.equal(vault.get().path, snapshot(fresh).path);
  release();
  await reconciliation;
  listGate = undefined;
  assert.equal(get(vault.tabs).length, 1);
  assert.equal(vault.getSessionEpoch(old), undefined);
});

test("retained native workspace refreshes saved status and subsequently reconciles missing native lifetimes", async () => {
  const first = await fixture();
  await vault.open("synthetic-second.kdbx", "synthetic-master");
  const second = active;
  sessions.get(second).statusRevision = 2;
  sessions.get(second).readOnly = true;
  await reconcileNativeWorkspace();
  assert.equal(get(vault.tabs).length, 2);
  assert.equal(vault.get().statusRevision, 2);
  assert.equal(vault.get().readOnly, true);
  assert.notEqual(vault.getSessionEpoch(first), undefined);
  sessions.delete(second);
  active = first;
  await reconcileNativeWorkspace();
  assert.equal(vault.getActiveSessionId(), first);
  assert.equal(vault.getSessionEpoch(second), undefined);
  assert.equal(vault.get().path, snapshot(first).path);
});

test("explicit password reads bind the requested session even after the visible tab changes", async () => {
  const first = await fixture();
  await vault.open("synthetic-second.kdbx", "synthetic-master");
  const second = active;
  calls.length = 0;
  assert.equal(
    await vault.callInSession(first, () => vault.getEntryPassword("synthetic-entry")),
    "synthetic-value",
  );
  assert.equal(vault.getActiveSessionId(), second);
  const request = calls.find((call) => call.command === "get_entry_password");
  assert.deepEqual(request.args, { uuid: "synthetic-entry", sessionId: first });
  assert.equal(vault.get().root.entries.length, 0);
});
