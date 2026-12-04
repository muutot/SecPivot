import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import test from "node:test";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
const ts = createRequire(import.meta.url)("typescript");
const viewIds = [
  "change-language",
  "toggle-toolbar",
  "toggle-detail",
  "detail-position",
  "toggle-always-on-top",
  "configure-columns",
  "entry-sorting",
  "list-grouping",
  "toggle-subgroup-entries",
  "toggle-hide-passwords",
  "toggle-database-order",
];
const dividerIds = [
  "toggle-toolbar",
  "toggle-always-on-top",
  "configure-columns",
  "toggle-subgroup-entries",
  "toggle-hide-passwords",
];
const pinKeys = [
  "saveAs",
  "toggleDetail",
  "securityReport",
  "similarPasswords",
  "hibpCheck",
  "importMenu",
  "exportMenu",
  "expiredEntries",
  "clearHistory",
  "dbSettings",
  "appSettings",
];
const pins = (value) => Object.fromEntries(pinKeys.map((key) => [key, value]));
const menu = (extra = {}) =>
  buildToolbarMenuItems({ locale: "en", detailVisible: false, busy: false, ...extra });

function paths(items, id, ancestors = []) {
  return items.flatMap((item) => {
    const path = [...ancestors, item.id];
    return [...(item.id === id ? [{ item, path }] : []), ...paths(item.children ?? [], id, path)];
  });
}

function view(items) {
  const branches = paths(items, "view");
  assert.equal(branches.length, 1);
  assert.deepEqual(branches[0].path, ["view"]);
  assert.equal(branches[0].item.disabled, undefined);
  const children = branches[0].item.children;
  assert.deepEqual(
    children.map((item) => item.id),
    viewIds,
  );
  assert.deepEqual(
    children.filter((item) => item.separatorBefore).map((item) => item.id),
    dividerIds,
  );
  for (const item of children) {
    assert.equal(item.separatorBefore, dividerIds.includes(item.id) ? true : undefined);
    const matches = paths(items, item.id);
    assert.equal(matches.length, 1);
    assert.deepEqual(matches[0].path, ["view", item.id]);
  }
  return Object.fromEntries(children.map((item) => [item.id, item]));
}

test("View groups survive both locales and toolbar overflow modes", () => {
  const configurations = [
    {},
    { showToolbar: false, toolbarItems: pins(false) },
    { showToolbar: true, toolbarItems: pins(true), toolbarOrder: [...pinKeys].reverse() },
    {
      showToolbar: false,
      toolbarItems: { ...pins(false), toggleDetail: true, appSettings: true },
      toolbarOrder: ["toggleDetail", "unknown", "appSettings"],
    },
  ];
  for (const locale of ["en", "zh-CN"]) {
    for (const busy of [false, true]) {
      for (const configuration of configurations) {
        const items = menu({ locale, busy, ...configuration });
        view(items);
        assert.equal(
          paths(items, "toolbar-new-entry").length,
          configuration.showToolbar === false ? 1 : 0,
        );
        assert.equal(
          paths(items, "toolbar-save").length,
          configuration.showToolbar === false ? 1 : 0,
        );
      }
    }
  }
});

test("grouping changes preserve checks, capability guards and complete nested choices", () => {
  const preferences = [
    {},
    {
      showToolbar: false,
      showDetailOnSelect: false,
      detailVisible: true,
      detailPanePosition: "bottom",
      alwaysOnTop: true,
      hidePasswordsMain: false,
      showEntriesOfSubGroups: true,
      listGrouping: "on",
      databaseOrder: true,
    },
    { showDetailOnSelect: true, detailVisible: false, listGrouping: "off" },
  ];
  for (const locale of ["en", "zh-CN"]) {
    for (const busy of [false, true]) {
      for (const capability of [undefined, false, true]) {
        for (const preference of preferences) {
          for (const columns of [[{ id: "title", label: "Title" }], []]) {
            const entrySortMenu = {
              columns,
              column: "title",
              direction: "asc",
              enabled: !!capability,
            };
            const nodes = view(
              menu({
                locale,
                busy,
                ...preference,
                canChangeLanguage: capability,
                canSetToolbarVisibility: capability,
                canSetDetailVisibility: capability,
                canChangeDetailPosition: capability,
                canSetAlwaysOnTop: capability,
                canConfigureColumns: capability,
                canShowPasswords: capability,
                canSetEntryOrder: capability,
                entrySortMenu,
              }),
            );
            const disabled = busy || !capability;
            const checks = [
              ["toggle-toolbar", preference.showToolbar ?? true, disabled],
              ["toggle-detail", preference.showDetailOnSelect ?? true, disabled],
              ["toggle-always-on-top", preference.alwaysOnTop ?? false, disabled],
              ["toggle-subgroup-entries", preference.showEntriesOfSubGroups ?? false, undefined],
              ["toggle-hide-passwords", preference.hidePasswordsMain ?? true, !capability],
              ["toggle-database-order", preference.databaseOrder ?? false, disabled],
            ];
            for (const [id, checked, unavailable] of checks) {
              assert.equal(nodes[id].checked, checked, id);
              assert.equal(nodes[id].disabled, unavailable, id);
              assert.equal(nodes[id].children, undefined, id);
            }
            assert.equal(nodes["configure-columns"].disabled, disabled);
            assert.equal(nodes["change-language"].disabled, disabled);
            assert.equal(nodes["detail-position"].disabled, disabled);
            for (const [parent, choices, selected] of [
              ["change-language", ["zh-CN", "en"], locale],
              ["detail-position", ["right", "bottom"], preference.detailPanePosition ?? "right"],
              ["list-grouping", ["auto", "on", "off"], preference.listGrouping ?? "auto"],
            ]) {
              const prefix = parent === "change-language" ? "view-language" : parent;
              assert.deepEqual(
                nodes[parent].children.map((item) => item.id),
                choices.map((id) => `${prefix}-${id}`),
              );
              for (const [index, leaf] of nodes[parent].children.entries()) {
                assert.equal(leaf.checked, choices[index] === selected);
                assert.equal(leaf.disabled, parent === "list-grouping" ? undefined : disabled);
                assert.equal(leaf.children, undefined);
                assert.equal(leaf.separatorBefore, undefined);
              }
            }
            const sorting = nodes["entry-sorting"];
            assert.equal(sorting.disabled, disabled || !columns.length);
            assert.deepEqual(
              sorting.children.map((item) => item.id),
              [
                ...(columns.length ? ['entry-sort-column:"title"'] : []),
                "entry-sort-ascending",
                "entry-sort-descending",
              ],
            );
            for (const leaf of sorting.children) {
              const ascending = leaf.id === "entry-sort-ascending";
              const descending = leaf.id === "entry-sort-descending";
              assert.equal(leaf.checked, !preference.databaseOrder && !descending);
              assert.equal(
                leaf.disabled,
                disabled || ((ascending || descending) && !columns.length),
              );
              assert.equal(leaf.separatorBefore, ascending ? true : descending ? false : undefined);
            }
          }
        }
      }
    }
  }
});

test("complete builder AST retains ordered View groups and state expressions", () => {
  const source = readFileSync(new URL("../src/lib/utils/menu-items.ts", import.meta.url), "utf8");
  const ast = ts.createSourceFile(
    "menu-items.ts",
    source,
    ts.ScriptTarget.Latest,
    true,
    ts.ScriptKind.TS,
  );
  assert.deepEqual(ast.parseDiagnostics, []);
  const named = (nodes, predicate, name) => {
    const matches = nodes.filter((node) => predicate(node) && node.name?.getText(ast) === name);
    assert.equal(matches.length, 1, `Unique complete source declaration: ${name}`);
    return matches[0];
  };
  const property = (object, name) => named(object.properties, ts.isPropertyAssignment, name);
  const id = (object) => {
    if (!ts.isObjectLiteralExpression(object)) return null;
    const identifiers = object.properties.filter(
      (node) => ts.isPropertyAssignment(node) && node.name.getText(ast) === "id",
    );
    assert.ok(identifiers.length <= 1);
    const value = identifiers[0]?.initializer;
    return value && ts.isStringLiteral(value) ? value.text : null;
  };
  const builder = named(ast.statements, ts.isFunctionDeclaration, "buildToolbarMenuItems");
  const variables = builder.body.statements
    .filter(ts.isVariableStatement)
    .flatMap((node) => [...node.declarationList.declarations]);
  const all = named(variables, ts.isVariableDeclaration, "all").initializer;
  assert.ok(ts.isArrayLiteralExpression(all));
  const views = all.elements.filter((node) => id(node) === "view");
  assert.equal(views.length, 1);
  const children = property(views[0], "children").initializer;
  assert.ok(ts.isArrayLiteralExpression(children));
  assert.ok(children.elements.every(ts.isObjectLiteralExpression));
  assert.deepEqual(children.elements.map(id), viewIds);
  const declarations = [];
  const visit = (node) => {
    if (ts.isObjectLiteralExpression(node) && ["view", ...viewIds].includes(id(node))) {
      declarations.push(node);
    }
    ts.forEachChild(node, visit);
  };
  visit(builder.body);
  for (const object of [views[0], ...children.elements]) {
    assert.deepEqual(
      declarations.filter((node) => id(node) === id(object)),
      [object],
    );
  }
  const stateExpressions = [
    ["change-language", null, "busy || !canChangeLanguage"],
    ["toggle-toolbar", "showToolbar", "busy || !canSetToolbarVisibility"],
    ["toggle-detail", "showDetailOnSelect", "busy || !canSetDetailVisibility"],
    ["detail-position", null, "!canChangeDetailPosition || busy"],
    ["toggle-always-on-top", "alwaysOnTop", "!canSetAlwaysOnTop || busy"],
    ["configure-columns", null, "!canConfigureColumns || busy"],
    ["entry-sorting", null, "busy || !entrySortMenu?.enabled || !entrySortMenu.columns.length"],
    ["list-grouping", null, null],
    ["toggle-subgroup-entries", "showEntriesOfSubGroups", null],
    ["toggle-hide-passwords", "hidePasswordsMain", "!canShowPasswords"],
    ["toggle-database-order", "databaseOrder", "!canSetEntryOrder || busy"],
  ];
  for (const [index, object] of children.elements.entries()) {
    const [action, checked, disabled] = stateExpressions[index];
    assert.equal(id(object), action);
    for (const [name, expected] of [
      ["checked", checked],
      ["disabled", disabled],
    ]) {
      const properties = object.properties.filter((node) => node.name?.getText(ast) === name);
      assert.equal(properties.length, expected === null ? 0 : 1);
      if (expected !== null) assert.equal(properties[0].initializer.getText(ast), expected);
    }
    const separators = object.properties.filter(
      (node) => node.name?.getText(ast) === "separatorBefore",
    );
    assert.equal(separators.length, dividerIds.includes(action) ? 1 : 0);
    if (separators.length) assert.equal(separators[0].initializer.kind, ts.SyntaxKind.TrueKeyword);
  }
});
