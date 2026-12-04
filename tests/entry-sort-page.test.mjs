import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import test from "node:test";
import { runInNewContext } from "node:vm";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const helpers = await import("../src/lib/utils/entry-sort-menu.ts");
const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
const ts = createRequire(import.meta.url)("typescript");
const page = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
const ast = ts.createSourceFile(
  "page.ts",
  page.match(/<script lang="ts">([^]*?)<\/script>/)[1],
  ts.ScriptTarget.Latest,
  true,
  ts.ScriptKind.TS,
);
const names = ["captureEntryColumnsTarget", "currentEntrySortMenu", "handleToolbarMenuAction"];
const functions = names.map((name) => {
  const declarations = ast.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert.equal(declarations.length, 1, `Unique complete actual Page function ${name}`);
  return declarations[0].getText(ast);
});
const code = ts.transpileModule([...functions, `({${names.join(",")}})`].join("\n"), {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;
const column = (id, label = id, sortable = true) => ({ id, label, sortable });

function fixture(overrides = {}) {
  const root = {};
  const source = { root, readOnly: true };
  const view = { sessionId: "synthetic-sort", generation: 1 };
  const context = {
    ...helpers,
    buildToolbarMenuItems,
    settings: { general: { language: "en" } },
    sortCol: "title",
    sortDir: "asc",
    databaseOrder: false,
    entryReportView: null,
    currentVault: source,
    currentVaultSessionId: view.sessionId,
    activeSource: source,
    activeView: view,
    epoch: 1,
    entryColumnsDisposed: false,
    busy: false,
    $fileReloadApplying: false,
    blocked: false,
    closing: false,
    modal: false,
    layout: { detailVisible: false },
    columns: {
      visibleCols: [
        column("title", "Title"),
        column("username", "Username"),
        column("password", "Password", false),
        column('custom:A"/中', "Project"),
      ],
    },
    columnLabel: (_locale, _id, fallback) => fallback,
    appSettings: {
      updateGeneral() {
        throw new Error("Page sorting must use the shared persistence binding");
      },
    },
    ...overrides,
  };
  Object.assign(context, {
    sessionView: {
      capture: () => context.activeView,
      isCurrent: (target) => target === context.activeView,
    },
    vault: { get: () => context.activeSource, getSessionEpoch: () => context.epoch },
    isFileReloadBlocked: () => context.blocked,
    isVaultClosePending: () => context.closing,
    isCommandSurfaceOpen: () => context.modal,
  });
  const api = runInNewContext(code, context);
  const target = api.captureEntryColumnsTarget();
  return {
    context,
    source,
    root,
    view,
    api,
    target,
    run(id) {
      api.handleToolbarMenuAction(id, null, null, null, target);
    },
    order() {
      return [context.sortCol, context.sortDir, context.databaseOrder];
    },
  };
}

test("complete dispatcher selects a visible field and explicit direction without changing content or directly writing settings", () => {
  const f = fixture({ sortDir: "desc", databaseOrder: true });
  f.run(helpers.entrySortColumnAction("username"));
  assert.deepEqual(f.order(), ["username", "asc", false]);
  f.run("entry-sort-descending");
  assert.deepEqual(f.order(), ["username", "desc", false]);
  f.run(helpers.entrySortColumnAction("username"));
  assert.deepEqual(f.order(), ["username", "desc", false]);
  f.run("entry-sort-ascending");
  assert.deepEqual(f.order(), ["username", "asc", false]);
  f.run(helpers.entrySortColumnAction('custom:A"/中'));
  assert.deepEqual(f.order(), ['custom:A"/中', "asc", false]);
  assert.equal(f.source.readOnly, true);
  assert.equal("dirty" in f.source, false);
});

test("direction reactivates remembered visible sorting while unknown or non-sortable fields stay inert", () => {
  const f = fixture({ databaseOrder: true });
  f.run("entry-sort-descending");
  assert.deepEqual(f.order(), ["title", "desc", false]);
  for (const id of [
    helpers.entrySortColumnAction("password"),
    helpers.entrySortColumnAction("missing"),
    "entry-sort-column:null",
    "entry-sort-ascending-extra",
  ]) {
    f.run(id);
    assert.deepEqual(f.order(), ["title", "desc", false]);
  }
  const hidden = fixture({ sortCol: "hidden", databaseOrder: true });
  hidden.run("entry-sort-descending");
  assert.deepEqual(hidden.order(), ["hidden", "asc", true]);
  hidden.run(helpers.entrySortColumnAction("title"));
  assert.deepEqual(hidden.order(), ["title", "asc", false]);
});

test("complete dispatcher refuses stale source/session, report, busy, reload, close, modal and forged menus", () => {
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
      f.context.entryColumnsDisposed = true;
    },
    (f) => {
      f.context.entryReportView = {};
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
      f.context.modal = true;
    },
    (f) => {
      f.context.buildToolbarMenuItems = () => [];
    },
  ]) {
    const f = fixture();
    retire(f);
    f.run(helpers.entrySortColumnAction("username"));
    f.run("entry-sort-descending");
    assert.deepEqual(f.order(), ["title", "asc", false]);
  }
  const f = fixture();
  f.api.handleToolbarMenuAction("entry-sort-descending");
  assert.deepEqual(f.order(), ["title", "asc", false]);
});

test("current menu rebuild rejects a hidden column and a source retired during menu construction", () => {
  const f = fixture();
  f.context.columns.visibleCols = [column("title", "Title")];
  f.run(helpers.entrySortColumnAction("username"));
  assert.deepEqual(f.order(), ["title", "asc", false]);
  const interrupted = fixture();
  interrupted.context.buildToolbarMenuItems = (input) => {
    const tree = buildToolbarMenuItems(input);
    interrupted.context.epoch += 1;
    return tree;
  };
  interrupted.run(helpers.entrySortColumnAction("username"));
  assert.deepEqual(interrupted.order(), ["title", "asc", false]);
});
