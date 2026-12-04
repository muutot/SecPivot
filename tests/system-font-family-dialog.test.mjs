import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import { pathToFileURL } from "node:url";
import test from "node:test";
import ts from "typescript";
import { compile } from "svelte/compiler";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const names = await import("../src/lib/utils/local-font-family.ts");
const { t } = await import("../src/lib/i18n/index.ts");
const require = createRequire(import.meta.url);
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);

function componentCode(path, props, id, exports) {
  const source = readFileSync(new URL(path, import.meta.url), "utf8");
  const scripts = [...source.matchAll(/<script lang="ts">([^]*?)<\/script>/g)];
  assert.equal(scripts.length, 1, "One complete production script is required");
  assert.equal(scripts[0][1].split(props).length, 2, "The actual props declaration is retained");
  assert.equal(scripts[0][1].split("$appSettings.general.language").length, 2);
  assert.equal(scripts[0][1].split(id).length, 2);
  const script =
    scripts[0][1]
      .replace("$appSettings.general.language", "globalThis.fixtureLanguage")
      .replace(id, id.replace("$props.id()", '"fixture-system-font"')) + exports;
  return ts.transpile(
    compile(`<script>${ts.transpile(script, { target: ts.ScriptTarget.ESNext })}</script>`, {
      generate: "client",
      discloseVersion: false,
      filename: path,
    }).js.code,
    { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
  );
}

const familyCode = componentCode(
  "../src/lib/components/settings/FontFamilySettings.svelte",
  "let { family, customFamily, label, defaultLabel, ariaLabel, onchange }: Props = $props();",
  "const inputId = $props.id();",
  "\nexport function read() { return {family, customFamily, draft, touched, valid, invalid, disposed, systemDialog}; }" +
    "\nexport const open = openSystemDialog; export const input = inputFamily;" +
    "\nexport const choose = chooseFamily; export const apply = applyFamily;",
);
const dialogCode = componentCode(
  "../src/lib/components/settings/SystemFontFamilyDialog.svelte",
  "let { initialValue, onselect, onclose }: Props = $props();",
  "const listId = $props.id();",
  "\nexport function read() { return {phase, query, catalog, matches, page, selected, canChoose, finished, disposed}; }" +
    "\nexport const load = loadCatalog; export const search = updateSearch;" +
    "\nexport const pageBy = changePage; export const select = selectFont;" +
    "\nexport const key = handleListKeydown; export const choose = chooseSelection;" +
    "\nexport const cancel = cancelSelection;",
);

function componentFixture(ctx, code, props, service) {
  const exports = {};
  const mounted = [];
  const retirement = [];
  const parent = client.state(props);
  const incoming = {};
  for (const key of Object.keys(props)) {
    Object.defineProperty(incoming, key, {
      enumerable: true,
      get: () => client.get(parent)[key],
    });
  }
  let effectRuns = 0;
  const trackedClient = {
    ...client,
    user_effect: (callback) =>
      client.user_effect(() => {
        effectRuns += 1;
        return callback();
      }),
  };
  function importModule(name) {
    if (name === "svelte/internal/client") return trackedClient;
    if (name === "svelte")
      return {
        untrack: client.untrack,
        onMount: (callback) => mounted.push(callback),
        onDestroy: (callback) => retirement.push(callback),
      };
    if (name === "$lib/services/system-font-families") return service;
    if (name === "$lib/utils/local-font-family") return names;
    if (name === "$lib/i18n") return { t };
    if (name === "$lib/services/settings") return { appSettings: {} };
    if (name.endsWith(".svelte")) return { default: () => {} };
    throw new Error(`Unexpected complete system-font component import ${name}`);
  }
  let api;
  const dispose = client.effect_root(() => {
    new Function("exports", "require", "globalThis", code)(exports, importModule, {
      fixtureLanguage: "en",
    });
    api = exports.default(null, incoming);
  });
  for (const callback of mounted) callback();
  let retired = false;
  function retire() {
    if (retired) return;
    retired = true;
    for (const callback of retirement) callback();
    dispose();
  }
  ctx.after(retire);
  client.flush();
  return {
    api,
    retire,
    effectRuns: () => effectRuns,
    currentProps: () => client.get(parent),
    props: (next) => client.set(parent, { ...client.get(parent), ...next }),
  };
}

function familyFixture(ctx, initial = {}, supported = true) {
  const writes = [];
  const f = componentFixture(
    ctx,
    familyCode,
    {
      family: "custom",
      customFamily: "Saved Name",
      label: "Family",
      defaultLabel: "Default",
      ...initial,
      onchange: (family, name) => writes.push([family, name]),
    },
    { getSystemFontFamiliesSupport: () => supported },
  );
  return { ...f, writes };
}

function dialogFixture(ctx, load, initialValue = "", callbacks = {}) {
  const selections = [];
  let closes = 0;
  let loads = 0;
  const f = componentFixture(
    ctx,
    dialogCode,
    {
      initialValue,
      onselect: (name) => {
        selections.push(name);
        callbacks.onselect?.(name);
      },
      onclose: () => {
        closes += 1;
        callbacks.onclose?.();
      },
    },
    {
      loadSystemFontFamilies: () => {
        loads += 1;
        return load();
      },
    },
  );
  return { ...f, selections, closes: () => closes, loads: () => loads };
}

function deferred() {
  let resolve;
  let reject;
  const promise = new Promise((accept, refuse) => {
    resolve = accept;
    reject = refuse;
  });
  return { promise, resolve, reject };
}

async function drain() {
  await Promise.resolve();
  client.flush();
}

const input = (value) => ({ currentTarget: { value } });
function keyEvent(key, extra = {}) {
  return {
    key,
    defaultPrevented: false,
    isComposing: false,
    altKey: false,
    ctrlKey: false,
    metaKey: false,
    preventDefault() {
      this.defaultPrevented = true;
    },
    ...extra,
  };
}

test("the complete catalog is captured once per open and its initial selection finds the correct page", async (ctx) => {
  const pending = deferred();
  const catalog = Array.from({ length: 4096 }, (_, index) => `Family ${index}`);
  const f = dialogFixture(ctx, () => pending.promise, "Family 49");
  assert.equal(f.loads(), 1);
  assert.equal(f.api.read().phase, "loading");
  f.api.select("Family 49");
  f.api.choose();
  assert.deepEqual(f.selections, []);
  pending.resolve(catalog);
  await drain();
  assert.equal(f.api.read().phase, "ready");
  assert.deepEqual(f.api.read().catalog, catalog);
  assert.equal(f.api.read().page.count, 86);
  assert.equal(f.api.read().page.index, 1);
  assert.equal(f.api.read().page.rows.length, 48);
  assert.equal(f.api.read().selected, "Family 49");
  assert.equal(f.api.read().canChoose, true);
  catalog[49] = "Changed source";
  assert.equal(f.api.read().catalog[49], "Family 49");
  f.api.choose();
  f.api.choose();
  f.api.cancel();
  assert.deepEqual(f.selections, ["Family 49"]);
  assert.equal(f.closes(), 0);
});

test("search and pagination require a visible catalog member before explicit selection", async (ctx) => {
  const catalog = [
    "中文 字体",
    ...Array.from({ length: 100 }, (_, index) => `Alpha Family ${index}`),
  ];
  const f = dialogFixture(ctx, async () => catalog);
  await drain();
  f.api.select("Alpha Family 70");
  assert.equal(f.api.read().selected, "");
  f.api.pageBy(1);
  client.flush();
  f.api.select("Alpha Family 70");
  client.flush();
  assert.equal(f.api.read().canChoose, true);
  assert.deepEqual(f.selections, []);
  f.api.search("  中文  ");
  client.flush();
  assert.equal(f.api.read().page.index, 0);
  assert.deepEqual(f.api.read().matches, ["中文 字体"]);
  assert.equal(f.api.read().selected, "");
  f.api.choose();
  f.api.select("Alpha Family 70");
  f.api.select("Missing name");
  assert.deepEqual(f.selections, []);
  f.api.select("中文 字体");
  f.api.search("  中文  ");
  client.flush();
  assert.equal(f.api.read().selected, "中文 字体");
  f.api.search("ALPHA FAMILY");
  client.flush();
  assert.equal(f.api.read().matches.length, 100);
  assert.equal(f.api.read().selected, "");
  f.api.pageBy(-1);
  f.api.pageBy(0);
  client.flush();
  assert.equal(f.api.read().page.index, 0);
  f.api.pageBy(1);
  client.flush();
  f.api.pageBy(1);
  client.flush();
  f.api.pageBy(1);
  client.flush();
  assert.equal(f.api.read().page.index, 2);
  assert.equal(f.api.read().page.rows.length, 4);
});

test("list keyboard navigation stays within the current page and Enter chooses only once", async (ctx) => {
  const f = dialogFixture(ctx, async () =>
    Array.from({ length: 60 }, (_, index) => `Font ${index}`),
  );
  await drain();
  for (const extra of [
    { isComposing: true },
    { altKey: true },
    { ctrlKey: true },
    { metaKey: true },
    { defaultPrevented: true },
  ]) {
    f.api.key(keyEvent("ArrowDown", extra));
    assert.equal(f.api.read().selected, "");
  }
  f.api.key(keyEvent("ArrowDown"));
  client.flush();
  assert.equal(f.api.read().selected, "Font 0");
  f.api.key(keyEvent("ArrowUp"));
  client.flush();
  assert.equal(f.api.read().selected, "Font 0");
  f.api.key(keyEvent("End"));
  client.flush();
  assert.equal(f.api.read().selected, "Font 47");
  f.api.key(keyEvent("Home"));
  client.flush();
  assert.equal(f.api.read().selected, "Font 0");
  f.api.key(keyEvent("PageDown"));
  client.flush();
  assert.equal(f.api.read().page.index, 1);
  assert.equal(f.api.read().selected, "");
  f.api.key(keyEvent("ArrowUp"));
  client.flush();
  assert.equal(f.api.read().selected, "Font 59");
  f.api.key(keyEvent("Enter"));
  f.api.key(keyEvent("Enter"));
  f.api.cancel();
  assert.deepEqual(f.selections, ["Font 59"]);
  assert.equal(f.closes(), 0);
});

test("cancel and disposal retire pending catalogs without late selection or error publication", async (ctx) => {
  for (const reject of [false, true]) {
    const pending = deferred();
    const f = dialogFixture(ctx, () => pending.promise, "Font");
    f.api.cancel();
    f.api.cancel();
    if (reject) pending.reject(new Error("retired detail"));
    else pending.resolve(["Font"]);
    await drain();
    assert.equal(f.api.read().phase, "loading");
    assert.deepEqual(f.api.read().catalog, []);
    assert.deepEqual(f.selections, []);
    assert.equal(f.closes(), 1);
  }
  const pending = deferred();
  const f = dialogFixture(ctx, () => pending.promise);
  f.retire();
  pending.resolve(["Font"]);
  await drain();
  f.api.select("Font");
  f.api.choose();
  f.api.cancel();
  assert.equal(f.api.read().disposed, true);
  assert.equal(f.api.read().phase, "loading");
  assert.deepEqual(f.api.read().catalog, []);
  assert.deepEqual(f.selections, []);
  assert.equal(f.closes(), 0);
});

test("unsupported, empty, failed and retried catalogs keep selection unavailable", async (ctx) => {
  const unsupported = dialogFixture(ctx, async () => null);
  await drain();
  assert.equal(unsupported.api.read().phase, "unsupported");
  assert.equal(unsupported.api.read().canChoose, false);
  let fail = true;
  const f = dialogFixture(ctx, async () => {
    if (fail) throw new Error("opaque loader failure");
    return [];
  });
  await drain();
  assert.equal(f.api.read().phase, "error");
  assert.deepEqual(f.api.read().catalog, []);
  assert.equal(f.api.read().canChoose, false);
  fail = false;
  await f.api.load();
  client.flush();
  assert.equal(f.loads(), 2);
  assert.equal(f.api.read().phase, "ready");
  assert.deepEqual(f.api.read().matches, []);
  assert.equal(f.api.read().page.count, 1);
  assert.equal(f.api.read().canChoose, false);
  f.api.select("Missing");
  f.api.choose();
  assert.deepEqual(f.selections, []);
});

test("a superseded request cannot overwrite the current catalog", async (ctx) => {
  const first = deferred();
  const second = deferred();
  const queue = [first.promise, second.promise];
  const f = dialogFixture(ctx, () => queue.shift(), "Second Font");
  const latest = f.api.load();
  second.resolve(["Second Font"]);
  await latest;
  client.flush();
  first.resolve(["First Font"]);
  await drain();
  assert.equal(f.loads(), 2);
  assert.deepEqual(f.api.read().catalog, ["Second Font"]);
  assert.equal(f.api.read().selected, "Second Font");
  f.api.choose();
  assert.deepEqual(f.selections, ["Second Font"]);
});

test("actual dialog props retain equal snapshots and reject replaced values or callbacks", async (ctx) => {
  const replacements = [];
  let replacementCloses = 0;
  const changes = [
    { initialValue: "Other Font" },
    { onselect: (name) => replacements.push(name) },
    { onclose: () => (replacementCloses += 1) },
  ];
  const pending = deferred();
  const equal = dialogFixture(ctx, () => pending.promise, "Font");
  equal.props({ ...equal.currentProps(), size: 12, bold: true });
  pending.resolve(["Font"]);
  await drain();
  const captured = equal.api.read().catalog;
  assert.equal(equal.api.read().canChoose, true);
  equal.props({ ...equal.currentProps(), size: 13, bold: false });
  client.flush();
  assert.equal(equal.api.read().catalog, captured);
  assert.equal(equal.api.read().selected, "Font");
  assert.equal(equal.api.read().canChoose, true);
  equal.api.choose();
  assert.deepEqual(equal.selections, ["Font"]);

  for (const change of changes) {
    for (const reject of [false, true]) {
      const request = deferred();
      const f = dialogFixture(ctx, () => request.promise, "Font");
      f.props(change);
      if (reject) request.reject(new Error("retired callback detail"));
      else request.resolve(["Font"]);
      await drain();
      await f.api.load();
      f.api.select("Font");
      f.api.choose();
      f.api.cancel();
      assert.equal(f.loads(), 1);
      assert.equal(f.api.read().phase, "loading");
      assert.deepEqual(f.api.read().catalog, []);
      assert.equal(f.api.read().canChoose, false);
      assert.equal(f.api.read().finished, false);
      assert.deepEqual(f.selections, []);
      assert.equal(f.closes(), 0);
    }

    const f = dialogFixture(
      ctx,
      async () => Array.from({ length: 60 }, (_, index) => `Font ${index}`),
      "Font 0",
    );
    await drain();
    assert.equal(f.api.read().canChoose, true);
    const before = f.api.read();
    f.props(change);
    assert.equal(f.api.read().canChoose, false, "Ownership rejects before effect flush");
    f.api.search("Other");
    f.api.pageBy(1);
    f.api.select("Font 1");
    f.api.key(keyEvent("End"));
    f.api.choose();
    f.api.cancel();
    await f.api.load();
    client.flush();
    assert.equal(f.loads(), 1);
    assert.equal(f.api.read().catalog, before.catalog);
    assert.equal(f.api.read().query, before.query);
    assert.equal(f.api.read().page.index, before.page.index);
    assert.equal(f.api.read().selected, before.selected);
    assert.equal(f.api.read().finished, false);
    assert.deepEqual(f.selections, []);
    assert.equal(f.closes(), 0);
  }
  assert.deepEqual(replacements, []);
  assert.equal(replacementCloses, 0);
});

test("unsupported and preset parents retain manual custom-name behavior without opening a catalog", (ctx) => {
  const f = familyFixture(ctx, {}, false);
  f.api.input(input("  Manual Name  "));
  f.api.open();
  client.flush();
  assert.equal(f.api.read().systemDialog, null);
  assert.deepEqual(f.writes, []);
  f.api.apply();
  assert.deepEqual(f.writes, [["custom", "Manual Name"]]);
  const preset = familyFixture(ctx, { family: "mono" });
  preset.api.open();
  assert.equal(preset.api.read().systemDialog, null);
  assert.deepEqual(preset.writes, []);
});

test("connected cancellation retains valid and invalid drafts while selection waits for parent Apply", async (ctx) => {
  for (const draft of ["Unapplied Name", "Invalid\u0000Name"]) {
    const f = familyFixture(ctx);
    f.api.input(input(draft));
    client.flush();
    const before = f.api.read();
    f.api.open();
    client.flush();
    const cancelled = f.api.read().systemDialog;
    assert.equal(cancelled.initialValue, draft);
    const first = dialogFixture(ctx, async () => ["Chosen Name"], draft, cancelled);
    await drain();
    first.api.cancel();
    client.flush();
    assert.equal(f.api.read().systemDialog, null);
    assert.equal(f.api.read().draft, before.draft);
    assert.equal(f.api.read().touched, before.touched);
    assert.equal(f.api.read().invalid, before.invalid);
    assert.deepEqual(f.writes, []);
    f.api.open();
    client.flush();
    const active = f.api.read().systemDialog;
    cancelled.onselect("Retired Name");
    cancelled.onclose();
    assert.equal(f.api.read().systemDialog.onselect, active.onselect);
    const second = dialogFixture(ctx, async () => ["Chosen Name"], active.initialValue, active);
    await drain();
    second.api.select("Chosen Name");
    client.flush();
    second.api.choose();
    client.flush();
    assert.equal(f.api.read().systemDialog, null);
    assert.equal(f.api.read().draft, "Chosen Name");
    assert.equal(f.api.read().touched, true);
    assert.equal(f.api.read().invalid, false);
    assert.deepEqual(f.writes, []);
    f.api.apply();
    assert.deepEqual(f.writes, [["custom", "Chosen Name"]]);
  }
});

test("actual equal props preserve a catalog but changed saved tuples reject its callbacks before the effect", (ctx) => {
  const f = familyFixture(ctx);
  f.api.input(input("Unapplied Name"));
  f.api.open();
  client.flush();
  const first = f.api.read().systemDialog;
  const runs = f.effectRuns();
  f.props({ family: "custom", customFamily: "Saved Name", size: 12, bold: true });
  client.flush();
  assert.equal(f.effectRuns(), runs + 1, "The actual equal-value props effect must invalidate");
  assert.equal(f.api.read().systemDialog.onselect, first.onselect);
  assert.equal(f.api.read().draft, "Unapplied Name");
  f.props({ customFamily: "Replaced Name" });
  first.onselect("Too late");
  assert.equal(f.api.read().draft, "Unapplied Name");
  client.flush();
  assert.equal(f.api.read().systemDialog, null);
  assert.equal(f.api.read().draft, "Replaced Name");
  assert.equal(f.api.read().touched, false);
  f.api.open();
  client.flush();
  const second = f.api.read().systemDialog;
  f.props({ family: "mono" });
  second.onselect("Wrong kind");
  client.flush();
  assert.equal(f.api.read().systemDialog, null);
  assert.equal(f.api.read().draft, "");
  assert.deepEqual(f.writes, []);
});

test("new openings, preset gestures and disposal reject retired selection and close callbacks", (ctx) => {
  const f = familyFixture(ctx);
  f.api.input(input("Unapplied Name"));
  f.api.open();
  const first = f.api.read().systemDialog;
  f.api.open();
  const second = f.api.read().systemDialog;
  assert.notEqual(first.onselect, second.onselect);
  first.onselect("Retired Name");
  first.onclose();
  assert.equal(f.api.read().systemDialog.onselect, second.onselect);
  second.onselect("Invalid\u0000Name");
  assert.equal(f.api.read().draft, "Unapplied Name");
  f.api.choose("mono");
  second.onselect("After preset");
  second.onclose();
  assert.equal(f.api.read().systemDialog, null);
  assert.equal(f.api.read().draft, "");
  assert.deepEqual(f.writes, [["mono", "Saved Name"]]);
  f.api.open();
  const third = f.api.read().systemDialog;
  f.retire();
  third.onselect("After disposal");
  third.onclose();
  f.api.open();
  assert.equal(f.api.read().disposed, true);
  assert.equal(f.api.read().systemDialog, null);
  assert.deepEqual(f.writes, [["mono", "Saved Name"]]);
});
