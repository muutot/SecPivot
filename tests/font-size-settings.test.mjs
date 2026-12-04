import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import { pathToFileURL } from "node:url";
import test from "node:test";
import ts from "typescript";
import { compileModule } from "svelte/compiler";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const sizes = await import("../src/lib/utils/font-size.ts");
const { t } = await import("../src/lib/i18n/index.ts");
const require = createRequire(import.meta.url);
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);
const source = readFileSync(
  new URL("../src/lib/components/settings/FontSizeSettings.svelte", import.meta.url),
  "utf8",
);
const scripts = [...source.matchAll(/<script lang="ts">([^]*?)<\/script>/g)];
assert.equal(scripts.length, 1, "One complete production script is required");
const declaration =
  "let { size, sizeUnit, maxPixels, label, ariaLabel, onchange }: Props = $props();";
assert.equal(scripts[0][1].split(declaration).length, 2, "One actual props seam is required");
let script = scripts[0][1].replace(
  declaration,
  "let size = $state(globalThis.fixtureProps.size);" +
    "let sizeUnit = $state(globalThis.fixtureProps.sizeUnit);" +
    "let maxPixels = $state(globalThis.fixtureProps.maxPixels);" +
    "const {label, ariaLabel, onchange} = globalThis.fixtureProps;",
);
assert.equal(script.split("$appSettings.general.language").length, 2);
script = script.replace("$appSettings.general.language", "globalThis.fixtureLanguage");
assert.equal(script.split("const inputId = $props.id();").length, 2);
script = script.replace("const inputId = $props.id();", 'const inputId = "fixture-font-size";');
script +=
  "\nexport const read = () => ({size, sizeUnit, draft, touched, valid, invalid, pixelOptions});" +
  "\nexport const props = (next) => {size = next.size; sizeUnit = next.sizeUnit; maxPixels = next.maxPixels;};" +
  "\nexport const pixels = choosePixels; export const unit = chooseUnit;" +
  "\nexport const input = inputPoints; export const apply = applyPoints;";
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
      label: "Font size",
      ...initial,
      onchange: (size, unit) => writes.push([size, unit]),
    },
  };
  function importModule(name) {
    if (name === "svelte/internal/client") return client;
    if (name === "svelte")
      return { untrack: client.untrack, onDestroy: (callback) => retirement.push(callback) };
    if (name === "$lib/utils/font-size") return sizes;
    if (name === "$lib/i18n") return { t };
    if (name === "$lib/services/settings") return { appSettings: {} };
    if (name.endsWith(".svelte")) return { default: () => {} };
    throw new Error(`Unexpected complete font size script import ${name}`);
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

test("pixel controls retain every original bounded option and reject nonpixel values", (ctx) => {
  for (const maxPixels of [20, 32]) {
    const f = fixture(ctx, { size: 0, sizeUnit: "px", maxPixels });
    const values = [0, ...Array.from({ length: maxPixels - 7 }, (_, index) => index + 8)];
    assert.deepEqual(f.api.read().pixelOptions.map((option) => option.value), values);
    assert.equal(f.api.read().pixelOptions[0].label, t("en", "settings.previewFontDefault"));
    for (const value of values) f.api.pixels(value);
    assert.deepEqual(f.writes, values.map((value) => [value, "px"]));
    for (const value of [7, maxPixels + 1, 8.25, NaN, Infinity, "8"]) f.api.pixels(value);
    assert.equal(f.writes.length, values.length);
  }
});

test("unit selection converts the saved value once and discards unapplied point text", (ctx) => {
  const vectors = [
    [0, "px", "pt", 20, 0],
    [0, "pt", "px", 32, 0],
    [8, "px", "pt", 20, 6],
    [20, "px", "pt", 20, 15],
    [32, "px", "pt", 32, 24],
    [8.3, "pt", "px", 20, 11],
    [8.3, "pt", "pt", 20, 8.3],
  ];
  for (const [size, sizeUnit, next, maxPixels, expected] of vectors) {
    const f = fixture(ctx, { size, sizeUnit, maxPixels });
    if (sizeUnit === "pt") f.api.input(input("12.125"));
    f.api.unit(next);
    client.flush();
    assert.deepEqual(f.writes, [[expected, next]]);
    assert.equal(f.api.read().draft, next === "pt" ? String(expected) : "");
    assert.equal(f.api.read().touched, false);
  }
});

test("point drafts save only on Apply and accept arbitrary valid decimals and zero", (ctx) => {
  for (const [text, value, maxPixels] of [["8.3", 8.3, 20], ["8.25", 8.25, 20], ["0.0", 0, 20], ["24.000", 24, 32]]) {
    const f = fixture(ctx, { size: 0, sizeUnit: "pt", maxPixels });
    f.api.input(input("6"));
    f.api.input(input(text));
    client.flush();
    assert.deepEqual(f.writes, []);
    assert.equal(f.api.read().draft, text);
    assert.equal(f.api.read().size, 0);
    assert.equal(f.api.read().valid, true);
    f.api.apply();
    client.flush();
    assert.deepEqual(f.writes, [[value, "pt"]]);
    assert.equal(f.api.read().draft, String(value));
    assert.equal(f.api.read().touched, false);
  }
});

test("invalid point drafts never publish and can recover at both font caps", (ctx) => {
  for (const maxPixels of [20, 32]) {
    const f = fixture(ctx, { size: 0, sizeUnit: "pt", maxPixels });
    assert.equal(f.api.read().invalid, false);
    const invalid = ["", " ", "5.99", String(maxPixels * 0.75 + 0.001), "6e0", "0x8", "+8", "-0", "8\u0000", "8\n", "6." + "0".repeat(31)];
    for (const text of invalid) {
      f.api.input(input(text));
      client.flush();
      assert.equal(f.api.read().valid, false);
      assert.equal(f.api.read().invalid, true);
      f.api.apply();
      assert.deepEqual(f.writes, []);
    }
    f.api.input(input("6." + "0".repeat(30)));
    client.flush();
    assert.equal(f.api.read().invalid, false);
    f.api.apply();
    assert.deepEqual(f.writes, [[6, "pt"]]);
  }
});

test("saved size and unit replace point drafts while unrelated font changes preserve them", (ctx) => {
  const f = fixture(ctx, { size: 8, sizeUnit: "pt", maxPixels: 20 });
  f.api.input(input("8.3"));
  client.flush();
  f.api.props({ size: 8, sizeUnit: "pt", maxPixels: 20, family: "custom", bold: true });
  client.flush();
  assert.equal(f.api.read().draft, "8.3");
  f.api.props({ size: 9.125, sizeUnit: "pt", maxPixels: 20 });
  client.flush();
  assert.equal(f.api.read().draft, "9.125");
  assert.equal(f.api.read().touched, false);
  f.api.input(input("Invalid"));
  client.flush();
  f.api.props({ size: 12, sizeUnit: "px", maxPixels: 20 });
  client.flush();
  assert.equal(f.api.read().draft, "");
  assert.equal(f.api.read().invalid, false);
  f.api.props({ size: 9, sizeUnit: "pt", maxPixels: 20 });
  client.flush();
  assert.equal(f.api.read().draft, "9");
  assert.deepEqual(f.writes, []);
});

test("hidden unit handlers and disposed size controls reject stale callbacks", (ctx) => {
  const f = fixture(ctx, { size: 8, sizeUnit: "px", maxPixels: 20 });
  f.api.input(input("8.3"));
  f.api.apply();
  client.flush();
  assert.deepEqual(f.writes, []);
  f.api.props({ size: 8.3, sizeUnit: "pt", maxPixels: 20 });
  client.flush();
  f.api.pixels(12);
  assert.deepEqual(f.writes, []);
  f.api.input(input("9.125"));
  client.flush();
  f.retire();
  f.api.input(input("12"));
  f.api.pixels(12);
  f.api.unit("px");
  f.api.apply();
  assert.equal(f.api.read().draft, "9.125");
  assert.deepEqual(f.writes, []);
});

test("pixel-cap changes retire point drafts with identical saved size and unit", (ctx) => {
  for (const size of [0, 8.3]) {
    const f = fixture(ctx, { size, sizeUnit: "pt", maxPixels: 32 });
    f.api.input(input("9.125"));
    client.flush();
    f.api.props({ size, sizeUnit: "pt", maxPixels: 20 });
    client.flush();
    assert.equal(f.api.read().draft, String(size));
    assert.equal(f.api.read().touched, false);
    assert.equal(f.api.read().valid, true);
    assert.equal(f.api.read().invalid, false);
    f.api.input(input("12.125"));
    client.flush();
    f.api.props({ size, sizeUnit: "pt", maxPixels: 32 });
    client.flush();
    assert.equal(f.api.read().draft, String(size));
    assert.equal(f.api.read().touched, false);
    assert.deepEqual(f.writes, []);
  }

  const f = fixture(ctx, { size: 16.125, sizeUnit: "pt", maxPixels: 32 });
  f.api.input(input("12.125"));
  client.flush();
  f.api.props({ size: 16.125, sizeUnit: "pt", maxPixels: 20 });
  client.flush();
  assert.equal(f.api.read().draft, "");
  assert.equal(f.api.read().touched, false);
  assert.equal(f.api.read().valid, false);
  assert.equal(f.api.read().invalid, false);
  f.api.apply();
  assert.deepEqual(f.writes, []);
  f.api.props({ size: 16.125, sizeUnit: "pt", maxPixels: 32 });
  client.flush();
  assert.equal(f.api.read().draft, "16.125");
  assert.equal(f.api.read().touched, false);
  assert.equal(f.api.read().valid, true);
  assert.equal(f.api.read().invalid, false);
  assert.deepEqual(f.writes, []);
});
