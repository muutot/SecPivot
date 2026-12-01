import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";
import ts from "typescript";
const source = readFileSync("src/lib/services/global-idle-lock.ts", "utf8");
const js = ts.transpileModule(source, {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
}).outputText;
const settle = async () => {
  for (let i = 0; i < 20; i++) await Promise.resolve();
};
function fixture() {
  const f = {
    native: true,
    mobile: false,
    callbacks: [],
    notifications: [],
    pending: [],
    reconciled: [],
    stopCount: 0,
    flushes: 0,
    failListen: false,
    settings: {
      security: {
        lockAfterGlobalSeconds: 1,
        exitInsteadOfLockingAfterTime: false,
        alwaysExitInsteadOfLocking: false,
        autoSaveOnClose: false,
        clearOnLock: true,
        minimizeAfterLocking: true,
        rememberPassword: false,
      },
      rpc: { keepSessionAfterLock: false },
    },
  };
  let resolveListen;
  const appSettings = {
    subscribe: (callback) => {
      f.callbacks.push(callback);
      callback(f.settings);
      return () => {
        f.callbacks = f.callbacks.filter((item) => item !== callback);
      };
    },
    flush: async (strict) => {
      assert.equal(strict, true);
      f.flushes++;
    },
  };
  const modules = {
    "@tauri-apps/api/event": {
      listen: (name, callback) => {
        assert.equal(name, "background-idle-lock");
        f.receive = callback;
        return new Promise((resolve, reject) => {
          resolveListen = () =>
            f.failListen
              ? reject(new Error("synthetic-listen-refusal"))
              : resolve(() => f.stopCount++);
        });
      },
    },
    "$lib/services/settings": {
      appSettings,
      isMobile: () => f.mobile,
      isTauriRuntime: () => f.native,
    },
    "$lib/services/vault": {
      setNativeVaultClosePending: (...args) => f.pending.push(args),
      reconcileNativeWorkspace: async (...args) => f.reconciled.push(args),
    },
  };
  const context = vm.createContext({
    exports: {},
    require: (name) => {
      assert(modules[name], name);
      return modules[name];
    },
  });
  vm.runInContext(js, context);
  f.install = context.exports.installGlobalIdleLock;
  f.ready = async () => {
    resolveListen();
    await settle();
  };
  f.emit = (payload) => f.receive({ payload });
  f.settingsChanged = () => f.callbacks.slice().forEach((callback) => callback(f.settings));
  return f;
}

test("background idle listener requires desktop runtime and reconciles after successful subscription", async () => {
  for (const key of ["native", "mobile"]) {
    const f = fixture();
    f[key] = key === "mobile";
    f.install()();
    assert.equal(f.receive, undefined);
    assert.equal(f.flushes, 0);
  }
  const f = fixture(),
    stop = f.install();
  assert.equal(f.reconciled.length, 0);
  await f.ready();
  assert.deepEqual(f.reconciled, [[]]);
  assert.equal(f.flushes, 1);
  stop();
  await settle();
  assert.equal(f.stopCount, 1);
  assert.equal(f.callbacks.length, 0);
});

test("native background request phases carry only bounded identities and reconcile retained or closed workspaces", async () => {
  const f = fixture(),
    stop = f.install(),
    id = randomUUID(),
    owner = randomUUID();
  await f.ready();
  f.emit({ requestId: id, phase: "closing", closedSessionIds: [] });
  assert.deepEqual(f.pending, [[id, true]]);
  f.emit({ requestId: id, phase: "closed", closedSessionIds: [owner] });
  await settle();
  assert.deepEqual(f.pending.at(-1), [id, false]);
  assert.deepEqual(JSON.parse(JSON.stringify(f.reconciled.at(-1))), [[owner]]);
  f.emit({ requestId: randomUUID(), phase: "retained", closedSessionIds: [] });
  await settle();
  assert.deepEqual(JSON.parse(JSON.stringify(f.reconciled.at(-1))), [[]]);
  stop();
});

test("malformed, over-budget and unknown idle notifications grant no renderer pending state", async () => {
  const f = fixture(),
    stop = f.install(),
    id = randomUUID();
  await f.ready();
  for (const payload of [
    null,
    {},
    { requestId: "bad", phase: "closing", closedSessionIds: [] },
    { requestId: id, phase: "closing", closedSessionIds: [randomUUID()] },
    { requestId: id, phase: "closing", closedSessionIds: [1] },
    { requestId: id, phase: "closed", closedSessionIds: Array(1025).fill(randomUUID()) },
    { requestId: id, phase: "unknown", closedSessionIds: [] },
  ])
    f.emit(payload);
  assert.deepEqual(f.pending, []);
  assert.equal(f.reconciled.length, 1);
  stop();
});

test("background pending IDs are bounded and disposal releases only its own outstanding requests", async () => {
  const f = fixture(),
    stop = f.install();
  await f.ready();
  const ids = Array.from({ length: 17 }, () => randomUUID());
  for (const id of ids) f.emit({ requestId: id, phase: "closing", closedSessionIds: [] });
  assert.equal(f.pending.length, 16);
  stop();
  await settle();
  assert.equal(f.pending.length, 32);
  assert.deepEqual(
    f.pending.slice(16),
    ids.slice(0, 16).map((id) => [id, false]),
  );
  f.emit({ requestId: ids[0], phase: "closed", closedSessionIds: [] });
  assert.equal(f.pending.length, 32);
  assert.equal(f.reconciled.length, 1);
});

test("idle policy changes flush strictly once per signature and ignore unrelated changes", async () => {
  const f = fixture(),
    stop = f.install();
  await f.ready();
  f.settingsChanged();
  assert.equal(f.flushes, 1);
  f.settings.security.rememberPassword = true;
  f.settingsChanged();
  assert.equal(f.flushes, 2);
  f.settings.security.unrelated = true;
  f.settingsChanged();
  assert.equal(f.flushes, 2);
  f.settings.rpc.keepSessionAfterLock = true;
  f.settingsChanged();
  assert.equal(f.flushes, 3);
  stop();
  f.settings.security.lockAfterGlobalSeconds = 2;
  f.settingsChanged();
  assert.equal(f.flushes, 3);
});

test("listener failure or disposal before readiness cannot reconcile or retain event ownership", async () => {
  const failed = fixture();
  failed.failListen = true;
  const stopFailure = failed.install();
  await failed.ready();
  assert.equal(failed.reconciled.length, 0);
  stopFailure();
  await settle();
  const f = fixture(),
    stop = f.install();
  stop();
  await f.ready();
  assert.equal(f.reconciled.length, 0);
  assert.equal(f.stopCount, 1);
});

function lockFixture() {
  const source = readFileSync("src/lib/services/security.ts", "utf8");
  const ast = ts.createSourceFile("security.ts", source, ts.ScriptTarget.Latest, true);
  const declaration = ast.statements.find(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === "lockVault",
  );
  assert(declaration);
  const f = { exiting: false, reopened: false, failure: null, cleared: 0, minimized: 0, calls: [] };
  const context = vm.createContext({
    get: () => ({ security: { clearOnLock: true, minimizeAfterLocking: true } }),
    appSettings: {},
    clearClipboard: async () => f.cleared++,
    isTauriRuntime: () => true,
    vault: {
      closeAll: async (...args) => {
        f.calls.push(args);
        if (f.failure) throw f.failure;
        return f.exiting;
      },
      get: () => (f.reopened ? {} : null),
      getActiveSessionId: () => (f.reopened ? "synthetic-reopened" : null),
    },
    require: (name) => {
      assert.equal(name, "@tauri-apps/api/window");
      return { getCurrentWindow: () => ({ minimize: () => f.minimized++ }) };
    },
  });
  vm.runInContext(
    ts.transpileModule(declaration.getText(ast).replace(/^export /, ""), {
      compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
    }).outputText,
    context,
  );
  f.lock = context.lockVault;
  return f;
}

test("actual lock passes idle admission and minimizes only a closed non-exiting workspace", async () => {
  for (const outcome of ["closed", "exiting", "reopened"]) {
    const f = lockFixture();
    f.exiting = outcome === "exiting";
    f.reopened = outcome === "reopened";
    const current = () => true,
      token = randomUUID();
    await f.lock({
      preserveClipboard: true,
      whenCurrent: current,
      globalIdleToken: token,
      timedIdle: true,
    });
    await settle();
    assert.equal(f.calls[0][0], current);
    assert.equal(f.calls[0][3], token);
    assert.equal(f.calls[0][4], true);
    assert.equal(f.cleared, 0);
    assert.equal(f.minimized, outcome === "closed" ? 1 : 0);
  }
});

test("actual lock propagates close refusal without minimizing and preserves independent clearing", async () => {
  const f = lockFixture();
  f.failure = new Error("synthetic-close-refusal");
  await assert.rejects(f.lock({ timedIdle: true }), /synthetic-close-refusal/);
  assert.equal(f.cleared, 1);
  assert.equal(f.minimized, 0);
});
