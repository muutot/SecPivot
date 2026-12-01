import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const normalizers = await import("../src/lib/utils/advanced-search-options.ts");
const settle = () => new Promise((resolve) => setImmediate(resolve));
const baseQuery = () =>
  normalizers.initialSearchQuery(
    {
      text: "synthetic native",
      tags: "own-tag",
      field: "password",
      fields: ["password", "title"],
      regex: false,
      exclude: false,
      searchInHistory: true,
      derefData: true,
    },
    normalizers.DEFAULT_SEARCH_OPTIONS,
  );
function fixture() {
  const timers = new Map(),
    publications = [],
    cancelled = [],
    queries = [];
  let timerId = 0,
    requestId = 0,
    valid = true;
  const context = {
    exports: {},
    crypto: { randomUUID: () => `synthetic-request-${++requestId}` },
    setTimeout: (callback, delay) => {
      const id = ++timerId;
      timers.set(id, { callback, delay });
      return id;
    },
    clearTimeout: (id) => timers.delete(id),
  };
  const compile = (file) =>
    ts.transpileModule(readFileSync(new URL(file, import.meta.url), "utf8"), {
      compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
    }).outputText;
  runInNewContext(compile("../src/lib/services/quick-find.ts"), context);
  const quick = context.exports;
  context.exports = {};
  context.require = (name) => {
    if (name === "$lib/services/quick-find") return quick;
    if (name === "$lib/utils/advanced-search-options") return normalizers;
    throw new Error("Unexpected production import " + name);
  };
  runInNewContext(compile("../src/lib/services/advanced-search.ts"), context);
  const controller = new context.exports.NativeAdvancedSearchController({
    query: (owner, id, current) =>
      new Promise((resolve, reject) => queries.push({ owner, id, current, resolve, reject })),
    cancel: async (id) => cancelled.push(id),
    publish: (state) => publications.push(state),
  });
  const owner = {
    sessionId: "synthetic-session",
    epoch: Symbol(),
    revision: 7,
    query: baseQuery(),
    whenCurrent: () => valid,
  };
  return {
    controller,
    owner,
    timers,
    publications,
    cancelled,
    queries,
    invalidate: () => (valid = false),
    advance: async () => {
      assert.equal(timers.size, 1);
      const [id, item] = [...timers][0];
      timers.delete(id);
      item.callback();
      await settle();
    },
    result: (q, ids = ["synthetic-entry"]) => ({ revision: q.owner.revision, entryIds: ids }),
  };
}

test("native controller identity includes every query flag, exact text/tags, arrays and source", () => {
  const f = fixture();
  f.controller.update(f.owner);
  assert(f.controller.matches(f.owner));
  for (const change of [{ sessionId: "other" }, { epoch: Symbol() }, { revision: 8 }])
    assert.equal(f.controller.matches({ ...f.owner, ...change }), false);
  const booleans = [
    "regex",
    "matchAllTerms",
    "caseSensitive",
    "exclude",
    "onlyExpired",
    "excludeExpired",
    "ignoreGroupSearching",
    "searchInHistory",
    "derefData",
    "onlyFavorites",
    "requireQualityCheck",
  ];
  for (const flag of booleans)
    assert.equal(
      f.controller.matches({
        ...f.owner,
        query: { ...f.owner.query, [flag]: !f.owner.query[flag] },
      }),
      false,
      flag,
    );
  for (const change of [
    { text: "changed" },
    { tags: "other-tag" },
    { field: "custom" },
    { fields: [] },
    { fields: ["title", "password"] },
  ])
    assert.equal(
      f.controller.matches({ ...f.owner, query: { ...f.owner.query, ...change } }),
      false,
    );
  const same = { ...f.owner, query: JSON.parse(JSON.stringify(f.owner.query)) };
  assert(f.controller.matches(same));
  f.controller.update(same);
  assert.equal(f.timers.size, 1);
  f.invalidate();
  assert.equal(f.controller.matches(f.owner), false);
  f.controller.dispose();
});

test("native controller snapshots complete query and rejects late IDs after array/query replacement", async () => {
  const f = fixture();
  f.controller.update(f.owner);
  assert.equal([...f.timers.values()][0].delay, 120);
  await f.advance();
  const original = f.queries[0];
  assert.deepEqual(JSON.parse(JSON.stringify(original.owner.query)), f.owner.query);
  assert.notEqual(original.owner.query.fields, f.owner.query.fields);
  const next = { ...f.owner, query: { ...f.owner.query, text: "new query", fields: ["custom"] } };
  f.controller.update(next);
  assert.deepEqual(f.cancelled, [original.id]);
  assert.equal(f.publications.at(-1).entryIds.size, 0);
  assert.equal(f.publications.at(-1).pending, true);
  original.resolve(f.result(original, ["obsolete-id"]));
  await settle();
  assert.equal(f.publications.at(-1).entryIds.size, 0);
  await f.advance();
  const current = f.queries[1];
  current.resolve(f.result(current, ["current-id"]));
  await settle();
  assert.deepEqual([...f.publications.at(-1).entryIds], ["current-id"]);
  assert.equal(f.publications.at(-1).pending, false);
  f.controller.dispose();
});

test("native controller refusals, wrong revision, source invalidation and disposal publish no IDs", async () => {
  for (const outcome of ["before", "after", "error", "revision", "dispose", "null"]) {
    const f = fixture();
    f.controller.update(f.owner);
    if (outcome === "before") f.invalidate();
    await f.advance();
    if (outcome === "before") assert.equal(f.queries.length, 0);
    else {
      const q = f.queries[0];
      if (outcome === "after") f.invalidate();
      if (outcome === "dispose") f.controller.dispose();
      if (outcome === "null") f.controller.update(null);
      if (outcome === "error") q.reject(new Error("ADVANCED_SEARCH_REGEX_INVALID synthetic-value"));
      else q.resolve({ ...f.result(q), ...(outcome === "revision" ? { revision: 8 } : {}) });
    }
    await settle();
    const state = f.publications.at(-1);
    assert.equal(state.entryIds?.size ?? 0, 0, outcome);
    assert.equal(state.pending, false, outcome);
    if (outcome === "error") assert.equal(state.error, true);
    assert(!JSON.stringify(state).includes("synthetic-value"));
    f.controller.dispose();
  }
});

test("native controller busy/cancel retries are finite and independent of Quick Find", async () => {
  for (const category of ["ADVANCED_SEARCH_BUSY", "ADVANCED_SEARCH_CANCELLED"]) {
    const f = fixture();
    f.controller.update(f.owner);
    for (let i = 0; i < 11; i++) {
      await f.advance();
      f.queries[i].reject(new Error(category));
      await settle();
      if (i < 10) {
        assert.equal([...f.timers.values()][0].delay, 100);
        assert.equal(f.publications.at(-1).pending, true);
      }
    }
    assert.equal(f.timers.size, 0);
    assert.equal(f.publications.at(-1).error, true);
    assert.equal(f.publications.at(-1).entryIds.size, 0);
    f.controller.dispose();
  }
});
