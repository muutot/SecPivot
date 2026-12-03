import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { writable } from "svelte/store";
import ts from "typescript";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const reorder = await import("../src/lib/utils/group-reorder.ts");
const expansion = await import("../src/lib/utils/group-expansion.ts");
const groupSearch = await import("../src/lib/utils/group-search-menu.ts");

const read = (name) => readFileSync(new URL(`../src/lib/${name}`, import.meta.url), "utf8");
const transpile = (source) =>
  ts.transpileModule(source, {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None },
  }).outputText;
const tracker = read("utils/long-press.ts").replaceAll("export ", "");
const store = read("stores/activeContextMenu.svelte.ts")
  .replace(/^import .*;\r?\n/m, "")
  .replaceAll("export ", "");

function fixture() {
  const shared = { writable };
  runInNewContext(transpile(store) + "\nglobalThis.ownerStore = activeContextMenu;", shared);
  let nextId = 0;
  function component(kind) {
    const root = kind === "root";
    const source = read(`components/${root ? "GroupTree" : "GroupNode"}.svelte`);
    const script = source.match(/<script lang="ts">([\s\S]*?)<\/script>/)[1];
    const ast = ts.createSourceFile("group.ts", script, ts.ScriptTarget.Latest, true);
    const names = root
      ? [
          "closeRootMenu",
          "openRootMenu",
          "startRootPress",
          "cancelRootPress",
          "rootMenuAction",
          "canOpenRootSearch",
          "canOpenRootExport",
          "applySubtreeExpansion",
        ]
      : [
          "openMenuAt",
          "startGroupPress",
          "cancelGroupPress",
          "openMenu",
          "openKeyboardMenu",
          "closeMenu",
          "handleMenuAction",
          "handleRowClick",
          "canOpenGroupProperty",
          "canOpenGroupExpansion",
          "canOpenGroupSearch",
          "canOpenGroupExport",
        ];
    const functions = names.map((name) => {
      const node = ast.statements.find((n) => ts.isFunctionDeclaration(n) && n.name?.text === name);
      assert(node, name);
      return node.getText(ast);
    });
    const ownerName = root ? "rootMenuOwner" : "menuOwner";
    const owner = ast.statements.find(
      (n) =>
        ts.isVariableStatement(n) &&
        n.declarationList.declarations.some((d) => d.name.getText(ast) === ownerName),
    );
    assert(owner);
    const effects = ast.statements
      .filter(
        (n) =>
          ts.isExpressionStatement(n) &&
          ts.isCallExpression(n.expression) &&
          n.expression.expression.getText(ast) === "$effect" &&
          (root ? /rootPressSource|rootMenu &&/ : /groupPressSource|menu &&/).test(n.getText(ast)),
      )
      .map((n) => n.getText(ast));
    assert.equal(effects.length, 2);
    const destroy = ast.statements.find(
      (n) =>
        ts.isExpressionStatement(n) &&
        ts.isCallExpression(n.expression) &&
        n.expression.expression.getText(ast) === "onDestroy",
    );
    assert(destroy);
    const timers = new Map();
    const guards = [],
      cleanup = [],
      selections = [],
      actions = [];
    let serial = 0;
    class Row {
      isConnected = true;
      getBoundingClientRect() {
        return { left: 17, bottom: 29 };
      }
    }
    const group = { uuid: "same", parentUuid: "root", children: [], entries: [] };
    const nodeRoot = {
      uuid: "root",
      children: [
        { uuid: "first", parentUuid: "root", children: [], entries: [] },
        group,
        { uuid: "last", parentUuid: "root", children: [], entries: [] },
      ],
      entries: [],
    };
    const context = {
      ...reorder,
      ...expansion,
      ...groupSearch,
      root: root ? { uuid: "same", children: [], entries: [] } : nodeRoot,
      group,
      reorderContext: root ? null : reorder.buildGroupReorderContext(nodeRoot),
      expansionContext: root ? null : expansion.buildGroupExpansionContext(nodeRoot),
      searchContext: root ? null : groupSearch.buildGroupSearchContext(nodeRoot, [], "en", true),
      exportSourceRoot: root ? null : nodeRoot,
      searchProfiles: [],
      isTauriRuntime: () => true,
      isMobile: () => false,
      sessionId: "session-a",
      readOnly: false,
      allowReadOnlyProperties: false,
      isBin: false,
      inRecycleBin: false,
      templatesGroup: null,
      lang: "en",
      t: (_lang, key) => key,
      $derived: Object.assign((value) => value, { by: (callback) => callback() }),
      renaming: false,
      hasChildren: false,
      count: 0,
      componentId: `fixture-${++nextId}`,
      $activeContextMenu: null,
      openContextMenu: shared.openContextMenu,
      closeContextMenu: shared.closeContextMenu,
      onselect: (value) => selections.push(value),
      ontoggle: (value) => actions.push(["toggle", value]),
      onchangeicon: (value) => actions.push(["icon", value]),
      onmeta: (value) => actions.push(["meta", value]),
      onautotype: (value) => actions.push(["autotype", value]),
      onaddsubgroup: (value) => actions.push(["add", value]),
      ontemplates: (value) => actions.push(["templates", value]),
      ondelete: (...value) => actions.push(["delete", ...value]),
      onrestore: (value) => actions.push(["restore", value]),
      onemptybin: () => actions.push(["empty"]),
      onreorder: (...value) => actions.push(["reorder", ...value]),
      onpreviousparent: undefined,
      onduplicate: undefined,
      onsort: undefined,
      onsearch: undefined,
      onexpand: undefined,
      onexport: undefined,
      $effect: (callback) => guards.push(callback),
      onDestroy: (callback) => cleanup.push(callback),
      setTimeout: (callback) => {
        timers.set(++serial, callback);
        return serial;
      },
      clearTimeout: (id) => timers.delete(id),
      HTMLElement: Row,
    };
    const unsubscribe = shared.ownerStore.subscribe((value) => {
      context.$activeContextMenu = value;
    });
    const prefix = root
      ? "let rootMenu = null, rootPressSource = null, disposed = false, subtreeExpansionRequest = 0; let expanded = new Set([root.uuid]); const rootPress = createLongPressTracker();"
      : "let menu = null, groupPressSource = null; const groupPress = createLongPressTracker();";
    const expose = root
      ? "globalThis.peek = () => rootMenu; globalThis.press = rootPress; globalThis.owner = rootMenuOwner;"
      : "globalThis.peek = () => menu; globalThis.press = groupPress; globalThis.owner = menuOwner;";
    let inline = "";
    const derivedNames = root
      ? [
          "reorderContext",
          "expansionContext",
          "searchContext",
          "canExpandRootSubtree",
          "rootExpansionMenuItems",
          "rootSortMenuItems",
          "rootSearchMenuItems",
          "rootExportMenuItems",
          "rootMenuItems",
          "canOpenRootMenu",
        ]
      : [
          "isRoot",
          "reorderMenuItems",
          "sortMenuItems",
          "canExpandSubtree",
          "expansionMenuItems",
          "searchMenuItems",
          "exportMenuItems",
          "menuItems",
          "displayedMenuItems",
        ];
    const capturedContexts = new Map();
    for (const name of derivedNames) {
      const declarations = ast.statements
        .filter(ts.isVariableStatement)
        .flatMap((n) => [...n.declarationList.declarations]);
      const declaration = declarations.find((n) => n.name.getText(ast) === name);
      assert(declaration?.initializer, name);
      inline += `\nglobalThis.derive_${name} = () => (${declaration.initializer.getText(ast)});`;
      Object.defineProperty(context, name, {
        configurable: true,
        enumerable: true,
        get: () => {
          if (!["reorderContext", "expansionContext", "searchContext"].includes(name))
            return context[`derive_${name}`]();
          // Match Svelte's source-bound derived identity, without rebuilding it
          // on every ordinary getter read during menu/hold admission.
          const inputs =
            name === "searchContext"
              ? [context.root, context.searchProfiles, context.lang, context.isTauriRuntime()]
              : [context.root];
          const captured = capturedContexts.get(name);
          if (!captured || inputs.some((value, index) => value !== captured.inputs[index])) {
            const value = context[`derive_${name}`]();
            capturedContexts.set(name, { inputs, value });
            return value;
          }
          return captured.value;
        },
      });
    }
    if (root)
      for (const [event, name] of [
        ["oncontextmenu", "contextHandler"],
        ["onkeydown", "keyboardHandler"],
      ]) {
        const handler = source.match(
          new RegExp(`${event}=\\{(\\(event\\) => \\{[\\s\\S]*?\\n      \\})\\}`),
        );
        assert(handler, event);
        inline += `\nglobalThis.${name} = ${handler[1]};`;
      }
    runInNewContext(
      transpile(
        tracker +
          "\n" +
          prefix +
          "\n" +
          owner.getText(ast) +
          "\n" +
          functions.join("\n") +
          "\n" +
          effects.join("\n") +
          "\n" +
          destroy.getText(ast) +
          "\n" +
          expose +
          inline,
      ),
      context,
    );
    const row = new Row();
    const pointer = (extra = {}) => ({
      button: 0,
      isPrimary: true,
      pointerType: "touch",
      clientX: 0,
      clientY: 0,
      currentTarget: row,
      ...extra,
    });
    return {
      context,
      source,
      row,
      pointer,
      actions,
      selections,
      open: () => (root ? context.openRootMenu(0, 0) : context.openMenuAt(0, 0)),
      start: (extra) =>
        root ? context.startRootPress(pointer(extra)) : context.startGroupPress(pointer(extra)),
      cancel: () => (root ? context.cancelRootPress() : context.cancelGroupPress()),
      action: (id) => (root ? context.rootMenuAction(id) : context.handleMenuAction(id)),
      close: () => (root ? context.closeRootMenu() : context.closeMenu()),
      flush: () => guards.forEach((callback) => callback()),
      fire: () => {
        const pending = [...timers.values()];
        timers.clear();
        pending.forEach((callback) => callback());
      },
      dispose: () => {
        cleanup.forEach((callback) => callback());
        unsubscribe();
      },
    };
  }
  return { component, shared };
}

test("same-UUID recursive owners take over independently and late closes cannot clear the new owner", () => {
  const f = fixture(),
    a = f.component("root"),
    b = f.component("node"),
    c = f.component("node");
  assert.equal(new Set([a.context.owner, b.context.owner, c.context.owner]).size, 3);
  a.open();
  b.open();
  a.flush();
  a.close();
  a.action("meta");
  assert.equal(a.context.peek(), null);
  assert.equal(b.context.$activeContextMenu, b.context.owner);
  c.open();
  b.action("change-icon");
  b.close();
  assert.equal(c.context.$activeContextMenu, c.context.owner);
  assert.deepEqual(a.actions, []);
  assert.deepEqual(b.actions, []);
  a.dispose();
  b.dispose();
  c.dispose();
});

test("dispatch refuses same-UUID source replacement, session replacement and readonly transitions before reactive cleanup", () => {
  for (const kind of ["root", "node"])
    for (const change of kind === "root"
      ? ["source", "session", "readonly"]
      : ["source", "readonly", "export-root"]) {
      const f = fixture(),
        c = f.component(kind);
      c.open();
      if (change === "source")
        c.context[kind === "root" ? "root" : "group"] = { uuid: "same", children: [], entries: [] };
      if (change === "session") c.context.sessionId = "session-b";
      if (change === "readonly") c.context.readOnly = true;
      if (change === "export-root") c.context.exportSourceRoot = { ...c.context.exportSourceRoot };
      c.action("meta");
      assert.deepEqual(c.actions, [], `${kind}/${change}`);
      assert.equal(c.context.peek(), null);
      c.dispose();
    }
});

test("owned actions dispatch once to their captured UUID while forged IDs and repeated callbacks do nothing", () => {
  for (const kind of ["root", "node"]) {
    const c = fixture().component(kind);
    c.action("meta");
    c.open();
    c.action("forged");
    assert.deepEqual(c.actions, []);
    c.open();
    c.action("meta");
    c.action("meta");
    assert.deepEqual(c.actions, [["meta", "same"]]);
    c.dispose();
  }
});

test("actual component primary-pointer guards reject mouse, secondary and nonprimary holds", () => {
  for (const kind of ["root", "node"])
    for (const extra of [{ pointerType: "mouse" }, { button: 1 }, { isPrimary: false }]) {
      const c = fixture().component(kind);
      c.start(extra);
      c.fire();
      assert.equal(c.context.peek(), null);
      c.dispose();
    }
  for (const kind of ["root", "node"]) {
    const c = fixture().component(kind);
    c.start();
    c.fire();
    assert.equal(c.context.peek().x, 0);
    assert.equal(c.context.peek().y, 0);
    c.dispose();
  }
});

test("captured holds retire on source, owner, session, readonly, rename, disconnect and destruction", () => {
  for (const kind of ["root", "node"])
    for (const change of kind === "root"
      ? ["source", "owner", "session", "readonly", "disconnect", "destroy"]
      : [
          "source",
          "reorder-context",
          "reorder-root",
          "export-root",
          "owner",
          "readonly",
          "rename",
          "disconnect",
          "destroy",
        ]) {
      const f = fixture(),
        c = f.component(kind);
      c.start();
      if (change === "source")
        c.context[kind === "root" ? "root" : "group"] = { uuid: "same", children: [], entries: [] };
      if (change === "reorder-context")
        c.context.reorderContext = reorder.buildGroupReorderContext(c.context.root);
      if (change === "reorder-root") c.context.reorderContext.root = { ...c.context.root };
      if (change === "export-root") c.context.exportSourceRoot = { ...c.context.exportSourceRoot };
      if (change === "owner") f.shared.openContextMenu("foreign");
      if (change === "session") c.context.sessionId = "session-b";
      if (change === "readonly") c.context.readOnly = true;
      if (change === "rename") c.context.renaming = true;
      if (change === "disconnect") c.row.isConnected = false;
      if (change === "destroy") c.dispose();
      else c.flush();
      c.fire();
      assert.equal(c.context.peek(), null, `${kind}/${change}`);
      assert.deepEqual(c.selections, []);
      if (change !== "destroy") c.dispose();
    }
});

test("tap, move and wired cancellation retire timers; a fired hold suppresses exactly one trailing click", () => {
  for (const kind of ["root", "node"]) {
    for (const cancel of ["tap", "move", "pointercancel", "pointerleave"]) {
      const c = fixture().component(kind);
      assert.match(
        c.source,
        new RegExp(
          `on${cancel === "tap" ? "pointerup" : cancel === "move" ? "pointermove" : cancel}=`,
        ),
      );
      c.start();
      if (cancel === "move") c.context.press.move({ x: 13, y: 0 });
      else c.cancel();
      c.fire();
      assert.equal(c.context.peek(), null, `${kind}/${cancel}`);
      c.dispose();
    }
    const c = fixture().component(kind);
    c.start();
    c.fire();
    c.cancel();
    assert.equal(c.context.press.consumeSuppressedClick(), true);
    assert.equal(c.context.press.consumeSuppressedClick(), false);
    c.dispose();
  }
});

test("zero-coordinate context events and Shift+F10 use actual row anchors and preserve existing zero menu coordinates", () => {
  for (const kind of ["root", "node"]) {
    const c = fixture().component(kind);
    let prevented = 0;
    const event = {
      currentTarget: c.row,
      clientX: 0,
      clientY: 0,
      preventDefault() {
        prevented++;
      },
    };
    const context = kind === "root" ? c.context.contextHandler : c.context.openMenu;
    const keyboard = kind === "root" ? c.context.keyboardHandler : c.context.openKeyboardMenu;
    context(event);
    assert.equal(c.context.peek().x, 17);
    assert.equal(c.context.peek().y, 29);
    c.open();
    context(event);
    assert.equal(c.context.peek().x, 0);
    assert.equal(c.context.peek().y, 0);
    c.close();
    keyboard({ ...event, key: "F10", shiftKey: true });
    assert.equal(c.context.peek().x, 17);
    assert.equal(c.context.peek().y, 29);
    assert.equal(prevented, 3);
    c.dispose();
  }
});

test("readonly root refuses opening and readonly normal-node menus refuse mutation dispatch", () => {
  for (const kind of ["root", "node"]) {
    const c = fixture().component(kind);
    c.context.readOnly = true;
    c.open();
    c.action("change-icon");
    assert.deepEqual(c.actions, []);
    assert.equal(c.context.peek(), null);
    c.dispose();
  }
});

test("native readonly root and normal menus allow exact property inspection while mutations stay blocked", () => {
  for (const kind of ["root", "node"])
    for (const action of ["meta", "autotype"]) {
      const c = fixture().component(kind);
      c.context.readOnly = true;
      c.context.allowReadOnlyProperties = true;
      c.open();
      c.action(action);
      assert.deepEqual(c.actions, [[action, "same"]]);
      c.open();
      c.action("change-icon");
      assert.deepEqual(c.actions, [[action, "same"]]);
      c.dispose();
    }
});

test("only the four enabled reorder leaves dispatch once with the captured complete source root", () => {
  for (const movement of ["top", "up", "down", "bottom"]) {
    const c = fixture().component("node");
    const sourceRoot = c.context.reorderContext.root;
    const parent = c.context.displayedMenuItems.find((item) => item.id === "rearrange");
    assert(parent && !parent.disabled);
    assert(parent.children.some((item) => item.id === `reorder-${movement}` && !item.disabled));
    c.open();
    c.action(`reorder-${movement}`);
    c.action(`reorder-${movement}`);
    assert.deepEqual(c.actions, [["reorder", "same", movement, sourceRoot]]);
    assert.equal(c.actions[0][3], sourceRoot);
    assert.equal(c.context.peek(), null);
    c.dispose();
  }
});

test("nested mutation or property IDs never inherit reorder leaf authorization", () => {
  for (const kind of ["root", "node"])
    for (const id of [
      "change-icon",
      "meta",
      "autotype",
      "delete",
      "delete-permanently",
      "empty-bin",
      "restore",
      "add-subgroup",
      "templates",
      "rename",
    ]) {
      const c = fixture().component(kind);
      Object.defineProperty(c.context, kind === "root" ? "rootMenuItems" : "displayedMenuItems", {
        get: () => [{ id: "rearrange", children: [{ id, disabled: false }], disabled: false }],
      });
      c.open();
      c.action(id);
      c.action(id);
      assert.deepEqual(c.actions, [], `${kind}/${id}`);
      assert.equal(c.context.renaming, false);
      assert.equal(c.context.peek(), null);
      c.dispose();
    }
});

test("reorder refuses forged IDs unavailable leaves replaced sources and disabled menu ownership", () => {
  for (const id of ["rearrange", "top", "reorder-delete", "reorder-top-extra", "reorder-UP"]) {
    const c = fixture().component("node");
    c.open();
    c.action(id);
    assert.deepEqual(c.actions, [], id);
    c.dispose();
  }
  for (const change of [
    "context",
    "source-root",
    "owner",
    "readonly",
    "callback",
    "boundary",
    "root",
    "bin",
    "inside-bin",
    "parent-disabled",
    "leaf-disabled",
    "leaf-nested",
    "parent-missing",
  ]) {
    const f = fixture(),
      c = f.component("node");
    if (change === "boundary") {
      c.context.root.children = [c.context.group];
      c.context.reorderContext = reorder.buildGroupReorderContext(c.context.root);
    }
    if (change === "root") c.context.group = c.context.reorderContext.root;
    if (change === "bin") {
      c.context.group.isRecycleBin = true;
      c.context.isBin = true;
      c.context.reorderContext = reorder.buildGroupReorderContext(c.context.root);
    }
    if (change === "inside-bin") c.context.inRecycleBin = true;
    c.open();
    if (change === "context")
      c.context.reorderContext = reorder.buildGroupReorderContext(c.context.root);
    if (change === "source-root") c.context.reorderContext.root = { ...c.context.root };
    if (change === "owner") f.shared.openContextMenu("foreign");
    if (change === "readonly") c.context.readOnly = true;
    if (change === "callback") c.context.onreorder = undefined;
    if (change.startsWith("parent-") || change.startsWith("leaf-")) {
      const items = c.context.displayedMenuItems;
      const replaced = items.flatMap((item) => {
        if (item.id !== "rearrange") return [item];
        if (change === "parent-missing") return [];
        return [
          {
            ...item,
            disabled: change === "parent-disabled" || item.disabled,
            children: item.children.map((leaf) => {
              if (leaf.id !== "reorder-up") return leaf;
              return {
                ...leaf,
                disabled: change === "leaf-disabled" || leaf.disabled,
                ...(change === "leaf-nested"
                  ? { children: [{ id: "delete", disabled: false }] }
                  : {}),
              };
            }),
          },
        ];
      });
      Object.defineProperty(c.context, "displayedMenuItems", { get: () => replaced });
    }
    c.action("reorder-up");
    c.action("reorder-up");
    assert.deepEqual(c.actions, [], change);
    assert.equal(c.context.peek(), null);
    c.dispose();
  }
  for (const movement of ["top", "up", "down", "bottom"]) {
    const c = fixture().component("root");
    c.open();
    c.action(`reorder-${movement}`);
    assert.deepEqual(c.actions, []);
    c.dispose();
  }
});
