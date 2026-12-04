import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import test from "node:test";
import { runInNewContext } from "node:vm";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
const { alwaysOnTopMenuAction } = await import("../src/lib/utils/window-view-menu.ts");
const ts = createRequire(import.meta.url)("typescript");
const menu = (extra = {}) =>
  buildToolbarMenuItems({
    locale: "en",
    detailVisible: false,
    busy: false,
    canSetAlwaysOnTop: true,
    alwaysOnTop: false,
    ...extra,
  });

test("localized View topmost leaf reflects current preference and desktop availability", () => {
  for (const locale of ["en", "zh-CN"]) {
    for (const alwaysOnTop of [false, true]) {
      for (const busy of [false, true]) {
        for (const canSetAlwaysOnTop of [false, true]) {
          const items = menu({ locale, alwaysOnTop, busy, canSetAlwaysOnTop });
          const parents = items.filter((item) => item.id === "view");
          assert.equal(parents.length, 1);
          const leaves = parents[0].children.filter((item) => item.id === "toggle-always-on-top");
          assert.equal(leaves.length, 1);
          const leaf = leaves[0];
          assert.equal(leaf.checked, alwaysOnTop);
          assert.equal(leaf.disabled, busy || !canSetAlwaysOnTop);
          assert.equal(leaf.label, locale === "en" ? "Always on top" : "窗口始终置顶");
          assert.equal(alwaysOnTopMenuAction(items, leaf.id), leaf.disabled ? null : !alwaysOnTop);
        }
      }
    }
  }
  const safeDefault = buildToolbarMenuItems({ locale: "en", detailVisible: false, busy: false });
  assert.equal(alwaysOnTopMenuAction(safeDefault, "toggle-always-on-top"), null);
});

test("topmost authorization rejects unrelated, missing, duplicate, disabled and malformed leaves", () => {
  for (const id of ["view", "always-on-top", "toggle-always-on-top-extra", ""]) {
    assert.equal(alwaysOnTopMenuAction(menu(), id), null);
  }
  for (const level of [0, 1]) {
    for (const kind of ["missing", "duplicate", "disabled"]) {
      const tree = menu().filter((item) => item.id === "view");
      const list = level === 0 ? tree : tree[0].children;
      const id = level === 0 ? "view" : "toggle-always-on-top";
      const target = list.find((item) => item.id === id);
      if (kind === "missing") list.splice(list.indexOf(target), 1);
      if (kind === "duplicate") list.push(structuredClone(target));
      if (kind === "disabled") target.disabled = true;
      assert.equal(alwaysOnTopMenuAction(tree, "toggle-always-on-top"), null, `${level}/${kind}`);
    }
  }
  for (const patch of [
    { children: [{ id: "forged" }] },
    { checked: undefined },
    { checked: "true" },
  ]) {
    const tree = menu().filter((item) => item.id === "view");
    Object.assign(
      tree[0].children.find((item) => item.id === "toggle-always-on-top"),
      patch,
    );
    assert.equal(alwaysOnTopMenuAction(tree, "toggle-always-on-top"), null);
  }
});

const page = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
const script = page.match(/<script lang="ts">([^]*?)<\/script>/)[1];
const ast = ts.createSourceFile("page.ts", script, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
const handlers = ast.statements.filter(
  (node) => ts.isFunctionDeclaration(node) && node.name?.text === "handleToolbarMenuAction",
);
assert.equal(handlers.length, 1, "Unique complete actual Page dispatcher");
const compiled = ts.transpileModule(`${handlers[0].getText(ast)}\nhandleToolbarMenuAction;`, {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;

function fixture(overrides = {}) {
  const calls = [];
  const settings = { general: { language: "en", alwaysOnTop: false } };
  const context = {
    settings,
    currentVault: null,
    busy: false,
    $fileReloadApplying: false,
    isTauriRuntime: () => true,
    isMobile: () => false,
    isFileReloadBlocked: () => false,
    isVaultClosePending: () => false,
    isCommandSurfaceOpen: () => false,
    layout: { detailVisible: false },
    buildToolbarMenuItems,
    alwaysOnTopMenuAction,
    appSettings: {
      updateGeneral: (key, value) => {
        calls.push([key, value]);
        settings.general[key] = value;
      },
    },
    ...overrides,
  };
  return { calls, context, run: runInNewContext(compiled, context) };
}

test("complete Page topmost dispatch uses the latest preference and works independently of vault writes", () => {
  for (const currentVault of [null, { readOnly: true }, { readOnly: false }]) {
    const f = fixture({ currentVault });
    f.run("toggle-always-on-top");
    assert.deepEqual(f.calls, [["alwaysOnTop", true]]);
    f.run("toggle-always-on-top");
    assert.deepEqual(f.calls, [
      ["alwaysOnTop", true],
      ["alwaysOnTop", false],
    ]);
    f.context.settings.general.alwaysOnTop = true;
    f.run("toggle-always-on-top");
    assert.deepEqual(f.calls[2], ["alwaysOnTop", false]);
  }
});

test("complete Page topmost dispatch refuses browser, mobile, busy, reload, close, modal and forged menus", () => {
  for (const overrides of [
    { isTauriRuntime: () => false },
    { isMobile: () => true },
    { busy: true },
    { $fileReloadApplying: true },
    { isFileReloadBlocked: () => true },
    { isVaultClosePending: () => true },
    { isCommandSurfaceOpen: () => true },
    { buildToolbarMenuItems: () => menu({ canSetAlwaysOnTop: false }) },
    { buildToolbarMenuItems: () => menu({ busy: true }) },
    { buildToolbarMenuItems: () => [] },
  ]) {
    const f = fixture(overrides);
    f.run("toggle-always-on-top");
    assert.deepEqual(f.calls, []);
  }
});
