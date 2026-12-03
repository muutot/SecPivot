import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";

const script = readFileSync("src/lib/components/Select.svelte", "utf8").match(
  /<script[^>]*>([^]*?)<\/script>/,
)[1];
const ast = ts.createSourceFile("Select.ts", script, ts.ScriptTarget.Latest, true);
const methods = ast.statements.filter(ts.isFunctionDeclaration);
assert(methods.some((method) => method.name?.text === "typeahead"));
const code = ts.transpileModule(methods.map((method) => method.getText(ast)).join("\n"), {
  compilerOptions: { target: ts.ScriptTarget.ES2022 },
}).outputText;

function fixture(
  labels = ["Alpha", "Banana", "Blue", "Black", "Éclair", "e\u0301cole", "😀code", "Zulu"],
) {
  const frames = [],
    changes = [],
    document = { activeElement: null, body: { appendChild() {} } };
  let now = 0;
  const c = {
    document,
    window: { innerHeight: 800 },
    performance: { now: () => now },
    options: labels.map((label, index) => ({ label, value: "value" + index })),
    value: "value0",
    disabled: false,
    disposed: false,
    open: false,
    pos: { top: 0, left: 0, width: 0 },
    highlight: -1,
    focusRequest: 0,
    prefix: "",
    prefixUntil: 0,
    requestAnimationFrame: (callback) => frames.push(callback),
    onchange: (value) => changes.push(value),
  };
  c.triggerEl = {
    isConnected: true,
    disabled: false,
    getBoundingClientRect: () => ({ left: 10, top: 100, bottom: 130, width: 200 }),
    focus: () => {
      document.activeElement = c.triggerEl;
    },
  };
  c.listEl = {
    isConnected: true,
    clientTop: 1,
    clientHeight: 80,
    scrollTop: 0,
    focus: () => {
      document.activeElement = c.listEl;
    },
    getBoundingClientRect: () => ({ top: 140 }),
    querySelector: (selector) => {
      const index = Number(selector.match(/data-index="(-?\d+)"/)[1]);
      if (index < 0 || index >= c.options.length) return null;
      return {
        getBoundingClientRect: () => ({
          top: 141 + index * 28 - c.listEl.scrollTop,
          bottom: 169 + index * 28 - c.listEl.scrollTop,
        }),
      };
    },
  };
  document.activeElement = c.triggerEl;
  runInNewContext(code, c);
  const event = (key, extra = {}) => ({
    key,
    defaultPrevented: false,
    isComposing: false,
    ctrlKey: false,
    altKey: false,
    metaKey: false,
    prevented: 0,
    stopped: 0,
    preventDefault() {
      this.prevented++;
    },
    stopPropagation() {
      this.stopped++;
    },
    ...extra,
  });
  return {
    c,
    changes,
    frames,
    event,
    now: (value) => {
      now = value;
    },
    settle: () => {
      while (frames.length) frames.shift()();
    },
  };
}

test("actual Select opens from keyboard and routes navigation before its deferred focus frame", () => {
  const f = fixture(),
    e = f.event("ArrowDown");
  f.c.onTriggerKeydown(e);
  assert.equal(f.c.open, true);
  assert.deepEqual({ ...f.c.pos }, { top: 134, left: 10, width: 200 });
  assert.equal(e.prevented, 1);
  f.c.onTriggerKeydown(f.event("End"));
  assert.equal(f.c.highlight, 7);
  assert(f.c.listEl.scrollTop > 0);
  assert.deepEqual(f.changes, []);
  f.settle();
  assert.equal(f.c.document.activeElement, f.c.listEl);
});

test("actual Select arrow Home End and prefix navigation reveal only its own portal", () => {
  const f = fixture();
  f.c.openMenu();
  f.settle();
  f.c.onListKeydown(f.event("End"));
  assert.equal(f.c.highlight, 7);
  const bottom = f.c.listEl.scrollTop;
  assert(bottom > 0);
  f.c.onListKeydown(f.event("Home"));
  assert.equal(f.c.highlight, 0);
  assert.equal(f.c.listEl.scrollTop, 0);
  f.c.onListKeydown(f.event("ArrowUp"));
  assert.equal(f.c.highlight, 7);
  assert.equal(f.c.listEl.scrollTop, bottom);
  f.c.onListKeydown(f.event("ArrowDown"));
  assert.equal(f.c.highlight, 0);
  f.c.onListKeydown(f.event("z"));
  assert.equal(f.c.highlight, 7);
  assert.equal(f.c.listEl.scrollTop, bottom);
  assert.deepEqual(f.changes, []);
});

test("actual Select prefix continuation cycles equal letters and normalizes Unicode labels", () => {
  const f = fixture();
  f.c.openMenu();
  f.c.onListKeydown(f.event("b"));
  assert.equal(f.c.highlight, 1);
  f.c.onListKeydown(f.event("b"));
  assert.equal(f.c.highlight, 2);
  f.c.onListKeydown(f.event("b"));
  assert.equal(f.c.highlight, 3);
  f.c.clearPrefix();
  f.c.highlight = 0;
  f.c.onListKeydown(f.event("b"));
  f.c.onListKeydown(f.event("l"));
  assert.equal(f.c.highlight, 2);
  f.c.clearPrefix();
  f.c.onListKeydown(f.event("É"));
  assert.equal(f.c.highlight, 4);
  f.c.onListKeydown(f.event("é"));
  assert.equal(f.c.highlight, 5);
  f.c.clearPrefix();
  f.c.onListKeydown(f.event("😀"));
  assert.equal(f.c.highlight, 6);
  assert.deepEqual(f.changes, []);
});

test("actual Select prefix has exact deadline and UTF16 bound and keeps misses list-owned", () => {
  const f = fixture();
  f.c.openMenu();
  f.c.onListKeydown(f.event("b"));
  f.now(749);
  f.c.onListKeydown(f.event("l"));
  assert.equal(f.c.highlight, 2);
  f.now(1499);
  f.c.onListKeydown(f.event("b"));
  assert.equal(f.c.prefix, "b");
  f.c.prefix = "a".repeat(127);
  f.c.prefixUntil = 3000;
  f.c.onListKeydown(f.event("x"));
  assert.equal(f.c.prefix.length, 128);
  f.c.onListKeydown(f.event("y"));
  assert.equal(f.c.prefix, "y");
  const miss = f.event("q");
  f.c.onListKeydown(miss);
  assert.equal(miss.prevented, 1);
  assert.equal(miss.stopped, 1);
  assert.deepEqual(f.changes, []);
});

test("actual Select leaves composing modified handled and whitespace input to their owners", () => {
  for (const extra of [
    { isComposing: true },
    { defaultPrevented: true },
    { ctrlKey: true },
    { altKey: true },
    { metaKey: true },
  ]) {
    const f = fixture();
    f.c.openMenu();
    const e = f.event("b", extra);
    f.c.onListKeydown(e);
    assert.equal(e.prevented, 0);
    assert.equal(e.stopped, 0);
    assert.equal(f.c.highlight, 0);
  }
  const f = fixture();
  f.c.openMenu();
  for (const key of ["\t", "\n", "\u007f", "Dead", "Shift"]) {
    const e = f.event(key);
    f.c.onListKeydown(e);
    assert.equal(e.prevented, 0);
    assert.equal(e.stopped, 0);
  }
});

test("actual Select commits only explicit Enter Space or pointer and preserves Escape Tab ownership", () => {
  for (const key of ["Enter", " "]) {
    const f = fixture();
    f.c.openMenu();
    f.c.onListKeydown(f.event("b"));
    assert.deepEqual(f.changes, []);
    f.c.onListKeydown(f.event(key));
    assert.deepEqual(f.changes, ["value1"]);
    assert.equal(f.c.open, false);
    assert.equal(f.c.document.activeElement, f.c.triggerEl);
  }
  for (const key of ["Escape", "Tab"]) {
    const f = fixture();
    f.c.openMenu();
    const e = f.event(key);
    f.c.onListKeydown(e);
    assert.equal(f.c.open, false);
    assert.deepEqual(f.changes, []);
    assert.equal(e.stopped, 1);
    assert.equal(e.prevented, key === "Escape" ? 1 : 0);
  }
  const f = fixture();
  f.c.openMenu();
  f.c.hoverOption(2);
  assert.equal(f.c.prefix, "");
  f.c.choose(2, "value2");
  assert.deepEqual(f.changes, ["value2"]);
});

test("actual Select focus frames refuse close reopen disposal disablement disconnect and focus transfer", () => {
  for (const stage of [
    "closed",
    "reopened",
    "disposed",
    "disabled",
    "trigger",
    "list",
    "focus",
    "replacement",
  ]) {
    const f = fixture();
    f.c.openMenu();
    const old = f.frames.shift();
    const sourceFocus = f.c.document.activeElement;
    if (stage === "closed") f.c.closeMenu();
    if (stage === "reopened") {
      f.c.closeMenu();
      f.c.openMenu();
    }
    if (stage === "disposed") f.c.disposed = true;
    if (stage === "disabled") f.c.disabled = true;
    if (stage === "trigger") f.c.triggerEl.isConnected = false;
    if (stage === "list") f.c.listEl.isConnected = false;
    if (stage === "focus") f.c.document.activeElement = {};
    if (stage === "replacement") f.c.triggerEl = { ...f.c.triggerEl };
    old();
    assert.notEqual(f.c.document.activeElement, f.c.listEl, stage);
    if (stage !== "focus") assert.equal(f.c.document.activeElement, sourceFocus, stage);
  }
});

test("actual Select rejects stale pointer indexes disabled publication and post-focus changes", () => {
  for (const stage of ["index", "value", "closed", "disabled", "disposed", "afterFocus"]) {
    const f = fixture();
    f.c.openMenu();
    if (stage === "index") {
      f.c.choose(100, "value1");
      continue;
    }
    if (stage === "value") f.c.options[1] = { value: "replacement", label: "Banana" };
    if (stage === "closed") f.c.closeMenu();
    if (stage === "disabled") f.c.disabled = true;
    if (stage === "disposed") f.c.disposed = true;
    if (stage === "afterFocus")
      f.c.triggerEl.focus = () => {
        f.c.disabled = true;
      };
    f.c.choose(1, "value1");
    assert.deepEqual(f.changes, [], stage);
  }
  for (const stage of ["empty", "disabled", "disposed", "detached"]) {
    const f = fixture();
    if (stage === "empty") f.c.options = [];
    if (stage === "disabled") f.c.disabled = true;
    if (stage === "disposed") f.c.disposed = true;
    if (stage === "detached") f.c.triggerEl.isConnected = false;
    f.c.openMenu();
    assert.equal(f.c.open, false);
    assert.equal(f.frames.length, 0);
  }
});
