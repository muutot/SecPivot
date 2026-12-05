import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { parse } from "svelte/compiler";
import ts from "typescript";
import { readCompleteFieldKeyboardHandler } from "./fixtures/entry-detail-field-keyboard.mjs";

const component = readFileSync(
  new URL("../src/lib/components/EntryDetail.svelte", import.meta.url),
  "utf8",
).replace(/\r\n/g, "\n");
const tree = parse(component, { modern: true });
const script = component.match(/<script lang="ts">([^]*?)<\/script>/);
assert.ok(script, "Complete actual production detail script");
const source = ts.createSourceFile("EntryDetail.ts", script[1], ts.ScriptTarget.Latest, true);
const editHandlers = source.statements.filter(
  (node) => ts.isFunctionDeclaration(node) && node.name?.text === "onEditKeydown",
);
assert.equal(editHandlers.length, 1, "Unique complete actual inline edit keyboard handler");
assert.ok(editHandlers[0].body);
const compilerOptions = { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None };
const code = ts.transpileModule(
  `${readCompleteFieldKeyboardHandler(component)}\n${editHandlers[0].getText(source)}\n({onFieldKeydown, onEditKeydown})`,
  { compilerOptions },
).outputText;

// A deterministic structural DOM boundary, not native activation emulation.
// Selector matching walks real fixture ancestry; no chosen closest/contains result
// is injected. Browser Element/SVG activation belongs to the actual UI gate.
class SyntheticElement {
  constructor(tagName, attributes = {}, parent = null) {
    this.tagName = tagName.toLowerCase();
    this.attributes = { ...attributes };
    this.parentElement = parent;
  }

  matches(selector) {
    const parsed = selector.match(/^([a-z][a-z0-9-]*)?(?:\[([a-z-]+)(?:="([^"]*)")?\])?$/);
    assert.ok(parsed && (parsed[1] || parsed[2]), `Supported structural selector ${selector}`);
    if (parsed[1] && this.tagName !== parsed[1]) return false;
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

function fixture() {
  const edits = [];
  let commits = 0;
  let cancels = 0;
  const api = runInNewContext(code, {
    Element: SyntheticElement,
    startEdit: (target) => {
      edits.push(target);
    },
    commitEdit: () => {
      commits += 1;
    },
    cancelEdit: () => {
      cancels += 1;
    },
  });
  const owner = new SyntheticElement("div", { role: "button", tabindex: "0" });
  const key = (value, target = owner, currentTarget = owner) => ({
    key: value,
    target,
    currentTarget,
    defaultPrevented: false,
    prevented: 0,
    stopped: 0,
    preventDefault() {
      this.defaultPrevented = true;
      this.prevented += 1;
    },
    stopPropagation() {
      this.stopped += 1;
    },
  });
  return { api, owner, key, edits, commits: () => commits, cancels: () => cancels };
}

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
  const values = node.attributes.filter((value) => value.name === name);
  assert.equal(values.length, 1, `Unique actual ${node.name}/${name}`);
  return values[0];
}

function expression(attr) {
  const node = attr.expression ?? attr.value?.expression ?? attr.value?.[0]?.expression;
  assert.ok(node && Number.isInteger(node.start) && Number.isInteger(node.end));
  return component.slice(node.start, node.end);
}

function evaluate(attr, context) {
  const javascript = ts.transpileModule(`(() => (${expression(attr)}))();`, {
    compilerOptions,
  }).outputText;
  return runInNewContext(javascript, context);
}

test("the complete outer handler preserves Enter and Space editing for every field target", () => {
  const targets = [
    { kind: "username" },
    { kind: "password" },
    { kind: "url" },
    { kind: "custom", name: "Synthetic field", protected: true },
  ];
  for (const target of targets) {
    for (const key of ["Enter", " "]) {
      for (const tagName of [null, "span"]) {
        const f = fixture();
        const origin = tagName ? new SyntheticElement(tagName, {}, f.owner) : f.owner;
        const event = f.key(key, origin);
        f.api.onFieldKeydown(event, target);
        assert.equal(event.prevented, 1);
        assert.equal(event.defaultPrevented, true);
        assert.equal(event.stopped, 0);
        assert.equal(f.edits.length, 1);
        assert.equal(f.edits[0], target, "The original complete edit target retains its identity");
      }
    }
  }
});

test("nested controls and SVG descendants keep Enter and Space without outer cancellation or editing", () => {
  const controls = [
    ["button", {}],
    ["button", { disabled: "" }],
    ["a", { href: "https://example.invalid/synthetic" }],
    ["input", {}],
    ["select", {}],
    ["textarea", {}],
    ["span", { role: "button" }],
    ["span", { role: "link" }],
    ["div", { contenteditable: "true" }],
    ["div", { contenteditable: "" }],
  ];
  for (const [tagName, attrs] of controls) {
    for (const key of ["Enter", " "]) {
      for (const depth of [0, 1, 2]) {
        const f = fixture();
        const control = new SyntheticElement(tagName, attrs, f.owner);
        const svg = new SyntheticSVGElement("svg", {}, control);
        const path = new SyntheticSVGElement("path", {}, svg);
        const event = f.key(key, [control, svg, path][depth]);
        f.api.onFieldKeydown(event, { kind: "custom", name: "Synthetic field", protected: true });
        assert.equal(event.prevented, 0, `${tagName}/${key}/${depth} preserves native ownership`);
        assert.equal(event.defaultPrevented, false);
        assert.equal(event.stopped, 0);
        assert.equal(f.edits.length, 0);
      }
    }
  }
});

test("plain descendants, non-Element targets and unrelated controls preserve the original boundary", () => {
  for (const tag of ["a", "div"]) {
    const f = fixture();
    const plain = new SyntheticElement(tag, { contenteditable: "false" }, f.owner);
    const event = f.key("Enter", plain);
    f.api.onFieldKeydown(event, { kind: "username" });
    assert.equal(event.prevented, 1);
    assert.equal(f.edits.length, 1);
  }
  for (const origin of [null, {}, new SyntheticElement("button")]) {
    const f = fixture();
    const event = f.key("Enter", origin);
    f.api.onFieldKeydown(event, { kind: "url" });
    assert.equal(event.prevented, 1);
    assert.equal(f.edits.length, 1);
  }
  const f = fixture();
  const event = f.key("Enter", new SyntheticElement("button"), null);
  f.api.onFieldKeydown(event, { kind: "url" });
  assert.equal(event.prevented, 1);
  assert.equal(f.edits.length, 1);
});

test("Escape, Tab and ordinary keys remain uncancelled for outer and nested origins", () => {
  for (const key of ["Escape", "Tab", "ArrowDown", "a"]) {
    const f = fixture();
    for (const origin of [f.owner, new SyntheticElement("input", {}, f.owner)]) {
      const event = f.key(key, origin);
      f.api.onFieldKeydown(event, { kind: "username" });
      assert.equal(event.prevented, 0);
      assert.equal(event.stopped, 0);
    }
    assert.equal(f.edits.length, 0);
  }
});

test("the complete inline input handler commits or cancels once without reentering outer editing", () => {
  for (const key of ["Enter", "Escape", " "]) {
    const f = fixture();
    const input = new SyntheticElement("input", {}, f.owner);
    const event = f.key(key, input);
    f.api.onEditKeydown(event);
    const preventedByInput = event.prevented;
    f.api.onFieldKeydown(event, { kind: "password" });
    assert.equal(event.prevented, preventedByInput);
    assert.equal(event.prevented, key === " " ? 0 : 1);
    assert.equal(event.stopped, 0);
    assert.equal(f.edits.length, 0);
    assert.equal(f.commits(), key === "Enter" ? 1 : 0);
    assert.equal(f.cancels(), key === "Escape" ? 1 : 0);
  }
});

test("all four complete actual field owners keep their edit targets and inline input bindings", () => {
  const owners = findNodes(
    tree.fragment,
    (node) =>
      node.type === "RegularElement" &&
      node.attributes.some(
        (attr) => attr.name === "onkeydown" && expression(attr).includes("onFieldKeydown("),
      ),
  );
  assert.equal(owners.length, 4);
  for (const [index, kind] of ["username", "password", "url", "custom"].entries()) {
    const owner = owners[index];
    assert.equal(attribute(owner, "role").value[0].data, "button");
    assert.equal(attribute(owner, "tabindex").value[0].data, "0");
    const inputs = findNodes(
      owner.fragment,
      (node) => node.type === "RegularElement" && node.name === "input",
    );
    assert.equal(inputs.length, 1);
    assert.equal(expression(attribute(inputs[0], "onkeydown")), "onEditKeydown");
    assert.equal(expression(attribute(inputs[0], "this")), "editInput");
    assert.equal(expression(attribute(inputs[0], "value")), "editValue");
    for (const protectedField of [false, true]) {
      const f = fixture();
      const field = { name: "Synthetic custom", protected: protectedField };
      const callback = evaluate(attribute(owner, "onkeydown"), { ...f.api, field });
      callback(f.key("Enter"));
      assert.deepEqual(JSON.parse(JSON.stringify(f.edits)), [
        kind === "custom" ? { kind, name: field.name, protected: field.protected } : { kind },
      ]);
      const event = f.key(" ", new SyntheticElement("button", {}, f.owner));
      callback(event);
      assert.equal(event.prevented, 0);
      assert.equal(f.edits.length, 1);
    }
  }
});
