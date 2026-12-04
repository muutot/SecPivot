import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import test from "node:test";
import { pathToFileURL } from "node:url";
import { runInNewContext } from "node:vm";
import { get } from "svelte/store";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
globalThis.window = globalThis;
const writes = [];
let pendingWrite = null;
let releaseLoad;
const loaded = new Promise((resolve) => {
  releaseLoad = resolve;
});
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    if (command === "get_config") return loaded;
    assert.equal(command, "set_config");
    const submitted = structuredClone(args.config);
    writes.push(submitted);
    if (pendingWrite) {
      const wait = pendingWrite;
      pendingWrite = null;
      return wait(submitted);
    }
    return structuredClone(submitted);
  },
};
const settings = await import("../src/lib/services/settings.ts");
const sorting = await import("../src/lib/utils/entry-list-sorting.ts");
const menu = await import("../src/lib/utils/entry-sort-menu.ts");
const menuItems = await import("../src/lib/utils/menu-items.ts");
const reorder = await import("../src/lib/utils/entry-reorder.ts");
const { resolveEntryMetadataFindAction } = await import("../src/lib/utils/entry-metadata-find.ts");
const { appSettings } = settings;
const require = createRequire(import.meta.url);
const ts = require("typescript");
const { compileModule } = require("svelte/compiler");
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);

// Execute the entire production composable with the same real client runtime
// for runes and untrack. Node's default Svelte server entry must not stand in
// for client untrack, because it would hide subscription dependency bugs.
function compile(source, imports) {
  const js = ts.transpileModule(source, {
    compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext },
  }).outputText;
  const compiled = compileModule(js, { generate: "client" }).js.code;
  const commonjs = ts.transpileModule(compiled, {
    compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.CommonJS },
  }).outputText;
  const exports = {};
  runInNewContext(commonjs, {
    exports,
    require(name) {
      assert.ok(Object.hasOwn(imports, name), `Unexpected compiled import: ${name}`);
      return imports[name];
    },
  });
  return exports;
}
const production = readFileSync(
  new URL("../src/lib/composables/useEntrySortPersistence.svelte.ts", import.meta.url),
  "utf8",
);
const page = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
const ast = ts.createSourceFile(
  "page.ts",
  page.match(/<script lang="ts">([^]*?)<\/script>/)[1],
  ts.ScriptTarget.Latest,
  true,
  ts.ScriptKind.TS,
);
const pageNames = [
  "captureEntryColumnsTarget",
  "currentEntrySortMenu",
  "handleToolbarMenuAction",
  "cycleSort",
  "entryDatabaseOrderTargetCurrent",
  "reorderEntries",
  "entryReorderTargetCurrent",
];
const functions = pageNames.map((name) => {
  const declarations = ast.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert.equal(declarations.length, 1, `Unique complete Page function ${name}`);
  return declarations[0].getText(ast);
});
const bindings = ast.statements.filter(
  (node) =>
    ts.isExpressionStatement(node) &&
    ts.isCallExpression(node.expression) &&
    ts.isIdentifier(node.expression.expression) &&
    node.expression.expression.text === "useEntrySortPersistence",
);
assert.equal(bindings.length, 1, "One complete Page persistence binding");
const binding = bindings[0].getText(ast);
const declarations = ["sortCol", "sortDir", "databaseOrder"].map((name) => {
  const matches = ast.statements.filter(
    (node) =>
      ts.isVariableStatement(node) &&
      node.declarationList.declarations.some(
        (decl) => ts.isIdentifier(decl.name) && decl.name.text === name,
      ),
  );
  assert.equal(matches.length, 1, `Unique Page rune ${name}`);
  return matches[0].getText(ast);
});
const pageHandlers = ts.transpileModule([...functions, `({${pageNames.join(",")}})`].join("\n"), {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;

function fixture(t, { service = appSettings, initial = sorting.DEFAULT_ENTRY_LIST_SORTING } = {}) {
  const imports = {
    "svelte/internal/client": client,
    svelte: { untrack: client.untrack },
    "$lib/services/settings": { appSettings: service },
    "$lib/utils/entry-list-sorting": sorting,
  };
  const { useEntrySortPersistence } = compile(production, imports);
  // The actual Page declarations and complete read/apply binding run inside a
  // synthetic export wrapper; this wrapper adds observation, not persistence.
  const wrapper = compile(
    `
    import { useEntrySortPersistence } from "fixture:persistence";
    export function bind(initial) {
      ${declarations.join("\n")}
      sortCol = initial.column; sortDir = initial.direction; databaseOrder = initial.databaseOrder;
      ${binding}
      return {
        read: () => ({ column: sortCol, direction: sortDir, databaseOrder }),
        set: (next) => { sortCol = next.column; sortDir = next.direction; databaseOrder = next.databaseOrder; }
      };
    }`,
    { "svelte/internal/client": client, "fixture:persistence": { useEntrySortPersistence } },
  );
  let state;
  const destroy = client.effect_root(() => {
    state = wrapper.bind(initial);
  });
  let disposed = false;
  const dispose = () => {
    if (!disposed) {
      disposed = true;
      destroy();
    }
  };
  client.flush();
  t.after(() => {
    dispose();
    appSettings.destroy();
  });
  return { state, dispose, read: () => ({ ...state.read() }), set: (next) => state.set(next) };
}
async function reset(value = sorting.DEFAULT_ENTRY_LIST_SORTING) {
  appSettings.merge({ general: { ...get(appSettings).general, entryListSorting: { ...value } } });
  await appSettings.flush(true);
  client.flush();
  writes.length = 0;
}
function syntheticStore(initial, synchronous = true) {
  let value = { general: { entryListSorting: initial } };
  const callbacks = new Set();
  const retained = [];
  const updates = [];
  let subscriptions = 0;
  return {
    subscribe(callback) {
      subscriptions += 1;
      callbacks.add(callback);
      retained.push(callback);
      if (synchronous) callback(value);
      return () => {
        callbacks.delete(callback);
      };
    },
    updateGeneral(key, next) {
      assert.equal(key, "entryListSorting");
      updates.push({ ...next });
      this.emit(next);
    },
    emit(next) {
      value = { general: { entryListSorting: next } };
      for (const callback of callbacks) callback(value);
    },
    late(next) {
      for (const callback of retained) callback({ general: { entryListSorting: next } });
    },
    updates,
    callbacks,
    subscriptions: () => subscriptions,
  };
}

test("real settings late initial load applies saved sorting without writing startup defaults", async (t) => {
  const initializing = appSettings.initialize();
  const f = fixture(t);
  assert.deepEqual(f.read(), sorting.DEFAULT_ENTRY_LIST_SORTING);
  assert.equal(writes.length, 0);
  const initial = structuredClone(settings.DEFAULT_APP_SETTINGS);
  initial.general.entryListSorting = {
    column: 'custom:A"/中',
    direction: "desc",
    databaseOrder: true,
  };
  releaseLoad(initial);
  await initializing;
  client.flush();
  await appSettings.flush(true);
  assert.deepEqual(f.read(), initial.general.entryListSorting);
  assert.equal(writes.length, 0);
});

test("real store writes one changed sort and reloads it into a fresh Page binding", async (t) => {
  await reset();
  const f = fixture(t);
  const next = { column: "modified", direction: "desc", databaseOrder: true };
  f.set(next);
  client.flush();
  await appSettings.flush(true);
  client.flush();
  assert.equal(writes.length, 1);
  assert.deepEqual(writes[0].general.entryListSorting, next);
  f.set({ ...next });
  client.flush();
  await appSettings.flush(true);
  assert.equal(writes.length, 1, "No-op sort does not write");
  f.dispose();
  const restored = fixture(t);
  assert.deepEqual(restored.read(), next);
  await appSettings.flush(true);
  assert.equal(writes.length, 1, "Restoring a new binding does not publish defaults");
});

test("unrelated settings publications preserve a user sort waiting for its effect", async (t) => {
  await reset();
  const f = fixture(t);
  const next = { column: "username", direction: "desc", databaseOrder: false };
  f.set(next);
  appSettings.updateGeneral(
    "showEntriesOfSubGroups",
    !get(appSettings).general.showEntriesOfSubGroups,
  );
  assert.deepEqual(f.read(), next);
  client.flush();
  await appSettings.flush(true);
  client.flush();
  assert.equal(writes.length, 1);
  assert.deepEqual(writes[0].general.entryListSorting, next);
  assert.equal(
    get(appSettings).general.showEntriesOfSubGroups,
    writes[0].general.showEntriesOfSubGroups,
  );
});

test("stale native write acknowledgement cannot replace a newer ordinary sort", async (t) => {
  await reset();
  const f = fixture(t);
  let release;
  pendingWrite = (submitted) =>
    new Promise((resolve) => {
      release = () => resolve(submitted);
    });
  const first = { column: "username", direction: "asc", databaseOrder: false };
  const last = { column: "uuid", direction: "desc", databaseOrder: true };
  f.set(first);
  client.flush();
  const flushing = appSettings.flush(true);
  assert.equal(typeof release, "function", "First real settings write is in flight");
  f.set(last);
  client.flush();
  release();
  await flushing;
  client.flush();
  assert.equal(writes.length, 2);
  assert.deepEqual(
    writes.map((config) => config.general.entryListSorting),
    [first, last],
  );
  assert.deepEqual(get(appSettings).general.entryListSorting, last);
  assert.deepEqual(f.read(), last);
});

test("real store update normalizes per-field values before persistence", async (t) => {
  await reset({ column: "username", direction: "desc", databaseOrder: true });
  const f = fixture(t);
  appSettings.updateGeneral("entryListSorting", {
    column: "password",
    direction: "asc",
    databaseOrder: "false",
  });
  client.flush();
  await appSettings.flush(true);
  client.flush();
  const expected = { column: "username", direction: "asc", databaseOrder: true };
  assert.equal(writes.length, 1);
  assert.deepEqual(writes[0].general.entryListSorting, expected);
  assert.deepEqual(f.read(), expected);
});

test("client subscription remains single, external changes apply without loops and disposed callbacks refuse", (t) => {
  const initial = { column: "url", direction: "desc", databaseOrder: true };
  const service = syntheticStore(initial);
  const f = fixture(t, { service });
  assert.deepEqual(f.read(), initial);
  assert.equal(service.subscriptions(), 1);
  const external = { column: "uuid", direction: "asc", databaseOrder: false };
  service.emit(external);
  client.flush();
  assert.deepEqual(f.read(), external);
  assert.equal(service.updates.length, 0);
  f.set({ column: "notes", direction: "desc", databaseOrder: false });
  client.flush();
  assert.equal(service.updates.length, 1);
  assert.equal(service.subscriptions(), 1, "Synchronous subscribe does not track saved state");
  f.dispose();
  assert.equal(service.callbacks.size, 0);
  const before = f.read();
  service.late(initial);
  client.flush();
  assert.deepEqual(f.read(), before);
  f.set(external);
  client.flush();
  assert.equal(service.updates.length, 1, "Destroyed binding cannot publish another sort");
});

test("missing subscription baseline blocks startup writes and invalid live state is corrected once", (t) => {
  const initial = { column: "url", direction: "desc", databaseOrder: true };
  const service = syntheticStore(initial, false);
  const f = fixture(t, { service });
  assert.equal(service.updates.length, 0);
  service.emit(initial);
  client.flush();
  assert.deepEqual(f.read(), initial);
  f.set({ column: "totp", direction: "bad", databaseOrder: "true" });
  client.flush();
  assert.deepEqual(f.read(), initial);
  assert.equal(service.updates.length, 0);
  f.set({ column: "notes", direction: "asc", databaseOrder: false });
  client.flush();
  assert.deepEqual(service.updates, [{ column: "notes", direction: "asc", databaseOrder: false }]);
});

test("complete Page menu, header cycle, database-order action and report exit share real persistence", (t) => {
  const service = syntheticStore(sorting.DEFAULT_ENTRY_LIST_SORTING);
  const f = fixture(t, { service });
  const source = { root: {}, readOnly: true };
  const view = { sessionId: "synthetic-persistence", generation: 1 };
  const context = {
    ...menu,
    ...menuItems,
    resolveEntryMetadataFindAction,
    settings: { general: { language: "en" } },
    entryReportView: null,
    entryFilterOwner: {},
    currentVault: source,
    currentVaultSessionId: view.sessionId,
    entryColumnsDisposed: false,
    entryDatabaseOrderDisposed: false,
    busy: false,
    $fileReloadApplying: false,
    layout: { detailVisible: false },
    columns: {
      visibleCols: [
        { id: "title", label: "Title" },
        { id: "username", label: "Username" },
      ],
    },
    columnLabel: (_locale, _id, fallback) => fallback,
    sessionView: { capture: () => view, isCurrent: (target) => target === view },
    vault: { get: () => source, getSessionEpoch: () => 1 },
    isFileReloadBlocked: () => false,
    isVaultClosePending: () => false,
    isCommandSurfaceOpen: () => false,
    appSettings: {
      updateGeneral() {
        throw new Error("Page must use the shared persistence binding");
      },
    },
  };
  for (const [name, key] of [
    ["sortCol", "column"],
    ["sortDir", "direction"],
    ["databaseOrder", "databaseOrder"],
  ]) {
    Object.defineProperty(context, name, {
      get: () => f.read()[key],
      set: (value) => f.set({ ...f.read(), [key]: value }),
    });
  }
  const api = runInNewContext(pageHandlers, context);
  const target = api.captureEntryColumnsTarget();
  api.handleToolbarMenuAction(menu.entrySortColumnAction("username"), null, null, null, target);
  client.flush();
  api.handleToolbarMenuAction("entry-sort-descending", null, null, null, target);
  client.flush();
  api.cycleSort("username");
  client.flush();
  api.cycleSort("username");
  client.flush();
  const orderTarget = {
    view,
    epoch: 1,
    root: source.root,
    enabled: false,
    sourceCurrent: () => true,
  };
  api.handleToolbarMenuAction("toggle-database-order", orderTarget);
  client.flush();
  context.entryReportView = { report: { entries: ["synthetic"] } };
  client.flush();
  assert.equal(service.updates.length, 5, "Publishing a report does not persist report sorting");
  api.cycleSort("title");
  client.flush();
  assert.equal(context.entryReportView, null);
  assert.deepEqual(service.updates, [
    { column: "username", direction: "asc", databaseOrder: false },
    { column: "username", direction: "desc", databaseOrder: false },
    { column: "username", direction: "desc", databaseOrder: true },
    { column: "username", direction: "asc", databaseOrder: false },
    { column: "username", direction: "asc", databaseOrder: true },
    { column: "title", direction: "asc", databaseOrder: false },
  ]);
  assert.equal(source.readOnly, true);
  assert.equal("dirty" in source, false);
});

test("complete Page rearrangement confirmation persists sorting deactivation once before any vault mutation", async (t) => {
  const initial = { column: "username", direction: "desc", databaseOrder: false };
  const service = syntheticStore(initial);
  const f = fixture(t, { service });
  const first = "00000000-0000-0000-0000-000000000001";
  const second = "00000000-0000-0000-0000-000000000002";
  const root = {
    uuid: "root",
    children: [],
    entries: [
      { uuid: first, groupUuid: "root" },
      { uuid: second, groupUuid: "root" },
    ],
  };
  const entryReorderContext = reorder.buildEntryReorderContext(root);
  assert.ok(entryReorderContext, "Complete synthetic topology is accepted by production capture");
  const view = { sessionId: "synthetic-reorder", generation: 1 };
  let confirmed = false;
  const messages = [];
  const context = {
    ...reorder,
    entryReorderContext,
    currentVault: { root, readOnly: false },
    entryPreviousParentDisposed: false,
    entryReportView: null,
    entryFilterOwner: {},
    settings: { general: { language: "en" } },
    canMutateEntryTags: () => true,
    isMobile: () => false,
    isCommandSurfaceOpen: () => false,
    entryTagTargetCurrent: (target) => target.view === view,
    window: { confirm: () => confirmed },
    t: (_locale, key) => key,
    flash: (message) => messages.push(message),
    vault: {
      callInSession() {
        throw new Error("Sorting deactivation must precede vault IPC");
      },
    },
  };
  for (const [name, key] of [
    ["sortCol", "column"],
    ["sortDir", "direction"],
    ["databaseOrder", "databaseOrder"],
  ]) {
    Object.defineProperty(context, name, {
      get: () => f.read()[key],
      set: (value) => f.set({ ...f.read(), [key]: value }),
    });
  }
  const api = runInNewContext(pageHandlers, context);
  const target = {
    view,
    sourceRoot: root,
    sourceCurrent: () => true,
    uuids: [second],
    databaseOrder: false,
    sortCol: "username",
    sortDir: "desc",
  };
  await api.reorderEntries(target, "up");
  client.flush();
  assert.deepEqual(f.read(), initial);
  assert.equal(service.updates.length, 0);
  confirmed = true;
  await api.reorderEntries(target, "up");
  client.flush();
  assert.deepEqual(service.updates, [{ ...initial, databaseOrder: true }]);
  assert.deepEqual(messages, ["entryReorder.sortingDisabled"]);
  assert.deepEqual(
    root.entries.map((entry) => entry.uuid),
    [first, second],
  );
  await api.reorderEntries(target, "up");
  client.flush();
  assert.equal(service.updates.length, 1, "A stale sorted-mode target cannot repeat the action");
});
