import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const search = await import("../src/lib/utils/entry-search.ts");
const options = await import("../src/lib/utils/advanced-search-options.ts");
const profiles = await import("../src/lib/utils/search-profiles.ts");
const compile = (source) =>
  ts.transpileModule(source, {
    compilerOptions: {
      target: ts.ScriptTarget.ES2022,
      module: ts.ModuleKind.CommonJS,
    },
  }).outputText;
const text = readFileSync(
  new URL("../src/lib/components/AdvancedSearchDialog.svelte", import.meta.url),
  "utf8",
);
const ast = ts.createSourceFile(
  "dialog.ts",
  text.match(/<script lang="ts">([^]*?)<\/script>/)[1],
  ts.ScriptTarget.Latest,
  true,
);
const declarations = ast.statements.filter(ts.isFunctionDeclaration);
const destroy = ast.statements.find(
  (n) =>
    ts.isExpressionStatement(n) &&
    ts.isCallExpression(n.expression) &&
    n.expression.expression.getText(ast) === "onDestroy",
);
assert(destroy);
const code = compile(
  declarations.map((n) => n.getText(ast)).join("\n") +
    "\nexports.handlers={" +
    declarations.map((n) => n.name.text).join(",") +
    "}; exports.destroy=" +
    destroy.expression.arguments[0].getText(ast),
);
function dialog(native = true) {
  const requests = [],
    writes = [],
    applied = [],
    clears = [];
  const c = {
    exports: {},
    ...options.DEFAULT_SEARCH_OPTIONS,
    text: "public marker",
    tags: "",
    field: native ? "password" : "title",
    multipleFields: false,
    fields: [],
    range: "current",
    nativeAvailable: true,
    saveName: "Exact",
    savedSearches: [],
    nativeValidating: false,
    nativeValidationError: null,
    validationIdentity: "",
    validationGeneration: 0,
    disposed: false,
    DEFAULT_SEARCH_OPTIONS: options.DEFAULT_SEARCH_OPTIONS,
    DEFAULT_PUBLIC_SEARCH_FIELDS: search.DEFAULT_PUBLIC_SEARCH_FIELDS,
    SEARCH_FIELD_SCOPES: search.SEARCH_FIELD_SCOPES,
    normalizeSearchOptions: options.normalizeSearchOptions,
    normalizeSearchFieldSelection: search.normalizeSearchFieldSelection,
    saveSearchProfile: profiles.saveSearchProfile,
    onapply: (q, range) => {
      applied.push({ q, range });
      return c.acceptApply;
    },
    onclear: () => {
      clears.push(true);
      return c.acceptClear;
    },
    onclose: () => {
      c.closes++;
      c.onCloseHook?.();
    },
    closes: 0,
    validateNativeAdvancedSearch: (q) => new Promise((resolve) => requests.push({ q, resolve })),
    appSettings: {
      updateGeneral: (key, value) => {
        writes.push({ key, value });
        if (key === "savedSearches") c.savedSearches = value;
      },
    },
  };
  Object.defineProperties(c, {
    nativeSelected: {
      get: () =>
        search.requiresNativeAdvancedSearch({
          ...c,
          fields: c.multipleFields ? c.fields : undefined,
        }),
    },
    inputError: { get: () => search.advancedSearchInputError(c) },
    visibleError: {
      get: () =>
        c.validationIdentity === c.exports.handlers.draftIdentity()
          ? c.nativeValidationError
          : null,
    },
  });
  runInNewContext(code, c);
  return {
    c,
    h: c.exports.handlers,
    destroy: c.exports.destroy,
    requests,
    writes,
    applied,
    clears,
  };
}

test("complete dialog serializes copied query/range, blocks concurrent Apply and preserves native rejection", async () => {
  const f = dialog(),
    c = f.c;
  c.multipleFields = true;
  c.fields = ["password", "title"];
  c.range = "selectedGroup";
  const pending = f.h.apply();
  assert(c.nativeValidating);
  assert.equal(f.requests.length, 1);
  assert.notEqual(f.requests[0].q.fields, c.fields);
  await f.h.apply();
  assert.equal(f.requests.length, 1);
  f.requests[0].resolve("regex");
  await pending;
  assert.equal(c.nativeValidating, false);
  assert.equal(c.visibleError, "regex");
  assert.equal(f.applied.length, 0);
  assert.equal(f.writes.length, 0);
  assert.equal(c.closes, 0);
  const retry = f.h.apply();
  f.requests[1].resolve(null);
  await retry;
  assert.equal(f.applied[0].range, "selectedGroup");
  assert.equal(c.closes, 1);
  assert.equal(c.disposed, true);
  const stored = f.writes[0].value;
  assert.deepEqual(Array.from(stored.fields), ["password", "title"]);
  assert(
    !Object.hasOwn(stored, "text") &&
      !Object.hasOwn(stored, "tags") &&
      !Object.hasOwn(stored, "range"),
  );
});

test("every captured condition and range edit invalidates acceptance and hides validation feedback", async () => {
  for (const [key, changed] of [
    ["text", "changed"],
    ["tags", "changed"],
    ["field", "custom"],
    ["multipleFields", true],
    ["fields", ["title"]],
    ["regex", true],
    ["matchAllTerms", true],
    ["caseSensitive", true],
    ["exclude", true],
    ["onlyExpired", true],
    ["excludeExpired", true],
    ["ignoreGroupSearching", true],
    ["searchInHistory", true],
    ["derefData", true],
    ["onlyFavorites", true],
    ["requireQualityCheck", true],
    ["range", "database"],
  ]) {
    const f = dialog(),
      c = f.c,
      pending = f.h.apply();
    c[key] = changed;
    f.requests[0].resolve("regex");
    await pending;
    assert.equal(f.applied.length, 0, key);
    assert.equal(f.writes.length, 0, key);
    assert.equal(c.nativeValidationError, null, key);
    assert.equal(c.nativeValidating, false, key);
    assert.equal(c.visibleError, null, key);
    assert.equal(c.closes, 0, key);
  }
});

test("Cancel and accepted Clear retire before delayed destroy, late resolve/reject and onclose reentry", async () => {
  for (const method of ["closeDialog", "clear"])
    for (const error of [null, "regex", "query", "unavailable"]) {
      const f = dialog(),
        c = f.c,
        pending = f.h.apply();
      let reentered;
      c.onCloseHook = () => {
        reentered = f.h.apply();
        f.h.clear();
        f.h.closeDialog();
      };
      f.h[method]();
      assert(c.disposed);
      assert.equal(c.closes, 1);
      const writes = f.writes.length,
        clears = f.clears.length,
        generation = c.validationGeneration;
      assert.equal(writes, method === "clear" ? 1 : 0);
      f.requests[0].resolve(error);
      await pending;
      await reentered;
      assert.equal(f.applied.length, 0);
      assert.equal(f.writes.length, writes);
      assert.equal(f.clears.length, clears);
      assert.equal(c.closes, 1);
      assert.equal(c.nativeValidationError, null);
      assert.equal(c.validationGeneration, generation);
      // Current HEAD leaves the inert busy flag set after retirement. Disposal,
      // rather than a busy reset or delayed onDestroy, owns the no-action boundary.
      assert.equal(c.nativeValidating, true);
      f.destroy();
      await f.h.apply();
      f.h.clear();
      f.h.closeDialog();
      assert.equal(f.applied.length, 0);
      assert.equal(f.writes.length, writes);
      assert.equal(c.closes, 1);
    }
});

test("actual onDestroy retires pending validation independently, while refused Apply/Clear permit retry", async () => {
  for (const error of [null, "regex"]) {
    const f = dialog(),
      pending = f.h.apply();
    f.destroy();
    f.requests[0].resolve(error);
    await pending;
    assert(f.c.disposed);
    assert.equal(f.applied.length, 0);
    assert.equal(f.writes.length, 0);
  }
  const f = dialog();
  f.c.acceptApply = false;
  f.c.acceptClear = false;
  const first = f.h.apply();
  f.requests[0].resolve(null);
  await first;
  assert.equal(f.applied.length, 1);
  assert.equal(f.c.disposed, false);
  assert.equal(f.writes.length, 0);
  f.h.clear();
  assert.equal(f.c.disposed, false);
  assert.equal(f.writes.length, 0);
  f.c.acceptApply = true;
  const retry = f.h.apply();
  f.requests[1].resolve(null);
  await retry;
  assert.equal(f.applied.length, 2);
  assert.equal(f.writes.length, 1);
  assert.equal(f.c.closes, 1);
});

test("public Apply skips native validation, browser-native refusal and named Save remain distinct", async () => {
  const publicDialog = dialog(false);
  await publicDialog.h.apply();
  assert.equal(publicDialog.requests.length, 0);
  assert.equal(publicDialog.applied.length, 1);
  const browser = dialog();
  browser.c.nativeAvailable = false;
  await browser.h.apply();
  assert.equal(browser.requests.length, 0);
  assert.equal(browser.writes.length, 0);
  const saved = dialog();
  saved.c.regex = true;
  saved.c.text = "(?=valid-js-native-unsupported)";
  saved.h.saveSearch();
  assert.equal(saved.writes[0].key, "savedSearches");
  assert.equal(saved.requests.length, 0);
  assert.equal(saved.applied.length, 0);
  assert.equal(saved.c.disposed, false);
  assert.match(text, /onclose=\{closeDialog\}/);
  assert.match(text, /onclick=\{closeDialog\}/);
});

const serviceCode = compile(
  readFileSync(
    new URL("../src/lib/services/advanced-search-validation.ts", import.meta.url),
    "utf8",
  ),
);
function service(runtime = true) {
  const pending = [],
    timers = [],
    cleared = [];
  const c = {
    exports: {},
    require: (name) => {
      if (name === "@tauri-apps/api/core")
        return {
          invoke: (command, args) =>
            new Promise((resolve, reject) => pending.push({ command, args, resolve, reject })),
        };
      if (name === "$lib/services/settings") return { isTauriRuntime: () => runtime };
      if (name === "$lib/utils/search-profiles") return profiles;
      throw Error("Unexpected service dependency " + name);
    },
    setTimeout: (callback, ms) => {
      const timer = { callback, ms };
      timers.push(timer);
      return timer;
    },
    clearTimeout: (timer) => cleared.push(timer),
  };
  runInNewContext(serviceCode, c);
  return { run: c.exports.validateNativeAdvancedSearch, pending, timers, cleared };
}
test("complete validation service copies finite query, releases timer and refuses browser without IPC", async () => {
  const f = service(),
    q = {
      ...options.DEFAULT_SEARCH_OPTIONS,
      text: "public query",
      tags: "public tag",
      fields: ["password", "title"],
    };
  const result = f.run(q);
  assert.equal(f.pending[0].command, "validate_advanced_search_query");
  assert.notEqual(f.pending[0].args.query.fields, q.fields);
  assert.equal(f.timers[0].ms, 1500);
  f.pending[0].resolve();
  assert.equal(await result, null);
  assert.equal(f.cleared.length, 1);
  const browser = service(false);
  assert.equal(await browser.run(q), "unavailable");
  assert.equal(browser.pending.length, 0);
  assert.equal(browser.timers.length, 0);
});
test("complete service returns only fixed categories for native errors and renderer timeout", async () => {
  for (const [error, category] of [
    ["ADVANCED_SEARCH_REGEX_INVALID", "regex"],
    ["ADVANCED_SEARCH_LIMIT", "query"],
    ["ADVANCED_SEARCH_INVALID_QUERY", "query"],
    ["ADVANCED_SEARCH_BUSY", "unavailable"],
    ["synthetic-private-error", "unavailable"],
  ]) {
    const f = service(),
      result = f.run({ ...options.DEFAULT_SEARCH_OPTIONS, text: "public query" });
    f.pending[0].reject(new Error(error));
    assert.equal(await result, category);
    assert.equal(f.cleared.length, 1);
  }
  const f = service(),
    result = f.run({ ...options.DEFAULT_SEARCH_OPTIONS, text: "public query" });
  f.timers[0].callback();
  assert.equal(await result, "unavailable");
  f.pending[0].resolve();
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(f.pending.length, 1);
  assert.equal(f.cleared.length, 1);
});
