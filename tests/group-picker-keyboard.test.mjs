import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import { pathToFileURL } from "node:url";
import test from "node:test";
import ts from "typescript";
import { compileModule, parse } from "svelte/compiler";
import { get, writable } from "svelte/store";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const require = createRequire(import.meta.url);
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);
const modules = new Map();
for (const name of ["utils/tree", "utils/keepass-icons", "i18n", "utils/escape-stack"]) {
  modules.set(`$lib/${name}`, await import(`$lib/${name}`));
}
const pickerSource = readFileSync("src/lib/components/GroupPicker.svelte", "utf8");
const modalSource = readFileSync("src/lib/components/ModalShell.svelte", "utf8");
const tree = parse(pickerSource, { modern: true });
const elements = [];
function walk(value) {
  if (!value || typeof value !== "object") return;
  if (Array.isArray(value)) {
    value.forEach(walk);
    return;
  }
  if (value.type === "RegularElement" || value.type === "SvelteWindow") elements.push(value);
  for (const [key, child] of Object.entries(value)) {
    if (key !== "parent") walk(child);
  }
}
walk(tree.fragment);
function element(className) {
  const found = elements.filter((node) =>
    node.attributes?.some((attr) => attr.name === "class" && attr.value?.[0]?.data === className),
  );
  assert.equal(found.length, 1, className);
  return found[0];
}
function expression(node, name, source = pickerSource) {
  const label = `${node.name}.${name}`;
  const attributes = (node.attributes ?? []).filter(
    (attr) => attr.type === "Attribute" && attr.name === name,
  );
  assert.equal(attributes.length, 1, label);
  const value = attributes[0].value;
  if (Array.isArray(value)) assert.equal(value.length, 1, label);
  const tag = Array.isArray(value) ? value[0] : value;
  assert.equal(tag?.type, "ExpressionTag", label);
  const body = tag.expression;
  assert.ok(body && typeof body.type === "string", label);
  assert.ok(Number.isInteger(body.start) && Number.isInteger(body.end), label);
  assert.ok(body.start >= 0 && body.start < body.end && body.end <= source.length, label);
  return source.slice(body.start, body.end);
}
const triggerNode = element("picker-trigger");
const panelNode = element("picker-panel");
const rowNode = element("picker-row");
const crumbNode = element("crumb-link");
const confirmNode = element("picker-confirm");

// Compile each complete production script. Only props, store auto-subscription
// syntax and DOM/service boundaries are fixture seams. Click callbacks below
// are the complete actual markup expressions, not recreated browse logic.
function compile(source, hooks) {
  const scripts = [...source.matchAll(/<script lang="ts">([^]*?)<\/script>/g)];
  assert.equal(scripts.length, 1);
  const script = scripts[0][1]
    .replaceAll("$props()", "globalThis.fixtureProps")
    .replaceAll("$appSettings", "globalThis.fixtureSettings");
  const compiled = compileModule(ts.transpile(script + hooks, { target: ts.ScriptTarget.ESNext }), {
    generate: "client",
  }).js.code;
  return ts.transpile(compiled, {
    target: ts.ScriptTarget.ES2022,
    module: ts.ModuleKind.CommonJS,
  });
}
const pickerCode = compile(
  pickerSource,
  `
export const fixtureRead = () => ({ open, browseUuid, value, current: current?.uuid,
  chain: chain.map(group => group.uuid) });
export const fixtureHandlers = { handleKeydown, handleClickOutside, toggle, close, commit };
export const fixtureBind = (element: HTMLDivElement) => pickerEl = element;
export const fixtureValue = (uuid: string) => value = uuid;
export const fixtureRow = (child: VaultGroup) => (${expression(rowNode, "onclick")});
export const fixtureCrumb = (crumb: VaultGroup) => (${expression(crumbNode, "onclick")});
export const fixtureConfirm = (${expression(confirmNode, "onclick")});
`,
);
const modalCode = compile(
  modalSource,
  `
export const fixtureKeydown = handleKeydown;
export const fixtureBind = (element: HTMLDivElement) => dialogRef = element;
`,
);

function fixture(ctx) {
  const doc = { activeElement: null };
  const commits = [],
    modalCloses = [],
    disposers = [];
  const settings = writable({ general: { language: "en" } });
  // Real bound DOM nodes have a nonplain prototype and are not rune proxies.
  class FixtureElement {}
  function dom(tagName = "DIV", parent = null) {
    const value = Object.assign(new FixtureElement(), {
      tagName,
      parent,
      tabIndex: tagName === "BUTTON" ? 0 : -1,
      matches: () => false,
      getClientRects: () => [{}],
      contains(target) {
        for (let current = target; current; current = current.parent) {
          if (current === this) return true;
        }
        return false;
      },
      closest(selector) {
        if (selector !== "button") return null;
        for (let current = this; current; current = current.parent) {
          if (current.tagName === "BUTTON") return current;
        }
        return null;
      },
      focus(options) {
        this.focusOptions = options;
        doc.activeElement = this;
      },
    });
    return value;
  }
  function load(code, props) {
    const exports = {};
    const context = { fixtureProps: props, fixtureSettings: get(settings) };
    function importModule(name) {
      if (name === "svelte/internal/client") return client;
      if (name === "$lib/services/settings") return { appSettings: settings };
      if (name === "$lib/utils/liquid-glass") return { liquidGlass: () => {} };
      if (modules.has(name)) return modules.get(name);
      if (name.endsWith(".svelte")) return { default: () => {} };
      throw new Error(`Unexpected complete-script import ${name}`);
    }
    const disposeRoot = client.effect_root(() => {
      new Function("exports", "require", "globalThis", "document", "getComputedStyle", code)(
        exports,
        importModule,
        context,
        doc,
        () => ({ visibility: "visible" }),
      );
    });
    let disposed = false;
    const dispose = () => {
      if (disposed) return;
      disposed = true;
      disposeRoot();
    };
    disposers.push(dispose);
    return { exports, dispose };
  }
  ctx.after(() => disposers.reverse().forEach((dispose) => dispose()));
  const dialog = dom();
  const pickerRoot = dom("DIV", dialog);
  const trigger = dom("BUTTON", pickerRoot);
  const panel = dom("DIV", pickerRoot);
  const row = dom("BUTTON", panel);
  const rowLabel = dom("SPAN", row);
  const crumb = dom("BUTTON", panel);
  const confirm = dom("BUTTON", panel);
  pickerRoot.querySelector = () => trigger;
  dialog.querySelectorAll = () => [trigger, row, crumb, confirm];
  const modal = load(modalCode, {
    title: "Synthetic editor",
    closeOnEscape: true,
    onclose: () => modalCloses.push("outer"),
  }).exports;
  modal.fixtureBind(dialog);
  const child = { uuid: "child", name: "Child", entries: [], children: [] };
  const root = { uuid: "root", name: "Root", entries: [], children: [child] };
  let picker;
  picker = load(pickerCode, {
    groups: [root],
    value: "root",
    onchange(uuid) {
      commits.push(uuid);
      picker.fixtureValue(uuid);
    },
  }).exports;
  picker.fixtureBind(pickerRoot);
  trigger.onclick = picker.fixtureHandlers.toggle;
  row.onclick = picker.fixtureRow(child);
  crumb.onclick = picker.fixtureCrumb(root);
  confirm.onclick = picker.fixtureConfirm;
  client.flush();
  function event(key, target = panel, extra = {}) {
    return {
      key,
      target,
      shiftKey: false,
      defaultPrevented: false,
      propagationStopped: false,
      preventDefault() {
        this.defaultPrevented = true;
      },
      stopPropagation() {
        this.propagationStopped = true;
      },
      ...extra,
    };
  }
  function key(key, target = panel, extra = {}) {
    const e = event(key, target, extra);
    if (trigger.contains(target) || panel.contains(target)) picker.fixtureHandlers.handleKeydown(e);
    if (!e.propagationStopped) modal.fixtureKeydown(e);
    // Deterministic native/default-click seam; Edge checks actual dispatch.
    const button = target.closest("button");
    if (key === "Enter" && !e.defaultPrevented && button) {
      button.onclick?.({ detail: 0, stopPropagation() {} });
    }
    client.flush();
    return e;
  }
  function nested() {
    const nestedDialog = dom();
    nestedDialog.querySelectorAll = () => [];
    const loaded = load(modalCode, {
      title: "Synthetic nested dialog",
      closeOnEscape: true,
      onclose: () => modalCloses.push("nested"),
    });
    loaded.exports.fixtureBind(nestedDialog);
    client.flush();
    return { ...loaded, dialog: nestedDialog };
  }
  return {
    ...picker.fixtureHandlers,
    read: picker.fixtureRead,
    modal,
    modalCloses,
    commits,
    event,
    key,
    nested,
    doc,
    trigger,
    panel,
    row,
    rowLabel,
    crumb,
    confirm,
  };
}

test("picker Escape retires browsing, preserves the editor and restores trigger focus", (ctx) => {
  const f = fixture(ctx);
  f.toggle();
  f.key("Enter", f.rowLabel);
  f.key("Enter", f.confirm);
  assert.deepEqual(f.commits, ["child"]);
  f.toggle();
  assert.equal(f.read().current, "child");
  f.key("Enter", f.crumb);
  assert.equal(f.read().current, "root");
  const e = f.key("Escape");
  assert.equal(e.defaultPrevented, true);
  assert.equal(e.propagationStopped, true);
  assert.equal(f.read().open, false);
  assert.equal(f.read().browseUuid, null);
  assert.equal(f.read().value, "child");
  assert.deepEqual(f.commits, ["child"]);
  assert.deepEqual(f.modalCloses, []);
  assert.equal(f.doc.activeElement, f.trigger);
  assert.deepEqual(f.trigger.focusOptions, { preventScroll: true });
  f.key("Escape", f.trigger);
  assert.deepEqual(f.modalCloses, ["outer"]);
});

test("button Enter keeps native child, breadcrumb, confirm and trigger activation", (ctx) => {
  const f = fixture(ctx);
  f.key("Enter", f.trigger);
  assert.equal(f.read().open, true);
  const e = f.key("Enter", f.rowLabel);
  assert.equal(e.defaultPrevented, false);
  assert.equal(e.propagationStopped, true);
  assert.equal(f.read().open, true);
  assert.equal(f.read().current, "child");
  assert.deepEqual(f.commits, []);
  f.key("Enter", f.crumb);
  assert.equal(f.read().current, "root");
  assert.deepEqual(f.commits, []);
  f.key("Enter", f.row);
  f.key("Enter", f.confirm);
  assert.deepEqual(f.commits, ["child"]);
  f.key("Enter", f.trigger);
  f.key("Enter", f.trigger);
  assert.equal(f.read().open, false);
  assert.deepEqual(f.commits, ["child"]);
});

test("nonbutton Enter confirms the browsed group exactly once", (ctx) => {
  const f = fixture(ctx);
  f.toggle();
  f.key("Enter", f.row);
  const e = f.key("Enter");
  assert.equal(e.defaultPrevented, true);
  assert.equal(e.propagationStopped, true);
  assert.equal(f.read().open, false);
  assert.deepEqual(f.commits, ["child"]);
  f.handleKeydown(f.event("Enter"));
  assert.deepEqual(f.commits, ["child"]);
});

test("picker leaves both actual outer modal Tab boundaries intact while open", (ctx) => {
  const f = fixture(ctx);
  f.toggle();
  f.confirm.focus();
  const forward = f.key("Tab", f.confirm);
  assert.equal(forward.defaultPrevented, true);
  assert.equal(forward.propagationStopped, false);
  assert.equal(f.doc.activeElement, f.trigger);
  const backward = f.key("Tab", f.trigger, { shiftKey: true });
  assert.equal(backward.defaultPrevented, true);
  assert.equal(f.doc.activeElement, f.confirm);
  f.row.focus();
  assert.equal(f.key("Tab", f.row).defaultPrevented, false);
  assert.equal(f.read().open, true);
  assert.deepEqual(f.commits, []);
});

test("foreign, closed and consumed keys cannot mutate or steal picker ownership", (ctx) => {
  const f = fixture(ctx);
  const closed = f.event("Escape");
  f.handleKeydown(closed);
  assert.equal(closed.defaultPrevented, false);
  f.toggle();
  for (const key of ["Escape", "Enter"]) {
    const consumed = f.event(key, f.panel, { defaultPrevented: true });
    f.handleKeydown(consumed);
    assert.equal(consumed.propagationStopped, false);
    const foreign = f.event(key, { parent: null });
    f.handleKeydown(foreign);
    assert.equal(foreign.defaultPrevented, false);
    assert.equal(foreign.propagationStopped, false);
  }
  assert.equal(f.read().open, true);
  assert.deepEqual(f.commits, []);
});

test("a real nested modal scope owns foreign Escape without closing the editor or picker", (ctx) => {
  const f = fixture(ctx);
  f.toggle();
  const nested = f.nested();
  const e = f.event("Escape", nested.dialog);
  f.handleKeydown(e);
  f.modal.fixtureKeydown(e);
  assert.equal(e.defaultPrevented, false);
  nested.exports.fixtureKeydown(e);
  assert.equal(e.defaultPrevented, true);
  assert.deepEqual(f.modalCloses, ["nested"]);
  assert.equal(f.read().open, true);
  assert.deepEqual(f.commits, []);
  nested.dispose();
  f.key("Escape");
  assert.deepEqual(f.modalCloses, ["nested"]);
  assert.equal(f.read().open, false);
});

test("keyboard bindings stay on the trigger and listbox while clicks retain actual handlers", () => {
  const windows = elements.filter((node) => node.type === "SvelteWindow");
  assert.equal(windows.length, 1);
  assert.equal(
    windows[0].attributes.some((attr) => attr.name === "onkeydown"),
    false,
  );
  assert.equal(expression(windows[0], "onclick"), "handleClickOutside");
  const bindings = elements.filter((node) =>
    node.attributes?.some((attr) => attr.name === "onkeydown"),
  );
  assert.deepEqual(bindings, [triggerNode, panelNode]);
  assert.equal(expression(triggerNode, "onkeydown"), "handleKeydown");
  assert.equal(expression(panelNode, "onkeydown"), "handleKeydown");
  assert.equal(expression(triggerNode, "onclick"), "toggle");
  assert.equal(rowNode.name, "button");
  assert.equal(crumbNode.name, "button");
  assert.equal(confirmNode.name, "button");
  assert.equal(pickerSource.includes("acquireEscapeScope"), false);
});

test("callback extraction accepts exact Svelte expression shapes and refuses ambiguity", () => {
  for (const [source, array] of [
    ["<button onclick={handleClick}></button>", false],
    ['<button onclick="{handleClick}"></button>', true],
  ]) {
    const button = parse(source, { modern: true }).fragment.nodes[0];
    const attribute = button.attributes.find((attr) => attr.name === "onclick");
    assert.equal(Array.isArray(attribute.value), array);
    assert.equal(expression(button, "onclick", source), "handleClick");
    const tag = array ? attribute.value[0] : attribute.value;
    const text = { type: "Text", data: "synthetic" };
    for (const value of [
      true,
      [],
      [tag, tag],
      [text, tag],
      text,
      { type: "UnknownTag", expression: tag.expression },
      { type: "ExpressionTag" },
      { ...tag, expression: { ...tag.expression, start: -1 } },
      { ...tag, expression: { ...tag.expression, end: source.length + 1 } },
    ]) {
      const malformed = { ...button, attributes: [{ ...attribute, value }] };
      assert.throws(() => expression(malformed, "onclick", source), /button\.onclick/);
    }
    assert.throws(() => expression(button, "missing", source), /button\.missing/);
    const duplicate = { ...button, attributes: [attribute, attribute] };
    assert.throws(() => expression(duplicate, "onclick", source), /button\.onclick/);
  }
});
