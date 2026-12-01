import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";
import ts from "typescript";
const js = ts.transpileModule(readFileSync("src/lib/services/application-idle-lock.ts", "utf8"), {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
}).outputText;
const settle = async () => {
  for (let i = 0; i < 25; i++) await Promise.resolve();
};
const clone = (value) => JSON.parse(JSON.stringify(value));
function fixture() {
  const id = randomUUID();
  const f = {
    native: true,
    mobile: false,
    id,
    epoch: Symbol(),
    tabs: [{ sessionId: id }],
    state: {},
    minutes: 1,
    pending: false,
    visible: true,
    focused: true,
    time: 1000,
    failFlush: false,
    failCommand: undefined,
    accepted: true,
    defer: undefined,
    waiting: [],
    calls: [],
    available: [],
    activityTimes: [],
    periods: 0,
    flushes: 0,
    callbacks: [],
    timers: new Map(),
    stopCount: 0,
  };
  let next = 0,
    resolveSupport;
  const store = (value) => ({
    get: value,
    subscribe: (callback) => {
      f.callbacks.push(callback);
      callback();
      return () => {
        f.callbacks = f.callbacks.filter((item) => item !== callback);
      };
    },
  });
  const appSettings = store(() => ({ security: { autoLockMinutes: f.minutes } }));
  appSettings.flush = async (strict) => {
    assert.equal(strict, true);
    f.flushes++;
    if (f.failFlush) throw new Error("synthetic-flush-refusal");
  };
  const modules = {
    "svelte/store": { get: (s) => s.get() },
    "@tauri-apps/api/core": {
      invoke: (name, args) => {
        f.calls.push({ name, args: args && clone(args) });
        if (name === "application_idle_lock_supported")
          return new Promise((resolve) => {
            resolveSupport = resolve;
          });
        if (name === f.failCommand) return Promise.reject(new Error("synthetic-command-refusal"));
        if (name === f.defer)
          return new Promise((resolve, reject) => f.waiting.push({ resolve, reject }));
        return Promise.resolve(
          name === "application_idle_lock_observe" ? randomUUID() : f.accepted,
        );
      },
    },
    "@tauri-apps/api/event": {
      listen: (name, callback) => {
        assert.equal(name, "background-idle-capability");
        f.capability = callback;
        return Promise.resolve(() => f.stopCount++);
      },
    },
    "$lib/services/settings": {
      appSettings,
      isMobile: () => f.mobile,
      isTauriRuntime: () => f.native,
    },
    "$lib/services/vault": {
      vault: {
        get: () => f.state,
        getActiveSessionId: () => f.id,
        getSessionEpoch: () => f.epoch,
        activeId: store(() => f.id),
        tabs: store(() => f.tabs),
        subscribe: store(() => f.state).subscribe,
      },
      isVaultClosePending: () => f.pending,
    },
  };
  const context = vm.createContext({
    exports: {},
    require: (name) => {
      assert(modules[name], name);
      return modules[name];
    },
    performance: { now: () => f.time },
    document: {
      get visibilityState() {
        return f.visible ? "visible" : "hidden";
      },
      hasFocus: () => f.focused,
    },
    setTimeout: (callback, delay) => {
      const id = ++next;
      f.timers.set(id, { callback, due: f.time + delay });
      return id;
    },
    clearTimeout: (id) => f.timers.delete(id),
  });
  vm.runInContext(js, context);
  f.install = () =>
    context.exports.installNativeApplicationIdle(
      (value) => f.available.push(value),
      (time) => f.activityTimes.push(time),
      () => f.periods++,
    );
  f.support = async (value) => {
    await settle();
    resolveSupport(value);
    await settle();
  };
  f.emit = () => f.callbacks.slice().forEach((callback) => callback());
  f.tick = async (time = f.time) => {
    f.time = time;
    const due = [...f.timers].filter(([, item]) => item.due <= time);
    for (const [id, item] of due) {
      f.timers.delete(id);
      item.callback();
    }
    await settle();
  };
  return f;
}

test("native application activity requires desktop support, trusted visible focused events and live workspace", async () => {
  for (const key of ["native", "mobile"]) {
    const f = fixture();
    f[key] = key === "mobile";
    const installed = f.install();
    installed.activity({ isTrusted: true });
    installed.dispose();
    assert.equal(f.calls.length, 0);
  }
  for (const property of ["visible", "focused", "pending", "minutes", "state", "id"]) {
    const f = fixture(),
      installed = f.install();
    await f.support(true);
    f[property] =
      property === "pending"
        ? true
        : property === "minutes"
          ? 0
          : property === "state" || property === "id"
            ? null
            : false;
    installed.activity({ isTrusted: true });
    await f.tick();
    assert.equal(f.calls.length, 1);
    installed.dispose();
  }
  const f = fixture(),
    installed = f.install();
  await f.support(true);
  installed.activity({ isTrusted: false });
  await f.tick();
  assert.equal(f.calls.length, 1);
  installed.dispose();
});

test("application activity sends only sorted session identities then a native lease token", async () => {
  const f = fixture(),
    installed = f.install();
  f.tabs.push({ sessionId: randomUUID() });
  f.emit();
  await f.support(true);
  installed.activity({ isTrusted: true, key: "synthetic-not-sent", clientX: 123 });
  await f.tick();
  const observe = f.calls.find((item) => item.name === "application_idle_lock_observe");
  assert.deepEqual(observe.args, {
    sessionId: f.id,
    workspaceSessionIds: f.tabs.map((tab) => tab.sessionId).sort(),
  });
  const activity = f.calls.find((item) => item.name === "application_idle_lock_activity");
  assert.deepEqual(Object.keys(activity.args), ["activityToken"]);
  assert.equal(typeof activity.args.activityToken, "string");
  assert.deepEqual(f.activityTimes, [1000]);
  assert.equal(f.timers.size, 0);
  installed.dispose();
});

test("activity coalesces while one IPC runs and renews leases only on actual later activity", async () => {
  const f = fixture(),
    installed = f.install();
  await f.support(true);
  f.defer = "application_idle_lock_activity";
  installed.activity({ isTrusted: true });
  await f.tick();
  assert.equal(f.waiting.length, 1);
  for (let i = 0; i < 10; i++) installed.activity({ isTrusted: true });
  await f.tick(1500);
  assert.equal(f.waiting.length, 1);
  f.defer = undefined;
  f.waiting[0].resolve(true);
  await settle();
  await f.tick(2000);
  assert.equal(f.calls.filter((item) => item.name === "application_idle_lock_observe").length, 1);
  assert.equal(f.calls.filter((item) => item.name === "application_idle_lock_activity").length, 2);
  await f.tick(21000);
  assert.equal(f.calls.length, 4);
  installed.activity({ isTrusted: true });
  await f.tick(21000);
  assert.equal(f.calls.filter((item) => item.name === "application_idle_lock_observe").length, 2);
  installed.dispose();
});

test("workspace A to B to A and policy changes discard stale native replies", async () => {
  for (const replacement of ["epoch", "workspace", "policy"]) {
    const f = fixture(),
      installed = f.install();
    await f.support(true);
    f.defer = "application_idle_lock_observe";
    installed.activity({ isTrusted: true });
    await f.tick();
    assert.equal(f.waiting.length, 1);
    if (replacement === "epoch") {
      const old = f.id;
      f.id = randomUUID();
      f.epoch = Symbol();
      f.emit();
      f.id = old;
      f.epoch = Symbol();
      f.emit();
    }
    if (replacement === "workspace") {
      f.tabs.push({ sessionId: randomUUID() });
      f.emit();
    }
    if (replacement === "policy") {
      f.minutes = 2;
      f.emit();
      assert.equal(f.flushes, 1);
    }
    f.waiting[0].resolve(randomUUID());
    await settle();
    assert.equal(
      f.calls.some((item) => item.name === "application_idle_lock_activity"),
      false,
    );
    assert.equal(f.activityTimes.length, 0);
    installed.dispose();
  }
});

test("native refusal invalidates its lease and capability failure preserves fallback without activity credit", async () => {
  const refused = fixture(),
    first = refused.install();
  await refused.support(true);
  refused.accepted = false;
  first.activity({ isTrusted: true });
  await refused.tick();
  assert.equal(refused.activityTimes.length, 0);
  first.activity({ isTrusted: true });
  await refused.tick(2000);
  assert.equal(
    refused.calls.filter((item) => item.name === "application_idle_lock_observe").length,
    2,
  );
  first.dispose();
  const f = fixture(),
    installed = f.install();
  await f.support(true);
  f.failCommand = "application_idle_lock_activity";
  installed.activity({ isTrusted: true });
  await f.tick();
  assert.deepEqual(f.available, [true, false]);
  assert.equal(f.activityTimes.length, 0);
  installed.dispose();
});

test("worker teardown and disposal suppress stale capability replies, timers and queued activity", async () => {
  const f = fixture(),
    installed = f.install();
  await settle();
  f.capability({ payload: false });
  await f.support(true);
  assert.deepEqual(f.available, []);
  installed.activity({ isTrusted: true });
  await f.tick();
  assert.equal(f.calls.length, 1);
  installed.dispose();
  await settle();
  assert.equal(f.stopCount, 1);
  const late = fixture(),
    second = late.install();
  await late.support(true);
  late.defer = "application_idle_lock_observe";
  second.activity({ isTrusted: true });
  await late.tick();
  second.dispose();
  late.waiting[0].resolve(randomUUID());
  await settle();
  assert.equal(late.calls.length, 2);
  assert.equal(late.activityTimes.length, 0);
  assert.equal(late.timers.size, 0);
  assert.equal(late.callbacks.length, 0);
});

function fallbackFixture() {
  const source = readFileSync("src/lib/services/security.ts", "utf8");
  const ast = ts.createSourceFile("security.ts", source, ts.ScriptTarget.Latest, true);
  const names = new Set([
    "clearIdleTimer",
    "lockIdleVault",
    "checkIdleDeadline",
    "armIdleLock",
    "onActivity",
    "installAutoLock",
  ]);
  const variables = new Set([
    "idleTimer",
    "idleDeadline",
    "idleLockAttempt",
    "nativeIdleMode",
    "nativeFallbackDeadline",
  ]);
  const selected = ast.statements.filter(
    (node) =>
      (ts.isFunctionDeclaration(node) && names.has(node.name?.text)) ||
      (ts.isVariableStatement(node) &&
        node.declarationList.declarations.some((item) => variables.has(item.name.getText(ast)))),
  );
  assert.equal(selected.length, 11);
  const f = {
    time: 0,
    open: true,
    minutes: 1,
    locks: 0,
    timers: new Map(),
    callbacks: [],
    events: new Map(),
    activity: 0,
    disposed: false,
  };
  let next = 0;
  const appSettings = {
    subscribe: (callback) => {
      f.callbacks.push(callback);
      callback({ security: { autoLockMinutes: f.minutes } });
      return () => {
        f.callbacks = [];
      };
    },
  };
  const window = {
    addEventListener: (name, callback) => f.events.set(name, callback),
    removeEventListener: (name) => f.events.delete(name),
  };
  const document = { ...window, visibilityState: "visible" };
  const context = vm.createContext({
    exports: {},
    appSettings,
    get: () => ({ security: { autoLockMinutes: f.minutes } }),
    vault: { get: () => (f.open ? {} : null) },
    Date: { now: () => f.time },
    performance: { now: () => f.time },
    window,
    document,
    lockVaultAutomatically: async (timed) => {
      assert.equal(timed, true);
      f.locks++;
    },
    installNativeApplicationIdle: (...callbacks) => {
      [f.available, f.accepted, f.period] = callbacks;
      return {
        activity: () => f.activity++,
        dispose: () => {
          f.disposed = true;
        },
      };
    },
    setTimeout: (callback, delay) => {
      const id = ++next;
      f.timers.set(id, { callback, due: f.time + delay });
      return id;
    },
    clearTimeout: (id) => f.timers.delete(id),
  });
  vm.runInContext(
    ts.transpileModule(
      selected.map((node) => node.getText(ast).replace(/^export /, "")).join("\n"),
      {
        compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
      },
    ).outputText,
    context,
  );
  f.install = context.installAutoLock;
  return f;
}

test("actual automatic-lock fallback preserves the remaining period after native worker failure", async () => {
  const f = fallbackFixture(),
    stop = f.install();
  assert.equal([...f.timers.values()][0].due, 60000);
  f.time = 20000;
  f.available(true);
  assert.equal(f.timers.size, 0);
  f.time = 45000;
  f.available(false);
  assert.equal([...f.timers.values()][0].due, 60000);
  assert.equal(f.locks, 0);
  stop();
  assert.equal(f.timers.size, 0);
  assert.equal(f.events.size, 0);
  assert.equal(f.disposed, true);
});

test("accepted native activity and explicit period changes alone extend the fallback shadow", async () => {
  const f = fallbackFixture(),
    stop = f.install();
  f.available(true);
  f.time = 50000;
  f.accepted(49000);
  f.time = 60000;
  f.available(false);
  assert.equal([...f.timers.values()][0].due, 109000);
  f.available(true);
  f.time = 70000;
  f.period();
  f.time = 80000;
  f.available(false);
  assert.equal([...f.timers.values()][0].due, 130000);
  stop();
});

test("expired native fallback locks before the resumed first user event grants another period", async () => {
  const f = fallbackFixture(),
    stop = f.install();
  f.available(true);
  f.time = 61000;
  f.available(false);
  assert.equal(f.locks, 1);
  f.events.get("keydown")({ isTrusted: true });
  assert.equal(f.locks, 1);
  await settle();
  stop();
  assert.equal(f.timers.size, 0);
});
