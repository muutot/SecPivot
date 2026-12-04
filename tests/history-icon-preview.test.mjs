import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import { pathToFileURL } from "node:url";
import test from "node:test";
import ts from "typescript";
import { compileModule } from "svelte/compiler";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const icons = await import("../src/lib/utils/keepass-icons.ts");
const require = createRequire(import.meta.url);
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);
const source = readFileSync("src/lib/components/HistoryIconPreview.svelte", "utf8");
const scripts = [...source.matchAll(/<script lang="ts">([^]*?)<\/script>/g)];
assert.equal(scripts.length, 1);
const declaration = "let { index, imageUrl, size = 12 }: Props = $props();";
assert.equal(scripts[0][1].split(declaration).length, 2);
let script = scripts[0][1].replace(
  declaration,
  "let index = $state(globalThis.fixtureProps.index); let imageUrl = $state(globalThis.fixtureProps.imageUrl); let size = $state(globalThis.fixtureProps.size ?? 12);",
);
script +=
  "\nexport const read = () => ({previewUrl, failedImageUrl, glyph: keepassIconName(index)});" +
  "\nexport const props = (next) => {index = next.index; imageUrl = next.imageUrl; size = next.size ?? 12;};" +
  "\nexport const bind = (element) => {imageElement = element;};" +
  "\nexport const reject = rejectImage;";
const compiled = compileModule(ts.transpile(script, { target: ts.ScriptTarget.ESNext }), {
  generate: "client",
}).js.code;
const code = ts.transpile(compiled, {
  target: ts.ScriptTarget.ES2022,
  module: ts.ModuleKind.CommonJS,
});

function fixture(ctx, initial) {
  const exports = {};
  const context = { fixtureProps: initial };
  function importModule(name) {
    if (name === "svelte/internal/client") return client;
    if (name === "$lib/utils/keepass-icons") return icons;
    if (name.endsWith(".svelte")) return { default: () => {} };
    throw new Error("Unexpected complete preview script import " + name);
  }
  const dispose = client.effect_root(() => {
    new Function("exports", "require", "globalThis", code)(exports, importModule, context);
  });
  ctx.after(dispose);
  client.flush();
  return exports;
}
class SyntheticImage {}
const image = () => new SyntheticImage();
const A = "data:image/png;base64,synthetic-a";
const B = "data:image/png;base64,synthetic-b";

test("failed current history image uses the recorded builtin and a new URL can recover", (ctx) => {
  const f = fixture(ctx, { index: 68, imageUrl: A });
  const current = image();
  f.bind(current);
  assert.equal(f.read().previewUrl, A);
  f.reject({ currentTarget: current }, A);
  client.flush();
  assert.equal(f.read().previewUrl, undefined);
  assert.equal(f.read().glyph, icons.keepassIconName(68));
  assert.equal(f.read().failedImageUrl, A);
  f.props({ index: 0, imageUrl: B });
  client.flush();
  assert.equal(f.read().previewUrl, B);
  assert.equal(f.read().glyph, icons.keepassIconName(0));
  f.props({ index: 0, imageUrl: A });
  client.flush();
  assert.equal(f.read().previewUrl, undefined);
});

test("late history image errors cannot hide replacement or replacement same-URL elements", (ctx) => {
  const f = fixture(ctx, { index: 48, imageUrl: A });
  const old = image(),
    middle = image(),
    current = image();
  f.bind(old);
  f.props({ index: 68, imageUrl: B });
  f.bind(middle);
  f.reject({ currentTarget: old }, A);
  client.flush();
  assert.equal(f.read().previewUrl, B);
  assert.equal(f.read().failedImageUrl, undefined);
  f.props({ index: 0, imageUrl: A });
  f.bind(current);
  f.reject({ currentTarget: old }, A);
  f.reject({ currentTarget: middle }, B);
  f.reject({ currentTarget: current }, B);
  client.flush();
  assert.equal(f.read().previewUrl, A);
  assert.equal(f.read().failedImageUrl, undefined);
  f.reject({ currentTarget: current }, A);
  client.flush();
  assert.equal(f.read().previewUrl, undefined);
  assert.equal(f.read().glyph, icons.keepassIconName(0));
});

test("empty images and disconnected error targets preserve the ordinary preview", (ctx) => {
  for (const index of [undefined, 0, 48, 68]) {
    const f = fixture(ctx, { index, imageUrl: "" });
    assert.equal(f.read().previewUrl, undefined);
    assert.equal(f.read().glyph, icons.keepassIconName(index));
    f.props({ index, imageUrl: A });
    f.bind(undefined);
    f.reject({ currentTarget: image() }, A);
    client.flush();
    assert.equal(f.read().previewUrl, A);
    assert.equal(f.read().failedImageUrl, undefined);
  }
});
