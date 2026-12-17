import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import test from "node:test";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
const ts = createRequire(import.meta.url)("typescript");

const pinnedMapping = [
  ["saveAs", "save-as"],
  ["securityReport", "security-report"],
  ["similarPasswords", "similar-passwords"],
  ["hibpCheck", "hibp-check"],
  ["importMenu", "import"],
  ["exportMenu", "export"],
  ["expiredEntries", "expired-entries"],
  ["clearHistory", "clear-history"],
  ["dbSettings", "db-settings"],
  ["appSettings", "settings"],
];
const toolbarItems = (value = false, extra = {}) => ({
  ...Object.fromEntries(pinnedMapping.map(([key]) => [key, value])),
  toggleDetail: value,
  ...extra,
});
const topIds = [
  "search",
  "view",
  "save-as",
  "save-to-remote",
  "security-report",
  "similar-passwords",
  "hibp-check",
  "expired-entries",
  "large-entries",
  "database-changes",
  "import",
  "export",
  "clear-history",
  "custom-icons",
  "database-maintenance",
  "lock",
  "db-settings",
  "settings",
];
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
const menu = (extra = {}) =>
  buildToolbarMenuItems({ locale: "en", detailVisible: false, busy: false, ...extra });

function pathsFor(items, id, ancestry = []) {
  return items.flatMap((item) => {
    const path = [...ancestry, item.id];
    const match = item.id === id ? [{ item, path }] : [];
    return [...match, ...pathsFor(item.children ?? [], id, path)];
  });
}

function detailLeaf(items) {
  const parents = pathsFor(items, "view");
  assert.equal(parents.length, 1, "Exactly one View parent survives toolbar filtering");
  assert.deepEqual(parents[0].path, ["view"]);
  assert.notEqual(parents[0].item.disabled, true);
  const matches = pathsFor(items, "toggle-detail");
  assert.equal(matches.length, 1, "Exactly one detail action in the complete actual menu");
  assert.deepEqual(matches[0].path, ["view", "toggle-detail"]);
  assert.equal(matches[0].item.children, undefined, "Detail action is a terminal View leaf");
  assert.deepEqual(
    parents[0].item.children.map((item) => item.id),
    viewIds,
  );
  return matches[0].item;
}

test("detail leaf reflects saved preference across locale, transient visibility and guards", () => {
  for (const locale of ["en", "zh-CN"]) {
    for (const showDetailOnSelect of [undefined, false, true]) {
      for (const detailVisible of [false, true]) {
        for (const busy of [false, true]) {
          for (const canSetDetailVisibility of [undefined, false, true]) {
            const leaf = detailLeaf(
              menu({ locale, showDetailOnSelect, detailVisible, busy, canSetDetailVisibility }),
            );
            const expected = showDetailOnSelect ?? true;
            assert.equal(leaf.label, locale === "en" ? "Show detail pane" : "显示详情面板");
            assert.equal(leaf.checked, expected);
            assert.equal(leaf.icon, expected ? "check" : "eye");
            assert.equal(leaf.disabled, busy || !canSetDetailVisibility);
          }
        }
      }
    }
  }
});

test("detail defaults retain checked preference and safe unavailable capability", () => {
  for (const detailVisible of [false, true]) {
    const leaf = detailLeaf(menu({ detailVisible }));
    assert.equal(leaf.checked, true);
    assert.equal(leaf.icon, "check");
    assert.equal(leaf.disabled, true);
    const enabled = detailLeaf(menu({ detailVisible, canSetDetailVisibility: true }));
    assert.equal(enabled.checked, true);
    assert.equal(enabled.disabled, false);
  }
});

test("View detail action survives absent, individual and fully pinned toolbar choices", () => {
  const choices = [
    undefined,
    toolbarItems(),
    toolbarItems(false, { toggleDetail: true }),
    toolbarItems(true),
    toolbarItems(true, { toggleDetail: false }),
    ...pinnedMapping.map(([key]) => toolbarItems(false, { [key]: true })),
  ];
  for (const pins of choices) {
    for (const showDetailOnSelect of [false, true]) {
      const items = menu({
        toolbarItems: pins,
        showDetailOnSelect,
        detailVisible: !showDetailOnSelect,
        canSetDetailVisibility: true,
      });
      const leaf = detailLeaf(items);
      assert.equal(leaf.disabled, false);
      assert.equal(leaf.checked, showDetailOnSelect);
      assert.deepEqual(
        items.map((item) => item.id),
        topIds.filter((id) => !pinnedMapping.some(([key, menuId]) => menuId === id && pins?.[key])),
      );
    }
  }
});

test("toolbar order input never re-ranks canonical overflow groups or hidden anchors", () => {
  const forward = [
    "appSettings",
    "securityReport",
    "toggleDetail",
    "similarPasswords",
    "hibpCheck",
    "importMenu",
    "exportMenu",
    "expiredEntries",
    "clearHistory",
    "dbSettings",
  ];
  const separatorIds = (items) =>
    items.filter((item) => item.separatorBefore).map((item) => item.id);
  const cases = [undefined, [], forward, [...forward].reverse(), ["toggleDetail", "unknown"]];
  for (const order of cases) {
    for (const toggleDetail of [false, true]) {
      const items = menu({
        toolbarItems: toolbarItems(false, { toggleDetail }),
        toolbarOrder: order,
      });
      assert.deepEqual(
        items.map((item) => item.id),
        topIds,
      );
      assert.deepEqual(separatorIds(items), [
        "save-as",
        "security-report",
        "import",
        "clear-history",
        "lock",
      ]);
      detailLeaf(items);
      const folded = menu({
        toolbarItems: toolbarItems(false, { toggleDetail }),
        toolbarOrder: order,
        showToolbar: false,
      });
      assert.deepEqual(
        folded.map((item) => item.id),
        [...topIds.slice(0, 2), "toolbar-new-entry", "toolbar-save", ...topIds.slice(2)],
      );
      assert.deepEqual(separatorIds(folded), [
        "toolbar-new-entry",
        "security-report",
        "import",
        "clear-history",
        "lock",
      ]);
      detailLeaf(folded);
      const withoutPins = menu({ toolbarOrder: order });
      assert.deepEqual(
        withoutPins.map((item) => item.id),
        topIds,
      );
      assert.deepEqual(separatorIds(withoutPins), [
        "save-as",
        "security-report",
        "import",
        "clear-history",
        "lock",
      ]);
      detailLeaf(withoutPins);
      const allPinned = menu({
        toolbarItems: toolbarItems(true, { toggleDetail }),
        toolbarOrder: order,
      });
      assert.deepEqual(
        allPinned.map((item) => item.id),
        [
          "search",
          "view",
          "save-to-remote",
          "large-entries",
          "database-changes",
          "custom-icons",
          "database-maintenance",
          "lock",
        ],
      );
      assert.deepEqual(separatorIds(allPinned), [
        "save-to-remote",
        "large-entries",
        "custom-icons",
        "lock",
      ]);
      detailLeaf(allPinned);
    }
  }
});

const source = readFileSync(new URL("../src/lib/utils/menu-items.ts", import.meta.url), "utf8");
const ast = ts.createSourceFile(
  "menu-items.ts",
  source,
  ts.ScriptTarget.Latest,
  true,
  ts.ScriptKind.TS,
);

function named(nodes, predicate, name) {
  const matches = nodes.filter((node) => predicate(node) && node.name?.getText(ast) === name);
  assert.equal(matches.length, 1, `Unique complete source declaration: ${name}`);
  return matches[0];
}

function property(object, name) {
  return named(object.properties, ts.isPropertyAssignment, name);
}

function literalId(object) {
  if (!ts.isObjectLiteralExpression(object)) return null;
  const id = object.properties.find(
    (node) => ts.isPropertyAssignment(node) && node.name.getText(ast) === "id",
  )?.initializer;
  return id && ts.isStringLiteral(id) ? id.text : null;
}

test("actual builder source declares the compatible API and one direct View detail leaf", () => {
  assert.deepEqual(ast.parseDiagnostics, [], "Complete actual menu source parses without omission");
  const builder = named(ast.statements, ts.isFunctionDeclaration, "buildToolbarMenuItems");
  assert.ok(builder.modifiers.some((node) => node.kind === ts.SyntaxKind.ExportKeyword));
  assert.equal(builder.parameters.length, 1);
  const binding = builder.parameters[0].name;
  assert.ok(ts.isObjectBindingPattern(binding));
  const pref = named(binding.elements, ts.isBindingElement, "showDetailOnSelect");
  assert.equal(pref.initializer.kind, ts.SyntaxKind.TrueKeyword);
  const capability = named(binding.elements, ts.isBindingElement, "canSetDetailVisibility");
  assert.equal(capability.initializer.kind, ts.SyntaxKind.FalseKeyword);
  assert.equal(
    binding.elements.some((node) => node.name.getText(ast) === "detailVisible"),
    false,
  );
  const input = named(ast.statements, ts.isTypeAliasDeclaration, "ToolbarMenuInput");
  assert.ok(ts.isTypeLiteralNode(input.type));
  for (const name of ["showDetailOnSelect", "canSetDetailVisibility", "detailVisible"]) {
    const member = named(input.type.members, ts.isPropertySignature, name);
    assert.equal(member.type.kind, ts.SyntaxKind.BooleanKeyword);
    assert.equal(Boolean(member.questionToken), name !== "detailVisible");
  }
  const declarations = builder.body.statements
    .filter(ts.isVariableStatement)
    .flatMap((node) => [...node.declarationList.declarations]);
  const all = named(declarations, ts.isVariableDeclaration, "all").initializer;
  assert.ok(ts.isArrayLiteralExpression(all));
  assert.deepEqual(all.elements.filter(ts.isObjectLiteralExpression).map(literalId), topIds);
  const spreads = all.elements.filter(ts.isSpreadElement);
  assert.equal(spreads.length, 1, "Only the folded-toolbar actions are conditional");
  const condition = spreads[0].expression;
  assert.ok(ts.isParenthesizedExpression(condition));
  assert.ok(ts.isConditionalExpression(condition.expression));
  const folded = condition.expression;
  assert.equal(folded.condition.getText(ast), "!showToolbar");
  assert.ok(ts.isArrayLiteralExpression(folded.whenTrue));
  assert.deepEqual(folded.whenTrue.elements.map(literalId), ["toolbar-new-entry", "toolbar-save"]);
  assert.ok(ts.isArrayLiteralExpression(folded.whenFalse));
  assert.equal(folded.whenFalse.elements.length, 0);
  const views = all.elements.filter((node) => literalId(node) === "view");
  assert.equal(views.length, 1);
  const children = property(views[0], "children").initializer;
  assert.ok(ts.isArrayLiteralExpression(children));
  assert.deepEqual(children.elements.map(literalId), viewIds);
  const leaves = children.elements.filter((node) => literalId(node) === "toggle-detail");
  assert.equal(leaves.length, 1);
  const allDetailObjects = [];
  const visit = (node) => {
    if (ts.isObjectLiteralExpression(node) && literalId(node) === "toggle-detail") {
      allDetailObjects.push(node);
    }
    ts.forEachChild(node, visit);
  };
  visit(builder.body);
  assert.deepEqual(allDetailObjects, leaves, "No second or nested duplicate action in source");
  const leaf = leaves[0];
  const label = property(leaf, "label").initializer;
  assert.ok(ts.isCallExpression(label));
  assert.equal(label.expression.getText(ast), "t");
  assert.equal(label.arguments.length, 2);
  assert.equal(label.arguments[0].getText(ast), "locale");
  assert.equal(label.arguments[1].text, "menu.showDetail");
  assert.equal(property(leaf, "checked").initializer.getText(ast), "showDetailOnSelect");
  assert.equal(
    leaf.properties.some((node) => node.name?.getText(ast) === "children"),
    false,
  );
});
