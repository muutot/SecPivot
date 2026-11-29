import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register, createRequire } from "node:module";
import test from "node:test";
import { runInNewContext } from "node:vm";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { buildVaultTreeIndex } = await import("../src/lib/utils/tree.ts");
const ts = createRequire(import.meta.url)("typescript");
const page = readFileSync("src/routes/+page.svelte", "utf8");
const script = page.match(/<script lang="ts">([\s\S]*?)<\/script>/)[1];
const ast = ts.createSourceFile("page.ts", script, ts.ScriptTarget.Latest, true);
const names = ["groupInBin", "entryInBin", "restoreEntry"];
const bodies = ast.statements.filter(
  (node) => ts.isFunctionDeclaration(node) && names.includes(node.name?.text),
);
assert.equal(bodies.length, names.length);
const js = ts.transpileModule(bodies.map((node) => node.getText(ast)).join("\n"), {
  compilerOptions: { target: ts.ScriptTarget.ES2022 },
}).outputText;

function fixture() {
  const entry = { uuid: "synthetic-entry", groupUuid: "synthetic-deep" };
  const group = (uuid, children = [], entries = [], isRecycleBin = false) => ({
    uuid,
    name: uuid,
    children,
    entries,
    isRecycleBin,
  });
  const root = group("root", [
    group("synthetic-active"),
    group(
      "synthetic-bin",
      [group("synthetic-child", [group(entry.groupUuid, [], [entry])])],
      [],
      true,
    ),
  ]);
  const view = { sessionId: "synthetic-owner", epoch: 1 };
  let current = view;
  let resolve, reject;
  const pending = new Promise((a, b) => {
    resolve = a;
    reject = b;
  });
  const calls = [],
    flashes = [];
  const context = {
    treeIndex: buildVaultTreeIndex(root),
    selection: { selectedEntry: entry },
    settings: { general: { language: "en" } },
    sessionView: {
      capture: () => current,
      isCurrent: (value) => value === current,
    },
    vault: {
      callInSession: (owner, action) => {
        calls.push(["owner", owner]);
        return action();
      },
      restoreEntry: (uuid) => {
        calls.push(["restore", uuid]);
        return pending;
      },
    },
    t: (_language, key, args) => [key, args],
    flash: (text, kind) => flashes.push([text, kind]),
  };
  runInNewContext(js, context);
  return { context, entry, calls, flashes, resolve, reject, replace: (value) => (current = value) };
}

test("actual page restoration admits nested membership and guards origin, selection and feedback", async () => {
  const f = fixture();
  assert.equal(f.context.groupInBin("synthetic-bin"), true);
  assert.equal(f.context.groupInBin("synthetic-child"), true);
  assert.equal(f.context.entryInBin(f.entry.uuid), true);
  assert.equal(f.context.groupInBin("synthetic-active"), false);
  assert.equal(f.context.entryInBin("missing"), false);
  const restored = f.context.restoreEntry(f.entry);
  assert.deepEqual(f.calls, [
    ["owner", "synthetic-owner"],
    ["restore", f.entry.uuid],
  ]);
  f.resolve();
  await restored;
  assert.equal(f.context.selection.selectedEntry, null);
  assert.equal(f.flashes[0][0][0], "page.entryRestored");

  for (const mode of ["closed", "replaced", "failed", "late-failure", "new-selection"]) {
    const g = fixture();
    const task = g.context.restoreEntry(g.entry);
    const other = { uuid: "synthetic-other" };
    if (mode === "closed") g.replace(null);
    if (mode === "replaced" || mode === "late-failure") g.replace({ sessionId: "synthetic-other" });
    if (mode === "new-selection") g.context.selection.selectedEntry = other;
    if (mode === "failed" || mode === "late-failure") g.reject(new Error("Synthetic refusal"));
    else g.resolve();
    await task;
    assert.equal(g.context.selection.selectedEntry, mode === "new-selection" ? other : g.entry);
    if (mode === "failed") {
      assert.equal(g.flashes[0][0][0], "page.entryRestoreFailed");
      assert.equal(g.flashes[0][1], "error");
    } else assert.equal(g.flashes.length, mode === "new-selection" ? 1 : 0);
  }
  const closed = fixture();
  closed.replace(null);
  await closed.context.restoreEntry(closed.entry);
  assert.deepEqual(closed.calls, []);
});
