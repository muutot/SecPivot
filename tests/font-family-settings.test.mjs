import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import { pathToFileURL } from "node:url";
import test, { after } from "node:test";
import ts from "typescript";
import { compile, compileModule } from "svelte/compiler";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const names = await import("../src/lib/utils/local-font-family.ts");
const systemFonts = await import("../src/lib/services/system-font-families.ts");
const { appSettings: hostSettings } = await import("../src/lib/services/settings.ts");
after(() => hostSettings.destroy());
const { t } = await import("../src/lib/i18n/index.ts");
const require = createRequire(import.meta.url);
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);
const discloseVersion = await import(
  pathToFileURL(require.resolve("svelte/internal/disclose-version")).href
);
const source = readFileSync(
  new URL("../src/lib/components/settings/FontFamilySettings.svelte", import.meta.url),
  "utf8",
);
const scripts = [...source.matchAll(/<script lang="ts">([^]*?)<\/script>/g)];
assert.equal(scripts.length, 1, "One complete production script is required");
const declaration =
  "let { family, customFamily, label, defaultLabel, ariaLabel, onchange }: Props = $props();";
assert.equal(scripts[0][1].split(declaration).length, 2, "One actual props seam is required");
let script = scripts[0][1].replace(
  declaration,
  "let family = $state(globalThis.fixtureProps.family);" +
    "let customFamily = $state(globalThis.fixtureProps.customFamily);" +
    "const {label, defaultLabel, ariaLabel, onchange} = globalThis.fixtureProps;",
);
assert.equal(script.split("$appSettings.general.language").length, 2);
script = script.replace("$appSettings.general.language", "globalThis.fixtureLanguage");
assert.equal(script.split("const inputId = $props.id();").length, 2);
script = script.replace("const inputId = $props.id();", 'const inputId = "fixture-font-name";');
script +=
  "\nexport const read = () => ({family, customFamily, draft, touched, valid, invalid});" +
  "\nexport const props = (next) => {family = next.family; customFamily = next.customFamily;};" +
  "\nexport const input = inputFamily; export const choose = chooseFamily;" +
  "\nexport const apply = applyFamily;";
const compiled = compileModule(ts.transpile(script, { target: ts.ScriptTarget.ESNext }), {
  generate: "client",
}).js.code;
const code = ts.transpile(compiled, {
  target: ts.ScriptTarget.ES2022,
  module: ts.ModuleKind.CommonJS,
});

function fixture(ctx, initial) {
  const exports = {};
  const writes = [];
  const retirement = [];
  const context = {
    fixtureLanguage: "en",
    fixtureProps: {
      label: "Font family",
      defaultLabel: "Default",
      ...initial,
      onchange: (family, customFamily) => writes.push([family, customFamily]),
    },
  };
  function importModule(name) {
    if (name === "svelte/internal/client") return client;
    if (name === "svelte")
      return { untrack: client.untrack, onDestroy: (callback) => retirement.push(callback) };
    if (name === "$lib/utils/local-font-family") return names;
    if (name === "$lib/i18n") return { t };
    if (name === "$lib/services/settings") return { appSettings: {} };
    if (name === "$lib/services/system-font-families") return systemFonts;
    if (name.endsWith(".svelte")) return { default: () => {} };
    throw new Error(`Unexpected complete font script import ${name}`);
  }
  const dispose = client.effect_root(() => {
    new Function("exports", "require", "globalThis", code)(exports, importModule, context);
  });
  let retired = false;
  function retire() {
    if (retired) return;
    retired = true;
    for (const callback of retirement) callback();
    dispose();
  }
  ctx.after(retire);
  client.flush();
  return { api: exports, writes, retire };
}

const input = (value) => ({ currentTarget: { value } });

test("all five font choices discard an unsaved name and publish only the selected saved pair", (ctx) => {
  for (const family of ["default", "mono", "sans", "serif", "custom"]) {
    const f = fixture(ctx, { family: "custom", customFamily: "Saved Name" });
    f.api.input(input("Unapplied Name"));
    client.flush();
    assert.deepEqual(f.writes, []);
    f.api.choose(family);
    client.flush();
    assert.deepEqual(f.writes, [[family, "Saved Name"]]);
    assert.equal(f.api.read().draft, family === "custom" ? "Saved Name" : "");
    assert.equal(f.api.read().touched, false);
  }
});

test("custom font typing stays local and explicit Apply publishes one normalized complete pair", (ctx) => {
  const f = fixture(ctx, { family: "custom", customFamily: "Saved Name" });
  const raw = '  中文 Font, "quoted" \\ Name  ';
  f.api.input(input(raw));
  client.flush();
  assert.deepEqual(f.writes, []);
  assert.equal(f.api.read().draft, raw);
  assert.equal(f.api.read().customFamily, "Saved Name");
  assert.equal(f.api.read().valid, true);
  assert.equal(f.api.read().invalid, false);
  f.api.apply();
  client.flush();
  assert.deepEqual(f.writes, [["custom", raw.trim()]]);
  assert.equal(f.api.read().draft, raw.trim());
  assert.equal(f.api.read().touched, false);
});

test("empty saved names await input and invalid drafts never publish a font", (ctx) => {
  const f = fixture(ctx, { family: "custom", customFamily: "" });
  assert.equal(f.api.read().valid, false);
  assert.equal(f.api.read().invalid, false);
  const invalid = [
    "",
    "   ",
    "Name\u0000",
    "Name\u0085",
    "Name\u2028",
    "Name\u2029",
    "Name\ud800",
    "Name\udc00",
    "x".repeat(129),
  ];
  for (const value of invalid) {
    f.api.input(input(value));
    client.flush();
    assert.equal(f.api.read().valid, false);
    assert.equal(f.api.read().invalid, true);
    f.api.apply();
    client.flush();
    assert.deepEqual(f.writes, []);
  }
  f.api.input(input("  Restored Name  "));
  client.flush();
  assert.equal(f.api.read().invalid, false);
  f.api.apply();
  assert.deepEqual(f.writes, [["custom", "Restored Name"]]);
});

test("family and saved-name changes retire drafts while unrelated font updates retain them", (ctx) => {
  const f = fixture(ctx, { family: "custom", customFamily: "Saved Name" });
  f.api.input(input("Unapplied Name"));
  client.flush();
  f.api.props({ family: "custom", customFamily: "Saved Name", size: 20, bold: true });
  client.flush();
  assert.equal(f.api.read().draft, "Unapplied Name");
  f.api.props({ family: "custom", customFamily: "New Saved Name" });
  client.flush();
  assert.equal(f.api.read().draft, "New Saved Name");
  assert.equal(f.api.read().touched, false);
  f.api.input(input("Broken\u0000"));
  client.flush();
  f.api.props({ family: "mono", customFamily: "New Saved Name" });
  client.flush();
  assert.equal(f.api.read().draft, "");
  assert.equal(f.api.read().invalid, false);
  f.api.props({ family: "custom", customFamily: "New Saved Name" });
  client.flush();
  assert.equal(f.api.read().draft, "New Saved Name");
  assert.deepEqual(f.writes, []);
});

test("preset-only and disposed font controls reject stale input and Apply callbacks", (ctx) => {
  const preset = fixture(ctx, { family: "mono", customFamily: "Saved Name" });
  preset.api.input(input("Unapplied Name"));
  preset.api.apply();
  client.flush();
  assert.equal(preset.api.read().draft, "");
  assert.deepEqual(preset.writes, []);

  const custom = fixture(ctx, { family: "custom", customFamily: "Saved Name" });
  custom.api.input(input("Unapplied Name"));
  client.flush();
  custom.retire();
  custom.api.input(input("Stale Name"));
  custom.api.choose("serif");
  custom.api.apply();
  assert.equal(custom.api.read().draft, "Unapplied Name");
  assert.deepEqual(custom.writes, []);
});

// Keep the actual $props compiler boundary: both getters read one parent font source.
let parentScript = scripts[0][1];
assert.equal(parentScript.split("$appSettings.general.language").length, 2);
parentScript = parentScript.replace("$appSettings.general.language", "globalThis.fixtureLanguage");
assert.equal(parentScript.split("const inputId = $props.id();").length, 2);
parentScript = parentScript.replace(
  "const inputId = $props.id();",
  'const inputId = "fixture-parent-font-name";',
);
parentScript +=
  "\nexport const read = () => ({family, customFamily, draft, touched, valid, invalid});" +
  "\nexport const input = inputFamily; export const choose = chooseFamily;" +
  "\nexport const apply = applyFamily;";
assert.equal(
  parentScript.split(declaration).length,
  2,
  "The complete original $props seam remains",
);
const parentCompiled = compile(
  `<script>${ts.transpile(parentScript, { target: ts.ScriptTarget.ESNext })}</script>`,
  { generate: "client", name: "CompleteFontParentFixture" },
).js.code;
const parentCode = ts.transpile(parentCompiled, {
  target: ts.ScriptTarget.ES2022,
  module: ts.ModuleKind.CommonJS,
});

function parentFixture(ctx, initial) {
  const exports = {};
  const writes = [];
  const retirement = [];
  const font = client.state({ ...initial });
  const context = { fixtureLanguage: "en" };
  const props = {
    get family() {
      return client.get(font).family;
    },
    get customFamily() {
      return client.get(font).customFamily;
    },
    label: "Font family",
    defaultLabel: "Default",
    onchange: (family, customFamily) => writes.push([family, customFamily]),
  };
  function importModule(name) {
    if (name === "svelte/internal/client") return client;
    if (name === "svelte/internal/disclose-version") return discloseVersion;
    if (name === "svelte")
      return { untrack: client.untrack, onDestroy: (callback) => retirement.push(callback) };
    if (name === "$lib/utils/local-font-family") return names;
    if (name === "$lib/i18n") return { t };
    if (name === "$lib/services/settings") return { appSettings: {} };
    if (name === "$lib/services/system-font-families") return systemFonts;
    if (name.endsWith(".svelte")) return { default: () => {} };
    throw new Error(`Unexpected complete parent font script import ${name}`);
  }
  let api;
  const dispose = client.effect_root(() => {
    new Function("exports", "require", "globalThis", parentCode)(exports, importModule, context);
    api = exports.default(null, props);
  });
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
    writes,
    retire,
    current: () => client.get(font),
    update: (next) => {
      client.set(font, { ...next });
      client.flush();
    },
  };
}

test("actual shared parent font invalidation preserves pending valid and invalid names across size bold italic updates", (ctx) => {
  for (const draft of ["Pending long local family 名称 😀 ".repeat(3), "Broken\u0000"]) {
    const f = parentFixture(ctx, {
      family: "custom",
      customFamily: "Arial",
      size: 0,
      bold: false,
      italic: false,
      enabled: true,
    });
    f.api.input(input(draft));
    client.flush();
    const before = f.api.read();
    assert.equal(before.draft, draft);
    assert.equal(before.touched, true);
    assert.equal(before.valid, names.isLocalFontFamilyName(draft));
    for (const change of [{ size: 18 }, { bold: true }, { italic: true }]) {
      const prior = f.current();
      const next = { ...prior, ...change };
      f.update(next);
      assert.notEqual(
        f.current(),
        prior,
        "A real replacement invalidates both actual prop getters",
      );
      assert.deepEqual(f.current(), next);
      assert.deepEqual(f.api.read(), before);
      assert.deepEqual(f.writes, []);
    }
    const count = f.writes.length;
    f.api.apply();
    client.flush();
    if (before.valid) {
      assert.deepEqual(f.writes, [["custom", draft.trim()]]);
      assert.equal(f.api.read().draft, draft.trim());
      assert.equal(f.api.read().touched, false);
    } else {
      assert.equal(f.writes.length, count);
      assert.equal(f.api.read().invalid, true);
      assert.equal(f.api.read().draft, draft);
    }
  }
});

test("actual parent font pair changes and disposal still retire pending drafts and old handlers", (ctx) => {
  const f = parentFixture(ctx, { family: "custom", customFamily: "Arial", size: 18 });
  f.api.input(input("Pending replacement"));
  client.flush();
  f.update({ ...f.current(), customFamily: "New saved name" });
  assert.equal(f.api.read().draft, "New saved name");
  assert.equal(f.api.read().touched, false);
  f.api.input(input("Broken\u0000"));
  client.flush();
  f.update({ ...f.current(), family: "mono" });
  assert.equal(f.api.read().draft, "");
  assert.equal(f.api.read().invalid, false);
  f.update({ ...f.current(), family: "custom" });
  assert.equal(f.api.read().draft, "New saved name");
  f.api.input(input("Retired parent draft"));
  client.flush();
  const before = f.api.read();
  f.retire();
  f.api.input(input("Stale name"));
  f.api.choose("serif");
  f.api.apply();
  assert.deepEqual(f.api.read(), before);
  assert.deepEqual(f.writes, []);
});
