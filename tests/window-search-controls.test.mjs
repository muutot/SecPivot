import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { test } from "node:test";
import { runInNewContext } from "node:vm";

const ts = createRequire(import.meta.url)("typescript");
const settle = () => new Promise((resolve) => setImmediate(resolve));
function deferred() {
  let resolve, reject;
  const promise = new Promise((yes, no) => {
    resolve = yes;
    reject = no;
  });
  return { promise, resolve, reject };
}
function harness({ invoke, flush, tick, ready } = {}) {
  const script = readFileSync("src/routes/+page.svelte", "utf8").match(
    /<script lang="ts">([\s\S]*?)<\/script>/,
  )[1];
  const source = ts.createSourceFile("window-search-page.ts", script, ts.ScriptTarget.Latest, true);
  const names = [
    "canFocusSearch",
    "handleOpenReady",
    "minimizeReviewedOpen",
    "handleWindowSearchFocus",
    "handleQuickFindSubmit",
  ];
  const functions = names.map((name) => {
    const node = source.statements.find(
      (item) => ts.isFunctionDeclaration(item) && item.name?.text === name,
    );
    assert(node, "current production function " + name);
    return node.getText(source);
  });
  const pendingEffect = source.statements.find(
    (item) =>
      ts.isExpressionStatement(item) &&
      ts.isCallExpression(item.expression) &&
      item.expression.expression.getText(source) === "$effect" &&
      item.getText(source).includes("const owner = pendingOpenMinimize;"),
  );
  assert(pendingEffect, "current pending-open effect");
  let effect;
  const requests = [],
    focuses = [],
    flushes = [],
    resultFocuses = [];
  const view = { sessionId: "synthetic-a", generation: Symbol("synthetic-view") };
  const epochs = new Map([[view.sessionId, Symbol("synthetic-epoch")]]);
  let currentView = view,
    native = true,
    mobile = false;
  const blocked = { commands: false, reload: false, close: false };
  const context = {
    currentVault: { revision: 1 },
    currentVaultSessionId: view.sessionId,
    busy: false,
    escapeActionPending: false,
    settings: {
      general: {
        minimizeAfterOpeningDatabase: true,
        focusQuickFindOnRestore: true,
        focusQuickFindOnUntray: true,
        focusResultsAfterQuickFind: true,
      },
    },
    search: "synthetic query",
    browseGroup: "synthetic-group",
    advancedQuery: null,
    tagView: null,
    isTcatoOverlay: false,
    quickFind: { ready: () => (ready ? ready() : Promise.resolve(true)) },
    resultTable: { focusResults: (whenCurrent) => resultFocuses.push(whenCurrent) },
    pendingOpenMinimize: null,
    reviewedOpenWindows: new Map(),
    searchFocusGeneration: 0,
    isTauriRuntime: () => native,
    isMobile: () => mobile,
    isCommandSurfaceOpen: () => blocked.commands,
    isFileReloadBlocked: () => blocked.reload,
    isVaultClosePending: () => blocked.close,
    get: (value) => value,
    vault: { tabs: [{ sessionId: view.sessionId }], getSessionEpoch: (id) => epochs.get(id) },
    sessionView: { capture: () => currentView, isCurrent: (value) => value === currentView },
    tick: () => (tick ? tick() : Promise.resolve()),
    appSettings: {
      flush: async (strict) => {
        flushes.push(strict);
        if (flush) await flush();
      },
    },
    invoke: async (...args) => {
      requests.push(args);
      return invoke
        ? invoke(...args)
        : args[0] === "prepare_open_window_minimize"
          ? "synthetic-ticket"
          : true;
    },
    document: { hasFocus: () => context.focused, visibilityState: "visible" },
    focused: true,
    toolbarEl: { focusSearch: (...args) => focuses.push(args) },
    $effect: (callback) => {
      effect = callback;
    },
  };
  runInNewContext(
    ts.transpileModule([...functions, pendingEffect.getText(source)].join("\n"), {
      compilerOptions: { target: ts.ScriptTarget.ES2022 },
    }).outputText,
    context,
  );
  return {
    context,
    view,
    epochs,
    blocked,
    requests,
    focuses,
    flushes,
    resultFocuses,
    effect: () => effect(),
    owner: () => ({ sessionId: view.sessionId, epoch: epochs.get(view.sessionId) }),
    replaceView: (value = { ...view, generation: Symbol("replacement-view") }) => {
      currentView = value;
    },
    setNative: (value) => {
      native = value;
    },
    setMobile: (value) => {
      mobile = value;
    },
  };
}
const request = (requestId = "synthetic-focus", reason = "restore") => ({
  requestId,
  sessionId: "synthetic-a",
  reason,
});

test("quick-find submit focuses results only after tick and retains current query/view/epoch admission", async () => {
  for (const invalidation of [
    "none",
    "view",
    "epoch",
    "query",
    "generation",
    "busy",
    "modal",
    "disabled",
    "group",
    "advanced",
    "revision",
  ]) {
    const gate = deferred();
    const h = harness({ tick: () => gate.promise });
    assert.equal(h.context.handleQuickFindSubmit(), true);
    assert.equal(h.resultFocuses.length, 0);
    if (invalidation === "view") h.replaceView();
    if (invalidation === "epoch") h.epochs.set("synthetic-a", Symbol("new epoch"));
    if (invalidation === "query") h.context.search = "replacement query";
    if (invalidation === "generation") h.context.searchFocusGeneration++;
    if (invalidation === "busy") h.context.busy = true;
    if (invalidation === "modal") h.blocked.commands = true;
    if (invalidation === "disabled") h.context.settings.general.focusResultsAfterQuickFind = false;
    if (invalidation === "group") h.context.browseGroup = "another-group";
    if (invalidation === "advanced") h.context.advancedQuery = {};
    if (invalidation === "revision") h.context.currentVault.revision++;
    gate.resolve();
    await settle();
    assert.equal(h.resultFocuses.length, invalidation === "none" ? 1 : 0, invalidation);
    if (invalidation === "none") {
      assert.equal(h.resultFocuses[0](), true);
      h.context.searchFocusGeneration++;
      assert.equal(h.resultFocuses[0](), false);
    }
  }
  const h = harness();
  h.context.settings.general.focusResultsAfterQuickFind = false;
  assert.equal(h.context.handleQuickFindSubmit(), false);
  assert.equal(h.context.searchFocusGeneration, 0);
  h.context.settings.general.focusResultsAfterQuickFind = true;
  h.replaceView(null);
  assert.equal(h.context.handleQuickFindSubmit(), false);
});

test("submitted native quick-find waits for ready and a current rendered result before focus", async () => {
  for (const invalidation of [
    "none",
    "false",
    "view",
    "epoch",
    "query",
    "group",
    "advanced",
    "revision",
    "generation",
    "busy",
    "modal",
    "disabled",
  ]) {
    const readyGate = deferred();
    let readyCalls = 0;
    const h = harness({
      ready: () => {
        readyCalls++;
        return readyGate.promise;
      },
    });
    assert.equal(h.context.handleQuickFindSubmit(), true);
    await settle();
    assert.equal(readyCalls, 1);
    assert.equal(h.resultFocuses.length, 0, "pending native matches must retain input focus");
    if (invalidation === "view") h.replaceView();
    if (invalidation === "epoch") h.epochs.set("synthetic-a", Symbol("replacement"));
    if (invalidation === "query") h.context.search = "replacement";
    if (invalidation === "group") h.context.browseGroup = "replacement";
    if (invalidation === "advanced") h.context.advancedQuery = {};
    if (invalidation === "revision") h.context.currentVault.revision++;
    if (invalidation === "generation") h.context.searchFocusGeneration++;
    if (invalidation === "busy") h.context.busy = true;
    if (invalidation === "modal") h.blocked.commands = true;
    if (invalidation === "disabled") h.context.settings.general.focusResultsAfterQuickFind = false;
    readyGate.resolve(invalidation !== "false");
    await settle();
    assert.equal(h.resultFocuses.length, invalidation === "none" ? 1 : 0, invalidation);
  }
  const render = deferred();
  let ticks = 0;
  const h = harness({ tick: () => (++ticks === 1 ? Promise.resolve() : render.promise) });
  h.context.handleQuickFindSubmit();
  await settle();
  assert.equal(ticks, 2);
  assert.equal(h.resultFocuses.length, 0);
  h.context.currentVault.revision++;
  render.resolve();
  await settle();
  assert.equal(h.resultFocuses.length, 0);
});

test("current page focus admission rejects busy, command, reload, close and absent-vault owners", () => {
  const h = harness();
  assert.equal(h.context.canFocusSearch(), true);
  for (const key of ["busy", "escapeActionPending"]) {
    h.context[key] = true;
    assert.equal(h.context.canFocusSearch(), false);
    h.context[key] = false;
  }
  for (const key of Object.keys(h.blocked)) {
    h.blocked[key] = true;
    assert.equal(h.context.canFocusSearch(), false);
    h.blocked[key] = false;
  }
  h.context.currentVault = null;
  assert.equal(h.context.canFocusSearch(), false);
});

test("reviewed-open minimize flushes strictly and uses one originating native ticket", async () => {
  const h = harness();
  await h.context.minimizeReviewedOpen(h.owner());
  assert.deepEqual(h.flushes, [true]);
  assert.equal(h.requests.length, 2);
  assert.equal(h.requests[0][0], "prepare_open_window_minimize");
  assert.equal(h.requests[1][0], "complete_open_window_minimize");
  assert.deepEqual(JSON.parse(JSON.stringify(h.requests[1][1])), {
    token: "synthetic-ticket",
    sessionId: "synthetic-a",
  });
  for (const phase of [
    "flush-failure",
    "before-prepare",
    "before-complete",
    "epoch",
    "busy",
    "preference",
    "null-ticket",
    "native-error",
  ]) {
    const gate = deferred(),
      reached = deferred();
    const f = harness({
      flush: async () => {
        if (phase === "flush-failure") throw new Error("synthetic-write-refusal");
        if (phase === "before-prepare") {
          reached.resolve();
          await gate.promise;
        }
      },
      invoke: async (command) => {
        if (phase === "native-error") throw new Error("synthetic-native-refusal");
        if (command === "prepare_open_window_minimize") {
          if (phase === "null-ticket") return null;
          if (["before-complete", "epoch", "busy", "preference"].includes(phase)) {
            reached.resolve();
            await gate.promise;
          }
          return "synthetic-ticket";
        }
        return true;
      },
    });
    const pending = f.context.minimizeReviewedOpen(f.owner());
    if (["before-prepare", "before-complete", "epoch", "busy", "preference"].includes(phase)) {
      await reached.promise;
      if (phase === "epoch") f.epochs.set("synthetic-a", Symbol("reopened-epoch"));
      else if (phase === "busy") f.context.busy = true;
      else if (phase === "preference")
        f.context.settings.general.minimizeAfterOpeningDatabase = false;
      else f.replaceView();
      gate.resolve();
    }
    await pending;
    assert.equal(
      f.requests.some(([command]) => command === "complete_open_window_minimize"),
      false,
      phase,
    );
  }
});

test("reviewed-open effects wait for modal release and only schedule each live epoch once", async () => {
  const h = harness(),
    a = h.owner();
  h.blocked.commands = true;
  h.context.handleOpenReady(a);
  assert.equal(h.context.pendingOpenMinimize, a);
  h.effect();
  assert.equal(h.context.pendingOpenMinimize, a);
  assert.equal(h.requests.length, 0);
  h.blocked.commands = false;
  h.effect();
  await settle();
  assert.equal(h.context.pendingOpenMinimize, null);
  assert.equal(h.requests.length, 2);
  h.context.handleOpenReady(a);
  assert.equal(h.context.pendingOpenMinimize, null);
  const reopened = Symbol("synthetic-reopened-epoch");
  h.epochs.set(a.sessionId, reopened);
  h.context.handleOpenReady({ sessionId: a.sessionId, epoch: reopened });
  assert(h.context.pendingOpenMinimize);
  h.replaceView({ sessionId: "synthetic-b", generation: Symbol("view-b") });
  h.context.currentVaultSessionId = "synthetic-b";
  h.effect();
  assert.equal(h.context.pendingOpenMinimize, null);
  for (const unsupported of ["browser", "mobile", "disabled"]) {
    const f = harness();
    if (unsupported === "browser") f.setNative(false);
    if (unsupported === "mobile") f.setMobile(true);
    if (unsupported === "disabled") f.context.settings.general.minimizeAfterOpeningDatabase = false;
    f.context.handleOpenReady(f.owner());
    f.effect();
    assert.equal(f.context.pendingOpenMinimize, null);
    assert.equal(f.requests.length, 0);
  }
});

test("window focus validates requests and ignores stale native acknowledgements and hidden documents", async () => {
  for (const invalid of [
    null,
    {},
    request(1),
    { ...request(), sessionId: null },
    request("id", "other"),
  ]) {
    const h = harness();
    await h.context.handleWindowSearchFocus(invalid);
    assert.equal(h.requests.length, 0);
  }
  for (const reason of ["restore", "untray"]) {
    const h = harness();
    await h.context.handleWindowSearchFocus(request("id", reason));
    assert.equal(h.requests[0][0], "consume_window_search_focus");
    assert.equal(h.focuses.length, 1);
  }
  for (const refusal of [
    "native",
    "view",
    "epoch",
    "preference",
    "busy",
    "modal",
    "unfocused",
    "hidden",
    "later-request",
  ]) {
    const gate = deferred(),
      reached = deferred();
    const h = harness({
      invoke: async () => {
        reached.resolve();
        return gate.promise;
      },
    });
    const pending = h.context.handleWindowSearchFocus(request());
    await reached.promise;
    if (refusal === "view") h.replaceView();
    if (refusal === "epoch") h.epochs.set("synthetic-a", Symbol("replacement"));
    if (refusal === "preference") h.context.settings.general.focusQuickFindOnRestore = false;
    if (refusal === "busy") h.context.busy = true;
    if (refusal === "modal") h.blocked.commands = true;
    if (refusal === "unfocused") h.context.focused = false;
    if (refusal === "hidden") h.context.document.visibilityState = "hidden";
    if (refusal === "later-request") h.context.searchFocusGeneration++;
    gate.resolve(refusal !== "native");
    await pending;
    assert.equal(h.focuses.length, 0, refusal);
  }
  const gate = deferred(),
    h = harness({ tick: () => gate.promise });
  const pending = h.context.handleWindowSearchFocus(request());
  h.replaceView();
  gate.resolve();
  await pending;
  assert.equal(h.requests.length, 0);
});
