import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";
import ts from "typescript";

const source = readFileSync("src/lib/services/system-lock.ts", "utf8");
const js = ts.transpileModule(source, {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
}).outputText;
const settle = async () => {
  for (let i = 0; i < 12; i++) await Promise.resolve();
};
function fixture() {
  const f = {
    native: true,
    active: "synthetic-owner",
    state: {},
    clearOnLock: true,
    calls: [],
    errors: [],
    cleared: 0,
    subscriptions: 0,
    removed: 0,
    waiting: [],
  };
  let resolveListen;
  const modules = {
    "svelte/store": { get: () => ({ security: { clearOnLock: f.clearOnLock } }) },
    "@tauri-apps/api/event": {
      listen: (name, callback) => {
        assert.equal(name, "workspace-lock-request");
        f.subscriptions++;
        f.callback = callback;
        return new Promise((resolve, reject) => {
          resolveListen = resolve;
          f.rejectListen = reject;
        });
      },
    },
    "$lib/services/vault": { vault: { get: () => f.state, getActiveSessionId: () => f.active } },
    "$lib/services/security": {
      lockVault: (options) => {
        f.calls.push(options);
        return new Promise((resolve, reject) =>
          f.waiting.push({
            resolve: () => {
              f.active = null;
              f.state = null;
              resolve();
            },
            reject,
          }),
        );
      },
    },
    "$lib/services/vault-close": { reportCloseError: (...args) => f.errors.push(args) },
    "$lib/services/settings": { appSettings: {}, isTauriRuntime: () => f.native },
    "$lib/utils/clipboard": { clearClipboard: async () => f.cleared++ },
  };
  const context = vm.createContext({
    exports: {},
    require: (name) => {
      assert(name in modules);
      return modules[name];
    },
  });
  vm.runInContext(js, context);
  f.install = context.exports.installSystemLock;
  f.ready = () => resolveListen(() => f.removed++);
  f.event = (requestId) => f.callback({ payload: { requestId } });
  return f;
}

test("browser runtime never installs a native system-lock listener", () => {
  const f = fixture();
  f.native = false;
  f.install()();
  assert.equal(f.subscriptions, 0);
});

test("only UUIDv4 requests enter the current native save/discard/cancel lock", async () => {
  const f = fixture(),
    stop = f.install();
  f.ready();
  for (const invalid of [
    null,
    undefined,
    "",
    1,
    {},
    "synthetic",
    "00000000-0000-1000-8000-000000000000",
  ])
    f.event(invalid);
  assert.equal(f.calls.length, 0);
  const token = randomUUID();
  f.event(token);
  assert.equal(f.calls.length, 1);
  assert.equal(f.calls[0].systemLockToken, token);
  assert.equal(f.calls[0].preserveClipboard, true);
  assert.equal(f.calls[0].whenCurrent(), true);
  f.waiting[0].resolve();
  await settle();
  assert.equal(f.cleared, 1);
  stop();
  await settle();
  assert.equal(f.removed, 1);
});

test("cancelled, stale and failed native locks preserve the current copy and report owned errors", async () => {
  for (const marker of ["VAULT_CLOSE_CANCELLED:", "SYSTEM_LOCK_STALE", "synthetic-save-failure"]) {
    const f = fixture(),
      stop = f.install();
    f.ready();
    f.event(randomUUID());
    f.waiting[0].reject(marker);
    await settle();
    assert.equal(f.active, "synthetic-owner");
    assert.equal(f.cleared, 0);
    assert.deepEqual(f.errors, [[marker, true]]);
    stop();
    await settle();
  }
});

test("disabled clearing and a still-open workspace never clear after a resolved lock", async () => {
  const f = fixture(),
    stop = f.install();
  f.ready();
  f.clearOnLock = false;
  f.event(randomUUID());
  f.waiting[0].resolve();
  await settle();
  assert.equal(f.cleared, 0);
  stop();
  const g = fixture(),
    end = g.install();
  g.ready();
  g.event(randomUUID());
  // A later workspace can open before the native promise settles.
  g.waiting[0].resolve();
  g.active = "synthetic-new-workspace";
  g.state = {};
  await settle();
  assert.equal(g.cleared, 0);
  end();
});

test("bursts keep one running lock and coalesce pending notifications to the latest ticket", async () => {
  const f = fixture(),
    stop = f.install();
  f.ready();
  const tokens = [randomUUID(), randomUUID(), randomUUID()];
  for (const token of tokens) f.event(token);
  assert.equal(f.calls.length, 1);
  f.waiting[0].reject("SYSTEM_LOCK_STALE");
  await settle();
  assert.equal(f.calls.length, 2);
  assert.equal(f.calls[1].systemLockToken, tokens[2]);
  f.waiting[1].resolve();
  await settle();
  assert.equal(f.cleared, 1);
  stop();
  await settle();
});

test("disposal invalidates in-flight admission and suppresses later clipboard/error publication", async () => {
  for (const failed of [false, true]) {
    const f = fixture(),
      stop = f.install();
    f.event(randomUUID());
    stop();
    assert.equal(f.calls[0].whenCurrent(), false);
    f.ready();
    if (failed) f.waiting[0].reject("synthetic-late-failure");
    else f.waiting[0].resolve();
    await settle();
    assert.equal(f.cleared, 0);
    assert.equal(f.errors.length, 0);
    assert.equal(f.removed, 1);
    f.event(randomUUID());
    assert.equal(f.calls.length, 1);
  }
});

test("empty workspace notifications and listener registration failures are harmless", async () => {
  const f = fixture(),
    stop = f.install();
  f.active = null;
  f.state = null;
  f.event(randomUUID());
  assert.equal(f.calls.length, 0);
  f.rejectListen(new Error("synthetic-listen-refusal"));
  await settle();
  stop();
  await settle();
  assert.equal(f.errors.length, 0);
  assert.equal(f.cleared, 0);
});

test("system lock remains mounted for the main layout and passes its ticket through the ordinary lock", async () => {
  const layout = readFileSync("src/routes/+layout.svelte", "utf8");
  assert.match(layout, /installSystemLock\(\)/);
  const security = readFileSync("src/lib/services/security.ts", "utf8");
  const ast = ts.createSourceFile("security.ts", security, ts.ScriptTarget.Latest, true);
  const declaration = ast.statements.find(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === "lockVault",
  );
  assert(declaration);
  let cleared = 0;
  const calls = [];
  const context = vm.createContext({
    get: () => ({ security: { clearOnLock: true, minimizeAfterLocking: false } }),
    appSettings: {},
    isTauriRuntime: () => true,
    clearClipboard: async () => cleared++,
    vault: { closeAll: async (...args) => calls.push(args) },
  });
  vm.runInContext(
    ts.transpileModule(declaration.getText(ast).replace(/^export /, ""), {
      compilerOptions: { target: ts.ScriptTarget.ES2022 },
    }).outputText,
    context,
  );
  const current = () => true,
    token = randomUUID();
  await context.lockVault({
    preserveClipboard: true,
    whenCurrent: current,
    systemLockToken: token,
  });
  assert.equal(cleared, 0);
  assert.equal(calls[0][0], current);
  assert.equal(calls[0][1], undefined);
  assert.equal(calls[0][2], token);
});
