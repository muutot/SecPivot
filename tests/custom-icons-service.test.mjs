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
const row = () => ({
  uuid,
  name: "  exact 名称  ",
  lastModificationTime: null,
  currentReferences: 1,
  historicalReferences: 65,
  groupReferences: 1,
});
const catalog = () => ({ ...origin(), icons: [row()] });
const previews = () => ({ ...origin(), icons: { [uuid]: png }, unavailable: [other] });
test("complete icon service reads copied bounded catalog/previews without flushing or publishing state", async () => {
  for (const [command, run, reply] of [
    ["get_custom_icon_catalog", () => vault.getCustomIconCatalog(1), catalog],
    ["get_custom_icon_previews", () => vault.getCustomIconPreviews(1), previews],
  ]) {
    const id = await fixture(),
      operation = run(),
      p = await waiting(command),
      response = reply();
    assert.deepEqual(p.args, { expectedRevision: 1, sessionId: id });
    p.resolve(response);
    const result = await operation;
    assert.deepEqual(result, response);
    assert.equal(vault.get().revision, 1);
    assert(!calls.some((p) => p.command === "set_config"));
    if (Array.isArray(response.icons)) response.icons[0].name = "changed";
    else {
      response.icons[uuid] = "changed";
      response.unavailable[0] = "changed";
    }
    assert.equal(
      Array.isArray(result.icons) ? result.icons[0].name : result.icons[uuid],
      Array.isArray(result.icons) ? "  exact 名称  " : png,
    );
    if (result.unavailable) assert.deepEqual(result.unavailable, [other]);
  }
});
test("complete icon service rejects catalog and preview shape/resource boundary violations", async () => {
  const invalidCatalogs = [
    { ...catalog(), revision: 2 },
    { ...catalog(), token: "bad" },
    { ...catalog(), token: "00000000-0000-0000-0000-000000000000" },
    { ...catalog(), icons: null },
    { ...catalog(), icons: Array.from({ length: 513 }, row) },
    { ...catalog(), icons: [row(), { ...row(), uuid: uuid.toUpperCase() }] },
    ...[
      { uuid: "bad" },
      { name: "x\0y" },
      { name: "中".repeat(1366) },
      { lastModificationTime: "bad" },
      { currentReferences: -1 },
      { historicalReferences: 1.5 },
      { groupReferences: 2000001 },
    ].map((change) => ({ ...catalog(), icons: [{ ...row(), ...change }] })),
  ];
  const invalidPreviews = [
    null,
    { ...previews(), revision: 2 },
    { ...previews(), token: "bad" },
    { ...previews(), icons: { [uuid]: "https://synthetic.example/icon.png" } },
    { ...previews(), icons: { [uuid]: "data:image/png;base64," } },
    { ...previews(), icons: { [uuid]: png, [uuid.toUpperCase()]: png } },
    { ...previews(), unavailable: [uuid] },
    { ...previews(), unavailable: [other, other.toUpperCase()] },
    { ...previews(), unavailable: Array(513).fill(other) },
    { ...previews(), unavailable: ["bad"] },
  ];
  for (const [command, run, rows] of [
    ["get_custom_icon_catalog", () => vault.getCustomIconCatalog(1), invalidCatalogs],
    ["get_custom_icon_previews", () => vault.getCustomIconPreviews(1), invalidPreviews],
  ])
    for (const response of rows) {
      await fixture();
      const settled = Promise.allSettled([run()]);
      (await waiting(command)).resolve(response);
      assert.equal((await settled)[0].status, "rejected");
      assert.equal(vault.get().revision, 1);
    }
});
const operations = [
  {
    command: "rename_custom_icon",
    run: (value, source, guard) => vault.renameCustomIcon(uuid, value, source, guard),
    value: "  exact  ",
    args: { uuid, name: "  exact  " },
  },
  {
    command: "delete_custom_icons",
    run: (value, source, guard) => vault.deleteCustomIcons(value, source, guard),
    value: [uuid],
    args: { uuids: [uuid] },
  },
  {
    command: "import_custom_icons",
    run: (value, source, guard) => vault.importCustomIcons(value, source, guard),
    value: [{ path: "C:/synthetic/image.png", name: "123" }],
    args: { files: [{ path: "C:/synthetic/image.png", name: "123" }] },
  },
  {
    command: "export_custom_icons",
    run: (value, source, guard) =>
      vault.exportCustomIcons([uuid, uuid.toUpperCase()], value, source, guard),
    value: { kind: "folder", path: "C:/synthetic/out", fallbackName: "Export" },
    args: {
      uuids: [uuid],
      destination: { kind: "folder", path: "C:/synthetic/out", fallbackName: "Export" },
    },
  },
  {
    command: "export_custom_icons",
    run: (value, source, guard) => vault.exportCustomIcons([other, uuid], value, source, guard),
    value: {
      kind: "archive",
      path: "content://synthetic/document/archive",
      fallbackName: "Export",
    },
    args: {
      uuids: [other, uuid],
      destination: {
        kind: "archive",
        path: "content://synthetic/document/archive",
        fallbackName: "Export",
      },
    },
  },
];
function replyFor(c, id) {
  return c.command === "export_custom_icons"
    ? { exported: 0, failed: c.args.uuids.length }
    : c.command === "import_custom_icons"
      ? { uuids: [other], state: snapshot(id, 2) }
      : { changed: 1, state: snapshot(id, 2) };
}
test("complete icon mutations copy source, arrays and nested file destinations before strict configuration flush", async () => {
  for (const c of operations) {
    const id = await fixture(),
      source = origin(),
      value = structuredClone(c.value);
    delayConfig = true;
    const operation = c.run(value, source);
    source.token = "changed";
    source.revision = 99;
    if (Array.isArray(value)) {
      if (typeof value[0] === "string") value[0] = "changed";
      else value[0].path = "changed";
    } else if (typeof value === "object") {
      value.path = "changed";
      if ("fallbackName" in value) value.fallbackName = "changed";
    }
    const config = await waiting("set_config");
    assert(!calls.some((p) => p.command === c.command));
    config.resolve(config.args.config);
    const p = await waiting(c.command);
    assert.deepEqual(p.args, { ...c.args, expectedRevision: 1, token, sessionId: id });
    p.resolve(replyFor(c, id));
    await operation;
    assert.equal(vault.get().revision, c.command === "export_custom_icons" ? 1 : 2);
  }
});
test("complete icon operations reject strict flush failures and changed caller owners before mutation", async () => {
  for (const c of operations)
    for (const stage of ["initial", "flush", "draft"]) {
      await fixture();
      let current = stage !== "initial";
      delayConfig = stage !== "initial";
      const settled = Promise.allSettled([
        c.run(structuredClone(c.value), origin(), () => current),
      ]);
      if (stage !== "initial") {
        const p = await waiting("set_config");
        if (stage === "flush") p.reject(new Error("synthetic flush refusal"));
        else {
          current = false;
          p.resolve(p.args.config);
        }
      }
      assert.equal((await settled)[0].status, "rejected");
      assert(!calls.some((p) => p.command === c.command));
    }
});
test("complete catalog, previews and mutation completions reject active-away, epoch replacement, close and draft replacement", async () => {
  for (const c of [
    ...operations,
    {
      command: "get_custom_icon_catalog",
      run: (_, __, guard) => vault.getCustomIconCatalog(1, guard),
    },
    {
      command: "get_custom_icon_previews",
      run: (_, __, guard) => vault.getCustomIconPreviews(1, guard),
    },
  ])
    for (const stage of ["active", "epoch", "closed", "draft"]) {
      const id = await fixture();
      let current = true;
      const settled = Promise.allSettled([
          c.run(structuredClone(c.value), origin(), () => current),
        ]),
        p = await waiting(c.command);
      if (stage === "active") await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
      if (stage === "epoch") await vault.refreshRemote();
      if (stage === "closed") await vault.closeAll();
      if (stage === "draft") current = false;
      p.resolve(
        c.command === "get_custom_icon_catalog"
          ? catalog()
          : c.command === "get_custom_icon_previews"
            ? previews()
            : replyFor(c, id),
      );
      assert.equal((await settled)[0].status, "rejected", c.command + stage);
      assert.notEqual(vault.get()?.revision, 2);
    }
});
test("complete file service rejects invalid selected inputs and malformed aggregate replies without publication", async () => {
  await fixture();
  for (const run of [
    () => vault.importCustomIcons(Array(65).fill({ path: "x", name: null }), origin()),
    () => vault.importCustomIcons([{ path: "", name: null }], origin()),
    () => vault.importCustomIcons([{ path: "x\0", name: null }], origin()),
    () => vault.importCustomIcons([{ path: "中".repeat(10923), name: null }], origin()),
    () => vault.importCustomIcons([{ path: "x", name: "中".repeat(1366) }], origin()),
    () => vault.exportCustomIcons([], { kind: "file", path: "x" }, origin()),
    () => vault.exportCustomIcons([uuid, other], { kind: "file", path: "x" }, origin()),
    () =>
      vault.exportCustomIcons(
        [uuid],
        { kind: "folder", path: "x", fallbackName: "bad\0" },
        origin(),
      ),
    () =>
      vault.exportCustomIcons(
        [uuid, other],
        { kind: "archive", path: "x", fallbackName: "bad\0" },
        origin(),
      ),
    () =>
      vault.exportCustomIcons(
        [uuid, other],
        { kind: "archive", path: "x\0", fallbackName: "Export" },
        origin(),
      ),
    () =>
      vault.exportCustomIcons(
        [uuid, other],
        { kind: "archive", path: "x", fallbackName: "中".repeat(1366) },
        origin(),
      ),
    () => vault.renameCustomIcon(uuid, "bad\0", origin()),
    () => vault.deleteCustomIcons(["bad"], origin()),
  ])
    await assert.rejects(run());
  assert.equal(calls.length, 0);
  for (const response of [
    { uuids: [], state: {} },
    { uuids: ["bad"], state: {} },
    { uuids: [uuid, uuid.toUpperCase()], state: {} },
  ]) {
    await fixture();
    const settled = Promise.allSettled([
      vault.importCustomIcons([{ path: "x", name: null }], origin()),
    ]);
    (await waiting("import_custom_icons")).resolve(response);
    assert.equal((await settled)[0].status, "rejected");
    assert.equal(vault.get().revision, 1);
  }
  for (const response of [
    { exported: 2, failed: 0 },
    { exported: 0, failed: -1 },
    { exported: 0.5, failed: 0.5 },
    null,
  ]) {
    await fixture();
    const settled = Promise.allSettled([
      vault.exportCustomIcons([uuid], { kind: "file", path: "x" }, origin()),
    ]);
    (await waiting("export_custom_icons")).resolve(response);
    assert.equal((await settled)[0].status, "rejected");
  }
});
test("complete group icon service covers all 69, custom UUID and default with copied choices and actual offers", async () => {
  for (const value of [
    ...Array.from({ length: 69 }, (_, index) => ({ kind: "builtIn", index })),
    { kind: "custom", uuid: other },
    null,
  ]) {
    const id = await fixture(),
      selection = structuredClone(value),
      operation = vault.setGroupIconSelection(uuid, selection, 1);
    if (selection) {
      if (selection.kind === "builtIn") selection.index = 999;
      else selection.uuid = "changed";
    }
    (await waiting("entry_quick_edit_offer")).resolve(origin());
    const p = await waiting("set_group_icon_selection");
    assert.deepEqual(p.args, { uuid, selection: value, expectedRevision: 1, token, sessionId: id });
    p.resolve({ changed: 0, state: snapshot(id, 1) });
    await operation;
    assert(calls.some((p) => p.command === "set_config"));
  }
});
test("complete group service refuses bad offers, strict config failures and malformed publication results", async () => {
  for (const stage of ["offer", "config", "guard", "result"]) {
    const id = await fixture();
    let current = true;
    delayConfig = stage === "config";
    const settled = Promise.allSettled([vault.setGroupIconSelection(uuid, null, 1, () => current)]);
    const p = await waiting("entry_quick_edit_offer");
    if (stage === "guard") current = false;
    p.resolve(stage === "offer" ? { ...origin(), revision: 2 } : origin());
    if (stage === "config") (await waiting("set_config")).reject(new Error("synthetic refusal"));
    if (stage === "result")
      (await waiting("set_group_icon_selection")).resolve({ changed: 2, state: snapshot(id, 2) });
    assert.equal((await settled)[0].status, "rejected");
    assert.equal(vault.get().revision, 1);
  }
});
