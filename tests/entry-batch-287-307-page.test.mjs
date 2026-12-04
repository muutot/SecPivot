import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const duplicate = await import("../src/lib/utils/duplicate-password-find.ts");
const quality = await import("../src/lib/utils/password-quality-find.ts");
const menus = await import("../src/lib/utils/menu-items.ts");
const { t } = await import("../src/lib/i18n/index.ts");
const full = readFileSync("src/routes/+page.svelte", "utf8");
const script = full.match(/<script lang="ts">([^]*?)<\/script>/)[1];
const ast = ts.createSourceFile("page.ts", script, ts.ScriptTarget.Latest, true);
const names = [
  "captureExpiryFindTarget",
  "expirySourceCurrent",
  "expiryFindTargetCurrent",
  "applyDuplicatePasswordFind",
  "applyPasswordQualityFind",
  "entryTagOwnerCurrent",
  "entryTagTargetCurrent",
  "entryGroupedSourceCurrent",
  "entryDuplicateGroupPlan",
  "openEntryMenu",
  "handleEntryMenuAction",
  "setSingleSelection",
  "collectSelectedEntries",
  "reportColumnText",
];
const bodies = names.map((name) => {
  const nodes = ast.statements.filter((n) => ts.isFunctionDeclaration(n) && n.name?.text === name);
  assert.equal(nodes.length, 1, "complete actual function " + name);
  return nodes[0].getText(ast);
});
const derivedNames = [
  "entryReportViewCurrent",
  "reportColumn",
  "tableColumns",
  "resizeTableColumn",
];
const derived = derivedNames.map((name) => {
  const nodes = ast.statements
    .filter(ts.isVariableStatement)
    .flatMap((n) => [...n.declarationList.declarations])
    .filter((n) => n.name.getText(ast) === name);
  assert.equal(nodes.length, 1);
  const init = nodes[0].initializer;
  assert(ts.isCallExpression(init));
  const text = init.arguments[0].getText(ast);
  return `${name}:()=>${init.expression.getText(ast) === "$derived.by" ? `(${text})()` : `(${text})`}`;
});
const effects = ast.statements
  .filter(ts.isExpressionStatement)
  .map((n) => n.expression)
  .filter(
    (n) =>
      ts.isCallExpression(n) &&
      n.expression.getText(ast) === "$effect" &&
      n.arguments[0].getText(ast).includes("owner?.requestId"),
  );
assert.equal(effects.length, 1, "complete actual report retirement effect");
const code = ts.transpileModule(
  bodies.join("\n") +
    `\nexports={${names.join(",")},${derived.join(",")},cleanup:${effects[0].arguments[0].getText(ast)}};`,
  { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } },
).outputText;
const id = (n) => "12345678-1234-4234-8234-" + n.toString(16).padStart(12, "0");
const E = [100, 101, 102, 103].map(id),
  G = id(1);
function fixture() {
  const entry = (uuid, groupUuid) => ({
    uuid,
    groupUuid,
    title: "Synthetic",
    qualityCheck: true,
    hasPassword: false,
  });
  const root = {
    uuid: "root",
    parentUuid: null,
    enableSearching: true,
    entries: [entry(E[0], "root"), entry(E[1], "root")],
    children: [
      {
        uuid: G,
        parentUuid: "root",
        name: "Group",
        enableSearching: true,
        children: [],
        entries: [entry(E[2], G), entry(E[3], G)],
      },
    ],
  };
  const entries = [...root.entries, ...root.children[0].entries],
    raw = { root: structuredClone(root), revision: 7 };
  const view = { sessionId: "synthetic-session" },
    epoch = Symbol("synthetic");
  let currentRaw = raw,
    currentEpoch = epoch,
    viewCurrent = true;
  const calls = [],
    pending = [];
  const state = Object.assign((value) => value, { raw: (value) => value });
  const c = {
    exports: {},
    $state: state,
    crypto: { randomUUID: () => id(900 + pending.length) },
    currentVault: { root, revision: 7, readOnly: true },
    currentVaultSessionId: view.sessionId,
    currentVaultEpoch: epoch,
    expiryFindDisposed: false,
    entryPreviousParentDisposed: false,
    search: "old query",
    advancedQuery: {},
    tagView: {},
    expiryView: null,
    entryReportView: null,
    similarPasswordOccurrences: null,
    entryMenuOccurrenceGeneration: 0,
    entryFilterOwner: {},
    browseGroup: G,
    selectedGroup: G,
    searchFocusGeneration: 1,
    busy: false,
    $fileReloadApplying: false,
    isFileReloadBlocked: () => false,
    isVaultClosePending: () => false,
    isCommandSurfaceOpen: () => false,
    isTauriRuntime: () => true,
    isMobile: () => false,
    sessionView: { capture: () => view, isCurrent: (token) => token === view && viewCurrent },
    vault: {
      get: () => currentRaw,
      getSessionEpoch: () => currentEpoch,
      callInSession: async (sessionId, operation) => {
        assert.equal(sessionId, view.sessionId);
        return operation();
      },
      findDuplicatePasswords: (revision, requestId, current) =>
        new Promise((resolve, reject) =>
          pending.push({ kind: "duplicates", revision, requestId, current, resolve, reject }),
        ),
      findPasswordQuality: (revision, requestId, current) =>
        new Promise((resolve, reject) =>
          pending.push({ kind: "quality", revision, requestId, current, resolve, reject }),
        ),
      cancelAdvancedSearch: async (requestId) => calls.push(["cancel", requestId]),
    },
    duplicatePasswordFindContext: duplicate.buildDuplicatePasswordFindContext(root),
    passwordQualityFindContext: quality.buildPasswordQualityFindContext(root),
    copyDuplicatePasswordFindReport: duplicate.copyDuplicatePasswordFindReport,
    copyPasswordQualityFindReport: quality.copyPasswordQualityFindReport,
    duplicatePasswordGroupIds: duplicate.duplicatePasswordGroupIds,
    buildEntryMenuItems: menus.buildEntryMenuItems,
    allEntries: entries,
    sortedEntries: entries.map((entry) => ({ entry })),
    treeIndex: { entryByUuid: new Map(entries.map((entry) => [entry.uuid, entry])) },
    selection: {
      selectedEntry: entries[0],
      selectedUuids: new Set([E[0]]),
      selectionAnchor: E[0],
      selectionVersion: 1,
      setSingleSelection(entry) {
        this.selectedEntry = entry;
        this.selectedUuids = new Set(entry ? [entry.uuid] : []);
        this.selectionVersion++;
      },
    },
    blankMenu: null,
    toolbarMenu: null,
    columnMenu: null,
    entryMenu: null,
    layout: { suppressNextAutoOpen: () => calls.push(["suppress"]) },
    openContextMenu: () => calls.push(["menu"]),
    databaseOrder: false,
    sortCol: "title",
    sortDir: "asc",
    settings: { general: { language: "en" } },
    t,
    flash: (...args) => calls.push(["flash", ...args]),
    tick: async () => {},
    canFocusSearch: () => true,
    resultTable: {
      focusResults: (current) => {
        assert(current());
        calls.push(["focus"]);
      },
    },
    columns: {
      visibleCols: [{ id: "title", width: 140 }],
      resizeEntryColumn: (...args) => calls.push(["persist-width", ...args]),
      columnText: () => "ordinary",
    },
  };
  runInNewContext(code, c);
  for (const name of ["entryReportViewCurrent", "reportColumn"])
    Object.defineProperty(c, name, { get: c.exports[name] });
  return {
    c,
    calls,
    pending,
    entries,
    root,
    view,
    epoch,
    replaceSource: () => (currentRaw = { ...raw }),
    retireEpoch: () => (currentEpoch = Symbol("new")),
    retireView: () => (viewCurrent = false),
  };
}
const result = (kind) =>
  kind === "duplicates"
    ? {
        revision: 7,
        groups: [
          [E[0], E[2]],
          [E[1], E[3]],
        ],
      }
    : {
        revision: 7,
        model: "secpivot-pattern-v1",
        rows: [
          { entryId: E[2], quality: 3 },
          { entryId: E[0], quality: 8 },
        ],
      };
const apply = (f, kind) =>
  f.c.exports[kind === "duplicates" ? "applyDuplicatePasswordFind" : "applyPasswordQualityFind"](
    f.c.exports.captureExpiryFindTarget(),
  );
async function publish(f, kind) {
  const work = apply(f, kind);
  assert.equal(f.pending.length, 1);
  f.pending[0].resolve(result(kind));
  await work;
  return f.c.entryReportView;
}
test("actual Page reports own pending copied raw metadata and exclusive filters without writes", async () => {
  for (const kind of ["duplicates", "quality"]) {
    const f = fixture(),
      oldOwner = f.c.entryFilterOwner,
      work = apply(f, kind),
      owner = f.c.entryReportView;
    assert.notEqual(f.c.entryFilterOwner, oldOwner);
    assert.equal(owner.status.pending, true);
    assert.equal(f.c.search, "");
    assert.equal(f.c.advancedQuery, null);
    assert.equal(f.c.tagView, null);
    assert.equal(f.c.browseGroup, null);
    assert.equal(f.c.selectedGroup, null);
    assert.equal(f.c.selection.selectedUuids.size, 0);
    assert.equal(f.pending[0].revision, 7);
    assert.equal(f.pending[0].current(), true);
    const originalReport = owner.report;
    f.pending[0].resolve(result(kind));
    await work;
    assert.notEqual(owner.report, originalReport);
    assert.equal(owner.status.pending, false);
    assert.equal(owner.status.error, false);
    assert.deepEqual(
      Array.from(owner.report.entryIds),
      kind === "duplicates" ? [E[0], E[2], E[1], E[3]] : [E[2], E[0]],
    );
    assert.equal(f.calls.filter((c) => c[0] === "focus").length, 1);
    assert.equal(f.c.currentVault.revision, 7);
  }
});
test("actual captured Page target refuses source filter ABA busy close browser and disposal before request", async () => {
  for (const kind of ["duplicates", "quality"])
    for (const change of [
      "source",
      "filter",
      "busy",
      "reload",
      "close",
      "browser",
      "disposed",
      "surface",
    ]) {
      const f = fixture(),
        target = f.c.exports.captureExpiryFindTarget();
      if (change === "source") f.replaceSource();
      if (change === "filter") {
        f.c.search = "changed";
        f.c.search = "old query";
        f.c.entryFilterOwner = {};
      }
      if (change === "busy") f.c.busy = true;
      if (change === "reload") f.c.$fileReloadApplying = true;
      if (change === "close") f.c.isVaultClosePending = () => true;
      if (change === "browser") f.c.isTauriRuntime = () => false;
      if (change === "disposed") f.c.expiryFindDisposed = true;
      if (change === "surface") f.c.isCommandSurfaceOpen = () => true;
      await f.c.exports[
        kind === "duplicates" ? "applyDuplicatePasswordFind" : "applyPasswordQualityFind"
      ](target);
      assert.equal(f.pending.length, 0, kind + "/" + change);
      assert.equal(f.c.entryReportView, null);
    }
});
test("actual late Page replies and errors cannot publish after source view epoch search or owner retirement", async () => {
  for (const kind of ["duplicates", "quality"])
    for (const change of ["source", "view", "epoch", "search", "owner"]) {
      const f = fixture(),
        work = apply(f, kind),
        owner = f.c.entryReportView;
      if (change === "source") f.replaceSource();
      if (change === "view") f.retireView();
      if (change === "epoch") f.retireEpoch();
      if (change === "search") f.c.search = "new query";
      if (change === "owner") f.c.entryReportView = null;
      f.pending[0].resolve(result(kind));
      await work;
      assert.equal(owner.report.entryIds.size, 0);
      assert.equal(f.calls.filter((c) => c[0] === "flash" || c[0] === "focus").length, 0);
    }
});
test("actual malformed Page report leaves empty metadata and content-free current failure", async () => {
  for (const kind of ["duplicates", "quality"]) {
    const f = fixture(),
      work = apply(f, kind),
      owner = f.c.entryReportView;
    f.pending[0].resolve(
      kind === "duplicates"
        ? { revision: 7, groups: [[E[0], E[0]]] }
        : { revision: 7, model: "wrong", rows: [] },
    );
    await work;
    assert.equal(owner.status.pending, false);
    assert.equal(owner.status.error, true);
    assert.equal(owner.report.entryIds.size, 0);
    assert.equal(f.calls.filter((c) => c[0] === "flash").length, 1);
    assert.equal(f.calls.filter((c) => c[0] === "focus").length, 0);
  }
});
test("actual complete report effect cancels exact owner and retirement cannot retain old result", async () => {
  for (const kind of ["duplicates", "quality"]) {
    const f = fixture(),
      work = apply(f, kind),
      owner = f.c.entryReportView,
      cleanup = f.c.exports.cleanup();
    f.c.search = "new";
    const retiredCleanup = f.c.exports.cleanup();
    assert.equal(f.c.entryReportView, null);
    cleanup();
    retiredCleanup();
    assert(f.calls.some((call) => call[0] === "cancel" && call[1] === owner.requestId));
    f.pending[0].resolve(result(kind));
    await work;
    assert.equal(f.c.entryReportView, null);
  }
});
test("actual quality temporary column carries independent hint clamps local width and refuses stale saving", async () => {
  const f = fixture();
  await publish(f, "quality");
  assert.equal(f.c.reportColumn, "quality-estimate");
  const saved = f.c.columns.visibleCols;
  const savedValues = saved.map((column) => ({ ...column }));
  const cols = f.c.exports.tableColumns();
  assert.equal(cols[0].width, 140);
  assert.equal(cols[0].sortable, false);
  assert.equal(cols[0].hint, t("en", "passwordQualityFind.estimateHint"));
  assert.deepEqual(
    Array.from(cols, (column) => column.id),
    ["quality-estimate", "title"],
  );
  assert.equal(cols[1], saved[0]);
  assert.equal(cols[1].width, 140);
  assert.deepEqual(f.c.columns.visibleCols, savedValues);
  assert.equal(f.c.exports.reportColumnText(f.entries[2], "quality-estimate"), "3 bit");
  assert.equal(f.c.exports.reportColumnText(f.entries[3], "quality-estimate"), "");
  const resize = f.c.exports.resizeTableColumn();
  assert.equal(resize("quality-estimate", 999), false);
  assert.equal(f.c.entryReportView.columnState.width, 400);
  resize("quality-estimate", 1);
  assert.equal(f.c.entryReportView.columnState.width, 30);
  const old = f.c.entryReportView;
  f.c.entryReportView = null;
  resize("quality-estimate", 150);
  assert.equal(old.columnState.width, 30);
  assert.equal(f.calls.filter((c) => c[0] === "persist-width").length, 0);
  assert.deepEqual(f.c.columns.visibleCols, savedValues);
});
test("actual full menu group capture and dispatch select sole visible group and reject replacement selection ABA", async () => {
  for (const change of ["none", "report", "selection", "source", "missing", "pending", "error"]) {
    const f = fixture();
    const owner = await publish(f, "duplicates");
    f.c.selection.selectedEntry = f.entries[0];
    f.c.selection.selectedUuids = new Set([E[0]]);
    f.c.exports.openEntryMenu(
      { preventDefault() {}, stopPropagation() {}, clientX: 1, clientY: 1 },
      f.entries[0],
    );
    const target = f.c.entryMenu;
    assert.deepEqual(Array.from(target.duplicateGroup()), [E[0], E[2]]);
    if (change === "report") f.c.entryReportView = { ...owner };
    if (change === "selection") {
      const original = f.c.selection.selectedUuids;
      f.c.selection.selectedUuids = new Set();
      f.c.selection.selectedUuids = original;
      f.c.selection.selectionVersion++;
    }
    if (change === "source") f.replaceSource();
    if (change === "missing")
      f.c.sortedEntries = f.c.sortedEntries.filter((row) => row.entry.uuid !== E[2]);
    if (change === "pending") owner.status.pending = true;
    if (change === "error") owner.status.error = true;
    f.c.entryMenu = null;
    f.c.exports.handleEntryMenuAction(
      "select-duplicate-password-group",
      f.entries[0],
      undefined,
      undefined,
      undefined,
      target,
    );
    assert.deepEqual(
      Array.from(f.c.selection.selectedUuids),
      change === "none" ? [E[0], E[2]] : [E[0]],
      change,
    );
    if (change === "none") {
      assert.equal(f.c.selection.selectedEntry, f.entries[0]);
      assert.equal(f.c.selection.selectionAnchor, null);
    }
  }
});
