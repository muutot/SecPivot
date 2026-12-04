import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";
import ts from "typescript";

// Execute complete production declarations with a deterministic DOM measurement
// seam. This does not replace the sole verifier's actual clipped-control scene.
const component = readFileSync(
  new URL("../src/lib/components/EntryColumnsDialog.svelte", import.meta.url),
  "utf8",
);
const script = component.match(/<script lang="ts">([^]*?)<\/script>/);
assert.ok(script, "Complete production component script");
const source = ts.createSourceFile(
  "EntryColumnsDialog.ts",
  script[1],
  ts.ScriptTarget.Latest,
  true,
);
const names = ["filteredColumns", "columnPage", "movedColumns", "moveColumn", "focusMovedColumn"];
const pageSizes = source.statements.filter(
  (node) =>
    ts.isVariableStatement(node) &&
    node.declarationList.declarations.length === 1 &&
    ts.isIdentifier(node.declarationList.declarations[0].name) &&
    node.declarationList.declarations[0].name.text === "PAGE_SIZE",
);
assert.equal(pageSizes.length, 1, "Unique complete PAGE_SIZE declaration");
const declarations = [pageSizes[0].getText(source)];
for (const name of names) {
  const matches = source.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert.equal(matches.length, 1, `Unique complete function ${name}`);
  assert.ok(matches[0].body, `Complete body ${name}`);
  declarations.push(matches[0].getText(source));
}
const code = ts.transpileModule(declarations.join("\n"), {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;

function fixture(options = {}) {
  const id = options.id ?? "custom:100";
  const original = Array.from({ length: 101 }, (_, index) => ({
    id: index === 100 ? id : `custom:${index}`,
    label: `Custom ${index}`,
    visible: true,
    widthText: "100",
  }));
  let draft = original;
  let pageIndex = 1;
  let alive = true;
  let finished = false;
  let release;
  const tick = new Promise((resolve) => {
    release = resolve;
  });
  const initialScroll = options.scrollTop ?? 8108;
  const maximum = options.maxScroll ?? 8145;
  let scrollTop = initialScroll;
  let reads = 0;
  let buttonReads = 0;
  let active = null;
  const focused = [];
  const pendingFocus = [];
  const selectors = [];
  const otherOwner = { scrollTop: 171 };
  const region = {
    clientTop: options.clientTop ?? 0,
    clientHeight: options.clientHeight ?? 46,
    get scrollTop() {
      return scrollTop;
    },
    set scrollTop(value) {
      scrollTop = Math.max(0, Math.min(maximum, value));
    },
    getBoundingClientRect() {
      reads += 1;
      return { top: options.bodyTop ?? 82, bottom: options.bodyBottom ?? 128 };
    },
  };
  function rect(top, bottom) {
    const delta = scrollTop - initialScroll;
    return { top: top - delta, bottom: bottom - delta };
  }
  function button(name, disabled) {
    return {
      name,
      disabled,
      focus(value) {
        focused.push({ name, preventScroll: value.preventScroll });
        active = name;
      },
      getBoundingClientRect() {
        buttonReads += 1;
        return rect(options.buttonTop ?? 120, options.buttonBottom ?? 150);
      },
    };
  }
  const preferred = button("preferred", options.disabled ?? false);
  const fallback = button("fallback", false);
  const row = {
    dataset: { columnId: id },
    querySelector(selector) {
      selectors.push(selector);
      if (options.noButton) return null;
      return selector === "button:not([disabled])" ? fallback : preferred;
    },
    closest(selector) {
      selectors.push(selector);
      assert.equal(selector, "[data-modal-scroll-region]");
      return options.noRegion ? null : region;
    },
    getBoundingClientRect() {
      reads += 1;
      return rect(options.rowTop ?? 82, options.rowBottom ?? 157);
    },
  };
  const originalList = {
    isConnected: true,
    querySelectorAll(selector) {
      selectors.push(selector);
      assert.equal(selector, "[data-column-id]");
      return options.noRow ? [] : [row];
    },
  };
  let listRef = originalList;
  let api;
  const context = { tick: () => tick };
  Object.defineProperties(context, {
    alive: { get: () => alive },
    finished: { get: () => finished },
    listRef: { get: () => listRef },
    draft: {
      get: () => draft,
      set: (value) => {
        draft = value;
      },
    },
    query: { get: () => "" },
    pageIndex: {
      get: () => pageIndex,
      set: (value) => {
        pageIndex = value;
      },
    },
    page: { get: () => api.columnPage(api.filteredColumns(draft, ""), pageIndex) },
  });
  api = runInNewContext(`${code}\n({${names.join(",")}})`, context);
  // Retain the complete task started by production moveColumn's void call.
  // Releasing its host tick alone does not await the VM async continuation.
  const completeFocusMovedColumn = api.focusMovedColumn;
  context.focusMovedColumn = (...args) => {
    const task = completeFocusMovedColumn(...args);
    pendingFocus.push(task);
    return task;
  };
  return {
    api,
    id,
    original,
    region,
    otherOwner,
    focused,
    selectors,
    get draft() {
      return draft;
    },
    get pageIndex() {
      return pageIndex;
    },
    get active() {
      return active;
    },
    get reads() {
      return reads;
    },
    get buttonReads() {
      return buttonReads;
    },
    buttonRect: () => rect(options.buttonTop ?? 120, options.buttonBottom ?? 150),
    rowRect: () => rect(options.rowTop ?? 82, options.rowBottom ?? 157),
    async resume() {
      release();
      await tick;
      await Promise.all(pendingFocus);
    },
    retire(kind) {
      if (kind === "alive") alive = false;
      if (kind === "finished") finished = true;
      if (kind === "list") listRef = { ...originalList };
      if (kind === "source") draft = [...draft];
      if (kind === "connected") originalList.isConnected = false;
    },
  };
}

function assertControlVisible(f, top, bottom) {
  const control = f.buttonRect();
  assert.ok(control.top >= top, `Focused control top ${control.top} >= ${top}`);
  assert.ok(control.bottom <= bottom, `Focused control bottom ${control.bottom} <= ${bottom}`);
  assert.equal(control.bottom - control.top, 30, "Complete compact control height");
  assert.equal(f.otherOwner.scrollTop, 171, "Parent and outer scroll ownership stays unchanged");
}

test("cross-page movement keeps the tall row's focused control fully visible", async () => {
  const f = fixture();
  f.api.moveColumn(f.id, -1);
  assert.equal(f.pageIndex, 0);
  assert.equal(f.draft[99].id, f.id);
  assert.equal(f.draft[100].id, "custom:99");
  assert.equal(f.original[100].id, f.id, "Original metadata order stays intact");
  assert.equal(f.focused.length, 0, "Focus waits for actual tick continuation");
  await f.resume();
  assert.deepEqual(f.focused, [{ name: "preferred", preventScroll: true }]);
  assert.equal(f.region.scrollTop, 8138);
  assertControlVisible(f, 90, 120);
  assert.ok(
    f.rowRect().top < 82,
    "Tall rows may extend outside the body while focus stays visible",
  );
});

test("tall rows reveal controls above, below and inside padded bounds", async () => {
  const cases = [
    { buttonTop: 60, buttonBottom: 90, rowTop: 44, rowBottom: 119, expected: 50 },
    { buttonTop: 120, buttonBottom: 150, rowTop: 82, rowBottom: 157, expected: 110 },
    { buttonTop: 90, buttonBottom: 120, rowTop: 52, rowBottom: 127, expected: 80 },
  ];
  for (const geometry of cases) {
    for (const direction of [-1, 1]) {
      const f = fixture({ ...geometry, scrollTop: 80, maxScroll: 200 });
      const waiting = f.api.focusMovedColumn(f.id, direction, f.draft);
      await f.resume();
      await waiting;
      assert.equal(f.region.scrollTop, geometry.expected);
      assertControlVisible(f, 90, 120);
      assert.ok(f.selectors.includes(`[data-move="${direction < 0 ? "up" : "down"}"] button`));
    }
  }
});

test("client borders and scroll limits preserve the control and focus space", async () => {
  const cases = [
    { bodyTop: 80, bodyBottom: 130, clientTop: 2, clientHeight: 46, maxScroll: 8138 },
    { bodyTop: 82, bodyBottom: 128, clientTop: 0, clientHeight: 46, maxScroll: 8138 },
  ];
  for (const geometry of cases) {
    const f = fixture(geometry);
    const waiting = f.api.focusMovedColumn(f.id, -1, f.draft);
    await f.resume();
    await waiting;
    assert.equal(f.region.scrollTop, 8138);
    assertControlVisible(f, 90, 120);
  }
});

test("rows that fit retain their original complete row reveal", async () => {
  const f = fixture({
    bodyTop: 0,
    bodyBottom: 100,
    clientHeight: 100,
    rowTop: 95,
    rowBottom: 125,
    buttonTop: 95,
    buttonBottom: 125,
    scrollTop: 0,
    maxScroll: 100,
  });
  const waiting = f.api.focusMovedColumn(f.id, 1, f.draft);
  await f.resume();
  await waiting;
  assert.equal(f.region.scrollTop, 25, "Original complete-row scroll delta");
  assert.deepEqual(f.rowRect(), { top: 70, bottom: 100 });
  assert.equal(f.buttonReads, 0, "Ordinary rows retain their existing measurement target");
  assert.deepEqual(f.focused, [{ name: "preferred", preventScroll: true }]);
});

test("a disabled preferred move control reveals the actual enabled fallback", async () => {
  const f = fixture({ disabled: true });
  const waiting = f.api.focusMovedColumn(f.id, -1, f.draft);
  await f.resume();
  await waiting;
  assert.deepEqual(f.focused, [{ name: "fallback", preventScroll: true }]);
  assert.equal(f.active, "fallback");
  assertControlVisible(f, 90, 120);
  assert.deepEqual(f.selectors, [
    "[data-column-id]",
    '[data-move="up"] button',
    "button:not([disabled])",
    "[data-modal-scroll-region]",
  ]);
});

test("all original retirement guards refuse late focus and scroll measurements", async () => {
  for (const kind of ["alive", "finished", "list", "source", "connected"]) {
    const f = fixture();
    const waiting = f.api.focusMovedColumn(f.id, -1, f.draft);
    f.retire(kind);
    await f.resume();
    await waiting;
    assert.equal(f.focused.length, 0, kind);
    assert.equal(f.reads, 0, kind);
    assert.equal(f.buttonReads, 0, kind);
    assert.equal(f.region.scrollTop, 8108, kind);
    assert.equal(f.otherOwner.scrollTop, 171, kind);
  }
});

test("unusual column IDs remain data comparisons behind fixed selectors", async () => {
  const f = fixture({ id: 'custom:A"]' });
  const waiting = f.api.focusMovedColumn(f.id, 1, f.draft);
  await f.resume();
  await waiting;
  assert.deepEqual(f.selectors, [
    "[data-column-id]",
    '[data-move="down"] button',
    "[data-modal-scroll-region]",
  ]);
  assertControlVisible(f, 90, 120);
});

test("missing rows, controls and owning regions retain their original boundaries", async () => {
  for (const options of [{ noRow: true }, { noRegion: true }, { noButton: true }]) {
    const f = fixture(options);
    const waiting = f.api.focusMovedColumn(f.id, -1, f.draft);
    await f.resume();
    await waiting;
    assert.equal(f.otherOwner.scrollTop, 171);
    if (options.noRow || options.noButton) assert.equal(f.focused.length, 0);
    if (options.noRow || options.noRegion) assert.equal(f.region.scrollTop, 8108);
    if (options.noButton) assert.equal(f.region.scrollTop, 8137, "Original whole-row fallback");
  }
});
