import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";
import ts from "typescript";
import { effectiveShortcuts, dispatchShortcut } from "../src/lib/services/keyboard.ts";

const page = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
const script = page.match(/<script lang="ts">([^]*?)<\/script>/);
assert.ok(script, "Complete actual Page script");
const source = ts.createSourceFile("page.ts", script[1], ts.ScriptTarget.Latest, true);
assert.equal(source.parseDiagnostics.length, 0);
const handlers = source.statements.filter(
  (node) => ts.isFunctionDeclaration(node) && node.name?.text === "handleShortcutKeydown",
);
assert.equal(handlers.length, 1, "Unique complete actual Page capture handler");
assert.ok(handlers[0].body);
const code = ts.transpileModule(handlers[0].getText(source), {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;

// Structural native-target boundary only. Selector matching, closest and contains
// walk the fixture's ancestry; no chosen ownership result is injected. Native
// button activation, window capture and keyup focus are verified in the UI gate.
class SyntheticElement {
  constructor(tagName, attributes = {}, parent = null) {
    this.tagName = tagName.toUpperCase();
    this.attributes = { ...attributes };
    this.parentElement = parent;
  }

  get isContentEditable() {
    for (let node = this; node; node = node.parentElement) {
      if (!Object.hasOwn(node.attributes, "contenteditable")) continue;
      const value = node.attributes.contenteditable;
      if (value === "true" || value === "") return true;
      if (value === "false") return false;
    }
    return false;
  }

  matches(selector) {
    if (selector.startsWith(".")) {
      return (this.attributes.class ?? "").split(/\s+/).includes(selector.slice(1));
    }
    const parsed = selector.match(/^([a-z][a-z0-9-]*)?(?:\[([a-z-]+)(?:="([^"]*)")?\])?$/);
    assert.ok(parsed && (parsed[1] || parsed[2]), `Supported structural selector ${selector}`);
    if (parsed[1] && this.tagName !== parsed[1].toUpperCase()) return false;
    if (!parsed[2]) return true;
    if (!Object.hasOwn(this.attributes, parsed[2])) return false;
    return parsed[3] === undefined || this.attributes[parsed[2]] === parsed[3];
  }

  closest(selector) {
    const selectors = selector.split(",").map((part) => part.trim());
    for (let node = this; node; node = node.parentElement) {
      if (selectors.some((part) => node.matches(part))) return node;
    }
    return null;
  }

  contains(node) {
    for (let current = node; current; current = current.parentElement) {
      if (current === this) return true;
    }
    return false;
  }
}

class SyntheticSVGElement extends SyntheticElement {}

function fixture(shortcuts = {}) {
  const body = new SyntheticElement("body");
  const searchInput = new SyntheticElement("input", { class: "search-input" }, body);
  const focused = [];
  const actions = [];
  let activeElement = body;
  const entry = { uuid: "synthetic-entry" };
  const context = {
    $fileReloadApplying: false,
    isTcatoOverlay: false,
    currentVault: { readOnly: false },
    $activeContextMenu: null,
    busy: false,
    isCommandSurfaceOpen: () => false,
    groupIconDialogUuid: null,
    groupIconDraft: null,
    groupIconSaving: false,
    effectiveShortcuts,
    dispatchShortcut,
    get: (value) => value,
    appSettings: { keyboard: { shortcuts } },
    settings: { general: { focusSearchOnType: true } },
    toolbarEl: {
      focusSearch: (seed) => {
        focused.push(seed);
        activeElement = searchInput;
      },
    },
    entryFilterOwner: {},
    search: "Synthetic filter",
    tagView: {},
    expiryView: {},
    entryReportView: {},
    selection: { selectedEntry: entry, selectedUuids: new Set([entry.uuid]) },
    selectedGroup: "synthetic-group",
    openEntryDuplication: () => actions.push(["duplicate"]),
    handleSave: () => actions.push(["save"]),
    handleLock: () => actions.push(["lock"]),
    openEditEntry: (value) => actions.push(["edit", value]),
    copyEntryPassword: (value) => actions.push(["copy-password", value]),
    runAutoType: (...args) => actions.push(["autotype", ...args]),
    AUTOTYPE_PASSWORD_SEQUENCE: "{PASSWORD}",
    editor: { openCreate: () => actions.push(["new-entry"]) },
    locateSelectedInTree: () => actions.push(["locate-in-tree"]),
    askDeleteGroup: (...args) => actions.push(["delete-group", ...args]),
    askDeleteEntries: (...args) => actions.push(["delete-entries", ...args]),
    askDeleteEntry: (...args) => actions.push(["delete-entry", ...args]),
  };
  runInNewContext(code, context);
  const key = (value, target = body, extra = {}) => {
    activeElement = target;
    return {
      key: value,
      target,
      defaultPrevented: false,
      repeat: false,
      ctrlKey: false,
      altKey: false,
      metaKey: false,
      shiftKey: false,
      prevented: 0,
      stopped: 0,
      preventDefault() {
        this.defaultPrevented = true;
        this.prevented += 1;
      },
      stopPropagation() {
        this.stopped += 1;
      },
      ...extra,
    };
  };
  return { context, body, searchInput, focused, actions, key, active: () => activeElement };
}

test("the complete capture handler leaves native controls and SVG descendants their printable keys", () => {
  for (const [tagName, attrs] of [
    ["button", {}],
    ["button", { disabled: "" }],
    ["a", { href: "https://example.invalid/synthetic" }],
    ["span", { role: "button" }],
    ["span", { role: "link" }],
  ]) {
    for (const value of [" ", "a", "A"]) {
      for (const depth of [0, 1, 2, 3]) {
        const f = fixture();
        const owner = f.context.entryFilterOwner;
        const selected = f.context.selection.selectedUuids;
        const control = new SyntheticElement(tagName, attrs, f.body);
        const svg = new SyntheticSVGElement("svg", {}, control);
        const path = new SyntheticSVGElement("path", {}, svg);
        const text = new SyntheticElement("span", {}, control);
        const target = [control, svg, path, text][depth];
        assert.equal(f.body.contains(target), true);
        const event = f.key(value, target, { shiftKey: value === "A" });
        f.context.handleShortcutKeydown(event);
        assert.equal(event.defaultPrevented, false);
        assert.equal(event.prevented, 0);
        assert.equal(event.stopped, 0);
        assert.equal(f.active(), target);
        assert.equal(f.context.entryFilterOwner, owner);
        assert.equal(f.context.selection.selectedUuids, selected);
        assert.deepEqual(f.focused, []);
        assert.deepEqual(f.actions, []);
      }
    }
  }
});

test("body, list and ordinary descendants still seed type-to-search and replace its owner once", () => {
  for (const kind of ["body", "row", "text", "plain-link", "noneditable", "null"]) {
    for (const value of [" ", "a", "A"]) {
      const f = fixture();
      const row = new SyntheticElement("div", { role: "row", class: "entry-row" }, f.body);
      const targets = {
        body: f.body,
        row,
        text: new SyntheticElement("span", {}, row),
        "plain-link": new SyntheticElement("a", {}, row),
        noneditable: new SyntheticElement("span", { contenteditable: "false" }, row),
        null: null,
      };
      const owner = f.context.entryFilterOwner;
      const selected = f.context.selection.selectedUuids;
      const event = f.key(value, targets[kind], { shiftKey: value === "A" });
      f.context.handleShortcutKeydown(event);
      assert.equal(event.prevented, 1);
      assert.equal(event.stopped, 0);
      assert.deepEqual(f.focused, [value]);
      assert.equal(f.active(), f.searchInput);
      assert.notEqual(f.context.entryFilterOwner, owner);
      assert.equal(f.context.selection.selectedUuids, selected);
      assert.deepEqual(f.actions, []);
    }
  }
});

test("direct and inherited editing surfaces retain the existing input shortcut boundary", () => {
  for (const [tagName, attrs] of [
    ["input", {}],
    ["textarea", {}],
    ["select", {}],
    ["div", { contenteditable: "true" }],
    ["div", { contenteditable: "" }],
  ]) {
    for (const value of [" ", "a", "k"]) {
      const f = fixture();
      const control = new SyntheticElement(tagName, attrs, f.body);
      const target = tagName === "div" ? new SyntheticElement("span", {}, control) : control;
      const owner = f.context.entryFilterOwner;
      const event = f.key(value, target, { ctrlKey: value === "k" });
      f.context.handleShortcutKeydown(event);
      assert.equal(event.prevented, 0);
      assert.equal(f.context.entryFilterOwner, owner);
      assert.equal(f.active(), target);
      assert.deepEqual(f.focused, []);
      assert.deepEqual(f.actions, []);
    }
  }
});

test("explicit shortcuts on nested controls still dispatch before the printable ownership gate", () => {
  for (const mode of ["focus", "recorded-space", "clear", "save", "autotype"]) {
    const f = fixture(mode === "recorded-space" ? { "focus-search": "Space" } : {});
    const button = new SyntheticElement("button", {}, f.body);
    const target = new SyntheticSVGElement("path", {}, button);
    const owner = f.context.entryFilterOwner;
    const value = {
      focus: "k",
      "recorded-space": " ",
      clear: "k",
      save: "s",
      autotype: "v",
    }[mode];
    const event = f.key(value, target, {
      ctrlKey: mode !== "recorded-space",
      shiftKey: mode === "clear",
    });
    f.context.handleShortcutKeydown(event);
    assert.equal(event.prevented, 1);
    assert.equal(event.stopped, 0);
    if (mode === "focus" || mode === "recorded-space") {
      assert.deepEqual(f.focused, [undefined]);
      assert.equal(f.active(), f.searchInput);
    } else {
      assert.deepEqual(f.focused, []);
      assert.equal(f.active(), target);
    }
    if (mode === "clear") {
      assert.notEqual(f.context.entryFilterOwner, owner);
      assert.equal(f.context.search, "");
      assert.equal(f.context.tagView, null);
      assert.equal(f.context.expiryView, null);
      assert.equal(f.context.entryReportView, null);
    } else assert.equal(f.context.entryFilterOwner, owner);
    if (mode === "save") assert.deepEqual(f.actions, [["save"]]);
    else if (mode === "autotype") {
      assert.deepEqual(f.actions, [["autotype", f.context.selection.selectedEntry]]);
    } else assert.deepEqual(f.actions, []);
  }
});

test("type-to-search keeps its existing setting, toolbar and modifier admission", () => {
  for (const mode of ["disabled", "no-toolbar", "ctrl", "alt", "meta"]) {
    const f = fixture();
    if (mode === "disabled") f.context.settings.general.focusSearchOnType = false;
    if (mode === "no-toolbar") f.context.toolbarEl = null;
    const owner = f.context.entryFilterOwner;
    const event = f.key("x", f.body, {
      ctrlKey: mode === "ctrl",
      altKey: mode === "alt",
      metaKey: mode === "meta",
    });
    f.context.handleShortcutKeydown(event);
    assert.equal(event.prevented, 0);
    assert.equal(f.context.entryFilterOwner, owner);
    assert.deepEqual(f.focused, []);
    assert.deepEqual(f.actions, []);
  }
});

test("capture guards preserve consumed, repeat, busy, menu, modal, overlay and closed states", () => {
  for (const mode of [
    "prevented",
    "repeat",
    "busy",
    "menu",
    "modal",
    "overlay",
    "closed",
    "reload",
  ]) {
    const f = fixture();
    if (mode === "busy") f.context.busy = true;
    if (mode === "menu") f.context.$activeContextMenu = "synthetic-menu";
    if (mode === "modal") f.context.isCommandSurfaceOpen = () => true;
    if (mode === "overlay") f.context.isTcatoOverlay = true;
    if (mode === "closed") f.context.currentVault = null;
    if (mode === "reload") f.context.$fileReloadApplying = true;
    const owner = f.context.entryFilterOwner;
    const event = f.key(" ", f.body, {
      defaultPrevented: mode === "prevented",
      repeat: mode === "repeat",
    });
    f.context.handleShortcutKeydown(event);
    assert.equal(event.prevented, mode === "reload" ? 1 : 0);
    assert.equal(f.context.entryFilterOwner, owner);
    assert.deepEqual(f.focused, []);
    assert.deepEqual(f.actions, []);
  }
});

test("Delete and group-picker Escape preserve the original dispatch outside printable search", () => {
  for (const mode of ["tree", "entry", "entries", "readonly"]) {
    const f = fixture();
    const groupTree = new SyntheticElement("div", { class: "group-tree" }, f.body);
    const target = new SyntheticElement("button", {}, mode === "tree" ? groupTree : f.body);
    if (mode === "entries") f.context.selection.selectedUuids.add("synthetic-second");
    if (mode === "readonly") f.context.currentVault.readOnly = true;
    const event = f.key("Delete", target, { shiftKey: true });
    f.context.handleShortcutKeydown(event);
    assert.equal(event.prevented, mode === "readonly" ? 0 : 1);
    const expected =
      mode === "tree"
        ? [["delete-group", "synthetic-group", true]]
        : mode === "entries"
          ? [["delete-entries", true]]
          : mode === "readonly"
            ? []
            : [["delete-entry", f.context.selection.selectedEntry, true]];
    assert.deepEqual(f.actions, expected);
    assert.deepEqual(f.focused, []);
  }
  for (const saving of [false, true]) {
    const f = fixture();
    f.context.groupIconDialogUuid = "synthetic-group";
    f.context.groupIconDraft = {};
    f.context.groupIconSaving = saving;
    const event = f.key("Escape", new SyntheticElement("button", {}, f.body));
    f.context.handleShortcutKeydown(event);
    assert.equal(event.prevented, saving ? 0 : 1);
    assert.equal(f.context.groupIconDialogUuid, saving ? "synthetic-group" : null);
    assert.deepEqual(f.focused, []);
    assert.deepEqual(f.actions, []);
  }
});
