import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";

const page = readFileSync("src/routes/+page.svelte", "utf8").match(
  /<script lang="ts">([^]*?)<\/script>/,
)[1];
const ast = ts.createSourceFile("page.ts", page, ts.ScriptTarget.Latest, true);
const handler = ast.statements.find(
  (node) => ts.isFunctionDeclaration(node) && node.name?.text === "confirmDatabaseMaintenance",
);
assert(handler, "complete actual page confirmation handler");
const code = ts.transpileModule(
  handler.getText(ast) + "\nexports.run = confirmDatabaseMaintenance;",
  {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
  },
).outputText;

function fixture(kind = "repairTags", extra = {}) {
  const calls = [];
  const prompt = {
    view: { sessionId: "synthetic-session" },
    epoch: 7,
    revision: 11,
    token: "synthetic-token",
    kind,
    historyDays: 365,
    phase: "confirm",
    busy: false,
    error: "",
  };
  const context = {
    exports: {},
    maintenancePrompt: prompt,
    busy: false,
    $fileReloadApplying: false,
    selectedGroup: "gone",
    browseGroup: "existing",
    entryFilterOwner: {},
    treeIndex: { groupByUuid: new Map([["existing", {}]]) },
    isVaultClosePending: () => false,
    sessionView: { isCurrent: () => true },
    busyOperations: { begin: () => 1, isCurrent: () => true },
    vault: {
      getSessionEpoch: () => 7,
      callInSession: async (id, operation) => {
        calls.push(["owner", id]);
        return operation();
      },
      maintainDatabase: async (...args) => {
        calls.push(["maintain", ...args]);
        return { changed: 5, deleted: 91 };
      },
    },
    settings: { general: { language: "en", showDbMaintenanceResultsDialog: true } },
    tick: async () => {},
    pruneSelectionToVisible: () => calls.push(["prune"]),
    t: (_language, key, values) => ({ key, ...values }),
    flash: (message) => calls.push(["flash", message]),
    ...extra,
  };
  runInNewContext(code, context);
  return { context, prompt, calls, run: context.exports.run };
}

test("actual page repair result uses changed lists and preserves unrelated selection", async () => {
  for (const kind of ["repairTags", "duplicateEntries"]) {
    const f = fixture(kind);
    await f.run();
    assert.equal(f.prompt.phase, "result");
    assert.equal(f.prompt.count, kind === "repairTags" ? 5 : 91);
    assert.deepEqual(
      f.calls.find(([name]) => name === "maintain"),
      ["maintain", kind, 11, "synthetic-token", undefined],
    );
    assert.equal(
      f.calls.find(([name]) => name === "flash")[1].key,
      kind === "repairTags" ? "maintenance.repairedTags" : "maintenance.deleted",
    );
    assert.equal(f.context.selectedGroup, null);
    assert.equal(f.context.browseGroup, "existing");
    assert.equal(f.context.busy, false);
    assert.equal(f.prompt.busy, false);
  }
});

test("actual page confirmation refuses stale views and drops delayed stale repair results", async () => {
  for (const guard of ["busy", "reload", "closed", "epoch", "owner", "token"]) {
    const f = fixture();
    if (guard === "busy") f.context.busy = true;
    if (guard === "reload") f.context.$fileReloadApplying = true;
    if (guard === "closed") f.context.isVaultClosePending = () => true;
    if (guard === "epoch") f.context.vault.getSessionEpoch = () => 8;
    if (guard === "owner") f.context.sessionView.isCurrent = () => false;
    if (guard === "token") f.prompt.token = "";
    await f.run();
    assert.deepEqual(f.calls, [], guard);
  }
  const f = fixture();
  f.context.tick = async () => {
    f.context.vault.getSessionEpoch = () => 8;
  };
  await f.run();
  assert.equal(f.prompt.phase, "confirm");
  assert.equal(
    f.calls.some(([name]) => name === "flash" || name === "prune"),
    false,
  );
  const hidden = fixture("repairTags");
  hidden.context.settings.general.showDbMaintenanceResultsDialog = false;
  await hidden.run();
  assert.equal(hidden.context.maintenancePrompt, null);
  assert.equal(hidden.calls.find(([name]) => name === "flash")[1].count, 5);
});

test("actual old-history confirmation forwards bounded explicit days and preserves invalid drafts", async () => {
  for (const days of [0, 1, 3650]) {
    const f = fixture("oldHistory");
    await f.run(days);
    assert.deepEqual(
      f.calls.find(([name]) => name === "maintain"),
      ["maintain", "oldHistory", 11, "synthetic-token", days],
    );
    assert.equal(f.prompt.historyDays, days);
    assert.equal(f.prompt.count, 91);
    const message = f.calls.find(([name]) => name === "flash")[1];
    assert.equal(message.key, "maintenance.oldHistoryRemoved");
    assert.equal(message.days, days);
  }
  for (const days of [-1, 3651, 1.5, NaN]) {
    const f = fixture("oldHistory");
    await f.run(days);
    assert.deepEqual(f.calls, []);
    assert.equal(f.prompt.historyDays, 365);
    assert.equal(f.prompt.phase, "confirm");
  }
  const f = fixture("oldHistory");
  await f.run();
  assert.equal(f.calls.find(([name]) => name === "maintain")[4], 365);
});
