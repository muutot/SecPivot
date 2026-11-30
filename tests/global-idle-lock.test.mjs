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
    id: "synthetic-owner",
    state: {},
    tabs: [{ sessionId: "synthetic-owner" }],
    epoch: Symbol(),
    seconds: 1,
    clear: true,
    pending: false,
    failFlush: false,
    calls: [],
    locks: [],
    waiting: [],
    errors: [],
    cleared: 0,
    callbacks: [],
    timers: new Map(),
  };
  let next = 0;
  const store = (value) => ({
    get: value,
    subscribe(callback) {
      f.callbacks.push(callback);
      callback();
      return () => {
        f.callbacks = f.callbacks.filter((x) => x !== callback);
      };
    },
  });
  const settings = store(() => ({
    security: { lockAfterGlobalSeconds: f.seconds, clearOnLock: f.clear },
  }));
  settings.flush = async (strict) => {
    assert.equal(strict, true);
    if (f.failFlush) throw new Error("synthetic-config-refusal");
  };
  const vault = {
    get: () => f.state,
    getActiveSessionId: () => f.id,
    getSessionEpoch: () => f.epoch,
    activeId: store(() => f.id),
    tabs: store(() => f.tabs),
    subscribe: store(() => f.state).subscribe,
  };
  let resolveSupport;
  const modules = {
    "svelte/store": { get: (s) => s.get() },
    "@tauri-apps/api/core": {
      invoke: (name) => {
        f.calls.push(name);
        if (name === "global_idle_lock_supported")
          return new Promise((resolve) => {
            resolveSupport = resolve;
          });
        return new Promise((resolve, reject) => f.waiting.push({ resolve, reject }));
      },
    },
    "$lib/services/settings": {
      appSettings: settings,
      isMobile: () => f.mobile,
      isTauriRuntime: () => f.native,
    },
    "$lib/services/vault": { vault, isVaultClosePending: () => f.pending },
    "$lib/services/security": {
      lockVault: async (options) => {
        f.locks.push(options);
        if (options.whenCurrent()) {
          f.id = null;
          f.state = null;
        }
      },
    },
    "$lib/services/vault-close": { reportCloseError: (...args) => f.errors.push(args) },
    "$lib/utils/clipboard": {
      clearClipboard: async () => {
        f.cleared++;
      },
    },
  };
  const context = vm.createContext({
    exports: {},
    require: (name) => {
      assert(modules[name], name);
      return modules[name];
    },
    setTimeout: (callback) => {
      const id = ++next;
      f.timers.set(id, callback);
      return id;
    },
    clearTimeout: (id) => f.timers.delete(id),
  });
  vm.runInContext(js, context);
  f.install = context.exports.installGlobalIdleLock;
  f.support = (value) => resolveSupport(value);
  f.emit = () => f.callbacks.slice().forEach((callback) => callback());
  f.tick = async () => {
    const entries = [...f.timers];
    f.timers.clear();
    entries.forEach(([, callback]) => callback());
    await settle();
  };
  return f;
}
test("global idle polling requires desktop runtime, native capability and enabled workspace", async () => {
  for (const key of ["native", "mobile"]) {
    const f = fixture();
    f[key] = key === "mobile";
    f.install()();
    assert.equal(f.calls.length, 0);
  }
  const f = fixture(),
    stop = f.install();
  f.support(false);
  await settle();
  assert.equal(f.timers.size, 0);
  stop();
});
test("one in-flight strict poll passes only a valid UUID ticket and clears after closure", async () => {
  const f = fixture(),
    stop = f.install();
  f.support(true);
  await settle();
  await f.tick();
  assert.equal(f.waiting.length, 1);
  assert.equal(f.timers.size, 0);
  const token = randomUUID();
  f.waiting[0].resolve(token);
  await settle();
  assert.equal(f.locks.length, 1);
  assert.equal(f.locks[0].globalIdleToken, token);
  assert.equal(f.locks[0].preserveClipboard, true);
  assert.equal(f.cleared, 1);
  stop();
});
test("A to B to A epoch replacement rejects an older reply and resumes polling", async () => {
  const f = fixture(),
    stop = f.install();
  f.support(true);
  await settle();
  await f.tick();
  f.id = "synthetic-other";
  f.emit();
  f.id = "synthetic-owner";
  f.epoch = Symbol();
  f.emit();
  f.waiting[0].resolve(randomUUID());
  await settle();
  assert.equal(f.locks.length, 0);
  assert.equal(f.cleared, 0);
  assert.equal(f.timers.size, 1);
  stop();
});
test("disabled changed policy, pending close and malformed native replies grant no lock", async () => {
  for (const control of ["disabled", "pending", "malformed"]) {
    const f = fixture(),
      stop = f.install();
    f.support(true);
    await settle();
    await f.tick();
    if (control === "disabled") {
      f.seconds = 0;
      f.emit();
    } else if (control === "pending") f.pending = true;
    f.waiting[0].resolve(control === "malformed" ? "not-a-ticket" : randomUUID());
    await settle();
    assert.equal(f.locks.length, 0);
    stop();
  }
});
test("flush failure and disposal suppress native admission and late clipboard work", async () => {
  const f = fixture(),
    stop = f.install();
  f.support(true);
  f.failFlush = true;
  await settle();
  await f.tick();
  assert.equal(f.waiting.length, 0);
  stop();
  const g = fixture(),
    end = g.install();
  g.support(true);
  await settle();
  await g.tick();
  end();
  g.waiting[0].resolve(randomUUID());
  await settle();
  assert.equal(g.locks.length, 0);
  assert.equal(g.cleared, 0);
  assert.equal(g.timers.size, 0);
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
