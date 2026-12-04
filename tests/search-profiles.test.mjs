import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const profiles = await import("../src/lib/utils/search-profiles.ts");
const options = await import("../src/lib/utils/advanced-search-options.ts");
const search = await import("../src/lib/utils/entry-search.ts");
const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
const query = (extra = {}) =>
  options.initialSearchQuery(
    { text: "synthetic", tags: "", field: "title", regex: false, exclude: false, ...extra },
    options.DEFAULT_SEARCH_OPTIONS,
  );
const profile = (name, extra = {}) => ({ name, query: query(extra) });
const clone = (value) => JSON.parse(JSON.stringify(value));
function handlers(file, names) {
  const component = readFileSync(new URL(file, import.meta.url), "utf8"),
    script = component.match(/<script lang="ts">([^]*?)<\/script>/)[1],
    ast = ts.createSourceFile(file, script, ts.ScriptTarget.Latest, true);
  const nodes = ast.statements.filter(
    (n) => ts.isFunctionDeclaration(n) && names.includes(n.name?.text),
  );
  assert.equal(nodes.length, names.length);
  return ts.transpileModule(
    nodes.map((n) => n.getText(ast)).join("\n") +
      "\n" +
      names.map((n) => `exports.${n}=${n};`).join("\n"),
    { compilerOptions: { target: ts.ScriptTarget.ES2022 } },
  ).outputText;
}
const pageHandlers = handlers("../src/routes/+page.svelte", [
  "openAdvancedSearch",
  "handleSearchMenuAction",
  "advancedSearchDraftCurrent",
  "confirmAdvancedSearch",
  "clearAdvancedSearchDraft",
  "closeAdvancedSearchDraft",
  "applyAdvancedSearchRange",
]);
const pageSource = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
const pageAst = ts.createSourceFile(
  "page.ts",
  pageSource.match(/<script lang="ts">([^]*?)<\/script>/)[1],
  ts.ScriptTarget.Latest,
  true,
);
const retirementEffect = pageAst.statements.find(
  (n) =>
    ts.isExpressionStatement(n) &&
    ts.isCallExpression(n.expression) &&
    n.expression.expression.getText(pageAst) === "$effect" &&
    n.getText(pageAst).includes("!advancedSearchDraftCurrent(draft)"),
);
assert(retirementEffect);
const retirementCode = ts.transpileModule(
  "exports.invalidate=" + retirementEffect.expression.arguments[0].getText(pageAst),
  { compilerOptions: { target: ts.ScriptTarget.ES2022 } },
).outputText;
function pageFixture(searches = [profile("Work 2"), profile("Work 10")]) {
  const writes = [],
    context = {
      exports: {},
      settings: { general: { savedSearches: searches } },
      currentVault: { revision: 7, root: { uuid: "synthetic-root", children: [], entries: [] } },
      busy: false,
      $fileReloadApplying: false,
      isVaultClosePending: () => false,
      isCommandSurfaceOpen: () => false,
      isTauriRuntime: () => true,
      copySearchProfileQuery: profiles.copySearchProfileQuery,
      findSearchProfileAction: profiles.findSearchProfileAction,
      normalizeSearchOptions: options.normalizeSearchOptions,
      advancedSearchInputError: search.advancedSearchInputError,
      requiresNativeAdvancedSearch: search.requiresNativeAdvancedSearch,
      appSettings: { updateGeneral: (key, value) => writes.push({ key, value }) },
      search: "existing toolbar",
      advancedQuery: query({ text: "applied before" }),
      advancedSearchDraft: null,
      tagView: null,
      expiryView: null,
      entryReportView: null,
      entryFilterOwner: {},
      currentVaultSessionId: "session-A",
      currentVaultEpoch: Symbol("epoch-A"),
      selectedGroup: "synthetic-current-group",
      treeIndex: {
        groupByUuid: new Map([
          ["synthetic-current-group", {}],
          ["other-group", {}],
        ]),
      },
      browseGroup: "synthetic-current-group",
    };
  context.view = { sessionId: context.currentVaultSessionId };
  context.sessionView = { capture: () => context.view, isCurrent: (view) => view === context.view };
  context.vault = { getSessionEpoch: () => context.currentVaultEpoch };
  Object.defineProperties(context, {
    advancedSearchOpen: { get: () => context.advancedSearchDraft !== null },
    advancedSearchProfile: { get: () => context.advancedSearchDraft?.profile ?? null },
  });
  runInNewContext(pageHandlers, context);
  runInNewContext(retirementCode, context);
  return { context, writes, run: (id) => context.exports.handleSearchMenuAction(id) };
}

test("complete page retirement effect clears obsolete symbol/view drafts and preserves current revision drafts", () => {
  for (const replace of [
    (c) => {
      c.currentVaultEpoch = Symbol("new");
    },
    (c) => {
      c.currentVault = null;
    },
    (c) => {
      c.view = { sessionId: "session-A" };
    },
    (c) => {
      c.currentVaultSessionId = "session-B";
    },
  ]) {
    const f = pageFixture(),
      c = f.context;
    c.exports.openAdvancedSearch();
    const stale = c.advancedSearchDraft;
    replace(c);
    c.exports.invalidate();
    assert.equal(c.advancedSearchDraft, null);
    assert.equal(f.writes.length, 0);
    assert.equal(c.exports.confirmAdvancedSearch(query(), "database", stale), false);
  }
  const f = pageFixture(),
    c = f.context;
  c.exports.openAdvancedSearch();
  const current = c.advancedSearchDraft;
  c.currentVault = { revision: 8 };
  c.exports.invalidate();
  assert.equal(c.advancedSearchDraft, current);
  c.exports.openAdvancedSearch();
  const newer = c.advancedSearchDraft;
  c.exports.closeAdvancedSearchDraft(current);
  c.exports.invalidate();
  assert.equal(c.advancedSearchDraft, newer);
  assert.match(
    pageSource,
    /\{#each advancedSearchDraft \? \[advancedSearchDraft\] : \[\] as draft \(draft\)\}/,
  );
});

test("exact profile saving updates one identity and clones complete finite query arrays", () => {
  const initial = [profile("Work"), profile("work")],
    draft = query({
      fields: ["password", "title"],
      searchInHistory: true,
      derefData: true,
      matchAllTerms: true,
      caseSensitive: true,
      exclude: true,
      onlyExpired: true,
      excludeExpired: true,
      ignoreGroupSearching: true,
      onlyFavorites: true,
      requireQualityCheck: true,
      tags: "explicit-tag",
    });
  const saved = profiles.saveSearchProfile(initial, " Work ", draft);
  assert.deepEqual(
    saved.map((s) => s.name),
    ["Work", "work"],
  );
  assert.equal(saved[1], initial[1]);
  assert.equal(saved[0].query.text, draft.text);
  assert.deepEqual(saved[0].query, profiles.copySearchProfileQuery(draft));
  assert.notEqual(saved[0].query.fields, draft.fields);
  saved[0].query.fields.push("custom");
  assert.deepEqual(draft.fields, ["password", "title"]);
  assert.equal(initial[0].query.field, "title");
  assert.deepEqual(
    profiles.saveSearchProfile(initial, "New", query()).map((s) => s.name),
    ["Work", "work", "New"],
  );
});

test("profile save refuses invalid drafts and names without changing existing profiles", () => {
  const initial = [profile("Work")],
    before = clone(initial);
  for (const name of ["", " ", "x".repeat(129), "bad\0name"])
    assert.equal(profiles.saveSearchProfile(initial, name, query()), null);
  for (const change of [
    { text: "[broken", regex: true, exclude: true },
    { text: "\0" },
    { tags: "x".repeat(4097) },
    { text: Array(129).fill("x").join(" "), matchAllTerms: true },
  ])
    assert.equal(profiles.saveSearchProfile(initial, "Work", query(change)), null);
  assert.deepEqual(initial, before);
});

test("natural display sorting leaves persisted order and exact JSON action identities intact", () => {
  const original = [
      profile("Work 10"),
      profile("work 2"),
      profile("Work 2"),
      profile("项目 12"),
      profile("项目 3"),
      profile('punctuation: / " '),
      profile("lone\ud800"),
    ],
    before = clone(original);
  for (const locale of ["en", "zh-CN"]) {
    const sorted = profiles.sortedSearchProfiles(original, locale);
    assert.notEqual(sorted, original);
    assert(
      sorted.findIndex((s) => s.name === "Work 2") < sorted.findIndex((s) => s.name === "Work 10"),
    );
    assert(
      sorted.findIndex((s) => s.name === "项目 3") < sorted.findIndex((s) => s.name === "项目 12"),
    );
    assert.deepEqual(original, before);
  }
  for (const p of original) {
    for (const action of [
      "run",
      "open",
      "findDatabase",
      "findGroup",
      "openDatabase",
      "openGroup",
    ]) {
      const id = profiles.searchProfileAction(p.name, action);
      assert.equal(profiles.findSearchProfileAction(original, id).profile, p);
      assert.equal(profiles.findSearchProfileAction(original, id).action, action);
      assert.equal(
        profiles.findSearchProfileAction(
          original.filter((s) => s !== p),
          id,
        ),
        null,
      );
      assert.equal(profiles.findSearchProfileAction([...original].reverse(), id).profile, p);
      assert.equal(profiles.findSearchProfileAction(original, id + "forged"), null);
    }
  }
});

test("all four scoped profile actions separate immediate Find from captured Open drafts", () => {
  for (const action of ["findDatabase", "findGroup", "openDatabase", "openGroup"]) {
    const f = pageFixture(),
      c = f.context;
    c.selectedGroup = "other-group";
    const before = c.advancedQuery;
    const chosen = c.settings.general.savedSearches[0];
    assert(f.run(profiles.searchProfileAction(chosen.name, action)));
    const database = action.endsWith("Database");
    if (action.startsWith("find")) {
      assert.equal(c.browseGroup, database ? null : "other-group");
      assert.equal(c.search, "");
      assert.deepEqual(clone(c.advancedQuery), chosen.query);
      assert.notEqual(c.advancedQuery, chosen.query);
      assert.equal(f.writes.length, 1);
      assert(!Object.hasOwn(f.writes[0].value, "text"));
      assert.equal(c.advancedSearchDraft, null);
    } else {
      assert.equal(c.advancedQuery, before);
      assert.equal(c.browseGroup, "synthetic-current-group");
      assert.equal(f.writes.length, 0);
      assert.equal(c.advancedSearchDraft.range, database ? "database" : "selectedGroup");
      assert.equal(c.advancedSearchDraft.groupUuid, "other-group");
      assert.equal(c.advancedSearchDraft.epoch, c.currentVaultEpoch);
      assert.notEqual(c.advancedSearchDraft.profile.query, chosen.query);
    }
  }
});

test("actual draft callbacks require exact draft, continuous view and symbol epoch after close/reopen/ABA", () => {
  for (const retire of [
    (c) => c.exports.closeAdvancedSearchDraft(c.advancedSearchDraft),
    (c) => c.exports.openAdvancedSearch(),
    (c) => {
      c.currentVaultEpoch = Symbol("replacement");
    },
    (c) => {
      c.view = { sessionId: "session-B" };
      c.view = { sessionId: "session-A" };
    },
    (c) => {
      c.currentVaultSessionId = "session-B";
    },
    (c) => {
      c.currentVault = null;
    },
  ]) {
    const f = pageFixture(),
      c = f.context;
    c.exports.openAdvancedSearch();
    const old = c.advancedSearchDraft;
    retire(c);
    const newer = c.advancedSearchDraft;
    const before = c.advancedQuery;
    assert.equal(c.exports.confirmAdvancedSearch(query(), "database", old), false);
    assert.equal(c.exports.clearAdvancedSearchDraft(old), false);
    assert.equal(c.advancedQuery, before);
    assert.equal(f.writes.length, 0);
    c.exports.closeAdvancedSearchDraft(old);
    if (newer !== old) assert.equal(c.advancedSearchDraft, newer);
  }
});

test("captured current/selected groups refuse deletion and preserve scope while ordinary revisions remain usable", () => {
  for (const range of ["current", "selectedGroup"]) {
    const f = pageFixture(),
      c = f.context;
    c.selectedGroup = "other-group";
    c.exports.openAdvancedSearch(null, range);
    const draft = c.advancedSearchDraft;
    c.selectedGroup = "synthetic-current-group";
    c.browseGroup = "other-group";
    c.currentVault = { ...c.currentVault, revision: 8 };
    assert(c.exports.advancedSearchDraftCurrent(draft));
    const captured = range === "current" ? "synthetic-current-group" : "other-group";
    c.treeIndex.groupByUuid.delete(captured);
    const before = c.advancedQuery;
    assert.equal(c.exports.confirmAdvancedSearch(query(), range, draft), false);
    assert.equal(c.advancedQuery, before);
    c.treeIndex.groupByUuid.set(captured, {});
    assert.equal(c.exports.confirmAdvancedSearch(query(), range, draft), true);
    assert.equal(c.browseGroup, captured);
  }
});

test("busy/reload/close refusal retains exact draft and allows retry; invalid ranges never widen scope", () => {
  for (const key of ["busy", "$fileReloadApplying", "closePending"]) {
    const f = pageFixture(),
      c = f.context;
    c.isVaultClosePending = () => c.closePending;
    c.exports.openAdvancedSearch();
    const draft = c.advancedSearchDraft;
    c[key] = true;
    assert.equal(c.exports.confirmAdvancedSearch(query(), "database", draft), false);
    assert.equal(c.exports.clearAdvancedSearchDraft(draft), false);
    assert.equal(c.advancedSearchDraft, draft);
    c[key] = false;
    assert.equal(c.exports.confirmAdvancedSearch(query(), "invalid-range", draft), false);
    assert.equal(c.browseGroup, "synthetic-current-group");
    assert.equal(c.exports.confirmAdvancedSearch(query(), "database", draft), true);
    assert.equal(c.browseGroup, null);
  }
  const f = pageFixture(),
    c = f.context;
  c.selectedGroup = null;
  assert(f.run(profiles.searchProfileAction("Work 2", "findGroup")));
  assert.equal(f.writes.length, 0);
  assert(f.run(profiles.searchProfileAction("Work 2", "openGroup")));
  assert.equal(c.advancedSearchDraft, null);
});

test("named parents own exact four leaf IDs and noninteractive Find/Open separator including empty lists", () => {
  for (const locale of ["en", "zh-CN"]) {
    const input = {
      savedSearches: [profile("Work 10"), profile("Work 2")],
      canSearch: true,
      canSearchSelectedGroup: true,
      nativeSearchAvailable: true,
      busy: false,
      locale,
    };
    const searchMenu = buildToolbarMenuItems(input).find((i) => i.id === "search");
    const parents = searchMenu.children.filter(
      (i) => i.children && i.id.startsWith("search-profile-menu:"),
    );
    assert.deepEqual(
      parents.map((i) => i.label),
      ["Work 2", "Work 10"],
    );
    for (const parent of parents) {
      assert.equal(profiles.findSearchProfileAction(input.savedSearches, parent.id), null);
      assert.deepEqual(
        parent.children.map(
          (i) => profiles.findSearchProfileAction(input.savedSearches, i.id).action,
        ),
        ["findDatabase", "findGroup", "openDatabase", "openGroup"],
      );
      assert.deepEqual(
        parent.children.map((i) => Boolean(i.separatorBefore)),
        [false, false, true, false],
      );
      assert(parent.children.every((i) => !i.disabled));
    }
    const empty = buildToolbarMenuItems({ ...input, savedSearches: [] }).find(
      (i) => i.id === "search",
    );
    const note = empty.children.find((i) => i.id === "search-no-profiles");
    assert(note?.disabled && !note.children);
  }
});

test("view search menu gates run/open independently and uses natural exact-name actions", () => {
  const searches = [
      profile("Work 10"),
      profile("Work 2"),
      profile("Invalid", { text: "[broken", regex: true }),
      profile("Native", { field: "password" }),
    ],
    input = {
      savedSearches: searches,
      canSearch: true,
      nativeSearchAvailable: false,
      detailVisible: true,
      showEntriesOfSubGroups: false,
      listGrouping: "none",
      hidePasswordsMain: true,
      busy: false,
      locale: "en",
    };
  const menu = buildToolbarMenuItems(input).find((i) => i.id === "search");
  assert(menu);
  const children = menu.children;
  const parent = (name) =>
    children.find((i) => i.id === "search-profile-menu:" + JSON.stringify(name));
  const byId = (name, action) =>
    parent(name).children.find((i) => i.id === profiles.searchProfileAction(name, action));
  assert(children.indexOf(parent("Work 2")) < children.indexOf(parent("Work 10")));
  for (const name of ["Invalid", "Native"]) {
    assert.equal(byId(name, "findDatabase").disabled, true);
    assert.equal(byId(name, "openDatabase").disabled, false);
    assert.equal(byId(name, "findGroup").disabled, true);
    assert.equal(byId(name, "openGroup").disabled, true);
  }
  for (const flags of [{ busy: true }, { canSearch: false }]) {
    const guarded = buildToolbarMenuItems({ ...input, ...flags }).find((i) => i.id === "search");
    assert(guarded.disabled);
    assert(guarded.children.every((i) => i.disabled));
  }
});

test("complete page profile handlers apply current exact identity after reorder and preserve group scope", () => {
  const f = pageFixture(),
    c = f.context,
    chosen = c.settings.general.savedSearches[0];
  c.settings.general.savedSearches.reverse();
  assert(f.run(profiles.searchProfileAction(chosen.name, "run")));
  assert.equal(c.search, "");
  assert.deepEqual(clone(c.advancedQuery), chosen.query);
  assert.equal(c.browseGroup, "synthetic-current-group");
  assert.notEqual(c.advancedQuery, chosen.query);
  assert.equal(f.writes[0].key, "lastUsedSearchOptions");
  const applied = c.advancedQuery;
  assert(f.run(profiles.searchProfileAction(chosen.name, "open")));
  assert(c.advancedSearchOpen);
  assert.equal(c.advancedQuery, applied);
  assert.equal(c.advancedSearchProfile.name, chosen.name);
  assert.notEqual(c.advancedSearchProfile.query, chosen.query);
  c.settings.general.savedSearches = [];
  assert(f.run(profiles.searchProfileAction(chosen.name, "run")));
  assert.equal(c.advancedQuery, applied);
  assert(f.run('search-profile-run:"forged"'));
  assert.equal(c.advancedQuery, applied);
  assert.equal(f.run("unrelated-action"), false);
});

test("complete page profile handlers reject busy, closed, reload, command-surface and unsupported runs", () => {
  for (const override of [
    { currentVault: null },
    { busy: true },
    { $fileReloadApplying: true },
    { isVaultClosePending: () => true },
    { isCommandSurfaceOpen: () => true },
  ]) {
    const f = pageFixture();
    Object.assign(f.context, override);
    const before = f.context.advancedQuery;
    assert(f.run(profiles.searchProfileAction("Work 2", "run")));
    assert.equal(f.context.advancedQuery, before);
    assert.equal(f.writes.length, 0);
    assert(f.run(profiles.searchProfileAction("Work 2", "open")));
    assert.equal(f.context.advancedSearchOpen, false);
  }
  for (const p of [
    profile("Bad", { text: "[", regex: true }),
    profile("Native", { field: "password" }),
  ]) {
    const f = pageFixture([p]);
    f.context.isTauriRuntime = () => false;
    const before = f.context.advancedQuery;
    assert(f.run(profiles.searchProfileAction(p.name, "run")));
    assert.equal(f.context.advancedQuery, before);
    assert.equal(f.writes.length, 0);
  }
});
