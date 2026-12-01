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
]);
function pageFixture(searches = [profile("Work 2"), profile("Work 10")]) {
  const writes = [],
    context = {
      exports: {},
      settings: { general: { savedSearches: searches } },
      currentVault: { revision: 7 },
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
      advancedSearchProfile: null,
      advancedSearchOpen: false,
      browseGroup: "synthetic-current-group",
    };
  runInNewContext(pageHandlers, context);
  return { context, writes, run: (id) => context.exports.handleSearchMenuAction(id) };
}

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
    for (const action of ["run", "open"]) {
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
  const children = menu.children,
    byId = (id) => children.find((i) => i.id === id);
  assert(
    children.findIndex((i) => i.id === profiles.searchProfileAction("Work 2", "run")) <
      children.findIndex((i) => i.id === profiles.searchProfileAction("Work 10", "run")),
  );
  for (const name of ["Invalid", "Native"]) {
    assert.equal(byId(profiles.searchProfileAction(name, "run")).disabled, true);
    assert.equal(byId(profiles.searchProfileAction(name, "open")).disabled, false);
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
