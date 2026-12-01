import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { findNearestEntryIndex, findNextEntryIndex } from "../src/lib/utils/entry-nav.ts";
import { buildEntryRowOffsets } from "../src/lib/utils/entry-row-layout.ts";

const require = createRequire(import.meta.url);
const ts = require("typescript");
const source = readFileSync(
  new URL("../src/lib/components/EntryTable.svelte", import.meta.url),
  "utf8",
);
const ast = ts.createSourceFile(
  "EntryTable.ts",
  source.match(/<script lang="ts">([^]*?)<\/script>/)[1],
  ts.ScriptTarget.Latest,
  true,
);
const focus = ast.statements.find(
  (node) => ts.isFunctionDeclaration(node) && node.name?.text === "focusRowAt",
);
const clamp = ast.statements.find(
  (node) => ts.isExpressionStatement(node) && node.getText(ast).includes("const maxScrollTop"),
);
const results = ast.statements.find(
  (node) => ts.isFunctionDeclaration(node) && node.name?.text === "focusResults",
);
assert.ok(
  focus && clamp && results,
  "execute the full production focus handlers and scroll-clamp effect",
);
const js = ts.transpileModule(
  focus.getText(ast) +
    "\n" +
    results.getText(ast).replace(/^export\s+/, "") +
    "\nexports.results = focusResults;" +
    "\nexports.focus = focusRowAt; exports.clamp = () => {\n" +
    clamp.getText(ast) +
    "\n};",
  {
    compilerOptions: { target: ts.ScriptTarget.ESNext },
  },
).outputText;

// Model the independently known DOM flow: header, fixed-height rows and 16px
// bottom padding. Actual browser geometry/native keys are checked separately.
function fixture(headerHeight, rowHeight, viewportHeight, count = 100) {
  let scroll = 0;
  const focused = [];
  const context = {
    exports: {},
    rows: Array.from({ length: count }, (_, i) => ({ kind: "entry", entry: { uuid: `row-${i}` } })),
    headerHeight,
    rowHeight,
    viewportHeight,
    scrollTop: 0,
    lastFocusedIndex: 0,
    screenReaderEnabled: false,
    focusGeneration: 0,
    searchPending: false,
    findNearestEntryIndex,
    findNextEntryIndex,
    selectedUuids: new Set(),
    entryListEl: { focus: (options) => focused.push({ list: true, options }) },
    tick: async () => {},
    $effect: (run) => run(),
    get rowOffsets() {
      return buildEntryRowOffsets(this.rows, this.rowHeight);
    },
    get totalRowHeight() {
      return this.rowOffsets.at(-1);
    },
    get mountedRowHeight() {
      return this.totalRowHeight;
    },
  };
  const table = {
    clientHeight: viewportHeight,
    get scrollTop() {
      return scroll;
    },
    set scrollTop(value) {
      scroll = Math.max(
        0,
        Math.min(value, headerHeight + context.totalRowHeight + 16 - viewportHeight),
      );
    },
    querySelector(selector) {
      const index = Number(selector.match(/data-entry-index="(\d+)"/)[1]);
      return { focus: (options) => focused.push({ index, options }) };
    },
  };
  context.entryTableEl = table;
  runInNewContext(js, context);
  return {
    ...context.exports,
    context,
    table,
    focused,
    bounds(index) {
      return {
        top: headerHeight + context.rowOffsets[index] - scroll,
        bottom: headerHeight + context.rowOffsets[index + 1] - scroll,
      };
    },
  };
}

for (const [name, headerHeight, rowHeight, viewportHeight] of [
  ["desktop", 28, 30, 150],
  ["narrow full columns", 28, 36, 200],
  ["narrow summary", 0, 36, 200],
]) {
  test(`${name}: End target is fully visible and Home clears the sticky header`, async () => {
    const f = fixture(headerHeight, rowHeight, viewportHeight);
    await f.focus(99, -1);
    const last = f.bounds(99);
    assert.ok(last.top >= headerHeight, "focused row must be below the sticky header");
    assert.ok(last.bottom <= viewportHeight, "focused row bottom must remain inside the table");
    assert.equal(f.focused.at(-1).index, 99);
    assert.equal(f.focused.at(-1).options.preventScroll, true);
    await f.focus(0, 1);
    assert.equal(f.bounds(0).top, headerHeight);
    assert.equal(f.table.scrollTop, 0);
  });
}

test("clamping after filtering preserves enough scrolling space for the final row", async () => {
  const f = fixture(28, 30, 150);
  await f.focus(99, -1);
  f.context.rows = f.context.rows.slice(0, 20);
  f.clamp();
  assert.equal(f.table.scrollTop, 478);
  assert.equal(f.bounds(19).bottom, 150);
  await f.focus(19, -1);
  assert.equal(f.bounds(19).bottom, 150);
});

test("mixed separator heights keep End visible and restore focus below the sticky header", async () => {
  const f = fixture(28, 30, 150, 20);
  f.context.rows = Array.from({ length: 20 }, (_, i) => [
    { kind: "group" },
    { kind: "entry", entry: { uuid: `entry-${i}` } },
  ]).flat();
  await f.focus(39, -1);
  assert.equal(f.bounds(39).bottom, 150);
  assert.equal(f.focused.at(-1).index, 39);
  await f.focus(0, 1);
  assert.equal(f.focused.at(-1).index, 1);
  assert.equal(f.bounds(1).top, 28);
});

test("focus uses clientHeight when the resize observer has not populated viewport height", async () => {
  const f = fixture(28, 30, 150);
  f.context.viewportHeight = 0;
  await f.focus(99, -1);
  assert.equal(f.bounds(99).bottom, 150);
});

test("quick-find results prefer a selected entry, skip separators and focus an empty list", async () => {
  const f = fixture(28, 30, 150);
  f.context.rows = [{ kind: "group" }, ...f.context.rows];
  await f.results(() => true);
  assert.equal(f.focused.at(-1).index, 1);
  f.context.selectedUuids.add("row-80");
  await f.results(() => true);
  assert.equal(f.focused.at(-1).index, 81);
  assert.ok(f.bounds(81).bottom <= 150);
  f.context.rows = [];
  await f.results(() => true);
  assert.equal(f.focused.at(-1).list, true);
  assert.equal(f.focused.at(-1).options.preventScroll, true);
  const count = f.focused.length;
  await f.results(() => false);
  assert.equal(f.focused.length, count);
});

test("quick-find row focus rejects stale owner, replaced rows and replaced table after tick", async () => {
  for (const replacement of ["owner", "rows", "table"]) {
    const f = fixture(28, 30, 150);
    let release,
      current = true;
    f.context.tick = () =>
      new Promise((resolve) => {
        release = resolve;
      });
    const pending = f.results(() => current);
    if (replacement === "owner") current = false;
    if (replacement === "rows") f.context.rows = [...f.context.rows];
    if (replacement === "table") f.context.entryTableEl = { ...f.table };
    release();
    await pending;
    assert.equal(f.focused.length, 0, replacement);
  }
});
