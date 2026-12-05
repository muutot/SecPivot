import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { SessionViewGuard } = await import("../src/lib/utils/session-state.ts");
const source = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
const script = source.match(/<script lang="ts">([\s\S]*?)<\/script>/)[1];
const ast = ts.createSourceFile("page.ts", script, ts.ScriptTarget.Latest, true);
const functions = ["lastPassCsvPromptCurrent", "finishLastPassCsvPrompt"].map((name) => {
  const node = ast.statements.find(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert(node, "complete production prompt function");
  return node.getText(ast);
});
const host = ast.statements
  .filter(ts.isVariableStatement)
  .flatMap((node) => [...node.declarationList.declarations])
  .find((node) => node.name.getText(ast) === "ioHost");
assert(host && ts.isObjectLiteralExpression(host.initializer));
const request = host.initializer.properties.find(
  (node) => node.name?.getText(ast) === "requestLastPassCsvSettings",
);
assert(request && ts.isPropertyAssignment(request));
const invalidator = ast.statements
  .filter(ts.isExpressionStatement)
  .map((node) => node.expression)
  .filter((node) => ts.isCallExpression(node) && node.expression.getText(ast) === "$effect")
  .map((node) => node.arguments[0])
  .find((node) => node.getText(ast).includes("const prompt = lastPassCsvPrompt;"));
assert(invalidator, "complete source-lifetime invalidator");
const javascript = ts.transpileModule(
  functions.join("\n") +
    "\nglobalThis.requestChoice = " +
    request.initializer.getText(ast) +
    "; globalThis.invalidateChoice = " +
    invalidator.getText(ast) +
    ";",
  { compilerOptions: { target: ts.ScriptTarget.ES2022 } },
).outputText;

function fixture() {
  const sessionView = new SessionViewGuard();
  sessionView.activate("synthetic-owner");
  let epoch = Symbol("synthetic-lifetime");
  let close = false;
  let modal = false;
  const context = {
    sessionView,
    vault: { getSessionEpoch: () => epoch },
    currentVault: {
      revision: 1,
      readOnly: false,
      root: { uuid: "root", entries: [], children: [] },
    },
    currentVaultEpoch: epoch,
    $fileReloadApplying: false,
    isVaultClosePending: () => close,
    isAnyModalOpen: () => modal,
    lastPassCsvPrompt: null,
  };
  runInNewContext(javascript, context);
  return {
    context,
    sessionView,
    replaceEpoch: () => {
      epoch = Symbol("replacement");
    },
    setClose: (value) => {
      close = value;
    },
    setModal: (value) => {
      modal = value;
    },
  };
}

test("complete Page prompt callbacks publish only a source-owned boolean once", async () => {
  for (const chosen of [false, true]) {
    const f = fixture();
    let count = 0;
    const result = f.context
      .requestChoice(f.sessionView.capture(), () => true)
      .then((value) => {
        count++;
        return value;
      });
    const prompt = f.context.lastPassCsvPrompt;
    assert.deepEqual(Object.keys(prompt).sort(), ["epoch", "resolve", "view", "whenCurrent"]);
    assert.equal(f.context.lastPassCsvPromptCurrent(prompt), true);
    f.context.finishLastPassCsvPrompt(chosen, prompt);
    f.context.finishLastPassCsvPrompt(!chosen, prompt);
    assert.equal(await result, chosen);
    assert.equal(count, 1);
    assert.equal(f.context.lastPassCsvPrompt, null);
  }
});

test("complete Page prompt invalidation retires view ABA, lifetime, raw snapshot and mutation guards", async () => {
  for (const change of ["switch", "epoch", "snapshot", "readonly", "reload", "close", "caller"]) {
    const f = fixture();
    let callerCurrent = true;
    const pending = f.context.requestChoice(f.sessionView.capture(), () => callerCurrent);
    const prompt = f.context.lastPassCsvPrompt;
    if (change === "switch") {
      f.sessionView.activate("other");
      f.sessionView.activate("synthetic-owner");
    } else if (change === "epoch") f.replaceEpoch();
    else if (change === "snapshot")
      f.context.currentVault = structuredClone(f.context.currentVault);
    else if (change === "readonly") f.context.currentVault.readOnly = true;
    else if (change === "reload") f.context.$fileReloadApplying = true;
    else if (change === "close") f.setClose(true);
    else callerCurrent = false;
    assert.equal(f.context.lastPassCsvPromptCurrent(prompt), false);
    f.context.invalidateChoice();
    f.context.finishLastPassCsvPrompt(true, prompt);
    assert.equal(await pending, null);
    assert.equal(f.context.lastPassCsvPrompt, null);
  }
});

test("old keyed prompt callbacks cannot resolve a replacement prompt", async () => {
  const f = fixture();
  const first = f.context.requestChoice(f.sessionView.capture(), () => true);
  const old = f.context.lastPassCsvPrompt;
  const second = f.context.requestChoice(f.sessionView.capture(), () => true);
  const current = f.context.lastPassCsvPrompt;
  assert.notEqual(current, old);
  assert.equal(await first, null);
  f.context.finishLastPassCsvPrompt(true, old);
  assert.equal(f.context.lastPassCsvPrompt, current);
  f.context.finishLastPassCsvPrompt(false, current);
  assert.equal(await second, false);
});

test("prompt refusal and cancellation return no choice without retaining a dialog", async () => {
  for (const blocked of ["source", "readonly", "caller", "reload", "close", "modal"]) {
    const f = fixture();
    if (blocked === "source") f.context.currentVault = null;
    else if (blocked === "readonly") f.context.currentVault.readOnly = true;
    else if (blocked === "reload") f.context.$fileReloadApplying = true;
    else if (blocked === "close") f.setClose(true);
    else if (blocked === "modal") f.setModal(true);
    assert.equal(
      await f.context.requestChoice(f.sessionView.capture(), () => blocked !== "caller"),
      null,
    );
    assert.equal(f.context.lastPassCsvPrompt, null);
  }
  for (const chosen of [null, "true"]) {
    const f = fixture();
    const pending = f.context.requestChoice(f.sessionView.capture(), () => true);
    f.context.finishLastPassCsvPrompt(chosen);
    assert.equal(await pending, null);
    assert.equal(f.context.lastPassCsvPrompt, null);
  }
});
