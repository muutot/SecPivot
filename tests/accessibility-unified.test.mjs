import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";
import ts from "typescript";
import { readable, writable } from "svelte/store";
import * as navigation from "../src/lib/utils/entry-nav.ts";
import * as layout from "../src/lib/utils/entry-row-layout.ts";
const settle = async () => {
  for (let i = 0; i < 20; i++) await Promise.resolve();
};
function load(path, modules = {}, globals = {}) {
  const js = ts.transpileModule(readFileSync(path, "utf8"), {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
  }).outputText;
  const context = vm.createContext({
    exports: {},
    require: (name) => {
      assert(modules[name], name);
      return modules[name];
    },
    ...globals,
  });
  vm.runInContext(js, context);
  return context.exports;
}
const pages = load("src/lib/utils/accessible-entry-pages.ts");
function detector({ native = true, mobile = false, hidden = false } = {}) {
  const settings = writable({ general: { optimizeForScreenReader: false } }),
    events = new Map(),
    timers = new Map(),
    requests = [],
    values = [];
  const window = {
    addEventListener: (name, fn) => events.set("window:" + name, fn),
    removeEventListener: (name) => events.delete("window:" + name),
  };
  const document = {
    visibilityState: hidden ? "hidden" : "visible",
    addEventListener: (name, fn) => events.set("document:" + name, fn),
    removeEventListener: (name) => events.delete("document:" + name),
  };
  const exports = load(
    "src/lib/services/accessibility.ts",
    {
      "svelte/store": { readable },
      "@tauri-apps/api/core": {
        invoke: (name) => {
          assert.equal(name, "screen_reader_active");
          return new Promise((resolve, reject) => requests.push({ resolve, reject }));
        },
      },
      "$lib/services/settings": {
        appSettings: settings,
        isMobile: () => mobile,
        isTauriRuntime: () => native,
      },
    },
    {
      window,
      document,
      setInterval: (fn, delay) => {
        assert.equal(delay, 5000);
        timers.set(1, fn);
        return 1;
      },
      clearInterval: (id) => timers.delete(id),
    },
  );
  const subscribe = () =>
    exports.accessibility.subscribe((value) => values.push(JSON.parse(JSON.stringify(value))));
  return {
    settings,
    events,
    timers,
    requests,
    values,
    document,
    subscribe,
    state: () => values.at(-1),
    fire: () => {
      for (const fn of events.values()) fn();
      for (const fn of timers.values()) fn();
    },
  };
}

test("manual accessibility works in browser and mobile without native queries", async () => {
  for (const options of [{ native: false }, { mobile: true }]) {
    const f = detector(options),
      stop = f.subscribe();
    f.settings.set({ general: { optimizeForScreenReader: true } });
    await settle();
    assert.deepEqual(f.state(), { enabled: true, systemActive: false });
    assert.equal(f.requests.length, 0);
    stop();
    assert.equal(f.timers.size, 0);
    assert.equal(f.events.size, 0);
  }
});
test("visible focus and periodic detector events share one actual in-flight request", async () => {
  const f = detector(),
    stop = f.subscribe();
  assert.equal(f.requests.length, 1);
  f.fire();
  f.fire();
  assert.equal(f.requests.length, 1);
  f.requests[0].resolve(true);
  await settle();
  assert.deepEqual(f.state(), { enabled: true, systemActive: true });
  f.fire();
  assert.equal(f.requests.length, 2);
  f.requests[1].resolve(false);
  await settle();
  assert.equal(f.state().enabled, false);
  stop();
});
test("hidden detection waits for visibility and unsupported values preserve the last observation", async () => {
  const f = detector({ hidden: true }),
    stop = f.subscribe();
  assert.equal(f.requests.length, 0);
  f.document.visibilityState = "visible";
  f.fire();
  f.requests[0].resolve(true);
  await settle();
  for (const value of [null, "false", 0, {}, undefined]) {
    f.fire();
    f.requests.at(-1).resolve(value);
    await settle();
    assert.equal(f.state().systemActive, true);
  }
  f.fire();
  f.requests.at(-1).reject(new Error("synthetic-unavailable"));
  await settle();
  assert.equal(f.state().systemActive, true);
  f.settings.set({ general: { optimizeForScreenReader: false } });
  assert.equal(f.state().enabled, true);
  stop();
});
test("stopped subscriptions discard late detection replies and unregister all timers/listeners", async () => {
  const f = detector(),
    stop = f.subscribe(),
    count = f.values.length;
  stop();
  f.requests[0].resolve(true);
  await settle();
  assert.equal(f.values.length, count);
  assert.equal(f.events.size, 0);
  assert.equal(f.timers.size, 0);
  const again = f.subscribe();
  assert.equal(f.state().systemActive, false);
  assert.equal(f.requests.length, 2);
  f.requests[1].resolve(false);
  await settle();
  again();
});

function rows(count = 225) {
  return Array.from({ length: count }, (_, index) => [
    ...(index % 37 === 0 ? [{ kind: "group", label: "Group " + Math.floor(index / 37) }] : []),
    {
      kind: "entry",
      entry: { uuid: "entry-" + index, title: "Title " + index, expired: index === 3 },
    },
  ]).flat();
}
test("stable accessibility pages count entries independently of group separators and cover every row", () => {
  for (const count of [0, 1, 99, 100, 101, 200, 201, 225, 2001]) {
    const source = rows(count),
      result = pages.accessibleEntryPages(source);
    assert.equal(result.length, Math.ceil(count / 100));
    let previous = 0,
      total = 0;
    for (const page of result) {
      assert.equal(page.start, previous);
      const members = source.slice(page.start, page.end).filter((row) => row.kind === "entry");
      assert(members.length <= 100);
      assert.equal(page.firstEntry, total + 1);
      total += members.length;
      assert.equal(page.lastEntry, total);
      for (let i = page.start; i < page.end; i++)
        assert.equal(pages.accessiblePageForIndex(result, i), result.indexOf(page));
      previous = page.end;
    }
    assert.equal(total, count);
    if (count) assert.equal(previous, source.length);
  }
  assert.equal(pages.accessibleEntryPages([{ kind: "group", label: "empty" }]).length, 0);
});
const tableSource = readFileSync("src/lib/components/EntryTable.svelte", "utf8"),
  ast = ts.createSourceFile(
    "EntryTable.ts",
    tableSource.match(/<script lang="ts">([^]*?)<\/script>/)[1],
    ts.ScriptTarget.Latest,
    true,
  );
const names = [
  "focusRowAt",
  "changeAccessiblePage",
  "accessibleRowLabel",
  "handleListScroll",
  "handleListKeydown",
  "handleRowKeydown",
  "hideRevealedPassword",
];
const handlers = names.map((name) => {
  const node = ast.statements.find(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert(node, "complete actual handler " + name);
  return node.getText(ast);
});
const groupDeclarations = ast.statements
  .filter(ts.isVariableStatement)
  .flatMap((node) => Array.from(node.declarationList.declarations))
  .filter((node) => ts.isIdentifier(node.name) && node.name.text === "accessibleGroups");
assert.equal(groupDeclarations.length, 1);
const groupInitializer = groupDeclarations[0].initializer;
assert(
  groupInitializer &&
    ts.isCallExpression(groupInitializer) &&
    groupInitializer.expression.getText(ast) === "$derived.by" &&
    groupInitializer.arguments.length === 1 &&
    ts.isArrowFunction(groupInitializer.arguments[0]),
  "complete actual accessible group owner",
);
const handlerJS = ts.transpileModule(
  handlers.join("\n") +
    "\nexports.handlers={" +
    names.join(",") +
    "}; exports.accessibleGroups=" +
    groupInitializer.arguments[0].getText(ast) +
    ";",
  { compilerOptions: { target: ts.ScriptTarget.ES2022 } },
).outputText;
function tableFixture() {
  const focused = [],
    cleared = [],
    context = {
      exports: {},
      ...navigation,
      ...layout,
      ...pages,
      rows: rows(),
      screenReaderEnabled: true,
      accessiblePageIndex: 0,
      focusGeneration: 0,
      searchPending: false,
      lastFocusedIndex: 0,
      scrollTop: 0,
      rowHeight: 28,
      viewportHeight: 180,
      headerHeight: 36,
      revealedPassword: { uuid: "entry-0", value: "synthetic" },
      revealGeneration: 0,
      revealTimer: 1,
      clearTimeout: () => {},
      visiblePasswords: { clear: () => cleared.push(true) },
      selectedUuids: new Set(["entry-3"]),
      lang: "en",
      projectedText: (entry, key) => entry[key] ?? "",
      t: (_lang, key) => key,
      onselectall: () => {},
      onselectentry: () => {},
      onentrycontextmenu: () => {},
      MouseEvent: class {
        constructor(type) {
          this.type = type;
        }
      },
      tick: async () => {},
      document: { activeElement: null },
      VIRTUAL_OVERSCAN: 6,
      get accessiblePages() {
        return pages.accessibleEntryPages(this.rows);
      },
      get accessiblePage() {
        return this.accessiblePages[this.accessiblePageIndex];
      },
      get virtualRange() {
        return this.accessiblePage
          ? { start: this.accessiblePage.start, end: this.accessiblePage.end }
          : { start: 0, end: 0 };
      },
      get rowOffsets() {
        return layout.buildEntryRowOffsets(this.rows, this.rowHeight);
      },
      get accessibleGroups() {
        return this.exports.accessibleGroups();
      },
    };
  const table = {
    clientHeight: 180,
    scrollTop: 0,
    querySelector: (selector) => {
      const index = Number(selector.match(/data-entry-index="(\d+)"/)[1]);
      assert(index >= context.virtualRange.start && index < context.virtualRange.end);
      return { focus: (options) => focused.push({ index, options }) };
    },
  };
  context.entryTableEl = table;
  vm.runInNewContext(handlerJS, context);
  return { context, table, focused, cleared, ...context.exports.handlers };
}
test("actual accessibility table focus pages to End/Home and every arrow target without recycling on scroll", async () => {
  const f = tableFixture();
  await f.focusRowAt(f.context.rows.length - 1, -1);
  assert.equal(f.context.accessiblePageIndex, 2);
  assert.equal(f.context.revealedPassword, null);
  assert.equal(f.cleared.length, 1);
  assert.equal(f.focused.at(-1).index, f.context.rows.length - 1);
  const page = f.context.accessiblePage;
  f.table.scrollTop = 400;
  f.handleListScroll({ currentTarget: f.table });
  assert.deepEqual(f.context.accessiblePage, page);
  await f.focusRowAt(0, 1);
  assert.equal(f.context.accessiblePageIndex, 0);
  assert.equal(f.focused.at(-1).index, 1);
  for (let i = 1; i < f.context.rows.length; i++) {
    if (f.context.rows[i].kind !== "entry") continue;
    await f.focusRowAt(i, 1);
    assert.equal(f.focused.at(-1).index, i);
  }
  assert.equal(f.focused.at(-1).options.preventScroll, true);
});
test("actual paging/navigation preserves selected and group labels and rejects stale focus after tick", async () => {
  const f = tableFixture();
  f.changeAccessiblePage(1);
  await settle();
  assert.equal(f.context.accessiblePageIndex, 1);
  f.context.searchPending = true;
  f.changeAccessiblePage(1);
  await settle();
  assert.equal(f.context.accessiblePageIndex, 1);
  f.context.searchPending = false;
  const entryRow = f.context.rows.find(
    (row) => row.kind === "entry" && row.entry.uuid === "entry-3",
  );
  f.context.accessiblePageIndex = 0;
  const label = f.accessibleRowLabel(entryRow);
  assert(
    label.includes("Title 3") &&
      label.includes("Group 0") &&
      label.includes("table.selected") &&
      label.includes("table.expired"),
  );
  for (const replacement of ["rows", "mode", "table", "generation", "owner"]) {
    const g = tableFixture();
    let release,
      current = true;
    g.context.tick = () => new Promise((resolve) => (release = resolve));
    const pending = g.focusRowAt(g.context.rows.length - 1, -1, () => current);
    if (replacement === "rows") g.context.rows = [...g.context.rows];
    if (replacement === "mode") g.context.screenReaderEnabled = false;
    if (replacement === "table") g.context.entryTableEl = { ...g.table };
    if (replacement === "generation") g.context.focusGeneration++;
    if (replacement === "owner") current = false;
    release();
    await pending;
    assert.equal(g.focused.length, 0, replacement);
  }
});
test("actual accessible row and list key handlers retain action controls and navigate across complete pages", async () => {
  const f = tableFixture();
  let selected = 0,
    all = 0,
    contextMenu;
  f.context.onselectentry = () => selected++;
  f.context.onselectall = () => all++;
  f.context.onentrycontextmenu = (_event, entry, position) => (contextMenu = { entry, position });
  const row = { getBoundingClientRect: () => ({ left: 10, top: 20, width: 60, height: 30 }) };
  const event = (key, target = row, currentTarget = row) => ({
    key,
    target,
    currentTarget,
    ctrlKey: false,
    metaKey: false,
    shiftKey: false,
    preventDefault() {
      this.prevented = true;
    },
    stopPropagation() {
      this.stopped = true;
    },
  });
  const first = f.context.rows.findIndex((row) => row.kind === "entry"),
    entry = f.context.rows[first].entry;
  for (const key of ["Enter", " "]) {
    const e = event(key, {});
    f.handleRowKeydown(e, first, entry);
    assert.equal(e.prevented, undefined);
    assert.equal(selected, 0);
  }
  f.handleRowKeydown(event("Enter"), first, entry);
  assert.equal(selected, 1);
  f.handleRowKeydown(event("ContextMenu"), first, entry);
  assert.equal(contextMenu.entry, entry);
  assert.deepEqual(JSON.parse(JSON.stringify(contextMenu.position)), { x: 34, y: 35 });
  for (const key of ["End", "Home", "ArrowDown", "PageDown", "PageUp"]) {
    f.handleRowKeydown(event(key), f.context.lastFocusedIndex, entry);
    await settle();
    assert.equal(f.focused.at(-1).index, f.context.lastFocusedIndex);
  }
  const allEvent = event("a");
  allEvent.ctrlKey = true;
  f.handleRowKeydown(allEvent, first, entry);
  assert.equal(all, 1);
  assert.equal(allEvent.stopped, true);
  f.handleListKeydown(event("End"));
  await settle();
  assert.equal(f.context.accessiblePageIndex, 2);
  f.handleListKeydown(event("Home"));
  await settle();
  assert.equal(f.context.accessiblePageIndex, 0);
});

test("actual accessible labels and keyboard actions keep separate occurrence owners for one entry", () => {
  const f = tableFixture();
  const entry = { uuid: "shared-entry", title: "Shared title", expired: true };
  const first = {
    kind: "entry",
    id: "occurrence-first",
    entry,
    reportValue: { column: "usage", text: "first report value" },
  };
  const second = {
    kind: "entry",
    id: "occurrence-second",
    entry,
    reportValue: { column: "usage", text: "second report value" },
  };
  f.context.rows = [
    { kind: "group", label: "First owner" },
    first,
    { kind: "group", label: "Second owner" },
    second,
  ];
  f.context.selectedUuids = new Set([entry.uuid]);
  const expected = ["First owner", "Second owner"];
  for (const [position, row] of [first, second].entries()) {
    const label = f.accessibleRowLabel(row);
    assert(label.includes("Shared title"));
    assert(label.includes(expected[position]));
    assert(!label.includes(expected[1 - position]));
    assert(label.includes(row.reportValue.text));
    assert(label.includes("table.selected") && label.includes("table.expired"));
  }
  assert.equal(f.context.accessibleGroups.size, 2);
  assert.equal(f.context.accessibleGroups.has(entry.uuid), false);
  const selected = [],
    menus = [];
  f.context.onselectentry = (current, occurrenceId) => selected.push({ current, occurrenceId });
  f.context.onentrycontextmenu = (_event, current, _point, occurrenceId) =>
    menus.push({ current, occurrenceId });
  const target = { getBoundingClientRect: () => ({ left: 0, top: 0, width: 60, height: 30 }) };
  for (const [index, row] of [
    [1, first],
    [3, second],
  ]) {
    const event = (key) => ({
      key,
      ctrlKey: false,
      metaKey: false,
      shiftKey: false,
      target,
      currentTarget: target,
      preventDefault() {},
      stopPropagation() {},
    });
    f.handleRowKeydown(event("Enter"), index, row.entry);
    f.handleRowKeydown(event("ContextMenu"), index, row.entry);
  }
  for (const received of [selected, menus]) {
    assert.equal(received.length, 2);
    assert.equal(received[0].current, entry);
    assert.equal(received[1].current, entry);
    assert.deepEqual(
      received.map((item) => item.occurrenceId),
      [first.id, second.id],
    );
  }
  f.context.screenReaderEnabled = false;
  assert.equal(f.context.accessibleGroups.size, 0);
  assert.equal(f.accessibleRowLabel(first), undefined);
});
