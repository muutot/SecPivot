import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import test from "node:test";
import { setImmediate as nextTurn } from "node:timers/promises";
import { runInNewContext } from "node:vm";
import { parse } from "svelte/compiler";
import ts from "typescript";

const component = readFileSync(
  new URL("../src/lib/components/EntryDetail.svelte", import.meta.url),
  "utf8",
).replace(/\r\n/g, "\n");
const tree = parse(component, { modern: true });
const script = component.match(/<script lang="ts">([^]*?)<\/script>/);
assert.ok(script, "Complete production detail script");
const source = ts.createSourceFile("EntryDetail.ts", script[1], ts.ScriptTarget.Latest, true);
const compilerOptions = { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None };
const names = [
  "detailSessionId",
  "scheduleNotesSave",
  "persistNotes",
  "resizeNotes",
  "enterNotesEdit",
  "onNotesViewClick",
  "onNotesViewKeydown",
  "onNotesLinkClick",
  "onNotesLinkKeydown",
];
const declarations = names.map((name) => {
  const matches = source.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert.equal(matches.length, 1, `Unique complete production ${name}`);
  assert.ok(matches[0].body, `Complete body ${name}`);
  return matches[0].getText(source);
});
const code = ts.transpileModule(`${declarations.join("\n")}\n({${names.join(",")}})`, {
  compilerOptions,
}).outputText;
const plain = (value) => JSON.parse(JSON.stringify(value));

function findNodes(root, predicate) {
  const found = [];
  function visit(node) {
    if (!node || typeof node !== "object") return;
    if (predicate(node)) found.push(node);
    for (const [key, value] of Object.entries(node)) {
      if (key === "parent") continue;
      if (Array.isArray(value)) value.forEach(visit);
      else if (value && typeof value === "object") visit(value);
    }
  }
  visit(root);
  return found;
}

function attribute(node, name) {
  const matches = node.attributes.filter(
    (value) => value.type === "Attribute" && value.name === name,
  );
  assert.equal(matches.length, 1, `Unique ${node.name}/${name}`);
  return matches[0];
}

function classText(node) {
  const value = node.attributes?.find(
    (item) => item.type === "Attribute" && item.name === "class",
  )?.value;
  return Array.isArray(value)
    ? value
        .filter((item) => item.type === "Text")
        .map((item) => item.data)
        .join("")
    : "";
}

function element(className) {
  const matches = findNodes(
    tree.fragment,
    (node) => node.type === "RegularElement" && classText(node).split(/\s+/).includes(className),
  );
  assert.equal(matches.length, 1, `Unique complete ${className}`);
  return matches[0];
}

function expression(attr) {
  const node = attr.expression ?? attr.value?.expression ?? attr.value?.[0]?.expression;
  assert.ok(
    node && Number.isInteger(node.start) && Number.isInteger(node.end),
    "Complete production attribute expression",
  );
  return component.slice(node.start, node.end);
}

function evaluate(attr, context) {
  const javascript = ts.transpileModule(`(() => (${expression(attr)}))();`, {
    compilerOptions,
  }).outputText;
  return runInNewContext(javascript, context);
}

function rule(selector) {
  assert.ok(tree.css?.children, "Complete actual stylesheet");
  const matches = tree.css.children.filter(
    (node) =>
      node.type === "Rule" &&
      component.slice(node.prelude.start, node.prelude.end).trim() === selector,
  );
  assert.equal(matches.length, 1, `Unique complete top-level CSS rule ${selector}`);
  const properties = Object.create(null);
  for (const declaration of matches[0].block.children) {
    assert.equal(declaration.type, "Declaration", `Complete declaration in ${selector}`);
    assert.ok(
      !(declaration.property in properties),
      `No duplicate ${selector}/${declaration.property}`,
    );
    properties[declaration.property] = declaration.value.trim();
  }
  return properties;
}

function notesFixture() {
  const entry = { uuid: "synthetic-entry", notes: "Old notes" };
  for (const key of ["password", "customFields", "totp", "attachments"]) {
    Object.defineProperty(entry, key, {
      get() {
        throw new Error(`Forbidden ${key} read`);
      },
    });
  }
  const state = {
    entry,
    notesDraft: entry.notes,
    notesDirty: false,
    notesSaving: false,
    notesSaveTimer: undefined,
    notesSaveVersion: 0,
    notesEditing: false,
    notesTextareaEl: null,
    notesViewEl: null,
  };
  const writes = [];
  const timers = [];
  const cleared = [];
  const notices = [];
  const opened = [];
  const current = {};
  const context = {
    tick: () => Promise.resolve(),
    detailView: { capture: () => current, isCurrent: (view) => view === current },
    vault: {
      getActiveSessionId: () => "synthetic-session",
      callInSession: async (session, callback) => {
        assert.equal(session, "synthetic-session");
        return callback();
      },
      updateEntries: async (ids, patch) => {
        writes.push(plain({ ids, patch }));
      },
    },
    setTimeout: (callback, delay) => {
      timers.push({ callback, delay });
      return timers.length;
    },
    clearTimeout: (id) => {
      cleared.push(id);
    },
    flash: (kind) => {
      notices.push(kind);
    },
    openExternalUrl: (value) => {
      opened.push(value);
    },
  };
  for (const key of Object.keys(state)) {
    Object.defineProperty(context, key, {
      get: () => state[key],
      set: (value) => {
        state[key] = value;
      },
    });
  }
  const api = runInNewContext(code, context);
  Object.assign(context, api);
  return { api, context, state, writes, timers, cleared, notices, opened };
}

test("scroll repair preserves the entire frozen production script and markup", () => {
  const styleStart = component.indexOf("<style>");
  assert.ok(styleStart > 0);
  assert.equal(
    createHash("sha256").update(component.slice(0, styleStart)).digest("hex"),
    "2b046e49da2a52bae47972dab0913ed7ae52d84a501ceb3364ef3d936dc88762",
    "Exact pre-style bytes from formatter d8f26bf2; no field/notes/session callback changes",
  );
});

test("the complete detail surface owns overflow while its body and fields cannot shrink away", () => {
  const detail = rule(".detail");
  assert.equal(detail.height, "100%");
  assert.equal(detail["min-width"], "0");
  assert.equal(detail["min-height"], "0");
  assert.equal(detail["overflow-x"], "hidden");
  assert.equal(detail["overflow-y"], "auto");
  assert.equal(detail["scroll-padding-block"], "8px");
  assert.equal(detail["scrollbar-color"], "var(--scrollbar-color) transparent");
  const body = rule(".detail-body");
  assert.equal(body.flex, "1 0 auto");
  assert.equal(body.overflow, "visible");
  assert.equal(body.padding, "12px 14px 16px");
  const fields = rule(".fields-scroll");
  assert.equal(fields.flex, "0 0 auto");
  assert.equal(fields.overflow, "visible");
  assert.ok(!("max-height" in fields));
  assert.ok(!("height" in fields));
});

test("natural fields preserve every row while the original notes surface fills spare height", () => {
  const layout = rule(".fields-layout");
  assert.equal(layout.display, "flex");
  assert.equal(layout["flex-direction"], "column");
  assert.equal(layout.height, "auto");
  assert.equal(layout["min-height"], "100%");
  const notes = rule(".notes-section");
  assert.equal(notes.flex, "1 1 0");
  assert.equal(notes["min-height"], "140px");
  assert.equal(notes.background, "var(--input-bg)");
  assert.equal(notes.margin, "12px -14px -16px");
  for (const selector of [".notes-view", ".notes-textarea"]) {
    const properties = rule(selector);
    assert.equal(properties["overflow-y"], "auto");
    assert.equal(properties["white-space"], "pre-wrap");
    assert.equal(properties["overflow-wrap"], "anywhere");
  }
  const children = element("fields-layout").fragment.nodes.filter(
    (node) => node.type === "RegularElement",
  );
  assert.deepEqual(children.map(classText), ["fields-scroll", "notes-section"]);
});

test("complete header and wrapping tabs retain all four actual handlers and close", () => {
  assert.equal(rule(".detail-head").flex, "0 0 auto");
  const tabs = rule(".detail-tabs");
  assert.equal(tabs.flex, "0 0 auto");
  assert.equal(tabs["flex-wrap"], "wrap");
  assert.equal(tabs["min-width"], "0");
  assert.equal(rule(".detail-tab").flex, "0 0 auto");
  assert.equal(rule(".detail-tab")["max-width"], "100%");
  const buttons = element("detail-tabs").fragment.nodes.filter(
    (node) => node.type === "RegularElement",
  );
  assert.equal(buttons.length, 4);
  const state = { activeTab: null, storage: 0, history: 0 };
  const context = {
    loadStorage: () => {
      state.storage += 1;
    },
    loadHistory: () => {
      state.history += 1;
    },
  };
  Object.defineProperty(context, "activeTab", {
    get: () => state.activeTab,
    set: (value) => {
      state.activeTab = value;
    },
  });
  for (const [index, expected] of ["fields", "meta", "attachments", "history"].entries()) {
    assert.equal(attribute(buttons[index], "role").value[0].data, "tab");
    evaluate(attribute(buttons[index], "onclick"), context)();
    assert.equal(state.activeTab, expected);
  }
  assert.equal(state.storage, 1);
  assert.equal(state.history, 1);
  const close = findNodes(
    element("detail-head").fragment,
    (node) =>
      node.type === "RegularElement" &&
      node.name === "button" &&
      node.attributes.some((attr) => attr.name === "onclick" && expression(attr) === "oncollapse"),
  );
  assert.equal(close.length, 1);
  let closes = 0;
  evaluate(attribute(close[0], "onclick"), {
    oncollapse: () => {
      closes += 1;
    },
  })();
  assert.equal(closes, 1);
});

test("complete notes keyboard and focus bodies retain editing and intrinsic reflow", async () => {
  const f = notesFixture();
  const focused = [];
  const selection = [];
  let intrinsicReads = 0;
  f.state.notesTextareaEl = {
    value: "Synthetic note",
    style: { height: "140px" },
    focus: () => {
      focused.push(true);
    },
    setSelectionRange: (start, end) => {
      selection.push([start, end]);
    },
    get scrollHeight() {
      intrinsicReads += 1;
      return 1200;
    },
  };
  let prevented = 0;
  evaluate(
    attribute(element("notes-view"), "onkeydown"),
    f.context,
  )({
    key: "Enter",
    preventDefault: () => {
      prevented += 1;
    },
  });
  await nextTurn();
  assert.equal(prevented, 1);
  assert.equal(f.state.notesEditing, true);
  assert.deepEqual(focused, [true]);
  assert.deepEqual(selection, [[14, 14]]);
  assert.equal(f.state.notesTextareaEl.style.height, "auto");
  assert.equal(intrinsicReads, 1);
  assert.equal(f.writes.length, 0);
});

test("complete input and blur callbacks preserve debounced notes-only persistence", async () => {
  const f = notesFixture();
  f.state.notesDraft = "Synthetic replacement notes";
  f.state.notesEditing = true;
  evaluate(attribute(element("notes-textarea"), "oninput"), f.context)();
  assert.equal(f.state.notesDirty, true);
  assert.equal(f.timers.length, 1);
  assert.equal(f.timers[0].delay, 800);
  evaluate(attribute(element("notes-textarea"), "onblur"), f.context)();
  await nextTurn();
  assert.equal(f.state.notesEditing, false);
  assert.equal(f.state.notesDirty, false);
  assert.equal(f.state.notesSaving, false);
  assert.deepEqual(f.writes, [
    { ids: ["synthetic-entry"], patch: { notes: "Synthetic replacement notes" } },
  ]);
  assert.deepEqual(f.cleared, [1]);
  assert.deepEqual(f.notices, ["notes"]);
});

test("complete note link bodies preserve click isolation and explicit keyboard activation", () => {
  const f = notesFixture();
  let stopped = 0;
  let prevented = 0;
  const click = {
    stopPropagation: () => {
      stopped += 1;
    },
  };
  const keyboard = (key) => ({
    key,
    stopPropagation: () => {
      stopped += 1;
    },
    preventDefault: () => {
      prevented += 1;
    },
  });
  f.api.onNotesLinkClick(click, "https://example.invalid/synthetic");
  f.api.onNotesLinkKeydown(keyboard("Enter"), "https://example.invalid/enter");
  f.api.onNotesLinkKeydown(keyboard(" "), "https://example.invalid/space");
  f.api.onNotesLinkKeydown(keyboard("Tab"), "https://example.invalid/refused");
  assert.equal(stopped, 3);
  assert.equal(prevented, 2);
  assert.deepEqual(f.opened, [
    "https://example.invalid/synthetic",
    "https://example.invalid/enter",
    "https://example.invalid/space",
  ]);
  assert.equal(f.state.notesEditing, false);
  assert.equal(f.writes.length, 0);
});
