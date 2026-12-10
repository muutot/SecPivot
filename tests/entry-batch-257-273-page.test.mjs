import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const previous = await import("../src/lib/utils/entry-previous-parent.ts");
const reorder = await import("../src/lib/utils/entry-reorder.ts");
const move = await import("../src/lib/utils/entry-move-group.ts");
const navigation = await import("../src/lib/utils/entry-parent-navigation.ts");
const menus = await import("../src/lib/utils/menu-items.ts");
const metadataFind = await import("../src/lib/utils/entry-metadata-find.ts");
const expiryFind = await import("../src/lib/utils/expiry-find.ts");
const source = readFileSync("src/routes/+page.svelte", "utf8").match(
  /<script lang="ts">([^]*?)<\/script>/,
)[1];
const ast = ts.createSourceFile("page.ts", source, ts.ScriptTarget.Latest, true);
const names = [
  "captureEntryParentNavigation",
  "entryParentNavigationCurrent",
  "locateEntryParentInTree",
  "locateSelectedInTree",
  "entryDatabaseOrderTargetCurrent",
  "handleToolbarMenuAction",
  "cycleSort",
  "groupExportSourceCurrent",
  "handleGroupExport",
  "handleExportXml",
  "handleExportKdbx",
  "xmlExportCurrent",
  "kdbxExportCurrent",
  "entryTagOwnerCurrent",
  "entryTagTargetCurrent",
  "canMutateEntryTags",
  "entryMoveGroupTargetCurrent",
  "entryMoveGroupTargets",
  "openEntryMoveGroup",
  "confirmEntryMoveGroup",
  "entryReorderTargetCurrent",
  "reorderEntries",
  "entryPreviousParentPlan",
  "moveEntriesPreviousParent",
];
const bodies = names.map((name) => {
  const n = ast.statements.filter((n) => ts.isFunctionDeclaration(n) && n.name?.text === name);
  assert.equal(n.length, 1, name);
  return n[0].getText(ast);
});
const code = ts.transpileModule(bodies.join("\n") + "\nexports={" + names.join(",") + "};", {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
}).outputText;
const id = (n) => "12345678-1234-4234-8234-" + n.toString(16).padStart(12, "0");
const A = id(1),
  B = id(2),
  BIN = id(3),
  E = [0, 1, 2, 3].map((n) => id(100 + n));
const e = (uuid, groupUuid, previousParentUuid = null) => ({ uuid, groupUuid, previousParentUuid });
const g = (uuid, parentUuid, entries = [], children = [], extra = {}) => ({
  uuid,
  parentUuid,
  name: uuid,
  entries,
  children,
  ...extra,
});
function fixture() {
  const root = g(
    "root",
    null,
    [e(E[0], "root", A)],
    [
      g(A, "root", [e(E[1], A, B), e(E[2], A, "root")]),
      g(B, "root"),
      g(BIN, "root", [e(E[3], BIN, A)], [], { isRecycleBin: true }),
    ],
  );
  const view = { sessionId: "synthetic", generation: 1 },
    epoch = Symbol("synthetic"),
    raw = { root: structuredClone(root), revision: 1 };
  let currentRaw = raw,
    validView = true,
    currentEpoch = epoch,
    operation = 0;
  const c = {
    exports: {},
    currentVault: { root, revision: 1, fileName: "synthetic.kdbx", readOnly: false },
    currentVaultSessionId: view.sessionId,
    selection: { selectedEntry: root.children[0].entries[0], selectedUuids: new Set([E[1], E[2]]) },
    busy: false,
    $fileReloadApplying: false,
    entryLocateDisposed: false,
    entryLocateRequest: 0,
    entryDatabaseOrderDisposed: false,
    entryPreviousParentDisposed: false,
    selectedGroup: B,
    browseGroup: B,
    tagView: "synthetic tag",
    expiryView: null,
    entryReportView: null,
    entryFilterOwner: {},
    search: "retained query",
    advancedQuery: { text: "retained advanced" },
    revealGroupUuid: B,
    databaseOrder: false,
    sortCol: "title",
    sortDir: "desc",
    layout: { detailVisible: true },
    settings: { general: { language: "en" } },
    planEntryParentNavigation: navigation.planEntryParentNavigation,
    planEntriesPreviousParent: previous.planEntriesPreviousParent,
    planEntriesReorder: reorder.planEntriesReorder,
    availableEntryMoveGroupTargets: move.availableEntryMoveGroupTargets,
    buildEntryMoveGroupChoices: move.buildEntryMoveGroupChoices,
    planEntriesMoveToGroup: move.planEntriesMoveToGroup,
    entryPreviousParentContext: previous.buildEntryPreviousParentContext(root),
    entryReorderContext: reorder.buildEntryReorderContext(root),
    buildToolbarMenuItems: menus.buildToolbarMenuItems,
    resolveEntryMetadataFindAction: metadataFind.resolveEntryMetadataFindAction,
    resolveExpiryFindAction: expiryFind.resolveExpiryFindAction,
    treeIndex: {
      groupByUuid: new Map([root, ...root.children].map((g) => [g.uuid, g])),
      entryByUuid: new Map([E[0], E[1], E[2], E[3]].map((id) => [id, {}])),
    },
    isTcatoOverlay: false,
    remoteUploadDraft: null,
    xmlExportDraft: null,
    kdbxExportDraft: null,
    entryMoveGroupDraft: null,
    pendingEntryPreviousParentTarget: null,
    $state: (x) => x,
    t: (_l, key) => key,
    flashes: [],
    frames: [],
    calls: [],
    reloadBlocked: false,
    closePending: false,
    surface: false,
    mobile: false,
    desktop: true,
  };
  c.flash = (...a) => c.flashes.push(a);
  c.requestAnimationFrame = (cb) => c.frames.push(cb);
  c.isFileReloadBlocked = () => c.reloadBlocked;
  c.isVaultClosePending = () => c.closePending;
  c.isCommandSurfaceOpen = () => c.surface;
  c.isMobile = () => c.mobile;
  c.isTauriRuntime = () => c.desktop;
  c.sessionView = {
    capture: () => (validView ? view : null),
    isCurrent: (t) => validView && t === view,
  };
  Object.defineProperty(c, "entryParentNavigationContext", {
    get: () =>
      c.currentVault
        ? c.desktop
          ? c.entryPreviousParentContext
          : navigation.buildBrowserEntryParentNavigationContext(c.currentVault.root)
        : null,
  });
  c.vault = {
    get: () => currentRaw,
    getSessionEpoch: () => currentEpoch,
    callInSession: (_id, cb) => cb(),
  };
  c.busyOperations = { begin: () => ++operation, isCurrent: (n) => n === operation };
  c.window = { confirm: () => true };
  c.findEntryIn = (root, id) =>
    [...root.entries, ...root.children.flatMap((g) => g.entries)].find((e) => e.uuid === id) ??
    null;
  runInNewContext(code, c);
  const target = () => ({
    view,
    epoch,
    revision: 1,
    uuids: [E[1]],
    sourceRoot: root,
    sourceCurrent: () => currentRaw === raw && c.currentVault.root === root,
    databaseOrder: c.databaseOrder,
    sortCol: c.sortCol,
    sortDir: c.sortDir,
  });
  return {
    c,
    root,
    view,
    epoch,
    raw,
    target,
    replaceRaw: () => (currentRaw = { ...currentRaw }),
    invalidateView: () => (validView = false),
    invalidateEpoch: () => (currentEpoch = Symbol("new")),
    publish: (state) => {
      currentRaw = state;
      c.currentVault = state;
    },
    newOperation: () => operation++,
  };
}
function retire(f, kind) {
  const c = f.c;
  if (kind === "raw") f.replaceRaw();
  if (kind === "root") c.currentVault.root = { ...c.currentVault.root };
  if (kind === "view") f.invalidateView();
  if (kind === "epoch") f.invalidateEpoch();
  if (kind === "revision") c.currentVault.revision++;
  if (kind === "selection") c.selection.selectedEntry = f.root.entries[0];
  if (kind === "busy") c.busy = true;
  if (kind === "reload") c.$fileReloadApplying = true;
  if (kind === "blocked") c.reloadBlocked = true;
  if (kind === "close") c.closePending = true;
  if (kind === "surface") c.surface = true;
  if (kind === "dispose") c.entryLocateDisposed = true;
}
test("complete parent navigation capture distinguishes raw store and Page root and retires all stale callbacks", () => {
  for (const kind of [
    "raw",
    "root",
    "view",
    "epoch",
    "revision",
    "selection",
    "busy",
    "reload",
    "blocked",
    "close",
    "surface",
    "dispose",
    "none",
  ]) {
    const f = fixture(),
      target = f.c.exports.captureEntryParentNavigation();
    assert(target);
    retire(f, kind);
    f.c.exports.handleToolbarMenuAction("locate-entry-parent", null, target);
    assert.equal(f.c.frames.length, Number(kind === "none"), kind);
    if (kind === "none") {
      assert.equal(f.c.selectedGroup, A);
      assert.equal(f.c.browseGroup, A);
      f.c.frames.shift()();
      assert.equal(f.c.revealGroupUuid, A);
    }
  }
});
test("root bin and readonly navigation retain search entry selection and reveal after repeated collapse", () => {
  for (const [uuid, groupId, selectedGroup] of [
    [E[0], "root", null],
    [E[1], A, A],
    [E[3], BIN, BIN],
  ]) {
    const f = fixture(),
      c = f.c;
    c.currentVault.readOnly = true;
    c.desktop = false;
    c.selection.selectedEntry = c.findEntryIn(f.root, uuid);
    const selection = c.selection.selectedEntry,
      selected = c.selection.selectedUuids,
      advanced = c.advancedQuery;
    for (let iteration = 0; iteration < 2; iteration++) {
      c.revealGroupUuid = null;
      c.exports.locateSelectedInTree();
      assert.equal(c.selectedGroup, selectedGroup);
      assert.equal(c.browseGroup, groupId);
      c.frames.shift()();
      assert.equal(c.revealGroupUuid, groupId);
    }
    assert.equal(c.search, "retained query");
    assert.equal(c.advancedQuery, advanced);
    assert.equal(c.selection.selectedEntry, selection);
    assert.equal(c.selection.selectedUuids, selected);
    assert.equal(c.tagView, null);
  }
});
test("navigation RAF generation rejects source selection query browse disposal and newer navigation", () => {
  for (const kind of [
    "raw",
    "selection",
    "query",
    "advanced",
    "browse",
    "group",
    "tag",
    "dispose",
    "surface",
    "newer",
  ]) {
    const f = fixture(),
      c = f.c;
    c.exports.locateSelectedInTree();
    const old = c.frames.shift();
    if (["raw", "selection", "dispose", "surface"].includes(kind)) retire(f, kind);
    if (kind === "query") c.search = "new query";
    if (kind === "advanced") c.advancedQuery = { text: "new advanced" };
    if (kind === "browse") c.browseGroup = B;
    if (kind === "group") c.selectedGroup = B;
    if (kind === "tag") c.tagView = "new tag";
    if (kind === "newer") {
      c.selection.selectedEntry = f.root.entries[0];
      c.exports.locateSelectedInTree();
    }
    old();
    assert.equal(c.revealGroupUuid, null, kind);
    if (kind === "newer") {
      c.frames.shift()();
      assert.equal(c.revealGroupUuid, "root");
    }
  }
});
test("toolbar locate authorizes only the unique enabled Search ancestor and direct fixed leaf", () => {
  for (const kind of [
    "parentDisabled",
    "parentDuplicate",
    "leafDisabled",
    "leafDuplicate",
    "nested",
    "missing",
    "misplaced",
    "none",
  ]) {
    const f = fixture(),
      c = f.c,
      leaf = { id: "locate-entry-parent", disabled: false },
      parent = { id: "search", disabled: false, children: [leaf] },
      items = [parent];
    if (kind === "parentDisabled") parent.disabled = true;
    if (kind === "parentDuplicate") items.push(parent);
    if (kind === "leafDisabled") leaf.disabled = true;
    if (kind === "leafDuplicate") parent.children.push(leaf);
    if (kind === "nested") leaf.children = [{ id: "fake" }];
    if (kind === "missing") parent.children = [];
    if (kind === "misplaced") {
      parent.children = [];
      items.push(leaf);
    }
    c.buildToolbarMenuItems = () => items;
    c.exports.handleToolbarMenuAction(
      "locate-entry-parent",
      null,
      c.exports.captureEntryParentNavigation(),
    );
    assert.equal(c.frames.length, Number(kind === "none"), kind);
  }
});
test("column cycle and database mode callbacks preserve prior column direction and reject stale toggles", () => {
  const f = fixture(),
    c = f.c;
  c.sortDir = "asc";
  c.exports.cycleSort("title");
  assert.equal(c.sortDir, "desc");
  c.exports.cycleSort("title");
  assert.equal(c.databaseOrder, true);
  assert.equal(c.sortDir, "desc");
  c.exports.cycleSort("title");
  assert.equal(c.databaseOrder, false);
  assert.equal(c.sortDir, "asc");
  c.exports.cycleSort("username");
  assert.equal(c.sortCol, "username");
  assert.equal(c.sortDir, "asc");
  for (const kind of [
    "raw",
    "root",
    "view",
    "epoch",
    "busy",
    "reload",
    "blocked",
    "close",
    "mode",
    "dispose",
    "none",
  ]) {
    const f = fixture(),
      c = f.c,
      target = {
        view: f.view,
        epoch: f.epoch,
        root: f.root,
        enabled: false,
        sourceCurrent: () => c.vault.get() === f.raw,
      };
    retire(f, kind);
    if (kind === "mode") c.databaseOrder = true;
    if (kind === "dispose") c.entryDatabaseOrderDisposed = true;
    c.exports.handleToolbarMenuAction("toggle-database-order", target);
    assert.equal(c.databaseOrder, kind === "none" || kind === "mode", kind);
    if (kind === "none") {
      assert.equal(c.sortCol, "title");
      assert.equal(c.sortDir, "desc");
      c.exports.handleToolbarMenuAction("toggle-database-order", target);
      assert.equal(c.databaseOrder, true);
    }
  }
});
test("group XML and KDBX export drafts capture clicked scope empty selection readonly raw ownership", async () => {
  for (const kind of ["xml", "kdbx"])
    for (const uuid of ["root", A, BIN]) {
      const f = fixture(),
        c = f.c;
      c.currentVault.readOnly = true;
      const selected = c.selection.selectedUuids,
        query = c.search,
        browse = c.browseGroup;
      c.exports.handleGroupExport(uuid, kind, f.root);
      const draft = kind === "xml" ? c.xmlExportDraft : c.kdbxExportDraft;
      assert(draft);
      assert.equal(draft.groupUuid, uuid);
      assert.equal(draft.selectedUuids.length, 0);
      assert.equal(c.selection.selectedUuids, selected);
      assert.equal(c.search, query);
      assert.equal(c.browseGroup, browse);
      assert(draft.sourceCurrent());
      assert((kind === "xml" ? c.exports.xmlExportCurrent : c.exports.kdbxExportCurrent)(draft));
      f.replaceRaw();
      assert.equal(
        (kind === "xml" ? c.exports.xmlExportCurrent : c.exports.kdbxExportCurrent)(draft),
        false,
      );
    }
});
test("export group requests reject invalid format missing group browser mobile competing surface and view mismatch", () => {
  for (const kind of [
    "format",
    "group",
    "raw",
    "browser",
    "mobile",
    "surface",
    "blocked",
    "view",
    "none",
  ]) {
    const f = fixture(),
      c = f.c;
    let uuid = A,
      format = "xml",
      root = f.root;
    if (kind === "format") format = "csv";
    if (kind === "group") uuid = id(999);
    if (kind === "raw") root = { ...root };
    if (kind === "browser") c.desktop = false;
    if (kind === "mobile") c.mobile = true;
    if (kind === "surface") c.surface = true;
    if (kind === "blocked") c.reloadBlocked = true;
    if (kind === "view") c.currentVaultSessionId = "other";
    c.exports.handleGroupExport(uuid, format, root);
    assert.equal(Boolean(c.xmlExportDraft), kind === "none", kind);
  }
});
test("saved reorder first disables active sorting without mutation and reauthorizes confirmation", async () => {
  for (const kind of ["accepted", "cancelled", "raw", "mode", "blocked"]) {
    const f = fixture(),
      c = f.c;
    let mutations = 0;
    c.vault.reorderEntries = () => {
      mutations++;
      assert.fail("first sorting confirmation mutated entries");
    };
    c.window.confirm = () => {
      if (kind === "raw") f.replaceRaw();
      if (kind === "mode") c.sortDir = "asc";
      if (kind === "blocked") c.reloadBlocked = true;
      return kind !== "cancelled";
    };
    await c.exports.reorderEntries({ ...f.target(), uuids: [E[2]] }, "top");
    assert.equal(c.databaseOrder, kind === "accepted", kind);
    assert.equal(mutations, 0);
  }
});
test("move chooser captures immutable targets and retries only a current owned draft", async () => {
  const f = fixture(),
    c = f.c,
    target = f.target();
  c.exports.openEntryMoveGroup(target);
  const draft = c.entryMoveGroupDraft;
  assert(draft);
  assert.notEqual(draft.uuids, target.uuids);
  assert(draft.groups.some((g) => g.uuid === B));
  target.uuids.push(E[3]);
  assert.equal(draft.uuids.length, 1);
  let attempts = 0;
  c.vault.moveEntriesToGroup = async (ids, group, revision, guard) => {
    assert(guard());
    attempts++;
    if (attempts === 1) throw Error("synthetic retry refusal");
    const state = { ...c.currentVault, revision: 2, root: structuredClone(f.root) };
    const entry = state.root.children[0].entries.shift();
    entry.groupUuid = B;
    entry.previousParentUuid = A;
    state.root.children[1].entries.push(entry);
    f.publish(state);
    return { changed: 1, state };
  };
  await c.exports.confirmEntryMoveGroup(draft, B);
  assert.equal(c.entryMoveGroupDraft, draft);
  assert.equal(draft.status.busy, false);
  assert(draft.status.error);
  assert.equal(c.busy, false);
  await c.exports.confirmEntryMoveGroup(draft, B);
  assert.equal(attempts, 2);
  assert.equal(c.entryMoveGroupDraft, null);
  assert.equal(c.selection.selectedEntry.groupUuid, B);
  assert.equal(c.busy, false);
  assert.equal(c.search, "retained query");
  assert.equal(c.browseGroup, B);
});
test("chooser stale source surface readonly and unavailable targets never start a command", () => {
  for (const kind of ["raw", "readonly", "mobile", "surface", "blocked", "closed", "none"]) {
    const f = fixture(),
      c = f.c,
      target = f.target();
    if (kind === "raw") f.replaceRaw();
    if (kind === "readonly") c.currentVault.readOnly = true;
    if (kind === "mobile") c.mobile = true;
    if (kind === "surface") c.surface = true;
    if (kind === "blocked") c.reloadBlocked = true;
    if (kind === "closed") c.closePending = true;
    c.exports.openEntryMoveGroup(target);
    assert.equal(Boolean(c.entryMoveGroupDraft), kind === "none", kind);
  }
});
