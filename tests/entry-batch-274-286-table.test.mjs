import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { autoEntryGrid } = await import("../src/lib/utils/entry-list-layout.ts");
const source = readFileSync("src/lib/components/EntryTable.svelte", "utf8").match(
    /<script lang="ts">([^]*?)<\/script>/,
  )[1],
  ast = ts.createSourceFile("table.ts", source, ts.ScriptTarget.Latest, true);
const fn = ast.statements.filter(
  (n) => ts.isFunctionDeclaration(n) && n.name?.text === "startColResize",
);
assert.equal(fn.length, 1);
const reset = ast.statements
  .filter(ts.isExpressionStatement)
  .map((n) => n.expression)
  .filter(
    (n) =>
      ts.isCallExpression(n) &&
      n.expression.getText(ast) === "$effect" &&
      n.arguments.length === 1 &&
      ts.isArrowFunction(n.arguments[0]) &&
      ts.isBlock(n.arguments[0].body) &&
      n.arguments[0].getText(ast).includes("void columnLayoutOwner;") &&
      n.arguments[0].body.statements.some(
        (statement) =>
          ts.isExpressionStatement(statement) &&
          ts.isBinaryExpression(statement.expression) &&
          statement.expression.operatorToken.kind === ts.SyntaxKind.EqualsToken &&
          ts.isIdentifier(statement.expression.left) &&
          statement.expression.left.text === "manualGridCols" &&
          statement.expression.right.kind === ts.SyntaxKind.NullKeyword,
      ),
  );
assert.equal(reset.length, 1);
const destroy = ast.statements
  .filter(ts.isExpressionStatement)
  .map((n) => n.expression)
  .filter(
    (n) =>
      ts.isCallExpression(n) &&
      n.expression.getText(ast) === "onDestroy" &&
      n.arguments[0].getText(ast).includes("endColumnGesture?.()"),
  );
assert.equal(destroy.length, 1);
const code = ts.transpileModule(
  fn[0].getText(ast) +
    "\nexports={startColResize,reset:" +
    reset[0].arguments[0].getText(ast) +
    ",destroy:" +
    destroy[0].arguments[0].getText(ast) +
    "};",
  { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } },
).outputText;
function fixture(auto = true, temporary = true) {
  const events = new Map(),
    classes = new Set(),
    captures = new Set(),
    styles = [],
    resized = [];
  const c = {
    exports: {},
    endColumnGesture: null,
    focusGeneration: 1,
    COL_WIDTH_MIN: 30,
    COL_WIDTH_MAX: 400,
    rows: [],
    viewportWidth: 320,
    columnOrder: "title\0modified",
    autoResizeColumns: auto,
    columnLayoutOwner: {},
    narrow: false,
    mobileColumns: true,
    manualGridCols: null,
    visibleCols: [
      { id: "title", width: 190 },
      { id: "modified", width: 190 },
    ],
    autoGridCols: auto ? autoEntryGrid(2, 320) : null,
    renderedGridCols: auto ? autoEntryGrid(2, 320) : "34px 190px 190px 70px",
    saved: 0,
    document: {
      body: { classList: { add: (v) => classes.add(v), remove: (v) => classes.delete(v) } },
    },
    window: {
      addEventListener: (name, fn) => events.set(name, fn),
      removeEventListener: (name, fn) => {
        assert.equal(events.get(name), fn);
        events.delete(name);
      },
    },
    entryTableEl: { style: { setProperty: (name, value) => styles.push([name, value]) } },
  };
  c.oncolumnresize = (id, width) => {
    resized.push([id, width]);
    return temporary ? false : undefined;
  };
  c.onsavelayout = () => c.saved++;
  runInNewContext(code, c);
  const target = {
    parentElement: { getBoundingClientRect: () => ({ width: 107.5 }) },
    setPointerCapture: (id) => captures.add(id),
    hasPointerCapture: (id) => captures.has(id),
    releasePointerCapture: (id) => captures.delete(id),
  };
  const event = {
    preventDefault() {},
    stopPropagation() {},
    currentTarget: target,
    pointerId: 4,
    clientX: 100,
  };
  const emit = (name, x = 100, pointerId = 4) => events.get(name)?.({ pointerId, clientX: x });
  return {
    c,
    events,
    classes,
    captures,
    styles,
    resized,
    start: () => c.exports.startColResize(event, "modified"),
    emit,
  };
}
test("complete temporary and normal resize use rendered or stored width preserve save ownership and clamp", () => {
  for (const auto of [false, true])
    for (const temporary of [false, true])
      for (const delta of [-500, 10, 500]) {
        const f = fixture(auto, temporary);
        f.start();
        f.emit("pointermove", 100 + delta);
        f.emit("pointerup", 100 + delta);
        const expected = Math.min(400, Math.max(30, (auto ? 108 : 190) + delta));
        assert.deepEqual(f.resized, [["modified", expected]]);
        assert.equal(f.c.saved, Number(!temporary));
        assert.equal(f.events.size, 0);
        assert.equal(f.classes.size, 0);
        assert.equal(f.captures.size, 0);
        if (auto) assert(f.c.manualGridCols.includes(expected + "px"));
      }
});
test("replacement callback refuses stale resize save and manual-grid commit", () => {
  const f = fixture();
  f.start();
  f.c.oncolumnresize = () => assert.fail("new owner must not receive old gesture");
  f.emit("pointerup", 200);
  assert.deepEqual(f.resized, []);
  assert.equal(f.c.saved, 0);
  assert.equal(f.c.manualGridCols, null);
  assert.equal(f.events.size, 0);
  assert.equal(f.classes.size, 0);
});
test("wrong pointer cannot finish gesture; cancellation destroy and new gesture teardown remove owned listeners", () => {
  for (const end of ["cancel", "destroy", "replace"]) {
    const f = fixture();
    f.start();
    f.emit("pointerup", 100, 5);
    assert.equal(f.events.size, 3);
    if (end === "cancel") f.emit("pointercancel");
    if (end === "destroy") f.c.exports.destroy();
    if (end === "replace") {
      f.start();
      assert.equal(f.events.size, 3);
      f.emit("pointercancel");
    }
    assert.deepEqual(f.resized, []);
    assert.equal(f.c.saved, 0);
    assert.equal(f.events.size, 0);
    assert.equal(f.classes.size, 0);
  }
});
test("complete reactive reset clears transient grid across owner rows viewport order auto and narrow changes", () => {
  for (const key of [
    "rows",
    "viewportWidth",
    "columnOrder",
    "autoResizeColumns",
    "columnLayoutOwner",
    "narrow",
    "mobileColumns",
  ]) {
    const f = fixture();
    f.c.manualGridCols = "stale manual widths";
    f.c[key] =
      key === "rows"
        ? []
        : key === "columnLayoutOwner"
          ? {}
          : key === "viewportWidth"
            ? 300
            : key === "columnOrder"
              ? "modified\0title"
              : !f.c[key];
    f.c.exports.reset();
    assert.equal(f.c.manualGridCols, null, key);
  }
});
test("actual auto grid records five narrow data columns at forty-three pixels and retains established thirty-pixel minimum", () => {
  assert.equal(autoEntryGrid(5, 320), "34px 43px 43px 43px 43px 43px 70px");
  assert.equal(autoEntryGrid(5, 200), "34px 30px 30px 30px 30px 30px 70px");
  assert.equal(autoEntryGrid(5, 1280), "34px 235px 235px 235px 235px 235px 70px");
});
