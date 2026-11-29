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
  const js = ts.transpileModule(bodies.map((n) => n.getText(ast)).join("\n"), {
    compilerOptions: { target: ts.ScriptTarget.ES2022 },
  }).outputText;
  runInNewContext(js, context);
}
function fixture() {
  const entries = [
    { uuid: "active", title: "Synthetic active" },
    { uuid: "recycled", title: "Synthetic recycled" },
  ];
  const view = { sessionId: "synthetic-owner" };
  let current = view,
    resolve,
    reject;
  const pending = new Promise((a, b) => {
    resolve = a;
    reject = b;
  });
  const calls = [],
    flashes = [];
  const context = {
    selection: { selectedUuids: new Set(entries.map((e) => e.uuid)), selectedEntry: entries[0] },
    settings: { general: { language: "en" } },
    recycleBinEnabled: true,
    confirmState: null,
    entryInBin: (id) => id === "recycled",
    sessionView: { capture: () => current, isCurrent: (token) => token === current },
    vault: {
      callInSession: (id, action) => {
        calls.push(["owner", id]);
        return action();
      },
      deleteEntry: (id, permanent) => {
        calls.push(["entry", id, permanent]);
        return pending;
      },
      deleteEntries: (ids, permanent) => {
        calls.push(["entries", Array.from(ids), permanent]);
        return pending;
      },
    },
    t: (_, key, args) => ({ key, args }),
    flash: (message, kind) => flashes.push({ message, kind }),
  };
  execute(["askDeleteEntry", "askDeleteEntries"], context);
  return {
    context,
    entries,
    calls,
    flashes,
    resolve,
    reject,
    replace: (token) => (current = token),
  };
}
test("actual batch confirmation distinguishes recovery, permanent and mixed counts and intent", async () => {
  for (const mode of ["mixed", "active", "recycled", "forced", "disabled"]) {
    const f = fixture();
    if (mode === "active") f.context.selection.selectedUuids = new Set(["active"]);
    if (mode === "recycled") f.context.selection.selectedUuids = new Set(["recycled"]);
    if (mode === "disabled") f.context.recycleBinEnabled = false;
    f.context.askDeleteEntries(mode === "forced");
    const key = mode === "mixed" ? "Mixed" : mode === "active" ? "" : "Perm";
    assert.equal(f.context.confirmState.message.key, `page.deleteSelected${key}Ask`);
    assert.equal(
      f.context.confirmState.message.args.permanent,
      mode === "mixed" || mode === "recycled" ? 1 : mode === "active" ? 0 : 2,
    );
    assert.equal(
      f.context.confirmState.message.args.recycled,
      mode === "mixed" || mode === "active" ? 1 : 0,
    );
    assert.equal(f.calls.length, 0, "asking must not mutate");
    const task = f.context.confirmState.onconfirm();
    assert.equal(f.calls[0][1], "synthetic-owner");
    assert.equal(f.calls[1][2], mode === "forced", "mixed selection keeps per-entry policy");
    f.resolve();
    await task;
    assert.equal(f.flashes[0].message.key, `page.selectedDeleted${key === "" ? "Bin" : key}`);
  }
});
test("actual permanent entry confirmation, cancellation and before/after origin guards", async () => {
  for (const mode of [
    "cancel",
    "stale-before",
    "success",
    "stale-after",
    "failure",
    "late-failure",
  ]) {
    const f = fixture();
    f.context.askDeleteEntry(f.entries[0], true);
    assert.equal(f.context.confirmState.message.key, "page.deleteEntryPermAsk");
    if (mode === "cancel") {
      assert.equal(f.calls.length, 0);
      continue;
    }
    if (mode === "stale-before") f.replace(null);
    const task = f.context.confirmState.onconfirm();
    if (mode === "stale-before") {
      await task;
      assert.equal(f.calls.length, 0);
      continue;
    }
    assert.deepEqual(f.calls[1], ["entry", "active", true]);
    if (mode === "stale-after" || mode === "late-failure") f.replace({ sessionId: "other" });
    if (mode === "failure" || mode === "late-failure") f.reject(new Error("Synthetic refusal"));
    else f.resolve();
    await task;
    assert.equal(f.flashes.length, mode === "success" || mode === "failure" ? 1 : 0);
    assert.equal(f.context.selection.selectedEntry, mode === "success" ? null : f.entries[0]);
  }
  const f = fixture();
  f.context.selection.selectedUuids.clear();
  f.context.askDeleteEntries(true);
  assert.equal(f.context.confirmState, null);
});
test("actual group confirmation classifies bin and bin ancestor as explicitly permanent", () => {
  for (const mode of ["active", "recycled", "bin", "ancestor", "forced", "disabled"]) {
    let params;
    const group = { uuid: "synthetic-group", isRecycleBin: mode === "bin" };
    const context = {
      treeIndex: { groupByUuid: new Map([[group.uuid, group]]) },
      selectedGroupInBin: () => mode === "recycled" || mode === "bin",
      collectGroups: () => [group, ...(mode === "ancestor" ? [{ isRecycleBin: true }] : [])],
      recycleBinEnabled: mode !== "disabled",
      sessionView: { capture: () => ({ sessionId: "synthetic-owner" }) },
      groupFlowHost: {},
      confirmDeleteGroupFlow: (_host, value) => (params = value),
    };
    execute(["askDeleteGroup"], context);
    context.askDeleteGroup(group.uuid, mode === "forced");
    assert.equal(params.inBin || params.permanent, mode !== "active");
    assert.equal(params.sessionId, "synthetic-owner");
  }
});
test("actual Delete/Shift+Delete dispatch respects focus and all existing command guards", () => {
  function run({
    tree = false,
    multi = false,
    shift = false,
    guard = "",
    key = "Delete",
    modifier = false,
  } = {}) {
    const calls = [];
    const context = {
      $fileReloadApplying: guard === "reload",
      isTcatoOverlay: guard === "tcato",
      currentVault: guard === "closed" ? null : { readOnly: guard === "readonly" },
      $activeContextMenu: guard === "menu" ? "entry" : null,
      busy: guard === "busy",
      isCommandSurfaceOpen: () => guard === "modal",
      selection: {
        selectedUuids: new Set(multi ? ["a", "b"] : ["a"]),
        selectedEntry: { uuid: "a" },
      },
      selectedGroup: "group",
      effectiveShortcuts: () => ({}),
      get: () => ({ keyboard: { shortcuts: {} } }),
      appSettings: {},
      dispatchShortcut: () => false,
      locateSelectedInTree: () => {},
      settings: { general: { focusSearchOnType: false } },
      toolbarEl: null,
      askDeleteEntry: (_e, p) => calls.push(["entry", p]),
      askDeleteEntries: (p) => calls.push(["entries", p]),
      askDeleteGroup: (_id, p) => calls.push(["group", p]),
    };
    execute(["handleShortcutKeydown"], context);
    const event = {
      key,
      repeat: guard === "repeat",
      defaultPrevented: guard === "prevented",
      shiftKey: shift,
      ctrlKey: modifier,
      altKey: false,
      metaKey: false,
      target: {
        tagName: guard === "input" ? "INPUT" : "BUTTON",
        isContentEditable: guard === "editable",
        closest: () => tree,
      },
      preventDefault() {
        this.defaultPrevented = true;
      },
    };
    context.handleShortcutKeydown(event);
    return { calls, event };
  }
  for (const tree of [false, true])
    for (const shift of [false, true]) {
      for (const multi of [false, true]) {
        const r = run({ tree, shift, multi });
        assert.deepEqual(r.calls, [[tree ? "group" : multi ? "entries" : "entry", shift]]);
        assert.equal(r.event.defaultPrevented, true);
      }
    }
  for (const guard of [
    "reload",
    "tcato",
    "closed",
    "readonly",
    "menu",
    "busy",
    "modal",
    "repeat",
    "prevented",
    "input",
    "editable",
  ]) {
    assert.deepEqual(run({ guard, shift: true }).calls, [], guard);
  }
  assert.deepEqual(run({ modifier: true }).calls, []);
});
