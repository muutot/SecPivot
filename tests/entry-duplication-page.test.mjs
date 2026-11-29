import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
const ts = createRequire(import.meta.url)("typescript");
const source = readFileSync("src/routes/+page.svelte", "utf8").match(
  /<script lang="ts">([\s\S]*?)<\/script>/,
)[1];
const ast = ts.createSourceFile("page.ts", source, ts.ScriptTarget.Latest, true);
function execute(names, context) {
  const bodies = ast.statements.filter(
    (n) => ts.isFunctionDeclaration(n) && names.includes(n.name?.text),
  );
  assert.equal(bodies.length, names.length);
  runInNewContext(
    ts.transpileModule(bodies.map((n) => n.getText(ast)).join("\n"), {
      compilerOptions: { target: ts.ScriptTarget.ES2022 },
    }).outputText,
    context,
  );
}
function fixture(guard = "") {
  const original = [{ uuid: "first" }, { uuid: "second" }];
  const copies = [{ uuid: "copy-one" }, { uuid: "copy-two" }];
  const view = { sessionId: "synthetic-origin", epoch: 1 };
  let current = view;
  let operation = 0,
    resolve,
    reject;
  const pending = new Promise((a, b) => {
    resolve = a;
    reject = b;
  });
  const calls = [],
    flashes = [];
  const context = {
    isTauriRuntime: () => guard !== "browser",
    currentVault: guard === "closed" ? null : { readOnly: guard === "readonly" },
    busy: guard === "busy",
    $fileReloadApplying: guard === "reload",
    isVaultClosePending: () => guard === "closing",
    isFileReloadBlocked: () => guard === "inline",
    duplicationDraft: null,
    selection: {
      selectedUuids: new Set(original.map((e) => e.uuid)),
      selectedEntry: original[0],
      selectionAnchor: "first",
    },
    collectSelectedEntries: () =>
      original.filter((e) => context.selection.selectedUuids.has(e.uuid)),
    sessionView: { capture: () => current, isCurrent: (token) => token === current },
    busyOperations: { begin: () => ++operation, isCurrent: (token) => token === operation },
    settings: { general: { language: "en" } },
    appSettings: {
      updateDatabase: (key, options) => calls.push(["settings", key, { ...options }]),
    },
    vault: {
      callInSession: (id, action) => {
        calls.push(["owner", id]);
        return action();
      },
      duplicateEntries: (ids) => {
        calls.push(["duplicate", Array.from(ids)]);
        return pending;
      },
    },
    findEntryByUuid: (state, id) => state.root.entries.find((e) => e.uuid === id) ?? null,
    flash: (message, kind) => flashes.push({ message, kind }),
    t: (_, key, args) => ({ key, args }),
  };
  execute(["openEntryDuplication", "confirmEntryDuplication"], context);
  return {
    context,
    original,
    copies,
    calls,
    flashes,
    resolve,
    reject,
    replace: () => {
      current = { ...view, epoch: 2 };
      operation++;
      context.busy = false;
    },
  };
}
const options = { extendTitle: true, createFieldReferences: false, copyHistory: true };
test("actual duplication opens an origin-bound draft, supports one or many targets and cancel is inert", () => {
  for (const multi of [true, false]) {
    const f = fixture();
    if (!multi) f.context.selection.selectedUuids = new Set(["first"]);
    f.context.openEntryDuplication(f.original[0]);
    assert.deepEqual(
      Array.from(f.context.duplicationDraft.uuids),
      multi ? ["first", "second"] : ["first"],
    );
    assert.equal(f.context.duplicationDraft.view.sessionId, "synthetic-origin");
    assert.equal(f.calls.length, 0);
    f.context.duplicationDraft = null;
    assert.equal(f.calls.length, 0);
  }
  for (const guard of ["browser", "closed", "readonly", "busy", "reload", "closing", "inline"]) {
    const f = fixture(guard);
    f.context.openEntryDuplication();
    assert.equal(f.context.duplicationDraft, null, guard);
  }
  const f = fixture();
  f.context.selection.selectedUuids.clear();
  f.context.openEntryDuplication();
  assert.equal(f.context.duplicationDraft, null);
});
test("actual batch confirmation publishes preferences once and selects returned UUIDs only for the current view", async () => {
  for (const mode of ["success", "failure", "stale-before", "stale-after", "late-failure"]) {
    const f = fixture();
    f.context.openEntryDuplication();
    if (mode === "stale-before") f.replace();
    const task = f.context.confirmEntryDuplication(options);
    if (mode === "stale-before") {
      await task;
      assert.equal(f.calls.length, 0);
      continue;
    }
    assert.deepEqual(f.calls.slice(0, 2), [
      ["settings", "duplication", options],
      ["owner", "synthetic-origin"],
    ]);
    assert.equal(f.context.busy, true);
    assert.equal(f.context.duplicationDraft, null);
    await f.context.confirmEntryDuplication(options);
    assert.equal(f.calls.filter((c) => c[0] === "duplicate").length, 1);
    if (mode === "stale-after" || mode === "late-failure") f.replace();
    if (mode === "failure" || mode === "late-failure") f.reject(new Error("Synthetic refusal"));
    else f.resolve({ uuids: f.copies.map((e) => e.uuid), state: { root: { entries: f.copies } } });
    await task;
    assert.equal(f.context.busy, false);
    assert.deepEqual(
      Array.from(f.context.selection.selectedUuids),
      mode === "success" ? ["copy-one", "copy-two"] : ["first", "second"],
    );
    assert.equal(f.flashes.length, mode === "success" || mode === "failure" ? 1 : 0);
    if (mode === "success") assert.equal(f.flashes[0].message.args.count, 2);
  }
});
test("actual shortcut dispatch respects the command surface and recorded binding", () => {
  let calls = 0;
  const context = {
    $fileReloadApplying: false,
    isTcatoOverlay: false,
    currentVault: {},
    $activeContextMenu: null,
    busy: false,
    isCommandSurfaceOpen: () => false,
    effectiveShortcuts: () => ({ duplicate: "Ctrl+D" }),
    get: () => ({ keyboard: { shortcuts: {} } }),
    appSettings: {},
    dispatchShortcut: (event, bindings, handlers) => {
      assert.equal(bindings.duplicate, "Ctrl+D");
      handlers.duplicate();
      return true;
    },
    openEntryDuplication: () => calls++,
    locateSelectedInTree: () => {},
  };
  execute(["handleShortcutKeydown"], context);
  const event = { key: "d", ctrlKey: true, target: { tagName: "BUTTON" } };
  context.handleShortcutKeydown(event);
  assert.equal(calls, 1);
  context.isCommandSurfaceOpen = () => true;
  context.handleShortcutKeydown(event);
  assert.equal(calls, 1);
});
