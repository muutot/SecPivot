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
const sessions = new Map();
const calls = [];
const pending = [];
let sequence = 0;
let active = null;
let delayConfig = false;

const policy = {
  version: 1,
  rules: [
    { url: "https://synthetic.example:443/path", mode: "host" },
    { url: "https://synthetic.example/exact?x=1", mode: "exact" },
    { url: "https://other.example/", mode: "site" },
    { url: "https://ignored.example/", mode: "never" },
  ],
};
function snapshot(id, revision = 1) {
  return {
    path: `C:/synthetic/${id}.kdbx`,
    fileName: `${id}.kdbx`,
    revision,
    dirty: revision > 1,
    readOnly: false,
    root: { uuid: "root", name: "", children: [], entries: [] },
    customIcons: {},
  };
}
const backend = {
  invoke(command, args = {}) {
    calls.push({ command, args });
    switch (command) {
      case "open_vault": {
        active = `synthetic-${++sequence}`;
        const state = snapshot(active);
        sessions.set(active, state);
        return Promise.resolve({ sessionId: active, state });
      }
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
      case "close_all_vaults":
        sessions.clear();
        active = null;
        return Promise.resolve();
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
      case "entry_tag_offer":
      case "entry_quick_edit_offer":
      case "mutate_entry_tags":
      case "set_entries_expiry":
      case "set_entries_color":
      case "set_entries_icon":
      case "database_maintenance_offer":
      case "maintain_database":
        return new Promise((resolve, reject) => pending.push({ command, args, resolve, reject }));
      case "set_config":
        return delayConfig
          ? new Promise((resolve, reject) => pending.push({ command, args, resolve, reject }))
          : Promise.resolve(args.config);
      case "clear_saved_credential":
        return Promise.resolve();
      default:
        return Promise.reject(new Error(`Unexpected synthetic command: ${command}`));
    }
  },
};
globalThis.__TAURI_INTERNALS__ = backend;
const { vault } = await import("../src/lib/services/vault.ts");

async function fixture() {
  delayConfig = false;
  await vault.closeAll();
  await vault.open("C:/synthetic/open.kdbx", "synthetic-master");
  pending.length = 0;
  calls.length = 0;
  return vault.getActiveSessionId();
}

const uuid = "00000000-0000-0000-0000-000000000001";
const cases = [
  {
    kind: "tags",
    offer: "entry_tag_offer",
    command: "mutate_entry_tags",
    run: (ids, value, guard) => vault.mutateEntryTags(ids, value, "add", 1, guard),
    value: ["literal Tag"],
    envelope: { tags: ["literal Tag"], operation: "add" },
  },
  {
    kind: "expiry",
    offer: "entry_quick_edit_offer",
    command: "set_entries_expiry",
    run: (ids, value, guard) => vault.setEntriesExpiry(ids, value, 1, guard),
    value: "never",
    envelope: { action: "never" },
  },
  {
    kind: "color",
    offer: "entry_quick_edit_offer",
    command: "set_entries_color",
    run: (ids, value, guard) => vault.setEntriesColor(ids, value, 1, guard),
    value: "#aB12Cd",
    envelope: { color: "#aB12Cd" },
  },
  {
    kind: "icon",
    offer: "entry_quick_edit_offer",
    command: "set_entries_icon",
    run: (ids, value, guard) => vault.setEntriesIcon(ids, value, 1, guard),
    value: { kind: "builtIn", index: 68 },
    envelope: { selection: { kind: "builtIn", index: 68 } },
  },
];
const next = () => new Promise((resolve) => setImmediate(resolve));
async function waiting(command) {
  for (let i = 0; i < 100; i++) {
    const p = pending.find((p) => p.command === command && !p.used);
    if (p) {
      p.used = true;
      return p;
    }
    await next();
  }
  assert.fail("No synthetic pending " + command);
}
async function admit(c) {
  const p = await waiting(c.offer);
  p.resolve({ token: "synthetic-token", revision: 1 });
  return waiting(c.command);
}
test("complete service graph copies tag names/UUIDs/nested icons before offers and flush, and publishes only result state", async () => {
  for (const c of cases) {
    const id = await fixture(),
      ids = [uuid],
      value = structuredClone(c.value);
    const result = c.run(ids, value);
    ids[0] = "replacement";
    if (Array.isArray(value)) value[0] = "replacement";
    else if (value && typeof value === "object") value.index = 0;
    const p = await admit(c);
    assert.deepEqual(p.args, {
      ...c.envelope,
      uuids: [uuid],
      expectedRevision: 1,
      token: "synthetic-token",
      sessionId: id,
    });
    assert(
      calls.some((p) => p.command === "set_config"),
      "actual forced settings acknowledgement",
    );
    p.resolve({ changed: 0, state: snapshot(id, 2) });
    assert.equal((await result).changed, 0);
    assert.equal(vault.get().revision, 2);
  }
});
test("complete service graph rejects disabled owners and wrong offer revision before configuration or mutation", async () => {
  for (const c of cases) {
    await fixture();
    await assert.rejects(c.run([uuid], structuredClone(c.value), () => false));
    assert.equal(calls.length, 0);
    const observed = Promise.allSettled([c.run([uuid], structuredClone(c.value))]);
    (await waiting(c.offer)).resolve({ token: "synthetic-token", revision: 2 });
    assert.equal((await observed)[0].status, "rejected");
    assert(!calls.some((p) => p.command === "set_config" || p.command === c.command));
  }
});
test("complete service graph rejects offer failures, strict flush failures and changed draft guards", async () => {
  for (const c of cases) {
    for (const stage of ["offer", "config", "guard"]) {
      await fixture();
      let current = true;
      delayConfig = stage === "config";
      const result = Promise.allSettled([c.run([uuid], structuredClone(c.value), () => current)]);
      const p = await waiting(c.offer);
      if (stage === "offer") p.reject(new Error("synthetic offer refusal"));
      else {
        if (stage === "guard") current = false;
        p.resolve({ token: "synthetic-token", revision: 1 });
        if (stage === "config")
          (await waiting("set_config")).reject(new Error("synthetic config refusal"));
      }
      assert.equal((await result)[0].status, "rejected", c.kind + stage);
      assert(!calls.some((p) => p.command === c.command));
    }
  }
});
test("complete service graph rejects active-away, replacement epoch and closed result publication", async () => {
  for (const c of cases) {
    for (const stage of ["active", "epoch", "closed", "draft"]) {
      const id = await fixture();
      let current = true;
      const result = Promise.allSettled([c.run([uuid], structuredClone(c.value), () => current)]);
      const p = await admit(c);
      if (stage === "active") await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
      if (stage === "epoch") await vault.refreshRemote();
      if (stage === "closed") await vault.closeAll();
      if (stage === "draft") current = false;
      p.resolve({ changed: 5, state: snapshot(id, 99) });
      assert.equal((await result)[0].status, "rejected", c.kind + stage);
      assert.notEqual(vault.get()?.revision, 99);
    }
  }
});
test("complete service graph keeps parked-origin requests from crossing active-owner admission", async () => {
  for (const c of cases) {
    const id = await fixture();
    await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
    calls.length = 0;
    await assert.rejects(vault.callInSession(id, () => c.run([uuid], structuredClone(c.value))));
    assert.equal(calls.length, 0);
  }
});
test("complete quick-edit service validates invalid values before any offer and permits explicit Standard/custom UUID", async () => {
  await fixture();
  for (const operation of [
    () => vault.setEntriesExpiry([uuid], "invalid", 1),
    () => vault.setEntriesColor([uuid], undefined, 1),
    () => vault.setEntriesColor([uuid], "#123", 1),
    () => vault.setEntriesIcon([uuid], { kind: "builtIn", index: 69 }, 1),
    () => vault.setEntriesIcon([uuid], { kind: "custom", uuid: "bad" }, 1),
    () => vault.mutateEntryTags([uuid], [""], "add", 1),
    () => vault.mutateEntryTags([uuid], ["a"], "forged", 1),
    () => vault.mutateEntryTags([uuid], ["a"], "add", -1),
  ])
    await assert.rejects(operation());
  assert.equal(calls.length, 0);
  for (const [command, run, expected] of [
    ["set_entries_color", () => vault.setEntriesColor([uuid], null, 1), { color: null }],
    [
      "set_entries_icon",
      () => vault.setEntriesIcon([uuid], { kind: "custom", uuid }, 1),
      { selection: { kind: "custom", uuid } },
    ],
  ]) {
    const id = await fixture(),
      result = run();
    const p = await admit({ offer: "entry_quick_edit_offer", command });
    assert.deepEqual(p.args, {
      ...expected,
      uuids: [uuid],
      expectedRevision: 1,
      token: "synthetic-token",
      sessionId: id,
    });
    p.resolve({ changed: 1, state: snapshot(id, 2) });
    await result;
  }
});
test("complete old-history service preserves explicit days, omission and originating epoch", async () => {
  for (const days of [undefined, 0, 3650]) {
    const id = await fixture(),
      result = vault.maintainDatabase("oldHistory", 1, "synthetic-token", days);
    const p = await waiting("maintain_database");
    assert.deepEqual(p.args, {
      kind: "oldHistory",
      expectedRevision: 1,
      token: "synthetic-token",
      sessionId: id,
      ...(days === undefined ? {} : { historyDays: days }),
    });
    p.resolve({ changed: 0, deleted: 5, state: snapshot(id, 2) });
    assert.equal((await result).deleted, 5);
    assert.equal(vault.get().revision, 2);
  }
  await fixture();
  for (const [kind, days] of [
    ["oldHistory", -1],
    ["oldHistory", 3651],
    ["oldHistory", 1.5],
    ["repairTags", 0],
  ])
    await assert.rejects(vault.maintainDatabase(kind, 1, "synthetic-token", days));
  assert.equal(calls.length, 0);
  const id = vault.getActiveSessionId(),
    result = Promise.allSettled([vault.maintainDatabase("oldHistory", 1, "synthetic-token", 1)]);
  const p = await waiting("maintain_database");
  await vault.refreshRemote();
  p.resolve({ changed: 0, deleted: 5, state: snapshot(id, 99) });
  assert.equal((await result)[0].status, "rejected");
  assert.notEqual(vault.get().revision, 99);
});
