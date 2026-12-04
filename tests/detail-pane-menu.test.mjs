import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import test from "node:test";
import { runInNewContext } from "node:vm";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
const { detailPaneMenuAction } = await import("../src/lib/utils/detail-pane-menu.ts");
const require = createRequire(import.meta.url);
const ts = require("typescript");
const menu = (extra = {}) =>
  buildToolbarMenuItems({
    locale: "en",
    detailVisible: false,
    busy: false,
    detailPanePosition: "right",
    canChangeDetailPosition: true,
    ...extra,
  });

test("both localized placement leaves have current checks and shared availability", () => {
  for (const locale of ["en", "zh-CN"]) {
    for (const detailPanePosition of ["right", "bottom"]) {
      for (const busy of [false, true]) {
        for (const canChangeDetailPosition of [false, true]) {
          const views = menu({ locale, detailPanePosition, busy, canChangeDetailPosition }).filter(
            (item) => item.id === "view",
          );
          assert.equal(views.length, 1);
          const branches = views[0].children.filter((item) => item.id === "detail-position");
          assert.equal(branches.length, 1);
          assert.equal(branches[0].disabled, busy || !canChangeDetailPosition);
          assert.deepEqual(
            branches[0].children.map((item) => item.id),
            ["detail-position-right", "detail-position-bottom"],
          );
          for (const leaf of branches[0].children) {
            assert.equal(leaf.disabled, busy || !canChangeDetailPosition);
            assert.equal(leaf.checked, leaf.id === `detail-position-${detailPanePosition}`);
            assert.equal(
              leaf.label,
              locale === "en"
                ? leaf.id.endsWith("right")
                  ? "Right"
                  : "Bottom"
                : leaf.id.endsWith("right")
                  ? "右侧"
                  : "底部",
            );
            assert.equal(
              detailPaneMenuAction(views, leaf.id),
              busy || !canChangeDetailPosition
                ? null
                : leaf.id.endsWith("right")
                  ? "right"
                  : "bottom",
            );
          }
        }
      }
    }
  }
});

test("placement authorization refuses unknown, duplicate, disabled and cascade-only actions", () => {
  for (const id of [
    "view",
    "detail-position",
    "detail-position-top",
    "detail-position-right-extra",
    "right",
    "",
  ]) {
    assert.equal(detailPaneMenuAction(menu(), id), null);
  }
  for (const index of [0, 1, 2]) {
    for (const kind of ["disabled", "duplicate", "missing"]) {
      const tree = menu().filter((item) => item.id === "view");
      const branch = tree[0].children.find((item) => item.id === "detail-position");
      const levels = [tree, tree[0].children, branch.children];
      const id = ["view", "detail-position", "detail-position-bottom"][index];
      const target = levels[index].find((item) => item.id === id);
      if (kind === "disabled") target.disabled = true;
      if (kind === "duplicate") levels[index].push(structuredClone(target));
      if (kind === "missing") levels[index].splice(levels[index].indexOf(target), 1);
      assert.equal(detailPaneMenuAction(tree, "detail-position-bottom"), null, `${index}/${kind}`);
    }
  }
  const tree = menu();
  tree
    .find((item) => item.id === "view")
    .children.find((item) => item.id === "detail-position")
    .children.find((item) => item.id === "detail-position-bottom").children = [
    { id: "forged-child" },
  ];
  assert.equal(detailPaneMenuAction(tree, "detail-position-bottom"), null);
});

const page = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
const script = page.match(/<script lang="ts">([^]*?)<\/script>/)[1];
const ast = ts.createSourceFile("page.ts", script, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
const handlers = ast.statements.filter(
  (node) => ts.isFunctionDeclaration(node) && node.name?.text === "handleToolbarMenuAction",
);
assert.equal(handlers.length, 1, "Unique complete actual toolbar dispatcher");
const body = handlers[0].getText(ast);
const compiled = ts.transpileModule(`${body}\nhandleToolbarMenuAction;`, {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;

function fixture(overrides = {}) {
  const calls = [];
  const context = {
    currentVault: {},
    busy: false,
    $fileReloadApplying: false,
    isFileReloadBlocked: () => false,
    isVaultClosePending: () => false,
    isCommandSurfaceOpen: () => false,
    settings: { general: { detailPanePosition: "right", language: "en" } },
    layout: { detailVisible: false },
    buildToolbarMenuItems,
    detailPaneMenuAction,
    appSettings: { updateGeneral: (...args) => calls.push(args) },
    ...overrides,
  };
  return { calls, run: runInNewContext(compiled, context) };
}

test("complete Page dispatcher changes only admitted placement and keeps repeated choice inert", () => {
  const f = fixture();
  f.run("detail-position-bottom");
  assert.deepEqual(f.calls, [["detailPanePosition", "bottom"]]);
  for (const id of [
    "detail-position-right",
    "detail-position-top",
    "detail-position-right-extra",
  ]) {
    f.run(id);
    assert.equal(f.calls.length, 1);
  }
});

test("complete Page dispatcher refuses busy, closing, reload and modal contexts", () => {
  for (const overrides of [
    { currentVault: null },
    { busy: true },
    { $fileReloadApplying: true },
    { isFileReloadBlocked: () => true },
    { isVaultClosePending: () => true },
    { isCommandSurfaceOpen: () => true },
    { buildToolbarMenuItems: () => menu({ canChangeDetailPosition: false }) },
    { buildToolbarMenuItems: () => menu({ busy: true }) },
  ]) {
    const f = fixture(overrides);
    f.run("detail-position-bottom");
    assert.deepEqual(f.calls, []);
  }
});
