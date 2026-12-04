import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
import { parse } from "svelte/compiler";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const expiry = await import("../src/lib/utils/expiry-find.ts"),
  metadata = await import("../src/lib/utils/entry-metadata-find.ts"),
  navigation = await import("../src/lib/utils/entry-parent-navigation.ts"),
  menus = await import("../src/lib/utils/menu-items.ts"),
  grouped = await import("../src/lib/utils/entry-grouped-menu.ts"),
  commands = await import("../src/lib/utils/autotype-commands.ts"),
  reorder = await import("../src/lib/utils/entry-reorder.ts");
const full = readFileSync("src/routes/+page.svelte", "utf8"),
  source = full.match(/<script lang="ts">([^]*?)<\/script>/)[1],
  ast = ts.createSourceFile("page.ts", source, ts.ScriptTarget.Latest, true);
const names = [
  "captureExpiryFindTarget",
  "expirySourceCurrent",
  "expiryFindTargetCurrent",
  "applyExpiryFind",
  "applyEntryMetadataFind",
  "handleSearchMenuAction",
  "handleToolbarMenuAction",
  "applyAdvancedSearchRange",
  "cycleSort",
  "entryDatabaseOrderTargetCurrent",
  "captureEntryParentNavigation",
  "entryParentNavigationCurrent",
  "locateEntryParentInTree",
  "entryTagOwnerCurrent",
  "entryTagTargetCurrent",
  "entryGroupedSourceCurrent",
  "openEntryMenu",
  "handleEntryMenuAction",
  "reorderEntries",
];
const body = names.map((name) => {
  const nodes = ast.statements.filter((n) => ts.isFunctionDeclaration(n) && n.name?.text === name);
  assert.equal(nodes.length, 1, name);
  return nodes[0].getText(ast);
});
const derivedNames = [
  "selectedSubtree",
  "sortedEntries",
  "reportColumn",
  "tableColumns",
  "resizeTableColumn",
  "expiryViewCurrent",
  "entryReportViewCurrent",
];
const derived = derivedNames.map((name) => {
  const declarations = ast.statements
    .filter(ts.isVariableStatement)
    .flatMap((n) => [...n.declarationList.declarations])
    .filter((d) => d.name.getText(ast) === name);
  assert.equal(declarations.length, 1, name);
  const init = declarations[0].initializer;
  assert(ts.isCallExpression(init));
  const arg = init.arguments[0].getText(ast);
  return (
    name +
    ":()=>" +
    (init.expression.getText(ast) === "$derived.by" ? "(" + arg + ")()" : "(" + arg + ")")
  );
});
const effects = ast.statements
  .filter(ts.isExpressionStatement)
  .map((n) => n.expression)
  .filter(
    (n) =>
      ts.isCallExpression(n) &&
      n.expression.getText(ast) === "$effect" &&
      n.arguments[0].getText(ast).includes("vault.cancelAdvancedSearch(owner.requestId)") &&
      ts.isArrowFunction(n.arguments[0]) &&
      ts.isBlock(n.arguments[0].body) &&
      n.arguments[0].body.statements.some(
        (statement) =>
          ts.isVariableStatement(statement) &&
          statement.declarationList.declarations.some(
            (declaration) =>
              declaration.name.getText(ast) === "owner" &&
              declaration.initializer?.getText(ast) === "expiryView",
          ),
      ),
  );
assert.equal(effects.length, 1, "complete expiry cleanup effect");
const attrTree = parse(full, { modern: true });
function attribute(component, name) {
  const matches = [];
  function walk(x) {
    if (!x || typeof x !== "object") return;
    if (x.type === "Component" && x.name === component)
      for (const a of x.attributes || []) if (a.name === name) matches.push(a.value.expression);
    for (const [k, v] of Object.entries(x)) {
      if (k === "parent") continue;
      if (Array.isArray(v)) v.forEach(walk);
      else if (v && typeof v === "object") walk(v);
    }
  }
  walk(attrTree.fragment);
  assert.equal(matches.length, 1, component + "/" + name);
  return full.slice(matches[0].start, matches[0].end);
}
const callbacks = {
  searchInput: attribute("AppToolbar", "onsearchinput"),
  searchClear: attribute("AppToolbar", "onclearsearch"),
  groupSelect: attribute("GroupTree", "onselect"),
};
const expression =
  body.join("\n") +
  "\nexports={" +
  names.join(",") +
  "," +
  derived.join(",") +
  ",expiryCleanup:" +
  effects[0].arguments[0].getText(ast) +
  "," +
  Object.entries(callbacks)
    .map(([k, v]) => k + ":" + v)
    .join(",") +
  "};";
const code = ts.transpileModule(expression, {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
}).outputText;
const e = (uuid, groupUuid, extra = {}) => ({
  uuid,
  groupUuid,
  username: "synthetic",
  password: "synthetic",
  url: "https://example.invalid",
  hasTotp: true,
  modified: "2026-01-01T00:00:00Z",
  size: 1,
  historyCount: 1,
  ...extra,
});
function fixture() {
  const root = {
      uuid: "Root",
      parentUuid: null,
      entries: [e("root row", "Root", { size: 3 })],
      enableSearching: true,
      children: [
        {
          uuid: "Group",
          parentUuid: "Root",
          entries: [
            e("first", "Group", { modified: "2026-02-01T00:00:00Z", size: 2 }),
            e("second", "Group"),
          ],
          children: [],
          enableSearching: false,
        },
        {
          uuid: "Bin",
          parentUuid: "Root",
          entries: [e("bin row", "Bin")],
          children: [],
          enableSearching: true,
          isRecycleBin: true,
        },
      ],
    },
    raw = { root: structuredClone(root), revision: 4 },
    view = { sessionId: "synthetic", generation: 1 },
    epoch = Symbol("source");
  let currentRaw = raw,
    currentEpoch = epoch,
    validView = true;
  const groups = [root, ...root.children],
    entries = groups.flatMap((g) => g.entries);
  const c = {
    exports: {},
    currentVault: { root, revision: 4, readOnly: false },
    currentVaultSessionId: view.sessionId,
    currentVaultEpoch: epoch,
    selection: {
      selectedEntry: entries[1],
      selectedUuids: new Set(["first", "second"]),
      selectionAnchor: "first",
      selectionVersion: 1,
    },
    search: "prior",
    advancedQuery: null,
    tagView: null,
    browseGroup: "Group",
    selectedGroup: "Group",
    expiryView: null,
    entryReportView: null,
    similarPasswordOccurrences: null,
    entryMenuOccurrenceGeneration: 0,
    entryFilterOwner: {},
    entryReorderContext: null,
    revealGroupUuid: null,
    expiryFindDisposed: false,
    entryPreviousParentDisposed: false,
    entryLocateDisposed: false,
    entryDatabaseOrderDisposed: false,
    entryLocateRequest: 0,
    searchFocusGeneration: 1,
    busy: false,
    $fileReloadApplying: false,
    isTcatoOverlay: false,
    escapeActionPending: false,
    desktop: true,
    mobile: false,
    blocked: false,
    closing: false,
    surface: false,
    disposed: false,
    settings: { general: { language: "en", showAdvAutoTypeCommands: true, savedSearches: [] } },
    layout: { detailVisible: true, suppressNextAutoOpen() {} },
    databaseOrder: true,
    sortCol: "title",
    sortDir: "desc",
    flashes: [],
    frames: [],
    calls: [],
    focus: [],
    cancels: [],
    ticks: [],
    autoTick: true,
    allGroups: groups,
    allEntries: entries,
    filteredEntries: entries.map((entry) => ({ entry })),
    entryListGrouped: true,
    selectedSubtree: groups,
    emptyQuickFindIds: new Set(),
    columns: {
      visibleCols: [{ id: "title", width: 100 }],
      sortKeyFor(e) {
        return e.uuid;
      },
      resizeEntryColumn(id, width) {
        c.calls.push(["saved-width", id, width]);
      },
    },
    treeIndex: {
      groupByUuid: new Map(groups.map((g) => [g.uuid, g])),
      entryByUuid: new Map(entries.map((e) => [e.uuid, e])),
    },
    entryMenu: null,
    blankMenu: null,
    toolbarMenu: null,
    columnMenu: null,
    pendingEntryPreviousParentTarget: null,
    $state: (x) => x,
    t: (_l, k) => k,
    crypto: { randomUUID: () => "12345678-1234-4234-8234-123456789abc" },
    ENTRY_SORT_COLLATOR: new Intl.Collator("en"),
    buildToolbarMenuItems: menus.buildToolbarMenuItems,
    buildEntryMenuItems: menus.buildEntryMenuItems,
    resolveExpiryFindAction: expiry.resolveExpiryFindAction,
    resolveEntryMetadataFindAction: metadata.resolveEntryMetadataFindAction,
    copyExpiryFindIds: expiry.copyExpiryFindIds,
    browserExpiryFindIds: expiry.browserExpiryFindIds,
    planEntryParentNavigation: navigation.planEntryParentNavigation,
    entryGroupedMenuPath: grouped.entryGroupedMenuPath,
    enabledEntryGroupedAction: grouped.enabledEntryGroupedAction,
    advancedAutoTypeSequence: commands.advancedAutoTypeSequence,
    advancedAutoTypeOtpKind: commands.advancedAutoTypeOtpKind,
    resolveEntryReorderAction: reorder.resolveEntryReorderAction,
    AUTOTYPE_PASSWORD_SEQUENCE: "{PASSWORD}",
    columnLabel: (_l, _id, f) => f,
  };
  c.entryMetadataFindContext = metadata.buildEntryMetadataFindContext(root);
  c.expiryFindContext = expiry.buildBrowserExpiryFindContext(root);
  c.entryParentNavigationContext = navigation.buildBrowserEntryParentNavigationContext(root);
  c.isTauriRuntime = () => c.desktop;
  c.isMobile = () => c.mobile;
  c.isFileReloadBlocked = () => c.blocked;
  c.isVaultClosePending = () => c.closing;
  c.isCommandSurfaceOpen = () => c.surface;
  c.canFocusSearch = () => !c.busy && !c.blocked && !c.closing && !c.surface;
  c.flash = (...a) => c.flashes.push(a);
  c.requestAnimationFrame = (cb) => c.frames.push(cb);
  c.sessionView = {
    capture: () => (validView ? view : null),
    isCurrent: (v) => validView && v === view,
  };
  c.vault = {
    get: () => currentRaw,
    getSessionEpoch: () => currentEpoch,
    callInSession: (_id, cb) => cb(),
    findExpiry: async (...a) => {
      c.calls.push(["expiry", ...a]);
      return { revision: 4, entryIds: ["first", "bin row"] };
    },
    cancelAdvancedSearch: async (id) => {
      c.cancels.push(id);
    },
  };
  c.resultTable = {
    focusResults: (guard) => {
      if (guard()) c.focus.push(true);
    },
  };
  c.tick = () => (c.autoTick ? Promise.resolve() : new Promise((resolve) => c.ticks.push(resolve)));
  c.collectGroups = (g) => [g, ...g.children];
  c.groupInBin = (id) => id === "Bin";
  c.collectSelectedEntries = () => entries.filter((e) => c.selection.selectedUuids.has(e.uuid));
  c.setSingleSelection = (entry) => {
    c.selection.selectedUuids = new Set([entry.uuid]);
    c.selection.selectedEntry = entry;
    c.selection.selectionVersion++;
  };
  c.openContextMenu = () => {};
  c.findEntryIn = (_root, id) => entries.find((e) => e.uuid === id);
  for (const name of [
    "copyEntryUsername",
    "copyEntryPassword",
    "copyEntryValue",
    "runAutoType",
    "runAutoTypeOtp",
    "openTcatoOverlay",
  ])
    c[name] = (...a) => c.calls.push([name, ...a]);
  c.advancedSearchInputError = () => null;
  c.requiresNativeAdvancedSearch = () => false;
  c.copySearchProfileQuery = (q) => ({ ...q });
  c.canMutateEntryTags = () => true;
  c.entryReorderTargetCurrent = () => true;
  c.planEntriesReorder = () => ({ changed: 1, selected: ["first"] });
  c.window = { confirm: () => true };
  c.busyOperations = { begin: () => 1, isCurrent: () => true };
  runInNewContext(code, c);
  let reportCurrentEnabled = true;
  Object.defineProperty(c, "entryReportViewCurrent", {
    get: () => reportCurrentEnabled && c.exports.entryReportViewCurrent(),
    set: (current) => {
      reportCurrentEnabled = !!current;
    },
  });
  return {
    c,
    root,
    raw,
    view,
    epoch,
    entries,
    replaceRaw: () => (currentRaw = { ...currentRaw }),
    retireEpoch: () => (currentEpoch = Symbol("new")),
    retireView: () => (validView = false),
  };
}
function retire(f, kind) {
  const c = f.c;
  if (kind === "raw") f.replaceRaw();
  if (kind === "root") c.currentVault.root = { ...c.currentVault.root };
  if (kind === "revision") c.currentVault.revision++;
  if (kind === "epoch") f.retireEpoch();
  if (kind === "view") f.retireView();
  if (kind === "session") c.currentVaultSessionId = "new";
  if (kind === "busy") c.busy = true;
  if (kind === "reload") c.$fileReloadApplying = true;
  if (kind === "blocked") c.blocked = true;
  if (kind === "close") c.closing = true;
  if (kind === "dispose") c.expiryFindDisposed = true;
  if (kind === "query") c.search = "new";
  if (kind === "advanced") c.advancedQuery = {};
  if (kind === "tag") c.tagView = {};
  if (kind === "browse") c.browseGroup = "Bin";
  if (kind === "group") c.selectedGroup = "Bin";
  if (kind === "expiry") c.expiryView = {};
  if (kind === "report") c.entryReportView = {};
  if (kind === "surface") c.surface = true;
}
test("complete raw source and filter captures refuse every stale owner through proxy target", async () => {
  for (const kind of [
    "raw",
    "root",
    "revision",
    "epoch",
    "view",
    "session",
    "busy",
    "reload",
    "blocked",
    "close",
    "dispose",
    "query",
    "advanced",
    "tag",
    "browse",
    "group",
    "expiry",
    "report",
    "surface",
    "none",
  ]) {
    const f = fixture(),
      c = f.c,
      t = c.exports.captureExpiryFindTarget();
    assert(t);
    const proxy = new Proxy(t, {});
    retire(f, kind);
    await c.exports.applyExpiryFind("future", proxy);
    assert.equal(c.calls.filter((x) => x[0] === "expiry").length, Number(kind === "none"), kind);
  }
});
test("report capability does not depend on expiry context and missing expiry refuses before altering prior filters", async () => {
  const f = fixture(),
    c = f.c;
  c.expiryFindContext = null;
  const target = c.exports.captureExpiryFindTarget();
  await c.exports.applyExpiryFind("future", target);
  assert.equal(c.search, "prior");
  assert.equal(c.browseGroup, "Group");
  assert.equal(c.selection.selectedEntry, f.entries[1]);
  await c.exports.applyEntryMetadataFind("lastModified", target);
  assert(c.entryReportView);
  assert.equal(c.entryReportView.columnState.width, 190);
  assert.equal(c.search, "");
  assert.equal(c.expiryView, null);
  assert.equal(c.selection.selectedEntry, null);
  assert.equal(c.focus.length, 1);
});
test("report copies Set Map, flat global order defeats database favorites grouping and missing rows refuse", async () => {
  const f = fixture(),
    c = f.c;
  await c.exports.applyEntryMetadataFind("lastModified", c.exports.captureExpiryFindTarget());
  const owner = c.entryReportView;
  c.entryReportViewCurrent = true;
  c.filteredEntries.reverse();
  c.filteredEntries[0].entry.favorite = true;
  assert.deepEqual(
    Array.from(c.exports.sortedEntries(), (row) => row.entry.uuid),
    ["first", "root row", "second", "bin row"],
  );
  assert.equal(c.exports.selectedSubtree(), c.allGroups);
  const context = c.entryMetadataFindContext;
  context.lastModified.entryIds.clear();
  context.lastModified.rank.clear();
  assert.equal(owner.report.entryIds.size, 4);
  assert.equal(owner.report.rank.size, 4);
  c.filteredEntries.pop();
  assert.equal(c.exports.sortedEntries().length, 0);
  c.entryReportViewCurrent = false;
  assert.equal(c.exports.sortedEntries().length, 0);
});
test("temporary metadata widths belong to exact live owner and hidden column never saves", async () => {
  for (const kind of ["lastModified", "large", "historyCount"]) {
    const f = fixture(),
      c = f.c;
    await c.exports.applyEntryMetadataFind(kind, c.exports.captureExpiryFindTarget());
    c.entryReportViewCurrent = true;
    c.reportColumn =
      kind === "lastModified" ? "modified" : kind === "historyCount" ? "historyCount" : "size";
    const owner = c.entryReportView;
    assert.equal(
      owner.columnState.width,
      kind === "lastModified" ? 190 : kind === "historyCount" ? 80 : 110,
    );
    assert.equal(c.exports.tableColumns().length, 2);
    const shown = c.exports.tableColumns();
    assert.deepEqual(
      Array.from(shown, (column) => column.id),
      [c.reportColumn, "title"],
    );
    assert.equal(shown[1], c.columns.visibleCols[0]);
    assert.equal(shown[0].width, owner.columnState.width);
    assert.equal(shown[0].sortable, kind !== "historyCount");
    assert.deepEqual(c.columns.visibleCols, [{ id: "title", width: 100 }]);
    const resize = c.exports.resizeTableColumn();
    for (const [value, expected] of [
      [2, 30],
      [800, 400],
      [NaN, 400],
      [Infinity, 400],
      [123, 123],
    ]) {
      assert.equal(resize(c.reportColumn, value), false);
      assert.equal(owner.columnState.width, expected);
    }
    assert.equal(c.calls.length, 0);
    resize("title", 90);
    assert.deepEqual(c.calls, [["saved-width", "title", 90]]);
    c.entryReportView = { ...owner, columnState: { width: 222 } };
    resize(c.reportColumn, 200);
    assert.equal(owner.columnState.width, 123);
    assert.equal(c.entryReportView.columnState.width, 222);
    c.entryReportView = null;
    resize(c.reportColumn, 201);
    assert.equal(c.calls.length, 1);
  }
});
test("normal already-visible report column preserves existing width and uses normal saving callback", async () => {
  const f = fixture(),
    c = f.c;
  c.columns.visibleCols.push({ id: "modified", width: 77 });
  await c.exports.applyEntryMetadataFind("lastModified", c.exports.captureExpiryFindTarget());
  c.reportColumn = "modified";
  c.entryReportViewCurrent = true;
  const saved = c.columns.visibleCols;
  const savedValues = saved.map((column) => ({ ...column }));
  const promoted = c.exports.tableColumns();
  assert.notEqual(promoted, saved);
  assert.deepEqual(
    Array.from(promoted, (column) => column.id),
    ["modified", "title"],
  );
  assert.equal(promoted[0], saved[1]);
  assert.equal(promoted[1], saved[0]);
  assert.equal(promoted[0].width, 77);
  assert.equal(promoted[1].width, 100);
  assert.deepEqual(saved, savedValues);
  c.exports.resizeTableColumn()("modified", 85);
  assert.deepEqual(c.calls, [["saved-width", "modified", 85]]);
  assert.deepEqual(c.columns.visibleCols, savedValues);
});

test("history report dispatch preserves prior filters on stale source and admits only one enabled direct leaf", async () => {
  for (const kind of [
    "raw",
    "root",
    "revision",
    "epoch",
    "view",
    "session",
    "busy",
    "reload",
    "blocked",
    "close",
    "dispose",
    "query",
    "advanced",
    "tag",
    "browse",
    "group",
    "expiry",
    "report",
    "surface",
    "none",
  ]) {
    const f = fixture(),
      c = f.c;
    const target = c.exports.captureExpiryFindTarget();
    assert(target);
    retire(f, kind);
    c.exports.handleToolbarMenuAction("find-entries-with-history", null, null, target);
    await Promise.resolve();
    if (kind === "none") {
      assert.equal(c.entryReportView.report.kind, "historyCount");
      assert.deepEqual(Array.from(c.entryReportView.report.entryIds), [
        "root row",
        "first",
        "second",
        "bin row",
      ]);
      assert.equal(c.search, "");
      assert.equal(c.browseGroup, null);
      assert.equal(c.selection.selectedEntry, null);
      assert.equal(c.selection.selectedUuids.size, 0);
    } else {
      assert.notEqual(c.entryReportView?.report?.kind, "historyCount", kind);
      assert.equal(c.selection.selectedEntry, f.entries[1], kind);
    }
    assert.equal(c.calls.length, 0, "metadata report needs no IPC");
  }
  for (const defect of [
    "missing",
    "duplicate",
    "disabled",
    "nested",
    "foreign-context",
    "missing-capability",
  ]) {
    const f = fixture(),
      c = f.c;
    const target = c.exports.captureExpiryFindTarget();
    const leaf = { id: "find-entries-with-history", disabled: false };
    const parent = { id: "search", disabled: false, children: [leaf] };
    if (defect === "missing") parent.children = [];
    if (defect === "duplicate") parent.children.push({ ...leaf });
    if (defect === "disabled") leaf.disabled = true;
    if (defect === "nested") leaf.children = [{ id: "unexpected" }];
    if (defect === "foreign-context")
      c.entryMetadataFindContext = { ...c.entryMetadataFindContext, root: { ...f.root } };
    if (defect === "missing-capability") c.entryMetadataFindContext.historyCount = null;
    c.buildToolbarMenuItems = () => [parent];
    c.exports.handleToolbarMenuAction("find-entries-with-history", null, null, target);
    await Promise.resolve();
    assert.equal(c.entryReportView, null, defect);
    assert.equal(c.search, "prior", defect);
    assert.equal(c.selection.selectedEntry, f.entries[1], defect);
    assert.equal(c.calls.length, 0, defect);
  }
});
test("report column cycle and database mode exit owner; rearrange first confirmation makes no mutation", async () => {
  const f = fixture(),
    c = f.c;
  await c.exports.applyEntryMetadataFind("large", c.exports.captureExpiryFindTarget());
  c.exports.cycleSort("size");
  assert.equal(c.entryReportView, null);
  assert.equal(c.databaseOrder, false);
  assert.equal(c.sortCol, "size");
  assert.equal(c.sortDir, "asc");
  await c.exports.applyEntryMetadataFind("large", c.exports.captureExpiryFindTarget());
  const order = {
    view: f.view,
    epoch: f.epoch,
    root: f.root,
    sourceCurrent: () => true,
    enabled: false,
  };
  c.exports.handleToolbarMenuAction("toggle-database-order", order);
  assert.equal(c.entryReportView, null);
  assert.equal(c.databaseOrder, true);
  await c.exports.applyEntryMetadataFind("large", c.exports.captureExpiryFindTarget());
  await c.exports.reorderEntries(
    { sourceRoot: f.root, uuids: ["first"], databaseOrder: false },
    "top",
  );
  assert.equal(c.entryReportView, null);
  assert.equal(c.databaseOrder, true);
  assert.equal(c.calls.length, 0);
});
test("Ctrl+G current parent navigation retains global report owner and full membership", async () => {
  for (const id of ["root row", "first", "bin row"]) {
    const f = fixture(),
      c = f.c;
    await c.exports.applyEntryMetadataFind("large", c.exports.captureExpiryFindTarget());
    const owner = c.entryReportView;
    c.selection.selectedEntry = f.entries.find((e) => e.uuid === id);
    const target = c.exports.captureEntryParentNavigation();
    assert(target);
    c.exports.locateEntryParentInTree(target);
    c.frames.shift()();
    assert.equal(c.entryReportView, owner);
    assert.equal(owner.report.entryIds.size, 4);
    assert.equal(c.revealGroupUuid, c.selection.selectedEntry.groupUuid);
  }
});
test("held native expiry result and tick focus reject owner source filter and selection changes", async () => {
  for (const kind of [
    "raw",
    "epoch",
    "view",
    "revision",
    "query",
    "advanced",
    "tag",
    "expiry",
    "report",
    "busy",
    "close",
    "none",
  ]) {
    const f = fixture(),
      c = f.c;
    let release;
    c.vault.findExpiry = (...a) => {
      c.calls.push(["expiry", ...a]);
      return new Promise((resolve) => (release = resolve));
    };
    const pending = c.exports.applyExpiryFind("future", c.exports.captureExpiryFindTarget());
    const owner = c.expiryView;
    if (kind === "report")
      await c.exports.applyEntryMetadataFind("large", c.exports.captureExpiryFindTarget());
    else retire(f, kind);
    const focusBeforeNativeCompletion = c.focus.length;
    release({ revision: 4, entryIds: ["first"] });
    await pending;
    assert.equal(owner.status.pending, kind !== "none", kind);
    assert.equal(c.focus.length - focusBeforeNativeCompletion, Number(kind === "none"), kind);
  }
  for (const kind of ["selection", "generation", "surface", "owner", "none"]) {
    const f = fixture(),
      c = f.c;
    c.autoTick = false;
    const pending = c.exports.applyEntryMetadataFind("large", c.exports.captureExpiryFindTarget());
    if (kind === "selection") c.selection.selectedEntry = f.entries[0];
    if (kind === "generation") c.searchFocusGeneration++;
    if (kind === "surface") c.surface = true;
    if (kind === "owner") c.entryReportView = null;
    c.ticks.shift()();
    await pending;
    assert.equal(c.focus.length, Number(kind === "none"), kind);
  }
});
test("complete expiry effect cancels captured request on clear replacement retirement and disposal", async () => {
  for (const kind of ["clear", "replace", "stale", "dispose"]) {
    const f = fixture(),
      c = f.c;
    await c.exports.applyExpiryFind("future", c.exports.captureExpiryFindTarget());
    const owner = c.expiryView;
    c.expiryViewCurrent = true;
    const cleanup = c.exports.expiryCleanup();
    if (kind === "clear") c.exports.searchClear();
    if (kind === "replace") c.expiryView = { ...owner, requestId: "replacement" };
    if (kind === "stale") {
      c.expiryViewCurrent = false;
      c.exports.expiryCleanup();
      assert.equal(c.expiryView, null);
    }
    if (kind === "dispose") c.expiryFindDisposed = true;
    cleanup();
    await Promise.resolve();
    assert.deepEqual(c.cancels, [owner.requestId], kind);
  }
});
test("complete grouped entry menu capture guards selection identity version membership primary source and capability", () => {
  for (const kind of [
    "raw",
    "root",
    "epoch",
    "view",
    "revision",
    "busy",
    "reload",
    "blocked",
    "close",
    "setIdentity",
    "version",
    "membership",
    "primary",
    "sourceParent",
    "dispose",
    "surface",
    "none",
  ]) {
    const f = fixture(),
      c = f.c,
      e = f.entries[1];
    c.exports.openEntryMenu(
      { preventDefault() {}, stopPropagation() {}, clientX: 1, clientY: 2 },
      e,
    );
    const target = c.entryMenu;
    assert(target.selectionCurrent());
    if (
      [
        "raw",
        "root",
        "epoch",
        "view",
        "revision",
        "busy",
        "reload",
        "blocked",
        "close",
        "surface",
      ].includes(kind)
    )
      retire(f, kind);
    if (kind === "setIdentity") c.selection.selectedUuids = new Set(c.selection.selectedUuids);
    if (kind === "version") c.selection.selectionVersion++;
    if (kind === "membership") {
      c.selection.selectedUuids.delete("second");
      c.selection.selectedUuids.add("root row");
    }
    if (kind === "primary") c.selection.selectedEntry = f.entries[0];
    if (kind === "sourceParent") c.treeIndex.entryByUuid.set(e.uuid, { ...e, groupUuid: "Bin" });
    if (kind === "dispose") c.entryPreviousParentDisposed = true;
    c.exports.handleEntryMenuAction(
      "copy-password",
      e,
      undefined,
      undefined,
      undefined,
      new Proxy(target, {}),
    );
    assert.equal(c.calls.length, Number(kind === "none"), kind);
  }
});
test("grouped dispatch preserves browser copy readonly TOTP and ordinary Auto-Type but refuses HOTP mobile native input and hidden advanced", () => {
  for (const desktop of [false, true])
    for (const mobile of [false, true])
      for (const readonly of [false, true])
        for (const advanced of [false, true]) {
          const f = fixture(),
            c = f.c,
            e = f.entries[1];
          c.desktop = desktop;
          c.mobile = mobile;
          c.currentVault.readOnly = readonly;
          c.settings.general.showAdvAutoTypeCommands = advanced;
          c.exports.openEntryMenu(
            { preventDefault() {}, stopPropagation() {}, clientX: 0, clientY: 0 },
            e,
          );
          const target = c.entryMenu;
          for (const [id, allowed] of [
            ["copy-password", true],
            ["autotype", desktop && !mobile],
            ["tcato", desktop && !mobile],
            ["autotype-advanced-totp", desktop && !mobile && advanced],
            ["autotype-advanced-hotp", desktop && !mobile && advanced && !readonly],
          ]) {
            c.calls.length = 0;
            c.exports.handleEntryMenuAction(id, e, undefined, undefined, undefined, target);
            assert.equal(
              c.calls.length,
              Number(allowed),
              id + "/" + desktop + "/" + mobile + "/" + readonly + "/" + advanced,
            );
          }
        }
});
test("old expiry/report target must retire after real search input A to B to A", () => {
  const f = fixture(),
    c = f.c,
    target = c.exports.captureExpiryFindTarget();
  c.search = "intermediate";
  c.exports.searchInput();
  c.search = "prior";
  c.exports.searchInput();
  assert.equal(
    c.exports.expiryFindTargetCurrent(target),
    false,
    "input generation must retire old captured target after string ABA",
  );
});
test("old expiry/report target must retire after real GroupTree A to B to A", () => {
  const f = fixture(),
    c = f.c,
    target = c.exports.captureExpiryFindTarget();
  c.exports.groupSelect("Bin");
  c.exports.groupSelect("Group");
  assert.equal(
    c.exports.expiryFindTargetCurrent(target),
    false,
    "group gesture must retire old captured target after identity ABA",
  );
});
test("old expiry/report target must retire after advanced profile and clear returning to captured filter state", () => {
  const f = fixture(),
    c = f.c;
  c.search = "";
  const target = c.exports.captureExpiryFindTarget();
  assert(c.exports.applyAdvancedSearchRange({ text: "synthetic" }, "current", "Group"));
  assert(c.exports.handleSearchMenuAction("clear-search-filters"));
  assert.equal(
    c.exports.expiryFindTargetCurrent(target),
    false,
    "advanced plus clear must retire old target after filter ABA",
  );
});
