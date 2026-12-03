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
let readonlySnapshot = false;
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
    readOnly: readonlySnapshot,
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
      case "get_group_properties":
      case "get_auto_type_sequence_suggestions":
      case "update_group_properties":
      case "get_custom_icon_catalog":
      case "get_custom_icon_previews":
      case "rename_custom_icon":
      case "delete_custom_icons":
      case "import_custom_icons":
      case "export_custom_icons":
      case "entry_quick_edit_offer":
      case "set_group_icon_selection":
        break;
      default:
        return Promise.reject(new Error(`Unexpected synthetic command: ${command}`));
    }
    return new Promise((resolve, reject) => pending.push({ command, args, resolve, reject }));
  },
};
const { vault } = await import("../src/lib/services/vault.ts");
async function fixture(readOnly = false) {
  readonlySnapshot = readOnly;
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
const group = () => ({
  uuid,
  name: "  actual root 名称  ",
  notes: " literal\nnotes ",
  tags: ["one", "one"],
  inheritedTags: [],
  searchingSetting: null,
  expiryEnabled: false,
  expiry: "2026-02-03T04:05:06.123456789Z",
  autoTypeSetting: null,
  autoTypeSequence: "",
  searchingInherited: false,
  autoTypeInherited: true,
  autoTypeInheritedSequence: " \t ",
  iconIndex: 7,
  customIcon: other,
  customData: [
    { key: "", value: "" },
    { key: " ", binary: "" },
    { key: "absent", modified: "2026-02-03T04:05:06.123456789Z" },
    { key: "binary", binary: "AAH/" },
  ],
});
const offer = () => ({ ...origin(), group: group() });
const combined = () => ({
  name: " new ",
  notes: "",
  tags: ["one", "two"],
  searching: "disabled",
  expiry: { kind: "never" },
  autoType: { enabled: "inherit", sequence: { kind: "override", value: " \t{TITLE}\n " } },
  icon: { kind: "builtIn", index: 68 },
  customDataRemove: ["", " "],
});
test("complete group service reads copied raw root and UUID offers without flush or state publication", async () => {
  for (const target of ["root", uuid, uuid.toUpperCase()]) {
    const id = await fixture(),
      operation = vault.getGroupProperties(target, 1),
      p = await waiting("get_group_properties"),
      response = offer();
    assert.deepEqual(p.args, { uuid: target, expectedRevision: 1, sessionId: id });
    p.resolve(response);
    const result = await operation;
    assert.deepEqual(result, response);
    response.group.tags[0] = "changed";
    response.group.customData[0].value = "changed";
    assert.equal(result.group.tags[0], "one");
    assert.equal(result.group.customData[0].value, "");
    assert.equal(vault.get().revision, 1);
    assert(!calls.some((c) => c.command === "set_config"));
  }
});
test("complete group service validates finite handles and raw offer contracts before exposing data", async () => {
  await fixture();
  for (const [target, revision] of [
    ["ROOT", 1],
    [uuid, -1],
    [uuid, 0.5],
    [uuid, NaN],
  ])
    await assert.rejects(vault.getGroupProperties(target, revision));
  assert.equal(calls.length, 0);
  for (const response of [
    null,
    { ...offer(), revision: 2 },
    { ...offer(), token: "bad" },
    { ...offer(), group: { ...group(), uuid: other } },
    { ...offer(), group: { ...group(), customData: undefined } },
    { ...offer(), group: { ...group(), customData: [{ key: "a", binary: "AB==" }] } },
    { ...offer(), group: { ...group(), customData: [{ key: "a" }, { key: "a" }] } },
  ]) {
    await fixture();
    const settled = Promise.allSettled([vault.getGroupProperties(uuid, 1)]);
    (await waiting("get_group_properties")).resolve(response);
    assert.equal((await settled)[0].status, "rejected");
    assert.equal(vault.get().revision, 1);
  }
});
test("complete group mutations copy nested general AutoType icon and removal data before strict settings flush", async () => {
  const id = await fixture();
  delayConfig = true;
  const patch = combined(),
    original = structuredClone(patch),
    source = origin();
  const operation = vault.updateGroupProperties("root", patch, source);
  patch.name = "changed";
  patch.tags[0] = "changed";
  patch.autoType.sequence.value = "changed";
  patch.icon.index = 0;
  patch.customDataRemove[0] = "changed";
  source.revision = 999;
  source.token = "changed";
  const config = await waiting("set_config");
  assert(!calls.some((c) => c.command === "update_group_properties"));
  config.resolve(config.args.config);
  const p = await waiting("update_group_properties");
  assert.deepEqual(p.args, {
    uuid: "root",
    patch: original,
    expectedRevision: 1,
    token,
    sessionId: id,
  });
  p.resolve({ changed: 1, state: snapshot(id, 2) });
  const result = await operation;
  assert.equal(result.changed, 1);
  assert.equal(vault.get().revision, 2);
});
test("complete group writes reject strict flush failures and retired callers before invoking mutation", async () => {
  for (const stage of ["initial", "flush", "draft"]) {
    await fixture();
    let current = stage !== "initial";
    delayConfig = stage !== "initial";
    const settled = Promise.allSettled([
      vault.updateGroupProperties(uuid, combined(), origin(), () => current),
    ]);
    if (stage !== "initial") {
      const p = await waiting("set_config");
      if (stage === "flush") p.reject(new Error("synthetic flush failure"));
      else {
        current = false;
        p.resolve(p.args.config);
      }
    }
    assert.equal((await settled)[0].status, "rejected");
    assert(!calls.some((c) => c.command === "update_group_properties"));
  }
});
test("complete group read and write completions reject replacement close and retired view even after active return", async () => {
  for (const mode of ["read", "write"])
    for (const stage of ["active", "awayBack", "epoch", "closed", "draft"]) {
      const id = await fixture();
      let current = true;
      const settled = Promise.allSettled([
        mode === "read"
          ? vault.getGroupProperties(uuid, 1, () => current)
          : vault.updateGroupProperties(uuid, combined(), origin(), () => current),
      ]);
      const p = await waiting(mode === "read" ? "get_group_properties" : "update_group_properties");
      if (stage === "active" || stage === "awayBack") {
        await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
        if (stage === "awayBack") {
          current = false;
          await vault.setActiveSession(id);
        }
      }
      if (stage === "epoch") await vault.refreshRemote();
      if (stage === "closed") await vault.closeAll();
      if (stage === "draft") current = false;
      p.resolve(mode === "read" ? offer() : { changed: 1, state: snapshot(id, 2) });
      assert.equal((await settled)[0].status, "rejected", mode + stage);
      assert.notEqual(vault.get()?.revision, 2);
    }
});
test("complete group mutation replies require coherent 0 or 1 revision and preserve no-op publication", async () => {
  for (const changed of [0, 1]) {
    const id = await fixture(),
      operation = vault.updateGroupProperties(uuid, {}, origin()),
      p = await waiting("update_group_properties");
    p.resolve({ changed, state: snapshot(id, 1 + changed) });
    assert.equal((await operation).changed, changed);
    assert.equal(vault.get().revision, 1 + changed);
  }
  for (const reply of [
    null,
    { changed: -1, state: {} },
    { changed: 2, state: {} },
    { changed: 0.5, state: {} },
    { changed: 0, state: snapshot("x", 2) },
    { changed: 1, state: snapshot("x", 1) },
    { changed: 1, state: null },
  ]) {
    await fixture();
    const settled = Promise.allSettled([vault.updateGroupProperties(uuid, combined(), origin())]);
    (await waiting("update_group_properties")).resolve(reply);
    assert.equal((await settled)[0].status, "rejected");
    assert.equal(vault.get().revision, 1);
  }
});
test("complete group service refuses invalid patch and malformed origins without side effects", async () => {
  await fixture();
  for (const run of [
    () => vault.updateGroupProperties("ROOT", {}, origin()),
    () => vault.updateGroupProperties(uuid, { customDataRemove: ["a", "a"] }, origin()),
    () => vault.updateGroupProperties(uuid, { name: "x\0y" }, origin()),
    () => vault.updateGroupProperties(uuid, { icon: { kind: "builtIn", index: 69 } }, origin()),
    () => vault.updateGroupProperties(uuid, {}, { revision: 1, token: "bad" }),
    () => vault.updateGroupProperties(uuid, {}, { revision: 2, token }),
  ])
    await assert.rejects(run());
  assert.equal(calls.length, 0);
});

const suggestions = () => ({
  revision: 1,
  groupUuid: uuid,
  groupSequence: " \t ",
  sequences: ["{USERNAME}{TAB}{PASSWORD}{ENTER}", "{PASSWORD}", " \t "],
});
test("complete suggestions service reads exact source in readonly mode without settings flush or publication", async () => {
  const id = await fixture(true);
  for (const target of ["root", uuid]) {
    const operation = vault.getAutoTypeSequenceSuggestions(target, 1);
    const p = await waiting("get_auto_type_sequence_suggestions");
    assert.deepEqual(p.args, { groupUuid: target, expectedRevision: 1, sessionId: id });
    const value = suggestions();
    p.resolve(value);
    const result = await operation;
    value.sequences[2] = "changed";
    assert.equal(result.sequences[2], " \t ");
    assert.equal(vault.get().revision, 1);
  }
  assert(!calls.some((c) => c.command === "set_config"));
});
test("complete suggestions service rejects retired caller, changed revision, wrong source and replacement epoch", async () => {
  for (const stage of ["caller", "revision", "source", "epoch", "active", "closed"]) {
    await fixture();
    let current = true;
    const settled = Promise.allSettled([
      vault.getAutoTypeSequenceSuggestions(uuid, 1, () => current),
    ]);
    const p = await waiting("get_auto_type_sequence_suggestions"),
      value = suggestions();
    if (stage === "caller") current = false;
    if (stage === "revision") value.revision++;
    if (stage === "source") value.groupUuid = other;
    if (stage === "epoch") await vault.refreshRemote();
    if (stage === "active") await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
    if (stage === "closed") await vault.closeAll();
    p.resolve(value);
    assert.equal((await settled)[0].status, "rejected", stage);
  }
});
