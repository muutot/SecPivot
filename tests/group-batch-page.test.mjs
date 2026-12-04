import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const search = await import("../src/lib/utils/group-search-menu.ts");
const profiles = await import("../src/lib/utils/search-profiles.ts");
const entry = await import("../src/lib/utils/entry-search.ts");
const options = await import("../src/lib/utils/advanced-search-options.ts");
const tree = await import("../src/lib/utils/tree.ts");
const page = readFileSync("src/routes/+page.svelte", "utf8").match(
  /<script lang="ts">([^]*?)<\/script>/,
)[1];
const ast = ts.createSourceFile("page.ts", page, ts.ScriptTarget.Latest, true);
const names = [
  "openAdvancedSearch",
  "advancedSearchDraftCurrent",
  "confirmAdvancedSearch",
  "applyAdvancedSearchRange",
  "handleGroupSearch",
  "groupDuplicationSourceCurrent",
];
const bodies = names.map((name) => {
  const matches = ast.statements.filter(
    (n) => ts.isFunctionDeclaration(n) && n.name?.text === name,
  );
  assert.equal(matches.length, 1, name);
  return matches[0].getText(ast);
});
const code = ts.transpileModule(bodies.join("\n") + "\nexports={" + names.join(",") + "};", {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
}).outputText;
const g = (uuid, parentUuid, children = []) => ({
  uuid,
  name: uuid,
  parentUuid,
  children,
  entries: [],
});
function fixture() {
  const root = g("root", null, [g("invoked", "root"), g("selected", "root"), g("bin", "root")]);
  root.children[2].isRecycleBin = true;
  const saved = [
    { name: 'Case/"|:😀', query: { text: "synthetic" } },
    { name: "case", query: { text: "other" } },
  ];
  const c = {
    exports: {},
    currentVault: { root, revision: 7, readOnly: false },
    currentVaultSessionId: "synthetic",
    currentVaultEpoch: Symbol("epoch"),
    settings: { general: { language: "en" } },
    busy: false,
    $fileReloadApplying: false,
    blocked: false,
    closing: false,
    surface: false,
    runtime: true,
    viewCurrent: true,
    advancedSearchDraft: null,
    advancedQuery: null,
    browseGroup: "selected",
    selectedGroup: "selected",
    search: "older",
    tagView: null,
    expiryView: null,
    entryReportView: null,
    entryFilterOwner: {},
    searchFocusGeneration: 0,
    ticks: [],
    focused: [],
    updates: [],
    groupDuplicationDisposed: false,
  };
  c.view = { sessionId: c.currentVaultSessionId };
  c.sessionView = { capture: () => c.view, isCurrent: (view) => c.viewCurrent && view === c.view };
  c.vault = { getSessionEpoch: () => c.currentVaultEpoch };
  c.appSettings = { updateGeneral: (...args) => c.updates.push(args) };
  c.publication = { general: { savedSearches: saved } };
  c.get = (store) => {
    assert.equal(store, c.appSettings);
    return c.publication;
  };
  c.isTauriRuntime = () => c.runtime;
  c.isFileReloadBlocked = () => c.blocked;
  c.isVaultClosePending = () => c.closing;
  c.isCommandSurfaceOpen = () => c.surface;
  c.canFocusSearch = () => !c.busy && !c.closing && !c.surface;
  c.tick = () => new Promise((resolve) => c.ticks.push(resolve));
  c.resultTable = {
    focusResults: (guard) => {
      assert.equal(guard(), true);
      c.focused.push(c.browseGroup);
    },
  };
  Object.assign(c, {
    resolveGroupSearchAction: search.resolveGroupSearchAction,
    copySearchProfileQuery: profiles.copySearchProfileQuery,
    advancedSearchInputError: entry.advancedSearchInputError,
    requiresNativeAdvancedSearch: entry.requiresNativeAdvancedSearch,
    normalizeSearchOptions: options.normalizeSearchOptions,
  });
  c.treeIndex = tree.buildVaultTreeIndex(root);
  c.context = search.buildGroupSearchContext(root, saved, "en", true);
  runInNewContext(code, c);
  return c;
}
async function flush(c) {
  for (const resolve of c.ticks.splice(0)) resolve();
  await Promise.resolve();
}
test("complete Page group Find/Open handlers use the captured invocation instead of current selection", async () => {
  for (const action of ["findDatabase", "findGroup", "openDatabase", "openGroup"]) {
    const c = fixture(),
      name = c.publication.general.savedSearches[0].name;
    c.exports.handleGroupSearch("invoked", profiles.searchProfileAction(name, action), c.context);
    if (action.startsWith("open")) {
      const draft = c.advancedSearchDraft;
      assert(draft);
      assert.equal(draft.groupUuid, "invoked");
      assert.equal(draft.currentGroupUuid, "selected");
      assert.equal(draft.sourceRoot, c.currentVault.root);
      assert.equal(draft.range, action.endsWith("Group") ? "selectedGroup" : "database");
      assert.notEqual(draft.profile.query, c.publication.general.savedSearches[0].query);
      assert.equal(c.exports.confirmAdvancedSearch(draft.profile.query, draft.range, draft), true);
    } else {
      assert.equal(c.browseGroup, action.endsWith("Group") ? "invoked" : null);
      assert.equal(c.advancedQuery.text, "synthetic");
      assert.equal(c.updates.length, 1);
      await flush(c);
      assert.equal(c.focused.length, 1);
    }
  }
});
test("independent Find opens an invocation-owned empty editor for root bin and ordinary readonly groups", () => {
  for (const uuid of ["root", "bin", "invoked"]) {
    const c = fixture();
    c.currentVault.readOnly = true;
    c.exports.handleGroupSearch(uuid, "find-in-group", c.context);
    assert.equal(c.advancedSearchDraft.groupUuid, uuid);
    assert.equal(c.advancedSearchDraft.profile, null);
  }
});
test("Page source profiles locale capability session and lifecycle replacement refuse direct stale dispatch", () => {
  for (const change of [
    "root",
    "profiles",
    "locale",
    "runtime",
    "session",
    "busy",
    "reload",
    "blocked",
    "close",
    "surface",
    "missing",
    "forged",
  ]) {
    const c = fixture();
    let uuid = "invoked",
      id = profiles.searchProfileAction(c.publication.general.savedSearches[0].name, "findGroup");
    if (change === "root") c.currentVault.root = structuredClone(c.currentVault.root);
    if (change === "profiles")
      c.publication.general.savedSearches = structuredClone(c.publication.general.savedSearches);
    if (change === "locale") c.settings.general.language = "zh-CN";
    if (change === "runtime") c.runtime = false;
    if (change === "session") c.currentVaultSessionId = "other";
    if (change === "busy") c.busy = true;
    if (change === "reload") c.$fileReloadApplying = true;
    if (change === "blocked") c.blocked = true;
    if (change === "close") c.closing = true;
    if (change === "surface") c.surface = true;
    if (change === "missing") uuid = "missing";
    if (change === "forged") id += "/child";
    c.exports.handleGroupSearch(uuid, id, c.context);
    assert.equal(c.advancedQuery, null, change);
    assert.equal(c.advancedSearchDraft, null, change);
    assert.equal(c.updates.length, 0, change);
  }
});
test("raw saved-search publication remains required even when a structurally identical proxy is present", () => {
  const c = fixture(),
    proxy = new Proxy(c.publication.general.savedSearches, {});
  const wrong = search.buildGroupSearchContext(c.currentVault.root, proxy, "en", true);
  c.exports.handleGroupSearch("invoked", "find-in-group", wrong);
  assert.equal(c.advancedSearchDraft, null);
  c.exports.handleGroupSearch("invoked", "find-in-group", c.context);
  assert(c.advancedSearchDraft);
});
test("captured group editors reject root replacement active ABA and epoch replacement on confirmation", () => {
  for (const change of ["root", "view", "epoch", "draft", "session"]) {
    const c = fixture();
    c.exports.handleGroupSearch("invoked", "find-in-group", c.context);
    const draft = c.advancedSearchDraft;
    if (change === "root") c.currentVault.root = structuredClone(c.currentVault.root);
    if (change === "view") c.viewCurrent = false;
    if (change === "epoch") c.currentVaultEpoch = Symbol("replacement");
    if (change === "draft") c.advancedSearchDraft = { ...draft };
    if (change === "session") c.currentVaultSessionId = "other";
    assert.equal(
      c.exports.confirmAdvancedSearch({ text: "synthetic" }, "selectedGroup", draft),
      false,
      change,
    );
    assert.equal(c.advancedQuery, null);
  }
});
test("late result focus refuses newer query browse text tag session and lifecycle input", async () => {
  for (const change of [
    "query",
    "browse",
    "text",
    "tag",
    "generation",
    "view",
    "epoch",
    "root",
    "reload",
    "close",
    "surface",
    "none",
  ]) {
    const c = fixture();
    c.exports.handleGroupSearch(
      "invoked",
      profiles.searchProfileAction(c.publication.general.savedSearches[0].name, "findGroup"),
      c.context,
    );
    if (change === "query") c.advancedQuery = { ...c.advancedQuery };
    if (change === "browse") c.browseGroup = "selected";
    if (change === "text") c.search = "new text";
    if (change === "tag") c.tagView = {};
    if (change === "generation") c.searchFocusGeneration++;
    if (change === "view") c.viewCurrent = false;
    if (change === "epoch") c.currentVaultEpoch = Symbol("replacement");
    if (change === "root") c.currentVault.root = structuredClone(c.currentVault.root);
    if (change === "reload") c.$fileReloadApplying = true;
    if (change === "close") c.closing = true;
    if (change === "surface") c.surface = true;
    await flush(c);
    assert.equal(c.focused.length, Number(change === "none"), change);
  }
});
test("complete duplicate draft admission checks identity revision readonly and all lifecycle flags", () => {
  for (const change of [
    "disposed",
    "view",
    "epoch",
    "root",
    "revision",
    "readonly",
    "reload",
    "blocked",
    "close",
    "none",
  ]) {
    const c = fixture(),
      draft = { view: c.view, epoch: c.currentVaultEpoch, root: c.currentVault.root, revision: 7 };
    if (change === "disposed") c.groupDuplicationDisposed = true;
    if (change === "view") c.viewCurrent = false;
    if (change === "epoch") c.currentVaultEpoch = Symbol("replacement");
    if (change === "root") c.currentVault.root = structuredClone(c.currentVault.root);
    if (change === "revision") c.currentVault.revision++;
    if (change === "readonly") c.currentVault.readOnly = true;
    if (change === "reload") c.$fileReloadApplying = true;
    if (change === "blocked") c.blocked = true;
    if (change === "close") c.closing = true;
    assert.equal(c.exports.groupDuplicationSourceCurrent(draft), change === "none", change);
  }
});
