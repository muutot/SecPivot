import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import test from "node:test";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
const ts = createRequire(import.meta.url)("typescript");
const menu = (extra = {}) =>
  buildToolbarMenuItems({ locale: "en", detailVisible: false, busy: false, ...extra });
const originalViewIds = [
  "toggle-always-on-top",
  "configure-columns",
  "entry-sorting",
  "detail-position",
  "toggle-detail",
  "toggle-toolbar",
  "toggle-hide-passwords",
  "toggle-subgroup-entries",
  "list-grouping",
  "toggle-database-order",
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
const pins = (value) => Object.fromEntries(pinKeys.map((id) => [id, value]));

function paths(items, id, ancestors = []) {
  return items.flatMap((item) => {
    const path = [...ancestors, item.id];
    const match = item.id === id ? [{ item, path }] : [];
    return [...match, ...paths(item.children ?? [], id, path)];
  });
}

function languageBranch(items) {
  const views = paths(items, "view");
  assert.equal(views.length, 1);
  assert.deepEqual(views[0].path, ["view"]);
  const matches = paths(items, "change-language");
  assert.equal(matches.length, 1, "One Change language branch in the complete actual menu");
  assert.deepEqual(matches[0].path, ["view", "change-language"]);
  const branch = matches[0].item;
  assert.equal(views[0].item.children[0], branch, "Language is the first direct View child");
  assert.deepEqual(
    views[0].item.children.slice(1).map((item) => item.id),
    originalViewIds,
  );
  assert.deepEqual(
    branch.children.map((item) => item.id),
    ["view-language-zh-CN", "view-language-en"],
  );
  for (const leaf of branch.children) {
    const occurrences = paths(items, leaf.id);
    assert.equal(occurrences.length, 1);
    assert.deepEqual(occurrences[0].path, ["view", "change-language", leaf.id]);
    assert.equal(leaf.children, undefined, "Fixed language choices are terminal direct leaves");
  }
  return branch;
}

test("both locales show fixed language labels and shared busy/capability availability", () => {
  for (const locale of ["en", "zh-CN"]) {
    for (const busy of [false, true]) {
      for (const canChangeLanguage of [undefined, false, true]) {
        const branch = languageBranch(menu({ locale, busy, canChangeLanguage }));
        assert.equal(branch.label, locale === "en" ? "Change language" : "切换语言");
        assert.equal(branch.icon, "globe");
        assert.equal(branch.disabled, busy || !canChangeLanguage);
        assert.equal(branch.checked, undefined);
        for (const leaf of branch.children) {
          const language = leaf.id === "view-language-zh-CN" ? "zh-CN" : "en";
          assert.equal(leaf.label, language === "zh-CN" ? "中文" : "English");
          assert.equal(leaf.checked, locale === language);
          assert.equal(leaf.icon, locale === language ? "check" : "globe");
          assert.equal(leaf.disabled, busy || !canChangeLanguage);
        }
      }
    }
    const defaultBranch = languageBranch(menu({ locale }));
    assert.equal(defaultBranch.disabled, true);
    assert.ok(defaultBranch.children.every((item) => item.disabled));
    assert.equal(defaultBranch.children.filter((item) => item.checked).length, 1);
  }
});

test("language checks and ancestry survive toolbar and temporary detail preferences", () => {
  for (const locale of ["en", "zh-CN"]) {
    for (const showToolbar of [undefined, false, true]) {
      for (const toolbarItems of [undefined, pins(false), pins(true)]) {
        for (const toolbarOrder of [undefined, [], [...pinKeys].reverse()]) {
          for (const detailVisible of [false, true]) {
            const branch = languageBranch(
              menu({
                locale,
                showToolbar,
                toolbarItems,
                toolbarOrder,
                detailVisible,
                showDetailOnSelect: !detailVisible,
                canChangeLanguage: true,
              }),
            );
            assert.equal(branch.disabled, false);
            assert.ok(branch.children.every((item) => item.disabled === false));
            assert.deepEqual(
              branch.children.filter((item) => item.checked).map((item) => item.id),
              [`view-language-${locale}`],
            );
          }
        }
      }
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
function id(object) {
  if (!ts.isObjectLiteralExpression(object)) return null;
  const value = object.properties.find(
    (node) => ts.isPropertyAssignment(node) && node.name.getText(ast) === "id",
  )?.initializer;
  return value && ts.isStringLiteral(value) ? value.text : null;
}
function unwrapped(node) {
  while (ts.isParenthesizedExpression(node) || ts.isAsExpression(node)) node = node.expression;
  return node;
}

test("complete builder source has one first View branch and a fixed language catalog", () => {
  assert.deepEqual(ast.parseDiagnostics, []);
  const builder = named(ast.statements, ts.isFunctionDeclaration, "buildToolbarMenuItems");
  const input = named(ast.statements, ts.isTypeAliasDeclaration, "ToolbarMenuInput");
  const member = named(input.type.members, ts.isPropertySignature, "canChangeLanguage");
  assert.ok(member.questionToken);
  assert.equal(member.type.kind, ts.SyntaxKind.BooleanKeyword);
  const capability = named(
    builder.parameters[0].name.elements,
    ts.isBindingElement,
    "canChangeLanguage",
  );
  assert.equal(capability.initializer.kind, ts.SyntaxKind.FalseKeyword);
  const variables = builder.body.statements
    .filter(ts.isVariableStatement)
    .flatMap((node) => [...node.declarationList.declarations]);
  const all = named(variables, ts.isVariableDeclaration, "all").initializer;
  assert.ok(ts.isArrayLiteralExpression(all));
  const views = all.elements.filter((node) => id(node) === "view");
  assert.equal(views.length, 1);
  const children = property(views[0], "children").initializer;
  assert.ok(ts.isArrayLiteralExpression(children));
  assert.deepEqual(children.elements.map(id), ["change-language", ...originalViewIds]);
  const branches = [];
  const visit = (node) => {
    if (ts.isObjectLiteralExpression(node) && id(node) === "change-language") branches.push(node);
    ts.forEachChild(node, visit);
  };
  visit(builder.body);
  assert.deepEqual(branches, [children.elements[0]]);
  const label = property(branches[0], "label").initializer;
  assert.ok(ts.isCallExpression(label));
  assert.equal(label.expression.getText(ast), "t");
  assert.equal(label.arguments[0].getText(ast), "locale");
  assert.equal(label.arguments[1].text, "menu.changeLanguage");
  const map = property(branches[0], "children").initializer;
  assert.ok(ts.isCallExpression(map) && ts.isPropertyAccessExpression(map.expression));
  assert.equal(map.expression.name.text, "map");
  const catalog = unwrapped(map.expression.expression);
  assert.ok(ts.isArrayLiteralExpression(catalog));
  assert.ok(catalog.elements.every(ts.isStringLiteral));
  assert.deepEqual(
    catalog.elements.map((node) => node.text),
    ["zh-CN", "en"],
  );
  assert.equal(map.arguments.length, 1);
  const callback = map.arguments[0];
  assert.ok(ts.isArrowFunction(callback));
  assert.equal(callback.parameters.length, 1);
  assert.equal(callback.parameters[0].name.getText(ast), "language");
  const leaf = unwrapped(callback.body);
  assert.ok(ts.isObjectLiteralExpression(leaf));
  const action = property(leaf, "id").initializer;
  assert.ok(ts.isTemplateExpression(action));
  assert.equal(action.head.text, "view-language-");
  assert.equal(action.templateSpans.length, 1);
  assert.equal(action.templateSpans[0].expression.getText(ast), "language");
  assert.equal(action.templateSpans[0].literal.text, "");
  assert.equal(
    leaf.properties.some((node) => node.name?.getText(ast) === "children"),
    false,
  );
});
