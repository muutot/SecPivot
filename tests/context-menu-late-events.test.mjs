import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";

const source = readFileSync("src/lib/components/ContextMenu.svelte", "utf8").match(
  /<script lang="ts">([^]*?)<\/script>/,
)[1];
const ast = ts.createSourceFile("ContextMenu.ts", source, ts.ScriptTarget.Latest, true);
const names = [
  "expanded",
  "toggle",
  "itemAt",
  "anchorItem",
  "close",
  "dispatch",
  "pointerHover",
  "hoverItem",
  "navigateSubmenu",
  "enterSubmenu",
];
const bodies = names.map((name) => {
  const nodes = ast.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert.equal(nodes.length, 1, `complete actual ${name} body`);
  return nodes[0].getText(ast);
});
const code = ts.transpileModule(
  "let items = initialItems; let openSubmenu = []; const maxDepth = 8;\n" +
    bodies.join("\n") +
    "\nexports.api = { " +
    names.join(",") +
    " }; exports.state = () => ({ items, path: openSubmenu }); exports.replace = value => items = value; exports.setPath = value => openSubmenu = value;",
  { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } },
).outputText;

const row = (id, children) => ({
  id,
  label: id,
  icon: "search",
  ...(children ? { children } : {}),
});
function fixture(initialItems) {
  const ticks = [],
    focused = [],
    actions = [];
  const context = {
    exports: {},
    initialItems,
    document: { activeElement: null },
    tick: () => new Promise((resolve) => ticks.push(resolve)),
    focusMenuItem: (value) => {
      focused.push(value);
      context.document.activeElement = value;
    },
    menuItems: (value) => value.rows ?? [],
    onaction: (id) => actions.push(id),
    onclose: () => actions.push("closed"),
  };
  runInNewContext(code, context);
  const { api, state, replace, setPath } = context.exports;
  function anchor(path, id) {
    const root = {};
    const child = { isConnected: true, name: "synthetic-child" };
    const menu = { rows: [child], getAttribute: (name) => (name === "role" ? "menu" : null) };
    const owner = {
      dataset: { submenuPath: path.join("-"), submenuOwner: id },
      children: [menu],
      contains: (value) => value === button,
      closest: () => root,
    };
    const button = {
      parentElement: owner,
      disabled: false,
      isConnected: true,
      closest: (selector) => (selector === ".submenu" ? null : button),
    };
    context.document.activeElement = button;
    return { owner, button, child, root };
  }
  return {
    api,
    state,
    replace,
    setPath,
    anchor,
    context,
    focused,
    actions,
    ticks,
    flush: async () => {
      for (const resolve of ticks.splice(0)) resolve();
      await Promise.resolve();
      await Promise.resolve();
    },
  };
}

test("captured clicks refuse same-ID replacement objects, reordered paths and disabled ancestors", () => {
  for (const mutate of [
    (f, parent) => f.replace([row("parent", [row("leaf")])]),
    (_f, parent) => {
      parent.children = [row("other"), parent.children[0]];
    },
    (_f, parent) => {
      parent.disabled = true;
    },
  ]) {
    const leaf = row("leaf"),
      parent = row("parent", [leaf]),
      f = fixture([parent]);
    const previous = [0];
    f.setPath(previous);
    mutate(f, parent);
    f.api.toggle(leaf, [0, 0]);
    assert.deepEqual(f.actions, []);
    assert.equal(f.state().path, previous);
  }
  const leaf = row("leaf"),
    f = fixture([leaf]);
  f.api.toggle(leaf, [0]);
  assert.deepEqual(f.actions, ["leaf"]);
  leaf.disabled = true;
  f.api.toggle(leaf, [0]);
  assert.deepEqual(f.actions, ["leaf"]);
});

test("late pointer events cannot retire or open a replacement object's branch", () => {
  for (const mutate of [
    (f) => f.replace([row("parent", [row("new-child")])]),
    (f, parent) => {
      f.state().items.unshift(row("other"));
    },
    (_f, parent) => {
      parent.disabled = true;
    },
  ]) {
    const branch = row("branch", [row("leaf")]),
      parent = row("parent", [branch]),
      f = fixture([parent]);
    const previous = [0, 0];
    f.setPath(previous);
    mutate(f, parent);
    f.api.hoverItem({ currentTarget: {} }, branch, [0, 0]);
    assert.equal(f.state().path, previous);
    assert.deepEqual(f.focused, []);
  }
  const parent = row("parent", [row("leaf")]),
    f = fixture([parent]);
  f.context.document.activeElement = null;
  f.api.hoverItem({ currentTarget: {} }, parent, [0]);
  assert.deepEqual(Array.from(f.state().path), [0]);
});

test("actual keyboard anchors validate path shape, current IDs and bounded ancestry", () => {
  const leaf = row("leaf"),
    parent = row("parent", [leaf]),
    f = fixture([parent]);
  const a = f.anchor([0, 0], "leaf");
  assert.equal(f.api.anchorItem(a.owner).item, leaf);
  for (const path of ["", "-1", "0-a", "0--0", "9007199254740992", Array(9).fill("0").join("-")]) {
    a.owner.dataset.submenuPath = path;
    assert.equal(f.api.anchorItem(a.owner), null, path);
  }
  a.owner.dataset.submenuPath = "0-0";
  a.owner.dataset.submenuOwner = "other";
  assert.equal(f.api.anchorItem(a.owner), null);
  a.owner.dataset.submenuOwner = "leaf";
  parent.disabled = true;
  assert.equal(f.api.anchorItem(a.owner), null);
});

test("submenu admission refuses missing IDs, disabled source ancestors and depth-eight parents", () => {
  for (const change of [
    (f) => f.replace([row("replacement", [row("leaf")])]),
    (_f, parent) => {
      parent.disabled = true;
    },
    (_f, _parent, a) => {
      a.button.disabled = true;
    },
    (_f, parent) => {
      parent.children = [];
    },
  ]) {
    const parent = row("parent", [row("leaf")]),
      f = fixture([parent]),
      a = f.anchor([0], "parent");
    const previous = [];
    f.setPath(previous);
    change(f, parent, a);
    assert.equal(f.api.enterSubmenu(a.button), false);
    assert.equal(f.state().path, previous);
    assert.equal(f.ticks.length, 0);
  }
  let nested = row("depth8", [row("leaf")]);
  for (let depth = 7; depth > 0; depth--) nested = row(`depth${depth}`, [nested]);
  const f = fixture([nested]),
    a = f.anchor(Array(8).fill(0), "depth8");
  assert.equal(f.api.enterSubmenu(a.button), false);
  assert.equal(f.ticks.length, 0);
});

test("deferred child focus refuses same-ID replacement, in-place path changes and departed ownership", async () => {
  for (const mutate of [
    (f) => f.replace([row("parent", [row("new-child")])]),
    (f) => {
      f.state().items[0] = row("parent", [row("new-child")]);
    },
    (f, parent) => {
      f.state().items.unshift(row("other"));
    },
    (_f, parent) => {
      parent.disabled = true;
    },
    (_f, _parent, a) => {
      a.button.isConnected = false;
    },
    (f) => {
      f.context.document.activeElement = {};
    },
    (f) => {
      f.api.close();
    },
  ]) {
    const parent = row("parent", [row("leaf")]),
      f = fixture([parent]),
      a = f.anchor([0], "parent");
    assert.equal(f.api.enterSubmenu(a.button), true);
    assert.equal(f.ticks.length, 1);
    mutate(f, parent, a);
    await f.flush();
    assert.deepEqual(f.focused, []);
  }
  const parent = row("parent", [row("leaf")]),
    f = fixture([parent]),
    a = f.anchor([0], "parent");
  assert.equal(f.api.enterSubmenu(a.button), true);
  await f.flush();
  assert.deepEqual(f.focused, [a.child]);
});

test("late keyboard events with stale anchors cannot close or enter another branch", () => {
  for (const key of ["ArrowLeft", "Escape", "ArrowRight", "Enter", " "]) {
    const parent = row("parent", [row("leaf")]),
      f = fixture([parent]),
      a = f.anchor([0], "parent");
    const previous = [0];
    f.setPath(previous);
    f.replace([row("other", [row("new-leaf")])]);
    assert.equal(f.api.navigateSubmenu({ key, target: a.button }), false, key);
    assert.equal(f.state().path, previous);
    assert.deepEqual(f.focused, []);
    assert.equal(f.ticks.length, 0);
  }
});

test("stationary mouse and pen entry retain keyboard focus until movement in the same row", async () => {
  for (const pointerType of ["mouse", "pen"]) {
    const parent = row("parent", [row("leaf")]),
      disabled = { ...row("disabled"), disabled: true },
      f = fixture([parent, disabled]),
      a = f.anchor([0], "parent"),
      b = f.anchor([1], "disabled");
    const submenu = a.owner.children[0];
    submenu.parentElement = a.owner;
    submenu.closest = () => a.root;
    a.child.closest = (selector) => (selector === ".submenu" ? submenu : null);
    a.owner.querySelector = () => a.button;
    b.owner.closest = () => a.root;
    b.owner.querySelector = () => b.button;
    f.context.document.activeElement = a.button;
    assert.equal(f.api.navigateSubmenu({ key: "ArrowRight", target: a.button }), true);
    await f.flush();
    assert.equal(f.context.document.activeElement, a.child);
    const opened = f.state().path;
    const target = { closest: () => b.owner };
    f.api.pointerHover(
      { type: "pointerenter", pointerType, target, currentTarget: b.owner },
      disabled,
      [1],
    );
    assert.equal(f.state().path, opened, `${pointerType} layout entry retains the branch`);
    assert.equal(f.context.document.activeElement, a.child);
    assert.deepEqual(f.focused, [a.child]);
    f.api.pointerHover(
      { type: "pointermove", pointerType, target, currentTarget: b.owner },
      disabled,
      [1],
    );
    assert.deepEqual(Array.from(f.state().path), []);
    assert.equal(f.context.document.activeElement, a.button);
    assert.deepEqual(f.focused, [a.child, a.button]);
  }
});

test("movement over an enabled sibling opens it after transferring owned child focus", async () => {
  const parent = row("parent", [row("leaf")]),
    sibling = row("sibling", [row("other-leaf")]),
    f = fixture([parent, sibling]),
    a = f.anchor([0], "parent"),
    b = f.anchor([1], "sibling");
  const submenu = a.owner.children[0];
  submenu.parentElement = a.owner;
  submenu.closest = () => a.root;
  a.child.closest = (selector) => (selector === ".submenu" ? submenu : null);
  b.owner.closest = () => a.root;
  b.owner.querySelector = () => b.button;
  f.context.document.activeElement = a.button;
  assert.equal(f.api.enterSubmenu(a.button), true);
  await f.flush();
  f.api.pointerHover(
    {
      type: "pointermove",
      pointerType: "mouse",
      currentTarget: b.owner,
      target: { closest: () => b.owner },
    },
    sibling,
    [1],
  );
  assert.deepEqual(Array.from(f.state().path), [1]);
  assert.equal(f.context.document.activeElement, b.button);
  assert.deepEqual(f.focused, [a.child, b.button]);
});

test("nested pointer movement cannot reopen an ancestor or retire a deeper branch", () => {
  const branch = row("branch", [row("leaf")]),
    parent = row("parent", [branch]),
    f = fixture([parent]),
    a = f.anchor([0], "parent"),
    b = f.anchor([0, 0], "branch");
  f.context.document.activeElement = null;
  const opened = [0, 0];
  f.setPath(opened);
  f.api.pointerHover(
    {
      type: "pointermove",
      pointerType: "mouse",
      currentTarget: a.owner,
      target: { closest: () => b.owner },
    },
    parent,
    [0],
  );
  assert.equal(f.state().path, opened);
  assert.deepEqual(f.focused, []);
});

test("touch entry leaves admission to one click while touch scrolling cannot change the branch", () => {
  const parent = row("parent", [row("leaf")]),
    leaf = row("other"),
    f = fixture([parent, leaf]),
    a = f.anchor([0], "parent"),
    b = f.anchor([1], "other");
  f.context.document.activeElement = null;
  f.api.pointerHover(
    { type: "pointerenter", pointerType: "touch", currentTarget: a.owner },
    parent,
    [0],
  );
  assert.deepEqual(Array.from(f.state().path), []);
  f.api.toggle(parent, [0]);
  assert.deepEqual(Array.from(f.state().path), [0]);
  const opened = f.state().path;
  f.api.pointerHover(
    {
      type: "pointermove",
      pointerType: "touch",
      currentTarget: b.owner,
      target: { closest: () => b.owner },
    },
    leaf,
    [1],
  );
  assert.equal(f.state().path, opened);
  assert.deepEqual(f.focused, []);
  f.api.toggle(parent, [0]);
  assert.deepEqual(Array.from(f.state().path), []);
  f.api.toggle(parent, [0]);
  f.api.toggle(parent.children[0], [0, 0]);
  assert.deepEqual(f.actions, ["leaf"]);
  parent.disabled = true;
  f.api.toggle(parent, [0]);
  assert.deepEqual(Array.from(f.state().path), []);
  assert.deepEqual(f.actions, ["leaf"]);
});

test("admitted pointer movement still refuses a same-ID replacement source", () => {
  const parent = row("parent", [row("leaf")]),
    f = fixture([parent]),
    a = f.anchor([0], "parent");
  const opened = [0];
  f.setPath(opened);
  f.replace([row("parent", [row("new-leaf")])]);
  f.api.pointerHover(
    {
      type: "pointermove",
      pointerType: "mouse",
      currentTarget: a.owner,
      target: { closest: () => a.owner },
    },
    parent,
    [0],
  );
  assert.equal(f.state().path, opened);
  assert.deepEqual(f.focused, []);
});

test("recursive rows bind movement to the actual admission helper and leave touch entry to clicks", () => {
  const component = readFileSync("src/lib/components/ContextMenu.svelte", "utf8");
  assert.match(component, /onpointermove=\{\(event\) => pointerHover\(event, item, path\)\}/);
  assert.doesNotMatch(component, /onpointerenter=/);
});
