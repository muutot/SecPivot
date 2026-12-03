import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { buildEntryMenuItems, buildToolbarMenuItems } =
  await import("../src/lib/utils/menu-items.ts");
const entry = { username: "", password: "", url: "", favorite: false };
const find = (items, id) => items.filter((item) => item.id === id);
test("compact entry rearrange cascade has six direct actions and conservative optional defaults", () => {
  for (const locale of ["en", "zh-CN"])
    for (const selectedCount of [1, 8]) {
      const items = buildEntryMenuItems({ entry, selectedCount, isDesktop: true, locale }),
        parents = find(items, "entry-rearrange");
      assert.equal(parents.length, 1);
      assert.equal(parents[0].disabled, true);
      assert.deepEqual(
        parents[0].children.map((item) => item.id),
        [
          "entry-reorder-top",
          "entry-reorder-up",
          "entry-reorder-down",
          "entry-reorder-bottom",
          "entry-move-previous-parent",
          "entry-move-to-group",
        ],
      );
      assert(parents[0].children.every((item) => item.disabled));
      assert.equal(
        items.some((item) => /^entry-reorder-|^entry-move-/.test(item.id)),
        false,
      );
      assert.equal(parents[0].children[4].separatorBefore, true);
      assert.equal(parents[0].children[5].children, undefined);
    }
});
test("entry rearrange availability keeps previous move target and all four directions independently gated", () => {
  for (const isDesktop of [false, true])
    for (const canReorderEntries of [false, true])
      for (const canMovePreviousParent of [false, true])
        for (const canMoveToGroup of [false, true]) {
          const parent = find(
            buildEntryMenuItems({
              entry,
              selectedCount: 3,
              isDesktop,
              locale: "en",
              canReorderEntries,
              entryReorderAvailable: new Set(["up", "bottom"]),
              canMovePreviousParent,
              canMoveToGroup,
            }),
            "entry-rearrange",
          )[0];
          for (const item of parent.children) {
            const available =
              item.id === "entry-move-previous-parent"
                ? canMovePreviousParent
                : item.id === "entry-move-to-group"
                  ? canMoveToGroup
                  : canReorderEntries &&
                    ["entry-reorder-up", "entry-reorder-bottom"].includes(item.id);
            assert.equal(item.disabled, !(isDesktop && available), item.id);
          }
          assert.equal(
            parent.disabled,
            parent.children.every((item) => item.disabled),
          );
        }
});
test("toolbar fixed parent navigation and saved order stay inside existing Search and View cascades", () => {
  for (const locale of ["en", "zh-CN"])
    for (const busy of [false, true])
      for (const canSearch of [false, true])
        for (const canLocateEntryParent of [false, true])
          for (const canSetEntryOrder of [false, true])
            for (const databaseOrder of [false, true]) {
              const items = buildToolbarMenuItems({
                detailVisible: true,
                busy,
                locale,
                canSearch,
                canLocateEntryParent,
                canSetEntryOrder,
                databaseOrder,
              });
              const search = find(items, "search"),
                view = find(items, "view");
              assert.equal(search.length, 1);
              assert.equal(view.length, 1);
              const locate = find(search[0].children, "locate-entry-parent"),
                order = find(view[0].children, "toggle-database-order");
              assert.equal(locate.length, 1);
              assert.equal(order.length, 1);
              assert.equal(locate[0].disabled, !canSearch || busy || !canLocateEntryParent);
              assert.equal(locate[0].children, undefined);
              assert.equal(order[0].disabled, !canSetEntryOrder || busy);
              assert.equal(order[0].checked, databaseOrder);
              assert.equal(
                items.some((item) =>
                  ["locate-entry-parent", "toggle-database-order"].includes(item.id),
                ),
                false,
              );
            }
});

import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import ts from "typescript";
function exportGuard(component, name) {
  const source = readFileSync("src/lib/components/" + component + ".svelte", "utf8").match(
      /<script lang="ts">([^]*?)<\/script>/,
    )[1],
    ast = ts.createSourceFile("component.ts", source, ts.ScriptTarget.Latest, true),
    nodes = ast.statements.filter((n) => ts.isFunctionDeclaration(n) && n.name?.text === name);
  assert.equal(nodes.length, 1);
  return ts.transpileModule(nodes[0].getText(ast) + "\nexports=" + name + ";", {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
  }).outputText;
}
test("node and root export guards require supported direct leaf parent capability callback and current source", () => {
  for (const [component, name] of [
    ["GroupNode", "canOpenGroupExport"],
    ["GroupTree", "canOpenRootExport"],
  ])
    for (const kind of [
      "parent",
      "leaf",
      "nested",
      "missing",
      "callback",
      "desktop",
      "mobile",
      "source",
      "format",
      "none",
    ]) {
      if (component === "GroupTree" && kind === "source") continue;
      const leaf = { id: "export-xml", disabled: false },
        parent = { id: "export", disabled: false, children: [leaf] },
        items = [parent],
        c = {
          exports: null,
          onexport: () => {},
          exportSourceRoot: {},
          isTauriRuntime: () => kind !== "desktop",
          isMobile: () => kind === "mobile",
          rootMenuItems: items,
        };
      if (kind === "parent") parent.disabled = true;
      if (kind === "leaf") leaf.disabled = true;
      if (kind === "nested") leaf.children = [{ id: "fake" }];
      if (kind === "missing") parent.children = [];
      if (kind === "callback") c.onexport = undefined;
      if (kind === "source") c.exportSourceRoot = null;
      runInNewContext(exportGuard(component, name), c);
      assert.equal(
        c.exports(kind === "format" ? "export-csv" : "export-xml", items),
        kind === "none",
        component + "/" + kind,
      );
    }
});
