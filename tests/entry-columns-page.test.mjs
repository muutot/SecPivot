import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import test from "node:test";
import { runInNewContext } from "node:vm";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const helpers = await import("../src/lib/utils/entry-column-settings.ts");
const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
const ts = createRequire(import.meta.url)("typescript");
const page = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
const script = page.match(/<script lang="ts">([^]*?)<\/script>/)[1];
const ast = ts.createSourceFile("page.ts", script, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
const names = [
  "captureEntryColumnsTarget",
  "entryColumnsDraftCurrent",
  "openEntryColumnsDialog",
  "closeEntryColumnsDialog",
  "applyEntryColumnsDialog",
  "handleToolbarMenuAction",
];
const bodies = names.map((name) => {
  const declarations = ast.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert.equal(declarations.length, 1, `Unique complete actual Page function ${name}`);
  return declarations[0].getText(ast);
});
const registrations = [
  ["$effect", "const surface = columnMenu"],
  ["$effect", '$activeContextMenu !== "page"'],
  ["onDestroy", "entryColumnsDisposed = true"],
].map(([name, anchor]) => {
  const matches = ast.statements.filter(
    (node) =>
      ts.isExpressionStatement(node) &&
      ts.isCallExpression(node.expression) &&
      node.expression.expression.getText(ast) === name &&
      node.getText(ast).includes(anchor),
  );
  assert.equal(matches.length, 1, `Unique complete registration ${anchor}`);
  return matches[0].getText(ast);
});
const code = ts.transpileModule(
  [...bodies, ...registrations, `({${names.join(",")}})`].join("\n"),
  {
    compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
  },
).outputText;
const plain = (value) => JSON.parse(JSON.stringify(value));
const state = (id, visible = false, width = 140) => ({ id, visible, width });

function fixture(overrides = {}) {
  const root = {};
  const view = { sessionId: "synthetic-session", generation: 1 };
  const source = { root, readOnly: true };
  const effects = [];
  const destroy = [];
  const calls = [];
  const flashes = [];
  const context = {
    ...helpers,
    buildToolbarMenuItems,
    settings: {
      general: {
        language: "en",
        entryColumns: [state("title", true, 0), state("username", true, 120)],
      },
    },
    currentVault: source,
    currentVaultSessionId: view.sessionId,
    currentVaultEpoch: 1,
    activeView: view,
    activeSource: source,
    epoch: 1,
    busy: false,
    $fileReloadApplying: false,
    blocked: false,
    closing: false,
    modal: false,
    entryColumnsDisposed: false,
    columnMenu: null,
    $activeContextMenu: "page",
    entryMenu: null,
    blankMenu: null,
    toolbarMenu: null,
    entryMenuOccurrenceGeneration: 0,
    layout: { detailVisible: false },
    BUILTIN_COLUMNS: [
      { id: "title", label: "Title" },
      { id: "username", label: "Username" },
    ],
    columns: { customColumnNames: ["Project"] },
    columnLabel: (_locale, _id, fallback) => fallback,
    t: (_locale, key) => key,
    flash: (...args) => flashes.push(args),
    $effect: (callback) => effects.push(callback),
    onDestroy: (callback) => destroy.push(callback),
    ...overrides,
  };
  Object.assign(context, {
    sessionView: {
      capture: () => context.activeView,
      isCurrent: (captured) => captured === context.activeView,
    },
    vault: { get: () => context.activeSource, getSessionEpoch: () => context.epoch },
    isFileReloadBlocked: () => context.blocked,
    isVaultClosePending: () => context.closing,
    isCommandSurfaceOpen: () => context.modal || context.columnMenu !== null,
    appSettings: {
      updateGeneral: (key, value) => {
        calls.push([key, plain(value)]);
        context.settings.general[key] = value;
      },
    },
  });
  const api = runInNewContext(code, context);
  return {
    context,
    api,
    calls,
    flashes,
    effects,
    destroy,
    source,
    root,
    view,
    open() {
      const target = api.captureEntryColumnsTarget();
      api.handleToolbarMenuAction("configure-columns", null, null, null, target);
      return context.columnMenu;
    },
  };
}

test("complete dispatcher captures a names-only local transaction and atomically applies complete order", () => {
  const f = fixture();
  const original = plain(f.context.settings.general.entryColumns);
  const draft = f.open();
  assert.equal(draft.kind, "dialog");
  assert.deepEqual(plain(draft.baseline), original);
  assert.deepEqual(draft.catalog.map((row) => row.id).join("|"), "title|username|custom:Project");
  assert.equal(f.calls.length, 0);
  const result = [
    state("custom:Project", true, 250),
    state("title", true, 0),
    state("username", false, 30),
  ];
  f.api.applyEntryColumnsDialog(draft, result);
  assert.equal(f.context.columnMenu, null);
  assert.deepEqual(f.calls, [["entryColumns", result]]);
  assert.equal(f.source.readOnly, true);
  assert.equal("dirty" in f.source, false);
  result[0].width = 400;
  assert.equal(f.context.settings.general.entryColumns[0].width, 250);
  f.api.applyEntryColumnsDialog(draft, result);
  f.api.closeEntryColumnsDialog(draft);
  assert.equal(f.calls.length, 1);
});

test("cancel and unchanged complete draft preserve exact settings without saving appended defaults", () => {
  for (const finish of ["cancel", "unchanged"]) {
    const f = fixture();
    const before = f.context.settings.general.entryColumns;
    const draft = f.open();
    if (finish === "cancel") f.api.closeEntryColumnsDialog(draft);
    else f.api.applyEntryColumnsDialog(draft, draft.catalog);
    assert.equal(f.context.columnMenu, null);
    assert.equal(f.context.settings.general.entryColumns, before);
    assert.equal(f.calls.length, 0);
  }
});

test("complete opening and dispatcher refuse no source, stale owner, modal, busy, reload and closing", () => {
  for (const overrides of [
    { activeView: null },
    { activeSource: null },
    { currentVault: null },
    { currentVaultSessionId: "other" },
    { busy: true },
    { $fileReloadApplying: true },
    { blocked: true },
    { closing: true },
    { modal: true },
    { entryColumnsDisposed: true },
    { buildToolbarMenuItems: () => [] },
    {
      buildToolbarMenuItems: () => [
        { id: "view", children: [{ id: "configure-columns", disabled: true }] },
      ],
    },
    {
      buildToolbarMenuItems: () => [
        { id: "view", disabled: true, children: [{ id: "configure-columns" }] },
      ],
    },
  ]) {
    const f = fixture(overrides);
    f.open();
    assert.equal(f.context.columnMenu, null);
    assert.equal(f.calls.length, 0);
  }
  const f = fixture();
  const target = f.api.captureEntryColumnsTarget();
  f.context.epoch += 1;
  f.api.handleToolbarMenuAction("configure-columns", null, null, null, target);
  assert.equal(f.context.columnMenu, null);
  f.api.handleToolbarMenuAction("configure-columns");
  assert.equal(f.context.columnMenu, null);
});

test("catalog rejection and invalid payload preserve the open transaction and perform no partial write", () => {
  const oversized = fixture({
    columns: { customColumnNames: Array.from({ length: 8192 }, (_, index) => `Field${index}`) },
  });
  oversized.open();
  assert.equal(oversized.context.columnMenu, null);
  assert.equal(oversized.calls.length, 0);
  assert.equal(oversized.flashes[0][0], "colconfig.unavailable");
  const f = fixture();
  const draft = f.open();
  for (const value of [
    null,
    [],
    draft.catalog.slice(1),
    [draft.catalog[0], draft.catalog[0], draft.catalog[2]],
  ]) {
    f.api.applyEntryColumnsDialog(draft, value);
    assert.equal(f.context.columnMenu, draft);
    assert.equal(f.calls.length, 0);
  }
  assert.equal(f.flashes.length, 4);
  const corrected = draft.catalog.map((row) => ({ ...row, visible: true }));
  f.api.applyEntryColumnsDialog(draft, corrected);
  assert.equal(f.calls.length, 1);
});

test("complete retirement effect refuses session ABA, source/root replacement, settings edits and disposal", () => {
  for (const retire of [
    (f) => {
      f.context.activeView = { ...f.view, generation: 2 };
    },
    (f) => {
      f.context.epoch += 1;
    },
    (f) => {
      f.context.activeSource = { ...f.source };
    },
    (f) => {
      f.context.currentVault = { root: {} };
    },
    (f) => {
      f.context.settings.general.entryColumns = [
        state("title", true, 0),
        state("username", false, 120),
      ];
    },
    (f) => {
      f.context.settings.general.entryColumns.reverse();
    },
    (f) => {
      f.context.busy = true;
    },
    (f) => {
      f.context.$fileReloadApplying = true;
    },
    (f) => {
      f.context.blocked = true;
    },
    (f) => {
      f.context.closing = true;
    },
    (f) => {
      f.destroy[0]();
    },
  ]) {
    const f = fixture();
    const draft = f.open();
    retire(f);
    const changed = draft.catalog.map((row) => ({ ...row, visible: true }));
    f.api.applyEntryColumnsDialog(draft, changed);
    assert.equal(f.calls.length, 0);
    f.effects[0]();
    assert.equal(f.context.columnMenu, null);
  }
});

test("complete owner effect keeps modal drafts while old callbacks cannot close or apply a newer surface", () => {
  const f = fixture();
  const old = f.open();
  f.context.$activeContextMenu = null;
  f.effects[1]();
  assert.equal(f.context.columnMenu, old);
  f.api.closeEntryColumnsDialog(old);
  const current = f.open();
  f.api.closeEntryColumnsDialog(old);
  f.api.applyEntryColumnsDialog(
    old,
    old.catalog.map((row) => ({ ...row, visible: true })),
  );
  assert.equal(f.context.columnMenu, current);
  assert.equal(f.calls.length, 0);
  f.context.columnMenu = { x: 1, y: 2 };
  f.effects[1]();
  assert.equal(f.context.columnMenu, null);
});
