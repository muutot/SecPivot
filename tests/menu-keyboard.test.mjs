import test, { mock } from "node:test";
import assert from "node:assert/strict";
import { attachMenuKeyboard } from "../src/lib/utils/menu-keyboard.ts";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import ts from "typescript";
import { effectiveShortcuts, dispatchShortcut } from "../src/lib/services/keyboard.ts";

// Deterministic DOM seam for focus ownership/listener lifetime. Real Svelte
// mounting, native button activation and Tab traversal are verified in Edge.
class Element {
  constructor(doc, role = "", parent = null, disabled = false) {
    this.ownerDocument = doc;
    this.role = role;
    this.parent = parent;
    this.disabled = disabled;
    this.isConnected = true;
    this.children = [];
    parent?.children.push(this);
  }
  contains(node) {
    return node === this || this.children.some((child) => child.contains(node));
  }
  closest(selector) {
    if (selector === '[role="menu"]') {
      return this.role === "menu" ? this : (this.parent?.closest(selector) ?? null);
    }
    return this.role.startsWith("menuitem") ? this : (this.parent?.closest(selector) ?? null);
  }
  querySelectorAll() {
    return this.children.flatMap((child) => [
      ...(child.role.startsWith("menuitem") ? [child] : []),
      ...child.querySelectorAll(),
    ]);
  }
  querySelector(selector) {
    return selector === ".label" && this.label !== undefined ? { textContent: this.label } : null;
  }
  focus() {
    this.ownerDocument.activeElement = this;
    this.ownerDocument.emit("focusin", { target: this });
  }
  scrollIntoView() {
    this.scrolled = true;
  }
  click() {
    this.clicks = (this.clicks ?? 0) + 1;
  }
}

globalThis.HTMLElement = Element;

function fixture() {
  const listeners = new Map();
  const doc = {
    addEventListener(type, callback) {
      if (!listeners.has(type)) listeners.set(type, new Set());
      listeners.get(type).add(callback);
    },
    removeEventListener(type, callback) {
      listeners.get(type)?.delete(callback);
    },
    emit(type, event) {
      for (const callback of [...(listeners.get(type) ?? [])]) callback(event);
    },
  };
  doc.body = new Element(doc);
  const invoker = new Element(doc, "button", doc.body);
  invoker.focus();
  const root = new Element(doc, "menu", doc.body);
  const first = new Element(doc, "menuitemcheckbox", root);
  const disabled = new Element(doc, "menuitem", root, true);
  const last = new Element(doc, "menuitem", root);
  const nested = new Element(doc, "menu", root);
  const child = new Element(doc, "menuitem", nested);
  first.label = "Alpha";
  disabled.label = "Albatross";
  last.label = "Alpine";
  child.label = "项目 3";
  let closes = 0;
  const attach = (navigate, activate) =>
    attachMenuKeyboard(root, () => closes++, navigate, activate);
  function key(key, extras = {}) {
    const event = {
      key,
      target: doc.activeElement,
      defaultPrevented: false,
      stopped: false,
      preventDefault() {
        this.defaultPrevented = true;
      },
      stopPropagation() {
        this.stopped = true;
      },
      ...extras,
    };
    doc.emit("keydown", event);
    return event;
  }
  return { doc, root, invoker, first, last, child, disabled, attach, key, closes: () => closes };
}

test("Alt access keys activate exactly one current-level enabled leaf and clear typeahead", () => {
  const f = fixture();
  f.first.dataset = { menuAccessKey: "a" };
  f.last.dataset = { menuAccessKey: "b" };
  f.child.dataset = { menuAccessKey: "b" };
  f.disabled.dataset = { menuAccessKey: "b" };
  const dispose = f.attach();
  try {
    f.key("a");
    const event = f.key("B", { altKey: true });
    assert(event.defaultPrevented && event.stopped);
    assert.equal(f.doc.activeElement, f.last);
    assert.equal(f.last.clicks, 1);
    assert.equal(f.child.clicks, undefined);
    assert.equal(f.disabled.clicks, undefined);
    f.last.label = "Beta";
    f.key("b");
    assert.equal(f.doc.activeElement, f.last, "mnemonic clears prior prefix");
    assert.equal(f.last.clicks, 1, "unmodified prefix never activates");
    f.child.focus();
    f.key("b", { altKey: true });
    assert.equal(f.child.clicks, 1);
    assert.equal(f.last.clicks, 1);
  } finally {
    dispose();
  }
});

test("Alt access keys enter through the guarded submenu helper without a leaf click", () => {
  const f = fixture();
  f.last.dataset = { menuAccessKey: "2" };
  const entered = [];
  const dispose = f.attach(undefined, (row) => {
    entered.push(row);
    return true;
  });
  try {
    const event = f.key("2", { altKey: true });
    assert(event.defaultPrevented && event.stopped);
    assert.deepEqual(entered, [f.last]);
    assert.equal(f.last.clicks, undefined);
    f.key("2", { altKey: true, repeat: true });
    assert.deepEqual(entered, [f.last]);
  } finally {
    dispose();
  }
});

test("ambiguous metadata cycles focus, held repeats do nothing and misses retain modifiers", () => {
  const f = fixture();
  f.first.dataset = f.last.dataset = { menuAccessKey: "a" };
  const dispose = f.attach();
  try {
    f.key("a", { altKey: true });
    assert.equal(f.doc.activeElement, f.last);
    f.key("a", { altKey: true, repeat: true });
    assert.equal(f.doc.activeElement, f.last);
    f.key("a", { altKey: true });
    assert.equal(f.doc.activeElement, f.first);
    assert.equal(f.first.clicks, undefined);
    assert.equal(f.last.clicks, undefined);
    for (const key of ["z", "&", "项目", "😀", "F2"]) {
      const event = f.key(key, { altKey: true });
      assert(!event.defaultPrevented && !event.stopped, key);
    }
  } finally {
    dispose();
  }
});

test("AltGraph, Ctrl, Meta and IME refuse mnemonic activation", () => {
  const f = fixture();
  f.last.dataset = { menuAccessKey: "b" };
  const dispose = f.attach();
  try {
    for (const extras of [
      { altKey: true, ctrlKey: true },
      { altKey: true, metaKey: true },
      { altKey: true, isComposing: true },
      { altKey: true, getModifierState: (name) => name === "AltGraph" },
      { altKey: true, defaultPrevented: true },
    ]) {
      const event = f.key("b", extras);
      assert(!event.stopped);
      assert.equal(f.doc.activeElement, f.first);
      assert.equal(f.last.clicks, undefined);
    }
  } finally {
    dispose();
  }
});

test("synchronous focus handlers can retire, remove, disable or transfer the mnemonic row", () => {
  for (const kind of ["disconnect", "remove", "disable", "foreign-focus"]) {
    const f = fixture();
    f.last.dataset = { menuAccessKey: "b" };
    const focus = f.last.focus.bind(f.last);
    f.last.focus = () => {
      focus();
      if (kind === "disconnect") f.last.isConnected = false;
      if (kind === "remove") f.root.children = f.root.children.filter((row) => row !== f.last);
      if (kind === "disable") f.last.disabled = true;
      if (kind === "foreign-focus") f.invoker.focus();
    };
    let activations = 0;
    const dispose = f.attach(undefined, () => {
      activations++;
      return false;
    });
    try {
      assert.equal(f.key("b", { altKey: true }).defaultPrevented, true);
      assert.equal(activations, 0, kind);
      assert.equal(f.last.clicks, undefined, kind);
    } finally {
      dispose();
    }
  }
});

test("typeahead searches visible labels in the active level and repeated letters cycle enabled rows", () => {
  const f = fixture(),
    dispose = f.attach();
  f.first.textContent = "Alpha Ctrl+Q";
  try {
    assert.equal(f.key("a").defaultPrevented, true);
    assert.equal(f.doc.activeElement, f.last);
    f.key("a");
    assert.equal(f.doc.activeElement, f.first);
    f.key("a");
    assert.equal(f.doc.activeElement, f.last);
    f.key("l");
    assert.equal(f.doc.activeElement, f.last);
    f.key("p");
    assert.equal(f.doc.activeElement, f.last);
    const miss = f.key("q");
    assert(miss.defaultPrevented && miss.stopped);
    assert.equal(f.doc.activeElement, f.last);
    assert.notEqual(f.doc.activeElement, f.disabled);
    f.child.focus();
    f.key("项");
    assert.equal(f.doc.activeElement, f.child);
  } finally {
    dispose();
  }
});

test("typeahead normalizes NFC/case, handles Chinese and emoji, and falls back to textContent", () => {
  for (const [label, key] of [
    ["  E\u0301cole", "é"],
    ["项目 3", "项"],
    ["😀 Tools", "😀"],
  ]) {
    const f = fixture();
    f.last.label = label;
    const dispose = f.attach();
    try {
      f.key(key);
      assert.equal(f.doc.activeElement, f.last);
    } finally {
      dispose();
    }
  }
  const f = fixture();
  delete f.last.label;
  f.last.textContent = "Beta";
  const dispose = f.attach();
  try {
    f.key("b");
    assert.equal(f.doc.activeElement, f.last);
  } finally {
    dispose();
  }
});

test("typeahead has a 750ms deadline and 128 UTF16 bound without carrying stale prefixes", (t) => {
  let now = 0;
  t.mock.method(performance, "now", () => now);
  const f = fixture();
  f.first.label = "Apple";
  f.last.label = "Beta";
  const dispose = f.attach();
  try {
    f.key("a");
    now = 749;
    f.key("p");
    assert.equal(f.doc.activeElement, f.first);
    now = 1499;
    f.key("b");
    assert.equal(f.doc.activeElement, f.last);
    f.key("Home");
    for (let i = 0; i < 128; i++) f.key("a");
    f.key("b");
    assert.equal(f.doc.activeElement, f.last);
    f.key("Home");
    for (let i = 0; i < 64; i++) f.key("😀");
    f.key("b");
    assert.equal(f.doc.activeElement, f.last);
  } finally {
    dispose();
  }
});

test("navigation, level changes and native activation boundaries reset transient typeahead", () => {
  for (const key of [
    "ArrowDown",
    "ArrowUp",
    "Home",
    "End",
    "ArrowLeft",
    "ArrowRight",
    "Enter",
    " ",
  ]) {
    const f = fixture();
    f.first.label = "Apple";
    f.last.label = "Beta";
    const dispose = f.attach();
    try {
      f.key("a");
      f.key(key);
      f.key("b");
      assert.equal(f.doc.activeElement, f.last, key);
    } finally {
      dispose();
    }
  }
  const f = fixture();
  f.last.label = "Beta";
  const dispose = f.attach();
  try {
    f.key("a");
    f.child.focus();
    f.key("项");
    f.first.focus();
    f.key("b");
    assert.equal(f.doc.activeElement, f.last);
  } finally {
    dispose();
  }
});

test("modifier/IME/control input stays untouched while printable misses remain menu owned", () => {
  const f = fixture(),
    dispose = f.attach();
  try {
    for (const extras of [
      { altKey: true },
      { ctrlKey: true },
      { metaKey: true },
      { isComposing: true },
    ]) {
      const event = f.key("a", extras);
      assert(!event.stopped && !event.defaultPrevented);
    }
    for (const key of ["Dead", "Process", "\0", "\n"]) {
      const event = f.key(key);
      assert(!event.stopped && !event.defaultPrevented);
    }
    const miss = f.key("z");
    assert(miss.stopped && miss.defaultPrevented);
    assert.equal(f.doc.activeElement, f.first);
    f.doc.emit("click", { target: f.invoker });
    assert.equal(f.closes(), 1);
    assert.equal(f.key("a").stopped, false);
  } finally {
    dispose();
  }
});

test("navigation stays in its menu level and skips disabled rows", () => {
  const f = fixture();
  const dispose = f.attach();
  try {
    assert.equal(f.doc.activeElement, f.first);
    f.key("ArrowDown");
    assert.equal(f.doc.activeElement, f.last);
    f.key("ArrowDown");
    assert.equal(f.doc.activeElement, f.first);
    f.key("ArrowUp");
    assert.equal(f.doc.activeElement, f.last);
    f.key("Home");
    assert.equal(f.doc.activeElement, f.first);
    f.key("End");
    assert.equal(f.doc.activeElement, f.last);
    f.child.focus();
    f.key("Home");
    assert.equal(f.doc.activeElement, f.child);
    assert.equal(f.child.scrolled, true);
  } finally {
    dispose();
  }
});

test("Escape restores the invoker without recursively closing on focusin", () => {
  const f = fixture();
  const dispose = f.attach();
  const event = f.key("Escape");
  assert.equal(f.closes(), 1);
  assert.equal(f.doc.activeElement, f.invoker);
  assert.equal(event.defaultPrevented, true);
  assert.equal(event.stopped, true);
  f.doc.emit("click", { target: f.invoker });
  assert.equal(f.closes(), 1);
  dispose();
});

test("Tab leaves native traversal enabled and child Escape owns its layer", () => {
  const f = fixture();
  const dispose = f.attach((event) => event.key === "Escape");
  const childEscape = f.key("Escape");
  assert.equal(childEscape.defaultPrevented, true);
  assert.equal(f.closes(), 0);
  const tab = f.key("Tab", { shiftKey: true });
  assert.equal(tab.defaultPrevented, false);
  assert.equal(tab.stopped, true);
  assert.equal(f.doc.activeElement, f.invoker);
  assert.equal(f.closes(), 1);
  dispose();
});

test("outside focus or a nonfocusable outside click defeats cleanup restoration", () => {
  for (const byFocus of [true, false]) {
    const f = fixture();
    const dispose = f.attach();
    const outside = new Element(f.doc, "button", f.doc.body);
    if (byFocus) outside.focus();
    else f.doc.emit("click", { target: outside });
    dispose();
    assert.equal(f.closes(), 1);
    assert.equal(f.doc.activeElement, byFocus ? outside : f.first);
  }
});

test("unmount restores owned focus, removes listeners and skips a disconnected invoker", () => {
  for (const connected of [true, false]) {
    const f = fixture();
    const dispose = f.attach();
    f.invoker.isConnected = connected;
    dispose();
    assert.equal(f.doc.activeElement, connected ? f.invoker : f.first);
    f.key("Escape");
    f.doc.emit("click", { target: f.doc.body });
    assert.equal(f.closes(), 0);
  }
});

test("empty menus still focus a dismissible surface and respect consumed keys", () => {
  const f = fixture();
  f.root.children = [];
  const dispose = f.attach();
  assert.equal(f.doc.activeElement, f.root);
  f.key("Escape", { defaultPrevented: true });
  assert.equal(f.closes(), 0);
  f.key("ArrowDown");
  f.key("Escape");
  assert.equal(f.closes(), 1);
  assert.equal(f.doc.activeElement, f.invoker);
  dispose();
});

test("leaf activation keys keep native defaults but cannot reach page bubble shortcuts", () => {
  const f = fixture();
  const dispose = f.attach();
  for (const key of ["Enter", " "]) {
    const event = f.key(key);
    assert.equal(event.defaultPrevented, false);
    assert.equal(event.stopped, true);
  }
  dispose();
});

test("page capture shortcuts respect menus owned by recursive group components", () => {
  const source = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
  const script = source.match(/<script lang="ts">([\s\S]*?)<\/script>/)[1];
  const ast = ts.createSourceFile("page.ts", script, ts.ScriptTarget.Latest, true);
  const handler = ast.statements.find(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === "handleShortcutKeydown",
  );
  assert.ok(handler);
  const surface = ast.statements.find(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === "isCommandSurfaceOpen",
  );
  assert.ok(surface);
  const js = ts.transpileModule(surface.getText(ast) + "\n" + handler.getText(ast), {
    compilerOptions: { target: ts.ScriptTarget.ES2022 },
  }).outputText;
  const context = {
    isTcatoOverlay: false,
    currentVault: {},
    $activeContextMenu: "group-fixture",
    $fileReloadApplying: false,
    busy: false,
    groupIconDialogUuid: null,
    groupIconDraft: null,
    groupPropertiesDraft: null,
    customIconDraft: null,
    isAnyModalOpen: () => false,
    editor: { editorOpen: false },
    ...Object.fromEntries(
      [
        "groupModalOpen",
        "groupAutoTypeUuid",
        "groupMetaUuid",
        "reportOpen",
        "confirmState",
        "duplicationDraft",
        "groupDuplicationDraft",
        "entryTagDraft",
        "pendingEntryTagTarget",
        "pendingEntryQuickEditTarget",
        "pendingEntryPreviousParentTarget",
        "entryMoveGroupDraft",
        "entryColorDraft",
        "entryIconDraft",
        "entryMenu",
        "blankMenu",
        "toolbarMenu",
        "columnMenu",
        "advancedSearchOpen",
        "autotypePick",
        "remoteConflict",
        "emergencyExportOpen",
        "xmlExportDraft",
        "kdbxExportDraft",
        "remoteUploadDraft",
        "dbMetaOpen",
        "dbSettingsOpen",
        "similarOpen",
        "expiredOpen",
        "largeOpen",
        "timelineOpen",
        "historyEventsDraft",
        "databaseChangesDraft",
        "lastPassCsvPrompt",
        "hibpOpen",
        "faviconDialog",
        "maintenancePrompt",
        "importStatus",
      ].map((key) => [key, null]),
    ),
    effectiveShortcuts,
    dispatchShortcut,
    appSettings: { keyboard: { shortcuts: {} } },
    get: (value) => value,
    settings: { general: { focusSearchOnType: false } },
    saves: 0,
    handleSave: () => context.saves++,
    locateSelectedInTree: () => {},
  };
  const event = {
    key: "s",
    ctrlKey: true,
    altKey: false,
    shiftKey: false,
    metaKey: false,
    target: null,
    preventDefault() {},
  };
  runInNewContext(js, context);
  context.handleShortcutKeydown(event);
  assert.equal(context.saves, 0, "a group menu must block global Save before document capture");
  context.$activeContextMenu = null;
  context.handleShortcutKeydown(event);
  assert.equal(context.saves, 1, "Save must work again after menu dismissal");
  context.$fileReloadApplying = true;
  context.handleShortcutKeydown(event);
  assert.equal(context.saves, 1, "native reload commit must block overlapping shortcut actions");
  context.$fileReloadApplying = false;
  for (const key of [
    "maintenancePrompt",
    "importStatus",
    "xmlExportDraft",
    "kdbxExportDraft",
    "remoteUploadDraft",
    "groupIconDraft",
    "groupPropertiesDraft",
    "groupDuplicationDraft",
    "customIconDraft",
    "pendingEntryPreviousParentTarget",
    "entryMoveGroupDraft",
    "historyEventsDraft",
    "databaseChangesDraft",
    "lastPassCsvPrompt",
  ]) {
    context[key] = { id: Symbol("synthetic-owner"), busy: false };
    if (key === "groupIconDraft") context.groupIconDialogUuid = "synthetic";
    context.handleShortcutKeydown(event);
    assert.equal(context.saves, 1, `${key} blocks Save independently of busy and native menus`);
    context[key] = null;
    if (key === "groupIconDraft") context.groupIconDialogUuid = null;
  }
  context.handleShortcutKeydown(event);
  assert.equal(context.saves, 2, "dismissed command surfaces release Save ownership");
});

test("consumed menu keys refresh the actual idle deadline and cleanup removes the activity listener", () => {
  const source = readFileSync(new URL("../src/lib/services/security.ts", import.meta.url), "utf8");
  const ast = ts.createSourceFile("security.ts", source, ts.ScriptTarget.Latest, true);
  const names = [
    "clearIdleTimer",
    "lockIdleVault",
    "checkIdleDeadline",
    "armIdleLock",
    "onActivity",
    "installAutoLock",
  ];
  const functions = names.map((name) => {
    const node = ast.statements.find(
      (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
    );
    assert.ok(node);
    return node.getText(ast).replace(/^export /, "");
  });
  const js = ts.transpileModule(
    "let idleTimer = null; let idleDeadline = 0; let idleLockAttempt = null; let nativeIdleMode = false; let nativeFallbackDeadline = 0;\n" +
      functions.join("\n"),
    { compilerOptions: { target: ts.ScriptTarget.ES2022 } },
  ).outputText;
  const listeners = [];
  const capture = (options) => options === true || options?.capture === true;
  mock.timers.enable({ apis: ["setTimeout", "Date"], now: 1000 });
  const context = {
    Date,
    setTimeout,
    clearTimeout,
    window: {
      addEventListener(type, callback, options) {
        listeners.push({ type, callback, capture: capture(options) });
      },
      removeEventListener(type, callback, options) {
        const index = listeners.findIndex(
          (item) =>
            item.type === type && item.callback === callback && item.capture === capture(options),
        );
        if (index >= 0) listeners.splice(index, 1);
      },
    },
    appSettings: {
      security: { autoLockMinutes: 1 },
      subscribe(callback) {
        callback(this);
        return () => {};
      },
    },
    get: (value) => value,
    vault: { get: () => ({}) },
    locks: 0,
    installNativeApplicationIdle: () => ({ activity: () => {}, dispose: () => {} }),
    lockVaultAutomatically: async () => context.locks++,
  };
  context.document = context.window;
  const f = fixture();
  const disposeMenu = f.attach();
  let disposeActivity;
  try {
    runInNewContext(js, context);
    disposeActivity = context.installAutoLock();
    mock.timers.tick(45_000);
    // Window capture precedes document capture; stopped events never bubble.
    for (const item of listeners.filter((item) => item.type === "keydown" && item.capture))
      item.callback({ isTrusted: false });
    const event = f.key("ArrowDown");
    if (!event.stopped)
      for (const item of listeners.filter((item) => item.type === "keydown" && !item.capture))
        item.callback({ isTrusted: false });
    mock.timers.tick(15_001);
    assert.equal(context.locks, 0, "menu activity must defeat the old idle deadline");
    mock.timers.tick(45_000);
    assert.equal(context.locks, 1, "inactivity still locks at the refreshed deadline");
    disposeActivity();
    assert.equal(listeners.length, 0);
  } finally {
    disposeActivity?.();
    disposeMenu();
    mock.timers.reset();
  }
});
