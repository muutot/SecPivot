import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import { pathToFileURL } from "node:url";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const search = await import("../src/lib/utils/entry-search.ts");
const tree = await import("../src/lib/utils/tree.ts");
const normalizers = await import("../src/lib/utils/advanced-search-options.ts");
const { DEFAULT_SEARCH_OPTIONS } = normalizers;
const require = createRequire(import.meta.url);
const { compileModule } = require("svelte/compiler");
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);
const transpile = (source) =>
  ts.transpileModule(source, {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
  }).outputText;
const controllerModule = { exports: {}, crypto: globalThis.crypto, setTimeout, clearTimeout };
runInNewContext(
  transpile(readFileSync("src/lib/services/quick-find.ts", "utf8")),
  controllerModule,
);
const quickFind = controllerModule.exports;
controllerModule.exports = {};
controllerModule.require = (name) => {
  if (name === "$lib/services/quick-find") return quickFind;
  if (name === "$lib/utils/advanced-search-options") return normalizers;
  throw Error("Unexpected complete controller import " + name);
};
runInNewContext(
  transpile(readFileSync("src/lib/services/advanced-search.ts", "utf8")),
  controllerModule,
);
const { NativeAdvancedSearchController } = controllerModule.exports;
const page = readFileSync("src/routes/+page.svelte", "utf8").match(
  /<script lang="ts">([^]*?)<\/script>/,
)[1];
const ast = ts.createSourceFile("page.ts", page, ts.ScriptTarget.Latest, true);
const declarations = ast.statements
  .filter(ts.isVariableStatement)
  .flatMap((n) => [...n.declarationList.declarations]);
const context = declarations.find((n) => n.name.getText(ast) === "nativeAdvancedContext");
assert(context && ts.isCallExpression(context.initializer));
const filter = declarations.find((n) => n.name.getText(ast) === "entryFilter");
assert(filter && ts.isCallExpression(filter.initializer));
const ids = filter.initializer.arguments[0].properties.find(
  (n) => n.name?.getText(ast) === "advancedEntryIds",
);
assert(ids && ts.isPropertyAssignment(ids));
const pageCode = transpile(
  `exports.context=${context.initializer.arguments[0].getText(ast)};exports.ids=${ids.initializer.getText(ast)};`,
);
const rangeHandler = ast.statements.find(
  (n) => ts.isFunctionDeclaration(n) && n.name?.text === "applyAdvancedSearchRange",
);
const subtree = declarations.find((n) => n.name.getText(ast) === "selectedSubtree");
const binHandler = ast.statements.find(
  (n) => ts.isFunctionDeclaration(n) && n.name?.text === "groupInBin",
);
assert(rangeHandler && binHandler && subtree && ts.isCallExpression(subtree.initializer));
const rangeCode = transpile(
  rangeHandler.getText(ast) +
    "\n" +
    binHandler.getText(ast) +
    "\nexports.applyRange=applyAdvancedSearchRange;exports.subtree=" +
    subtree.initializer.arguments[0].getText(ast),
);
const filterSource = readFileSync("src/lib/composables/useEntryFilter.svelte.ts", "utf8");
const filterCode = transpile(
  compileModule(
    ts.transpileModule(filterSource, {
      compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext },
    }).outputText,
    { generate: "client" },
  ).js.code,
);
const row = (uuid, title) => ({
  uuid,
  groupUuid: "selected",
  title,
  username: "public-user",
  url: "",
  notes: "",
  tags: "",
  customFields: [],
});
const group = (uuid, entries, enabled = true) => ({
  uuid,
  name: uuid,
  entries,
  children: [],
  enableSearching: enabled,
});
function fixture(t) {
  const revision = client.state(0),
    queries = [],
    cancelled = [];
  const selected = group("selected", [row("a", "Alpha"), row("b", "Beta")]);
  const hidden = group("hidden", [row("hidden-id", "Alpha")], false);
  const outside = group("outside", [row("outside-id", "Alpha")]);
  const c = {
    exports: {},
    currentVault: { revision: 7, root: group("root", []) },
    currentVaultSessionId: "session-A",
    currentVaultEpoch: Symbol("epoch-A"),
    advancedQuery: {
      ...DEFAULT_SEARCH_OPTIONS,
      text: "native marker",
      tags: "",
      field: "password",
    },
    expiryView: null,
    entryReportView: null,
    entryFilterOwner: {},
    runtime: true,
    isTcatoOverlay: false,
    busy: false,
    $fileReloadApplying: false,
    $vaultClosePending: false,
    viewValid: true,
    searchText: "",
    subtree: [selected],
    emptyQuickFindIds: new Set(),
    nativeAdvancedState: { entryIds: null, pending: false, error: false },
    fileReloadApplying: {},
    isTauriRuntime: () => c.runtime,
    requiresNativeAdvancedSearch: search.requiresNativeAdvancedSearch,
    get: () => c.$fileReloadApplying,
    isVaultClosePending: () => c.$vaultClosePending,
    vault: { getSessionEpoch: () => c.currentVaultEpoch },
  };
  c.currentVault.root.children = [selected, hidden, outside];
  c.view = { sessionId: c.currentVaultSessionId };
  c.sessionView = { capture: () => c.view, isCurrent: (view) => c.viewValid && c.view === view };
  runInNewContext(pageCode, c);
  Object.defineProperty(c, "nativeAdvancedContext", { get: () => c.exports.context() });
  const refresh = () => {
    client.set(revision, client.get(revision) + 1);
    client.flush();
  };
  c.nativeAdvancedSearch = new NativeAdvancedSearchController({
    query: (owner, id, current) =>
      new Promise((resolve, reject) => queries.push({ owner, id, current, resolve, reject })),
    cancel: async (id) => cancelled.push(id),
    publish: (state) => {
      c.nativeAdvancedState = state;
      refresh();
    },
  });
  const exports = {};
  runInNewContext(filterCode, {
    exports,
    require: (name) => {
      if (name === "svelte/internal/client") return client;
      if (name === "$lib/utils/entry-search") return search;
      if (name === "$lib/utils/tree") return tree;
      throw Error("Unexpected current import " + name);
    },
  });
  let live;
  const dispose = client.effect_root(() => {
    live = exports.useEntryFilter({
      currentVault: () => {
        client.get(revision);
        return c.currentVault;
      },
      selectedSubtree: () => c.subtree,
      selectedGroup: () => c.browseGroup ?? "selected",
      search: () => c.searchText,
      advancedQuery: () => c.advancedQuery,
      advancedEntryIds: () => c.exports.ids(),
    });
  });
  t.after(() => {
    c.nativeAdvancedSearch.dispose();
    dispose();
  });
  return {
    c,
    queries,
    cancelled,
    hidden,
    outside,
    refresh,
    update: () => {
      c.nativeAdvancedSearch.update(c.nativeAdvancedContext);
      refresh();
    },
    ids: () => Array.from(live.filteredEntries, (item) => item.entry.uuid),
    settle: async () => {
      await new Promise((r) => setImmediate(r));
      refresh();
    },
    dispatched: async (n) => {
      const end = Date.now() + 1500;
      while (queries.length < n && Date.now() < end) await new Promise((r) => setTimeout(r, 5));
      assert.equal(queries.length, n);
      return queries[n - 1];
    },
  };
}
test("complete page native context refuses closed/busy/reload/overlay owners and binds snapshot/query/view/epoch", (t) => {
  const f = fixture(t),
    c = f.c;
  assert(c.nativeAdvancedContext?.whenCurrent());
  for (const [key, value] of [
    ["runtime", false],
    ["isTcatoOverlay", true],
    ["currentVault", null],
    ["currentVaultSessionId", null],
    ["currentVaultEpoch", null],
    ["advancedQuery", null],
    ["view", null],
    ["busy", true],
    ["$fileReloadApplying", true],
    ["$vaultClosePending", true],
  ]) {
    const before = c[key];
    c[key] = value;
    assert.equal(c.nativeAdvancedContext, null, key);
    c[key] = before;
  }
  const native = c.advancedQuery;
  c.advancedQuery = { ...native, field: "title" };
  assert.equal(c.nativeAdvancedContext, null);
  c.advancedQuery = native;
  for (const [key, value] of [
    ["currentVault", { ...c.currentVault }],
    ["currentVaultSessionId", "session-B"],
    ["currentVaultEpoch", Symbol()],
    ["advancedQuery", { ...native }],
    ["view", { sessionId: "session-A" }],
    ["viewValid", false],
    ["busy", true],
    ["$fileReloadApplying", true],
    ["$vaultClosePending", true],
  ]) {
    const captured = c.nativeAdvancedContext;
    const before = c[key];
    c[key] = value;
    assert.equal(captured.whenCurrent(), false, key);
    c[key] = before;
  }
});
test("actual controller/page IDs intersect selected subtree, toolbar text and inherited search admission", async (t) => {
  const f = fixture(t),
    c = f.c;
  f.update();
  assert.deepEqual(f.ids(), []);
  const request = await f.dispatched(1);
  request.resolve({ revision: 7, entryIds: ["a", "b", "hidden-id", "outside-id"] });
  await f.settle();
  assert.deepEqual(f.ids(), ["a", "b"]);
  c.searchText = "Alpha";
  f.refresh();
  assert.deepEqual(f.ids(), ["a"]);
  c.subtree.push(f.hidden);
  f.refresh();
  assert.deepEqual(f.ids(), ["a"]);
  c.advancedQuery = { ...c.advancedQuery, ignoreGroupSearching: true };
  f.update();
  assert.deepEqual(f.ids(), []);
  const next = await f.dispatched(2);
  next.resolve({ revision: 7, entryIds: ["a", "hidden-id", "outside-id"] });
  await f.settle();
  assert.deepEqual(f.ids(), ["a", "hidden-id"]);
  c.busy = true;
  f.update();
  assert.deepEqual(f.ids(), []);
});
test("genuine pending/error/unsupported/replaced/late controller state never supplies old IDs to complete filter", async (t) => {
  const f = fixture(t),
    c = f.c;
  f.update();
  const old = await f.dispatched(1);
  c.currentVaultEpoch = Symbol("replaced-A");
  f.update();
  old.resolve({ revision: 7, entryIds: ["a"] });
  await f.settle();
  assert.deepEqual(f.ids(), []);
  const current = await f.dispatched(2);
  current.reject(new Error("ADVANCED_SEARCH_REGEX_INVALID"));
  await f.settle();
  assert(c.nativeAdvancedState.error);
  assert.deepEqual(f.ids(), []);
  c.runtime = false;
  f.update();
  assert.deepEqual(f.ids(), []);
  c.runtime = true;
  c.advancedQuery = { ...c.advancedQuery, text: "retry" };
  f.update();
  const late = await f.dispatched(3);
  c.$vaultClosePending = true;
  f.update();
  late.resolve({ revision: 7, entryIds: ["b"] });
  await f.settle();
  assert.deepEqual(f.ids(), []);
  assert(f.cancelled.includes(old.id) && f.cancelled.includes(late.id));
});

test("actual page range admission and subtree compose with full public/native filter including descendants and bin policy", async (t) => {
  const profiles = await import("../src/lib/utils/search-profiles.ts");
  for (const native of [false, true]) {
    const f = fixture(t),
      c = f.c,
      selected = c.currentVault.root.children[0];
    const child = group("child", [row("descendant", "Alpha")]);
    selected.children = [child];
    const bin = group("bin", [row("bin-id", "Alpha")]);
    bin.isRecycleBin = true;
    bin.children = [group("bin-child", [row("bin-child-id", "Alpha")])];
    c.currentVault.root.children.push(bin);
    c.treeIndex = tree.buildVaultTreeIndex(c.currentVault.root);
    c.allGroups = c.treeIndex.groups;
    c.browseGroup = "selected";
    c.selectedGroup = "outside";
    c.copySearchProfileQuery = profiles.copySearchProfileQuery;
    c.advancedSearchInputError = search.advancedSearchInputError;
    c.collectGroups = tree.collectGroups;
    c.search = "toolbar-old";
    c.tagView = null;
    runInNewContext(rangeCode, c);
    Object.defineProperty(c, "subtree", { get: () => c.exports.subtree() });
    const allIds = ["a", "b", "descendant", "hidden-id", "outside-id", "bin-id", "bin-child-id"];
    let dispatchCount = 0;
    const apply = async (range, target) => {
      const q = {
        ...DEFAULT_SEARCH_OPTIONS,
        text: native ? "native marker" : "Alpha",
        tags: "",
        field: native ? "password" : "title",
      };
      assert(c.exports.applyRange(q, range, target));
      assert.equal(c.search, "");
      assert.notEqual(c.advancedQuery, q);
      if (native) {
        f.update();
        const req = await f.dispatched(++dispatchCount);
        req.resolve({ revision: 7, entryIds: allIds });
        await f.settle();
      } else f.refresh();
      return f.ids();
    };
    assert.deepEqual(
      await apply("current", "selected"),
      native ? ["a", "b", "descendant"] : ["a", "descendant"],
    );
    assert.equal(
      c.selectedGroup,
      "outside",
      "Current binds browse scope independently of highlighted tree group",
    );
    assert.deepEqual(
      await apply("database", null),
      native ? ["a", "b", "descendant", "outside-id"] : ["a", "descendant", "outside-id"],
    );
    assert.equal(c.browseGroup, null);
    assert.equal(c.selectedGroup, null);
    assert.deepEqual(await apply("selectedGroup", "bin"), ["bin-id", "bin-child-id"]);
    assert.equal(c.selectedGroup, "bin");
    const before = c.advancedQuery;
    c.treeIndex.groupByUuid.delete("selected");
    assert.equal(c.exports.applyRange(before, "selectedGroup", "selected"), false);
    assert.equal(c.advancedQuery, before);
    assert.equal(c.browseGroup, "bin");
  }
});
