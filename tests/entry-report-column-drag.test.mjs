import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";

const full = readFileSync("src/lib/components/EntryTable.svelte", "utf8");
const script = full.match(/<script lang="ts">([^]*?)<\/script>/)[1];
const ast = ts.createSourceFile("entry-table.ts", script, ts.ScriptTarget.Latest, true);
const names = ["startColDrag", "computeColumnDropIndex", "startColResize"];
const bodies = names.map((name) => {
  const functions = ast.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert.equal(functions.length, 1, "complete actual function " + name);
  return functions[0].getText(ast);
});
const constants = ["COL_WIDTH_MIN", "COL_WIDTH_MAX"].map((name) => {
  const declarations = ast.statements.filter(
    (node) =>
      ts.isVariableStatement(node) &&
      node.declarationList.declarations.some(
        (declaration) => declaration.name.getText(ast) === name,
      ),
  );
  assert.equal(declarations.length, 1, "complete actual constant " + name);
  assert.equal(declarations[0].declarationList.declarations.length, 1);
  return declarations[0].getText(ast);
});
const effects = ast.statements
  .filter(ts.isExpressionStatement)
  .map((node) => node.expression)
  .filter(
    (node) =>
      ts.isCallExpression(node) &&
      node.expression.getText(ast) === "$effect" &&
      node.arguments[0].getText(ast).includes("endColumnGesture?.()") &&
      node.arguments[0].getText(ast).includes("void columnLayoutOwner") &&
      node.arguments[0].getText(ast).includes("void columnOrder") &&
      node.arguments[0].getText(ast).includes("untrack("),
  );
assert.equal(effects.length, 1, "complete actual grid owner cleanup effect");
const code = ts.transpileModule(
  constants.join("\n") +
    "\n" +
    bodies.join("\n") +
    "\nexports={start:startColDrag,resize:startColResize,cleanup:" +
    effects[0].arguments[0].getText(ast) +
    "};",
  { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } },
).outputText;

function fixture(owner = null) {
  const listeners = new Map();
  const classes = new Set();
  const calls = [];
  const timers = [];
  const properties = new Map();
  const capture = new Set();
  const target = {
    parentElement: { getBoundingClientRect: () => ({ width: 140 }) },
    setPointerCapture: (id) => capture.add(id),
    hasPointerCapture: (id) => capture.has(id),
    releasePointerCapture: (id) => capture.delete(id),
  };
  const c = {
    exports: {},
    untrackCalls: 0,
    untrack(callback) {
      c.untrackCalls++;
      return callback();
    },
    columnOrder: "title\0username\0size",
    visibleCols: ["title", "username", "size"].map((id) => ({ id, width: 140 })),
    entryTableEl: { style: { setProperty: (name, value) => properties.set(name, value) } },
    renderedGridCols: "34px 140px 140px 140px 70px",
    autoGridCols: null,
    manualGridCols: null,
    oncolumnresize: (...args) => calls.push(["resize", ...args]),
    columnLayoutOwner: owner,
    colDrag: null,
    colDropIndex: null,
    suppressColumnSort: false,
    endColumnGesture: null,
    entryHeadEl: {
      querySelectorAll(selector) {
        assert.equal(selector, ".head-cell");
        return [34, 174, 314].map((left) => ({
          getBoundingClientRect: () => ({ left, width: 140 }),
        }));
      },
    },
    document: {
      body: {
        classList: { add: (name) => classes.add(name), remove: (name) => classes.delete(name) },
      },
    },
    window: {
      addEventListener(type, callback) {
        const current = listeners.get(type) ?? new Set();
        current.add(callback);
        listeners.set(type, current);
      },
      removeEventListener(type, callback) {
        listeners.get(type)?.delete(callback);
      },
    },
    setTimeout: (callback, delay) => timers.push({ callback, delay }),
    oncolumnreorder: (...args) => calls.push(["reorder", ...args]),
    onsavelayout: () => calls.push(["save"]),
  };
  runInNewContext(code, c);
  const event = (x = 100, y = 10, button = 0) => ({
    clientX: x,
    clientY: y,
    button,
    pointerId: 1,
    currentTarget: target,
    preventDefault() {},
    stopPropagation() {},
  });
  const emit = (type, payload = event()) => {
    for (const callback of [...(listeners.get(type) ?? [])]) callback(payload);
  };
  const listenerCount = () => [...listeners.values()].reduce((sum, set) => sum + set.size, 0);
  return { c, calls, classes, timers, listeners, properties, capture, event, emit, listenerCount };
}

test("report header drag cannot register or persist a projected column index", () => {
  for (const owner of [{}, { kind: "quality" }, { kind: "similarPairs" }]) {
    const f = fixture(owner);
    f.c.exports.start(f.event(), "quality-estimate", 0);
    f.emit("pointermove", f.event(300));
    f.emit("pointerup", f.event(300));
    assert.equal(f.listenerCount(), 0);
    assert.equal(f.classes.size, 0);
    assert.equal(f.c.colDrag, null);
    assert.equal(f.c.colDropIndex, null);
    assert.equal(f.c.endColumnGesture, null);
    assert.deepEqual(f.calls, []);
    assert.equal(f.timers.length, 0);
  }
});

test("ordinary drag keeps threshold drop order saving and sort suppression", () => {
  const f = fixture();
  f.c.exports.start(f.event(100, 10, 1), "title", 0);
  assert.equal(f.listenerCount(), 0);
  f.c.exports.start(f.event(), "title", 0);
  assert.equal(f.listenerCount(), 3);
  f.emit("pointermove", f.event(102));
  assert.equal(f.c.colDrag, null);
  f.emit("pointerup");
  assert.deepEqual(f.calls, []);
  assert.equal(f.listenerCount(), 0);
  f.c.exports.start(f.event(), "title", 0);
  f.emit("pointermove", f.event(300));
  assert.equal(f.c.colDrag.id, "title");
  assert.equal(f.c.colDrag.fromIndex, 0);
  assert.equal(f.c.colDropIndex, 2);
  assert.equal(f.classes.has("dragging-column"), true);
  f.emit("pointerup", f.event(300));
  assert.deepEqual(f.calls, [["reorder", "title", 2], ["save"]]);
  assert.equal(f.listenerCount(), 0);
  assert.equal(f.classes.size, 0);
  assert.equal(f.c.endColumnGesture, null);
  assert.equal(f.c.colDrag, null);
  assert.equal(f.c.colDropIndex, null);
  assert.equal(f.c.suppressColumnSort, true);
  assert.equal(f.timers.length, 1);
  assert.equal(f.timers[0].delay, 50);
  f.timers[0].callback();
  assert.equal(f.c.suppressColumnSort, false);
});

test("ordinary drag retires at the first move into a report and refuses a retained late release", () => {
  const f = fixture();
  f.c.exports.start(f.event(), "title", 0);
  f.emit("pointermove", f.event(300));
  const lateRelease = [...f.listeners.get("pointerup")][0];
  f.c.columnLayoutOwner = {};
  f.emit("pointermove", f.event(310));
  assert.equal(f.listenerCount(), 0);
  assert.equal(f.classes.size, 0);
  assert.equal(f.c.endColumnGesture, null);
  assert.equal(f.c.colDrag, null);
  assert.equal(f.c.colDropIndex, null);
  lateRelease(f.event(310));
  assert.deepEqual(f.calls, []);
  assert.equal(f.timers.length, 0);
  assert.equal(f.c.suppressColumnSort, false);
});

test("ordinary drag release across a report refuses reorder and save without another move", () => {
  const f = fixture();
  f.c.exports.start(f.event(), "title", 0);
  f.emit("pointermove", f.event(300));
  f.c.columnLayoutOwner = {};
  f.emit("pointerup", f.event(300));
  assert.deepEqual(f.calls, []);
  assert.equal(f.listenerCount(), 0);
  assert.equal(f.classes.size, 0);
  assert.equal(f.c.endColumnGesture, null);
  assert.equal(f.c.colDrag, null);
  assert.equal(f.c.colDropIndex, null);
  assert.equal(f.timers.length, 0);
  assert.equal(f.c.suppressColumnSort, false);
});

test("owner and order effects retire ordinary drag across an unobserved pointer ABA", () => {
  for (const change of ["owner", "order"]) {
    const f = fixture();
    f.c.exports.start(f.event(), "title", 0);
    f.emit("pointermove", f.event(300));
    const lateMove = [...f.listeners.get("pointermove")][0];
    const lateRelease = [...f.listeners.get("pointerup")][0];
    const previous = change === "owner" ? f.c.columnLayoutOwner : f.c.columnOrder;
    if (change === "owner") f.c.columnLayoutOwner = {};
    else f.c.columnOrder = "size\0title\0username";
    f.c.exports.cleanup();
    assert.equal(f.c.untrackCalls, 1);
    assert.equal(f.listenerCount(), 0);
    assert.equal(f.classes.size, 0);
    assert.equal(f.c.colDrag, null);
    assert.equal(f.c.colDropIndex, null);
    assert.equal(f.c.endColumnGesture, null);
    if (change === "owner") f.c.columnLayoutOwner = previous;
    else f.c.columnOrder = previous;
    lateMove(f.event(310));
    lateRelease(f.event(310));
    assert.deepEqual(f.calls, []);
    assert.equal(f.c.colDrag, null);
    assert.equal(f.c.colDropIndex, null);
    assert.equal(f.timers.length, 0);
  }
});

test("ordinary resizing preserves final width saving and pointer cancellation", () => {
  const f = fixture();
  f.c.exports.resize(f.event(), "title");
  assert.equal(f.capture.has(1), true);
  assert.equal(f.listenerCount(), 3);
  f.emit("pointermove", f.event(130));
  assert.equal(f.properties.get("--entry-cols"), "34px 170px 140px 140px 70px");
  f.emit("pointerup", f.event(130));
  assert.deepEqual(f.calls, [["resize", "title", 170], ["save"]]);
  assert.equal(f.capture.size, 0);
  assert.equal(f.listenerCount(), 0);
  assert.equal(f.classes.size, 0);
  assert.equal(f.c.endColumnGesture, null);
  assert.equal(f.properties.get("--entry-cols"), f.c.renderedGridCols);
  f.calls.length = 0;
  f.c.exports.resize(f.event(), "title");
  f.emit("pointermove", f.event(160));
  f.emit("pointercancel", f.event(160));
  assert.deepEqual(f.calls, []);
  assert.equal(f.capture.size, 0);
  assert.equal(f.listenerCount(), 0);
  assert.equal(f.classes.size, 0);
  assert.equal(f.c.endColumnGesture, null);
  assert.equal(f.properties.get("--entry-cols"), f.c.renderedGridCols);
});

test("owner and order effects retire resize including retained callbacks after ABA", () => {
  for (const change of ["owner", "order"]) {
    const f = fixture();
    f.c.exports.resize(f.event(), "title");
    f.emit("pointermove", f.event(130));
    const lateMove = [...f.listeners.get("pointermove")][0];
    const lateRelease = [...f.listeners.get("pointerup")][0];
    const previous = change === "owner" ? f.c.columnLayoutOwner : f.c.columnOrder;
    if (change === "owner") f.c.columnLayoutOwner = {};
    else f.c.columnOrder = "size\0title\0username";
    f.c.exports.cleanup();
    assert.equal(f.c.untrackCalls, 1);
    assert.equal(f.capture.size, 0);
    assert.equal(f.listenerCount(), 0);
    assert.equal(f.classes.size, 0);
    assert.equal(f.c.endColumnGesture, null);
    assert.equal(f.properties.get("--entry-cols"), f.c.renderedGridCols);
    if (change === "owner") f.c.columnLayoutOwner = previous;
    else f.c.columnOrder = previous;
    lateMove(f.event(160));
    lateRelease(f.event(160));
    assert.deepEqual(f.calls, []);
    assert.equal(f.properties.get("--entry-cols"), f.c.renderedGridCols);
    assert.equal(f.c.manualGridCols, null);
  }
});

test("automatic resizing retains its manual grid and temporary save refusal", () => {
  const f = fixture({ kind: "quality" });
  f.c.autoGridCols = f.c.renderedGridCols;
  f.c.oncolumnresize = (...args) => {
    f.calls.push(["temporary-width", ...args]);
    return false;
  };
  f.c.exports.resize(f.event(), "title");
  f.emit("pointermove", f.event(130));
  f.emit("pointerup", f.event(130));
  assert.deepEqual(f.calls, [["temporary-width", "title", 170]]);
  assert.equal(f.c.manualGridCols, "34px 170px 140px 140px 70px");
  assert.equal(f.capture.size, 0);
  assert.equal(f.listenerCount(), 0);
  assert.equal(f.classes.size, 0);
});

test("foreign pointer move release and cancellation cannot control the owned column drag", () => {
  const f = fixture();
  const foreign = (x = 300) => ({ ...f.event(x), pointerId: 2 });
  f.c.exports.start(f.event(), "title", 0);
  f.emit("pointermove", foreign());
  assert.equal(f.c.colDrag, null);
  f.emit("pointerup", foreign());
  f.emit("pointercancel", foreign());
  assert.equal(f.listenerCount(), 3);
  assert.deepEqual(f.calls, []);
  assert.equal(f.classes.size, 0);
  f.emit("pointermove", f.event(300));
  assert.equal(f.c.colDrag.id, "title");
  assert.equal(f.c.colDropIndex, 2);
  f.emit("pointermove", foreign(35));
  f.emit("pointerup", foreign());
  f.emit("pointercancel", foreign());
  assert.equal(f.c.colDropIndex, 2);
  assert.equal(f.listenerCount(), 3);
  assert.equal(f.classes.has("dragging-column"), true);
  assert.deepEqual(f.calls, []);
  f.emit("pointerup", f.event(300));
  assert.deepEqual(f.calls, [["reorder", "title", 2], ["save"]]);
  assert.equal(f.listenerCount(), 0);
  assert.equal(f.classes.size, 0);
  assert.equal(f.c.colDrag, null);
  assert.equal(f.c.colDropIndex, null);
});

test("owned pointer cancellation retires inactive and active drags without reordering or saving", () => {
  for (const active of [false, true]) {
    const f = fixture();
    f.c.exports.start(f.event(), "title", 0);
    if (active) f.emit("pointermove", f.event(300));
    const lateMove = [...f.listeners.get("pointermove")][0];
    const lateRelease = [...f.listeners.get("pointerup")][0];
    const lateCancel = [...f.listeners.get("pointercancel")][0];
    f.emit("pointercancel", f.event(300));
    assert.deepEqual(f.calls, []);
    assert.equal(f.listenerCount(), 0);
    assert.equal(f.classes.size, 0);
    assert.equal(f.c.endColumnGesture, null);
    assert.equal(f.c.colDrag, null);
    assert.equal(f.c.colDropIndex, null);
    assert.equal(f.c.suppressColumnSort, false);
    assert.equal(f.timers.length, 0);
    lateMove(f.event(310));
    lateRelease(f.event(310));
    lateCancel(f.event(310));
    assert.deepEqual(f.calls, []);
    assert.equal(f.c.colDrag, null);
    assert.equal(f.c.colDropIndex, null);
    assert.equal(f.c.suppressColumnSort, false);
    assert.equal(f.timers.length, 0);
  }
});
