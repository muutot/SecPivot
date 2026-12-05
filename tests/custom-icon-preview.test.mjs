import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { pathToFileURL } from "node:url";
import test from "node:test";
import ts from "typescript";
import { compile } from "svelte/compiler";
import { render } from "svelte/server";
import * as server from "svelte/internal/server";

const require = createRequire(import.meta.url);
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);
const source = readFileSync(
  new URL("../src/lib/components/CustomIconPreview.svelte", import.meta.url),
  "utf8",
);
const moduleScripts = [...source.matchAll(/<script module lang="ts">([^]*?)<\/script>/g)];
const instanceScripts = [...source.matchAll(/<script lang="ts">([^]*?)<\/script>/g)];
assert.equal(moduleScripts.length, 1, "The complete directory module is retained");
assert.equal(instanceScripts.length, 1, "The complete preview instance script is retained");
assert.equal(
  instanceScripts[0][1].split(
    "let { imageUrl, fallback, size = 16, imageRadius = 0 }: Props = $props();",
  ).length,
  2,
  "The actual component props declaration is retained",
);

function commonjs(text, generate, filename) {
  return ts.transpileModule(compile(text, { generate, discloseVersion: false, filename }).js.code, {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
  }).outputText;
}

// Both complete production scripts and the actual reactive $props declaration
// remain intact. Only exported observations and a synthetic element binder are
// added; the sole verifier separately exercises the complete rendered component.
const propsCode = commonjs(
  `<script module lang="ts">${moduleScripts[0][1]}</script>` +
    `<script lang="ts">${instanceScripts[0][1]}` +
    "\nexport const read = () => ({previewUrl, failedImageUrl, fallback, size, imageRadius});" +
    "\nexport const bind = (element: HTMLImageElement | undefined) => {imageElement = element;};" +
    "\nexport const reject = rejectImage;\n</script>",
  "client",
  "CustomIconPreview.props.svelte",
);

function fixture(ctx, initial = {}) {
  const props = client.state({
    imageUrl: undefined,
    fallback: "key",
    size: undefined,
    imageRadius: undefined,
    ...initial,
  });
  const incoming = {};
  for (const key of Object.keys(client.get(props))) {
    Object.defineProperty(incoming, key, {
      enumerable: true,
      get: () => client.get(props)[key],
    });
  }
  const exports = {};
  let api;
  const dispose = client.effect_root(() => {
    new Function("exports", "require", propsCode)(exports, (name) => {
      if (name === "svelte/internal/client") return client;
      if (name === "$lib/components/AppIcon.svelte") return { __esModule: true, default: () => {} };
      throw new Error(`Unexpected complete preview import ${name}`);
    });
    api = exports.default(null, incoming);
  });
  ctx.after(dispose);
  client.flush();
  return {
    api,
    ownUrl: exports.ownCustomIconUrl,
    props(next) {
      client.set(props, { ...client.get(props), ...next });
      client.flush();
    },
  };
}

class SyntheticImage {}
const image = () => new SyntheticImage();
const A = "data:image/png;base64,c3ludGhldGljLWE=";
const B = "data:image/png;base64,c3ludGhldGljLWI=";

test("actual Page table callback admits only the current own image directory", (ctx) => {
  const f = fixture(ctx);
  const page = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8").match(
    /<script lang="ts">([^]*?)<\/script>/,
  )[1];
  const ast = ts.createSourceFile("page.ts", page, ts.ScriptTarget.Latest, true);
  const callbacks = ast.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === "customIconUrl",
  );
  assert.equal(callbacks.length, 1, "complete unique actual Page callback");
  const code = ts.transpileModule(callbacks[0].getText(ast), {
    compilerOptions: { target: ts.ScriptTarget.ES2022 },
  }).outputText;
  const api = new Function(
    "ownCustomIconUrl",
    `let currentVault; ${code}; return {set(value) {currentVault = value;}, read: customIconUrl};`,
  )(f.ownUrl);
  api.set({ customIcons: Object.assign(Object.create({ inherited: A }), { own: A, invalid: 3 }) });
  assert.equal(api.read({ customIcon: "own" }), A);
  for (const key of ["inherited", "invalid", "missing"])
    assert.equal(api.read({ customIcon: key }), undefined);
  api.set({ customIcons: { own: B } });
  assert.equal(api.read({ customIcon: "own" }), B);
  api.set(null);
  assert.equal(api.read({ customIcon: "own" }), undefined);
});

test("ordinary custom icons accept only nonempty own directory strings", (ctx) => {
  const f = fixture(ctx);
  const directory = Object.assign(Object.create({ inherited: A }), {
    own: B,
    empty: "",
    number: 16,
    object: { image: A },
    absent: undefined,
  });
  assert.equal(f.ownUrl(directory, "own"), B);
  for (const key of ["inherited", "empty", "number", "object", "absent", "missing"])
    assert.equal(f.ownUrl(directory, key), undefined);
  for (const value of [null, undefined, {}]) assert.equal(f.ownUrl(value, "own"), undefined);
  for (const key of [null, undefined, ""]) assert.equal(f.ownUrl(directory, key), undefined);
  const ownSpecial = Object.create(null);
  ownSpecial.__proto__ = A;
  ownSpecial.toString = B;
  assert.equal(f.ownUrl(ownSpecial, "__proto__"), A);
  assert.equal(f.ownUrl(ownSpecial, "toString"), B);
  assert.equal(Object.getPrototypeOf(directory).inherited, A);
  assert.equal(directory.own, B);
});

test("valid ordinary images stay visible while builtin fallback props change", (ctx) => {
  const f = fixture(ctx, { imageUrl: A, fallback: "folder", size: 13 });
  assert.equal(f.api.read().previewUrl, A);
  f.props({ fallback: "trash", size: 16, imageRadius: 2 });
  assert.equal(f.api.read().previewUrl, A);
  assert.equal(f.api.read().failedImageUrl, undefined);
  assert.equal(f.api.read().fallback, "trash");
  assert.equal(f.api.read().size, 16);
  assert.equal(f.api.read().imageRadius, 2);
});

test("failed current ordinary images use the current fallback and a new image recovers", (ctx) => {
  const f = fixture(ctx, { imageUrl: A, fallback: "folder" });
  const current = image();
  f.api.bind(current);
  f.api.reject({ currentTarget: current }, A);
  client.flush();
  assert.equal(f.api.read().previewUrl, undefined);
  assert.equal(f.api.read().failedImageUrl, A);
  assert.equal(f.api.read().fallback, "folder");
  f.props({ fallback: "trash" });
  assert.equal(f.api.read().previewUrl, undefined);
  assert.equal(f.api.read().fallback, "trash");
  f.props({ imageUrl: B, fallback: "key" });
  assert.equal(f.api.read().previewUrl, B);
  f.props({ imageUrl: A });
  assert.equal(f.api.read().previewUrl, undefined);
});

test("late errors cannot reject replacement URLs or replacement same-URL elements", (ctx) => {
  const f = fixture(ctx, { imageUrl: A, fallback: "grid" });
  const old = image();
  const middle = image();
  const current = image();
  f.api.bind(old);
  f.props({ imageUrl: B });
  f.api.bind(middle);
  f.api.reject({ currentTarget: old }, A);
  client.flush();
  assert.equal(f.api.read().previewUrl, B);
  assert.equal(f.api.read().failedImageUrl, undefined);
  f.props({ imageUrl: A, fallback: "key" });
  f.api.bind(current);
  f.api.reject({ currentTarget: old }, A);
  f.api.reject({ currentTarget: middle }, B);
  f.api.reject({ currentTarget: current }, B);
  client.flush();
  assert.equal(f.api.read().previewUrl, A);
  assert.equal(f.api.read().failedImageUrl, undefined);
  f.api.reject({ currentTarget: current }, A);
  client.flush();
  assert.equal(f.api.read().previewUrl, undefined);
  assert.equal(f.api.read().fallback, "key");
});

test("missing images and disconnected targets retain the existing ordinary fallback", (ctx) => {
  const f = fixture(ctx, { fallback: "grid" });
  for (const imageUrl of [undefined, "", 16, { image: A }]) {
    f.props({ imageUrl });
    assert.equal(f.api.read().previewUrl, undefined);
    assert.equal(f.api.read().fallback, "grid");
  }
  f.props({ imageUrl: f.ownUrl({ own: A }, "own"), fallback: "folder" });
  f.api.bind(undefined);
  f.api.reject({ currentTarget: image() }, A);
  client.flush();
  assert.equal(f.api.read().previewUrl, A);
  assert.equal(f.api.read().failedImageUrl, undefined);
  f.props({ imageUrl: f.ownUrl({}, "own") });
  assert.equal(f.api.read().previewUrl, undefined);
  assert.equal(f.api.read().fallback, "folder");
});

function serverComponent(text, filename, imports) {
  const exports = {};
  new Function("exports", "require", commonjs(text, "server", filename))(exports, (name) => {
    assert.ok(Object.hasOwn(imports, name), `Unexpected complete server import ${name}`);
    return imports[name];
  });
  assert.equal(exports.__esModule, true);
  assert.equal(typeof exports.default, "function");
  return exports;
}

const serverImports = { "svelte/internal/server": server };
const AppIcon = serverComponent(
  readFileSync(new URL("../src/lib/components/AppIcon.svelte", import.meta.url), "utf8"),
  "AppIcon.svelte",
  serverImports,
);
serverImports["$lib/components/AppIcon.svelte"] = AppIcon;
const Preview = serverComponent(source, "CustomIconPreview.svelte", serverImports);
serverImports["$lib/components/CustomIconPreview.svelte"] = Preview;
const ThemeHost = serverComponent(
  '<script>import CustomIconPreview from "$lib/components/CustomIconPreview.svelte";' +
    "let { theme, imageUrl, fallback, size, imageRadius } = $props();</script>" +
    "<div class={theme}><CustomIconPreview {imageUrl} {fallback} {size} {imageRadius} /></div>",
  "CustomIconPreview.theme.svelte",
  serverImports,
);

function openingTag(markup, name) {
  const matches = [...markup.matchAll(new RegExp(`<${name}\\b[^>]*>`, "g"))];
  assert.equal(matches.length, 1, `One complete ${name} element`);
  return matches[0][0];
}

test("complete preview markup retains compact image and glyph sizes in both theme wrappers", () => {
  for (const theme of ["theme-light", "theme-dark"]) {
    for (const [size, imageRadius] of [
      [13, 0],
      [16, 2],
      [20, 3],
    ]) {
      const props = { theme, imageUrl: A, fallback: "folder", size, imageRadius };
      const html = render(ThemeHost.default, { props }).body;
      assert.ok(html.includes(`class="${theme}"`));
      const img = openingTag(html, "img");
      assert.ok(img.includes(`width="${size}"`));
      assert.ok(img.includes(`height="${size}"`));
      assert.match(img, new RegExp(`border-radius:\\s*${imageRadius}px`));
      assert.ok(img.includes('alt=""'));
      assert.ok(img.includes('draggable="false"'));
      assert.ok(html.includes('aria-hidden="true"'));
      assert.match(html, new RegExp(`width:\\s*${size}px`));
      assert.match(html, new RegExp(`height:\\s*${size}px`));
      assert.equal(html.includes("<svg"), false);
      for (const fallback of ["key", "folder", "trash", "grid", "x"]) {
        const fallbackHtml = render(ThemeHost.default, {
          props: { ...props, imageUrl: undefined, fallback },
        }).body;
        assert.equal(fallbackHtml.includes("<img"), false);
        const svg = openingTag(fallbackHtml, "svg");
        assert.ok(svg.includes(`width="${size}"`));
        assert.ok(svg.includes(`height="${size}"`));
        assert.ok(svg.includes('stroke="currentColor"'));
        const originalGlyph = render(AppIcon.default, {
          props: { name: fallback, size },
        }).body;
        const originalSvg = originalGlyph.match(/<svg\b[^]*?<\/svg>/);
        assert.ok(originalSvg, "The complete original glyph renders an SVG");
        assert.ok(fallbackHtml.includes(originalSvg[0]));
      }
    }
  }
});
