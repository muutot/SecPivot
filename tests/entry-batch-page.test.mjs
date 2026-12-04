import assert from "node:assert/strict";
import { register } from "node:module";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { buildTagViewIndex, tagViewAction, findTagViewAction } =
  await import("../src/lib/utils/tag-views.ts");
const { buildEntryTagMenuModel, resolveEntryTagAction, entryTagAction } =
  await import("../src/lib/utils/entry-tag-menu.ts");
const source = readFileSync("src/routes/+page.svelte", "utf8").match(
  /<script lang="ts">([^]*?)<\/script>/,
)[1];
const ast = ts.createSourceFile("page.ts", source, ts.ScriptTarget.Latest, true);
const names = [
  "entryTagOwnerCurrent",
  "entryTagTargetCurrent",
  "entryTagModel",
  "canMutateEntryTags",
  "handleEntryTagMenuAction",
  "runEntryQuickEdit",
  "runEntryTagMutation",
  "handleSearchMenuAction",
];
const bodies = names.map((name) => {
  const nodes = ast.statements.filter((n) => ts.isFunctionDeclaration(n) && n.name?.text === name);
  assert.equal(nodes.length, 1, name);
  return nodes[0].getText(ast);
});
const filter = ast.statements
  .filter(ts.isVariableStatement)
  .flatMap((n) => [...n.declarationList.declarations])
  .find((n) => n.name.getText(ast) === "entryFilter");
assert(filter && ts.isCallExpression(filter.initializer));
const tagFilter = filter.initializer.arguments[0].properties
  .find((n) => n.name.getText(ast) === "tagEntryIds")
  .initializer.getText(ast);
const retirement = ast.statements
  .find(
    (n) =>
      ts.isExpressionStatement(n) &&
      ts.isCallExpression(n.expression) &&
      n.expression.expression.getText(ast) === "$effect" &&
      n.getText(ast).includes("if (tagView && !tagViewCurrent)"),
  )
  .getText(ast);
const code = ts.transpileModule(
  bodies.join("\n") +
    "\nexports.api={" +
    names.join(",") +
    "}; exports.filter=" +
    tagFilter +
    "; exports.retire=()=>{" +
    retirement +
    "};",
  { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } },
).outputText;
const root = {
  uuid: "root",
  name: "root",
  tags: "",
  tagNames: ["groupOnly"],
  children: [],
  entries: [{ uuid: "a", tags: "", tagNames: ["Case"], title: "Synthetic" }],
};
const target = () => ({
  view: { sessionId: "synthetic-session" },
  epoch: 7,
  revision: 11,
  uuids: ["a"],
});
function fixture() {
  const calls = [],
    ticks = [],
    pending = [];
  let current = true,
    epoch = 7;
  const c = {
    exports: {},
    currentVault: { revision: 11, readOnly: false, root },
    currentVaultSessionId: "synthetic-session",
    currentVaultEpoch: 7,
    busy: false,
    $fileReloadApplying: false,
    isFileReloadBlocked: () => false,
    isVaultClosePending: () => false,
    isCommandSurfaceOpen: () => false,
    isTauriRuntime: () => true,
    sessionView: { isCurrent: () => current, capture: () => ({ sessionId: "synthetic-session" }) },
    tagView: null,
    expiryView: null,
    entryReportView: null,
    entryFilterOwner: {},
    tagViewIndex: buildTagViewIndex(root),
    emptyQuickFindIds: new Set(),
    search: "original",
    advancedQuery: { text: "original" },
    selectedGroup: "root",
    browseGroup: "root",
    searchFocusGeneration: 0,
    canFocusSearch: () => true,
    allEntries: root.entries,
    selection: {
      selectedUuids: new Set(["a"]),
      selectedEntry: root.entries[0],
      selectionAnchor: "a",
    },
    entryTagDraft: null,
    entryColorDraft: target(),
    entryIconDraft: target(),
    pendingEntryTagTarget: null,
    pendingEntryQuickEditTarget: null,
    buildEntryTagMenuModel,
    resolveEntryTagAction,
    findTagViewAction,
    $effect: (fn) => fn(),
    tick: () => new Promise((resolve) => ticks.push(resolve)),
    resultTable: {
      focusResults: (guard) => {
        if (guard()) calls.push(["focus"]);
      },
    },
    busyOperations: { begin: () => 1, isCurrent: () => true },
    settings: { general: { language: "en" } },
    t: (_lang, key, values) => ({ key, ...values }),
    flash: (...args) => calls.push(["flash", ...args]),
    findEntryByUuid: (state, id) => state.root.entries.find((entry) => entry.uuid === id) ?? null,
    vault: {
      getSessionEpoch: () => epoch,
      callInSession: async (id, op) => {
        calls.push(["owner", id]);
        return op();
      },
      mutateEntryTags: (...args) =>
        new Promise((resolve, reject) => pending.push({ kind: "tags", args, resolve, reject })),
      setEntriesExpiry: (...args) =>
        new Promise((resolve, reject) => pending.push({ kind: "expiry", args, resolve, reject })),
      setEntriesColor: (...args) =>
        new Promise((resolve, reject) => pending.push({ kind: "color", args, resolve, reject })),
      setEntriesIcon: (...args) =>
        new Promise((resolve, reject) => pending.push({ kind: "icon", args, resolve, reject })),
    },
  };
  Object.defineProperty(c, "tagViewCurrent", {
    get: () =>
      !!c.tagView &&
      current &&
      c.tagView.view.sessionId === c.currentVaultSessionId &&
      c.tagView.epoch === epoch,
  });
  runInNewContext(code, c);
  return {
    c,
    calls,
    pending,
    api: c.exports.api,
    filter: c.exports.filter,
    retire: c.exports.retire,
    stale: () => {
      current = false;
    },
    replace: () => {
      epoch++;
    },
    flush: async () => {
      for (const run of ticks.splice(0)) run();
      await Promise.resolve();
      await Promise.resolve();
    },
  };
}
test("actual tag action relooks up current literal name and keeps empty/stale result sets distinct from no filter", async () => {
  const f = fixture();
  assert.equal(f.filter(), null);
  assert.equal(f.api.handleSearchMenuAction(tagViewAction("Case")), true);
  assert.equal(f.c.tagView.name, "Case");
  assert.deepEqual([...f.filter()], ["a"]);
  assert.equal(f.c.search, "");
  assert.equal(f.c.advancedQuery, null);
  assert.equal(f.c.selectedGroup, null);
  assert.equal(f.c.selection.selectedUuids.size, 0);
  await f.flush();
  assert.deepEqual(f.calls, [["focus"]]);
  f.c.tagViewIndex = buildTagViewIndex({ ...root, entries: [] });
  assert.equal(f.filter().size, 0);
  const captured = f.c.tagView;
  f.api.handleSearchMenuAction(tagViewAction("Case"));
  assert.equal(f.c.tagView, captured, "missing current name refuses old action");
  f.replace();
  assert.equal(f.filter().size, 0);
  f.retire();
  assert.equal(f.c.tagView, null);
  assert.equal(f.filter(), null);
});
test("actual tag focus request refuses replacement, clear, generation change and outside-source changes", async () => {
  for (const change of [
    (f) => f.stale(),
    (f) => f.replace(),
    (f) => f.api.handleSearchMenuAction("clear-search-filters"),
    (f) => f.c.searchFocusGeneration++,
    (f) => (f.c.canFocusSearch = () => false),
  ]) {
    const f = fixture();
    f.api.handleSearchMenuAction(tagViewAction("Case"));
    change(f);
    await f.flush();
    assert.deepEqual(f.calls, []);
  }
  for (const name of ["busy", "reload", "closed", "surface"]) {
    const f = fixture();
    if (name === "busy") f.c.busy = true;
    if (name === "reload") f.c.$fileReloadApplying = true;
    if (name === "closed") f.c.isVaultClosePending = () => true;
    if (name === "surface") f.c.isCommandSurfaceOpen = () => true;
    f.api.handleSearchMenuAction(tagViewAction("Case"));
    assert.equal(f.c.tagView, null);
  }
});
test("actual new-tag ownership copies selection and refuses stale/missing/forged model actions", () => {
  const f = fixture(),
    t = target();
  f.api.handleEntryTagMenuAction("entry-tag-new", t);
  t.uuids[0] = "changed";
  assert.deepEqual(Array.from(f.c.entryTagDraft.uuids), ["a"]);
  assert.equal(f.api.entryTagModel({ ...target(), uuids: ["missing"] }), null);
  assert.equal(f.api.entryTagModel({ ...target(), revision: 12 }), null);
  const old = f.c.entryTagDraft;
  f.api.handleEntryTagMenuAction(entryTagAction("add", "missing"), target());
  assert.equal(f.c.entryTagDraft, old);
  f.stale();
  f.api.handleEntryTagMenuAction("entry-tag-new", target());
  assert.equal(f.c.entryTagDraft, old);
  assert.equal(f.pending.length, 0);
});
test("actual tag mutation owns UUID/name action, permits revision publication, and drops stale errors/results", async () => {
  for (const stage of ["valid", "owner", "epoch", "draft", "failure"]) {
    const f = fixture(),
      t = target(),
      run = f.api.runEntryTagMutation(t, ["new"], "add"),
      p = f.pending[0];
    assert(p);
    assert.equal(p.args[3], 11);
    assert.equal(p.args[4](), true);
    if (stage === "owner") f.stale();
    if (stage === "epoch") f.replace();
    if (stage === "draft") f.c.pendingEntryTagTarget = target();
    if (stage === "failure") p.reject(new Error("synthetic refusal"));
    else {
      f.c.currentVault.revision = 12;
      p.resolve({ changed: 1, state: { root: { entries: [{ uuid: "a", title: "Published" }] } } });
    }
    await run;
    const flashes = f.calls.filter((c) => c[0] === "flash");
    assert.equal(flashes.length, stage === "valid" || stage === "failure" ? 1 : 0);
    if (stage === "valid") assert.equal(f.c.selection.selectedEntry.title, "Published");
    if (stage === "failure") assert.equal(flashes[0][1].key, "entryTags.failed");
    if (stage === "draft") assert(f.c.pendingEntryTagTarget);
  }
});
test("actual quick edits copy nested choices, update only owned result selection, and deselect colors", async () => {
  for (const action of [
    { kind: "expiry", action: "never" },
    { kind: "color", color: "#AABBCC" },
    { kind: "icon", selection: { kind: "builtIn", index: 68 } },
  ]) {
    const f = fixture(),
      t = target(),
      run = f.api.runEntryQuickEdit(t, action),
      p = f.pending[0];
    t.uuids[0] = "changed";
    if (action.kind === "icon") action.selection.index = 0;
    assert.deepEqual(Array.from(p.args[0]), ["a"]);
    if (action.kind === "icon") assert.equal(p.args[1].index, 68);
    assert.equal(p.args[3](), true);
    f.c.currentVault.revision = 12;
    p.resolve({ changed: 0, state: { root: { entries: [{ uuid: "a", title: "Published" }] } } });
    await run;
    if (action.kind === "color") {
      assert.equal(f.c.selection.selectedUuids.size, 0);
      assert.equal(f.c.selection.selectedEntry, null);
    } else assert.equal(f.c.selection.selectedEntry.title, "Published");
    assert.equal(f.calls.find((c) => c[0] === "flash")[1].key, "entryQuickEdit.unchanged");
    assert.equal(f.c.busy, false);
    assert.equal(f.c.pendingEntryQuickEditTarget, null);
  }
});
test("actual quick-edit refusal keeps selection and stale completion cannot clear a later operation", async () => {
  for (const stage of ["failure", "owner", "epoch", "replacement"]) {
    const f = fixture(),
      run = f.api.runEntryQuickEdit(target(), { kind: "color", color: null }),
      p = f.pending[0];
    if (stage === "owner") f.stale();
    if (stage === "epoch") f.replace();
    if (stage === "replacement") f.c.pendingEntryQuickEditTarget = target();
    if (stage === "failure") p.reject(new Error("synthetic refusal"));
    else p.resolve({ changed: 1, state: { root: { entries: [] } } });
    await run;
    assert.equal(f.c.selection.selectedUuids.size, 1);
    assert.equal(f.calls.filter((c) => c[0] === "flash").length, stage === "failure" ? 1 : 0);
    if (stage === "replacement") assert(f.c.pendingEntryQuickEditTarget);
  }
});

test("complete actual entry-filter gives explicit tag IDs precedence over keyword/group/expiry/native quick filters", () => {
  const filterSource = readFileSync("src/lib/composables/useEntryFilter.svelte.ts", "utf8");
  const tree = ts.createSourceFile("filter.ts", filterSource, ts.ScriptTarget.Latest, true);
  const fn = tree.statements.find(
    (n) => ts.isFunctionDeclaration(n) && n.name?.text === "useEntryFilter",
  );
  assert(fn);
  const compiled = ts.transpileModule(fn.getText(tree), {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
  }).outputText;
  const entry = { uuid: "a", expired: true, title: "unrelated" },
    group = { uuid: "bin", isRecycleBin: true, enableSearching: false, entries: [entry] };
  for (const ids of [new Set(["a"]), new Set()]) {
    const context = { exports: {}, $derived: { by: (fn) => fn() } };
    runInNewContext(compiled, context);
    const value = context.exports.useEntryFilter({
      currentVault: () => ({ root: group }),
      selectedSubtree: () => [group],
      selectedGroup: () => "different",
      search: () => {
        throw Error("Tag views must bypass keyword filters");
      },
      advancedQuery: () => {
        throw Error("Tag views must bypass advanced filters");
      },
      tagEntryIds: () => ids,
      quickFindExcludeExpired: () => true,
      quickFindEntryIds: () => new Set(),
    });
    assert.deepEqual(
      Array.from(value.filteredEntries).map((row) => row.entry),
      ids.size ? [entry] : [],
    );
  }
});
