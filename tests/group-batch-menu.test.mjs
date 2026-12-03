import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const search = await import("../src/lib/utils/group-search-menu.ts");
const reorder = await import("../src/lib/utils/group-reorder.ts");
const expansion = await import("../src/lib/utils/group-expansion.ts");
const profiles = await import("../src/lib/utils/search-profiles.ts");
function functions(component, names) {
  const source = readFileSync(`src/lib/components/${component}.svelte`, "utf8").match(
    /<script lang="ts">([^]*?)<\/script>/,
  )[1];
  const ast = ts.createSourceFile(component + ".ts", source, ts.ScriptTarget.Latest, true);
  const bodies = names.map((name) => {
    const matches = ast.statements.filter(
      (n) => ts.isFunctionDeclaration(n) && n.name?.text === name,
    );
    assert.equal(matches.length, 1, name);
    return matches[0].getText(ast);
  });
  return ts.transpileModule(bodies.join("\n") + "\nexports={" + names.join(",") + "};", {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
  }).outputText;
}
const nodeCode = functions("GroupNode", [
  "canOpenGroupSearch",
  "canOpenGroupExport",
  "handleMenuAction",
]);
const rootCode = functions("GroupTree", [
  "canOpenRootSearch",
  "canOpenRootExport",
  "rootMenuAction",
]);
function fixture(kind) {
  const root = { uuid: "root", name: "root", parentUuid: null, children: [], entries: [] },
    group = { uuid: "invoked", name: "invoked", parentUuid: "root", children: [], entries: [] };
  root.children = [group];
  const saved = [{ name: 'case/"|:😀', query: { text: "synthetic" } }],
    context = search.buildGroupSearchContext(root, saved, "en", true),
    id = profiles.searchProfileAction(saved[0].name, "findGroup");
  const leaf = { id, disabled: false },
    profile = {
      id: `group-search-profile:${JSON.stringify(saved[0].name)}`,
      disabled: false,
      children: [leaf],
    },
    parent = { id: "search-profiles", disabled: false, children: [profile] },
    items = [parent, { id: "find-in-group", disabled: false }];
  const c = {
    exports: {},
    root,
    group,
    readOnly: true,
    isBin: false,
    inRecycleBin: false,
    sessionId: "synthetic",
    searchContext: context,
    exportSourceRoot: root,
    reorderContext: reorder.buildGroupReorderContext(root),
    expansionContext: expansion.buildGroupExpansionContext(root),
    menuOwner: {},
    rootMenuOwner: {},
    calls: [],
    canOpenGroupProperty: () => false,
    canOpenGroupExpansion: () => false,
    onexport: undefined,
    isTauriRuntime: () => true,
    isMobile: () => false,
    resolveGroupSearchAction: search.resolveGroupSearchAction,
    resolveGroupExpansionAction: expansion.resolveGroupExpansionAction,
    resolveGroupReorderAction: reorder.resolveGroupReorderAction,
    resolveGroupSortAction: reorder.resolveGroupSortAction,
    rootMenuItems: items,
    displayedMenuItems: items,
  };
  c.onsearch = (...args) => c.calls.push(args);
  c.$activeContextMenu = kind === "root" ? c.rootMenuOwner : c.menuOwner;
  c.menu = {
    group,
    readOnly: true,
    reorderContext: c.reorderContext,
    sourceRoot: root,
    expansionContext: c.expansionContext,
    expansionSourceRoot: root,
    searchContext: context,
    searchSourceRoot: root,
    exportSourceRoot: root,
  };
  c.rootMenu = {
    root,
    sessionId: c.sessionId,
    readOnly: true,
    reorderContext: c.reorderContext,
    expansionContext: c.expansionContext,
    expansionSourceRoot: root,
    searchContext: context,
    searchSourceRoot: root,
    exportSourceRoot: root,
  };
  c.closeMenu = () => {
    c.menu = null;
    c.$activeContextMenu = null;
  };
  c.closeRootMenu = () => {
    c.rootMenu = null;
    c.$activeContextMenu = null;
  };
  runInNewContext(kind === "root" ? rootCode : nodeCode, c);
  return {
    c,
    id,
    parent,
    profile,
    leaf,
    items,
    kind,
    allow: (action) =>
      kind === "root"
        ? c.exports.canOpenRootSearch(action)
        : c.exports.canOpenGroupSearch(action, items),
    dispatch: (action) =>
      kind === "root" ? c.exports.rootMenuAction(action) : c.exports.handleMenuAction(action),
  };
}
test("complete node and root search authorization requires the exact enabled profile hierarchy", () => {
  for (const kind of ["node", "root"])
    for (const change of [
      "parent",
      "profile",
      "leaf",
      "nested",
      "missing",
      "misplaced",
      "callback",
      "forged",
      "none",
    ]) {
      const f = fixture(kind);
      let id = f.id;
      if (change === "parent") f.parent.disabled = true;
      if (change === "profile") f.profile.disabled = true;
      if (change === "leaf") f.leaf.disabled = true;
      if (change === "nested") f.leaf.children = [{ id: "other" }];
      if (change === "missing") f.parent.children = [];
      if (change === "misplaced") {
        f.items.push(f.leaf);
        f.profile.children = [];
      }
      if (change === "callback") f.c.onsearch = undefined;
      if (change === "forged") id += "/child";
      assert.equal(f.allow(id), change === "none", `${kind}/${change}`);
      if (change !== "forged") {
        f.dispatch(id);
        assert.equal(f.c.calls.length, Number(change === "none"), `${kind}/${change}`);
      }
    }
});
test("independent readonly Find must remain an exact enabled top-level leaf", () => {
  for (const kind of ["node", "root"])
    for (const change of ["disabled", "children", "missing", "none"]) {
      const f = fixture(kind),
        leaf = f.items[1];
      if (change === "disabled") leaf.disabled = true;
      if (change === "children") leaf.children = [{ id: "other" }];
      if (change === "missing") f.items.splice(1, 1);
      assert.equal(f.allow("find-in-group"), change === "none");
      f.dispatch("find-in-group");
      assert.equal(f.c.calls.length, Number(change === "none"));
    }
});
test("complete dispatch rejects source replacement and ownership loss before reactive cleanup", () => {
  for (const kind of ["node", "root"])
    for (const change of [
      "owner",
      "source",
      "search",
      "expansion",
      "reorder",
      "export-source",
      "readonly",
      "session",
      "none",
    ]) {
      if (kind === "node" && change === "session") continue;
      const f = fixture(kind),
        c = f.c;
      if (change === "owner") c.$activeContextMenu = {};
      if (change === "source") {
        if (kind === "root") c.root = { ...c.root };
        else c.group = { ...c.group };
      }
      if (change === "search") c.searchContext = { ...c.searchContext };
      if (change === "expansion") c.expansionContext = { ...c.expansionContext };
      if (change === "reorder") c.reorderContext = { ...c.reorderContext };
      if (change === "export-source") {
        if (kind === "root") c.rootMenu.exportSourceRoot = { ...c.root };
        else c.exportSourceRoot = { ...c.root };
      }
      if (change === "readonly") c.readOnly = false;
      if (change === "session") c.sessionId = "other";
      f.dispatch(f.id);
      assert.equal(c.calls.length, Number(change === "none"), `${kind}/${change}`);
      if (change === "none") {
        assert.equal(c.calls[0][0], kind === "root" ? "root" : "invoked");
        assert.equal(c.calls[0][2], c.searchContext);
      }
    }
});
