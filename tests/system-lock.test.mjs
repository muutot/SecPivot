import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";
import ts from "typescript";
import { writable } from "svelte/store";

const source = readFileSync("src/lib/services/system-lock.ts", "utf8");
const js = ts.transpileModule(source, {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
}).outputText;
const settle = async () => {
  for (let i = 0; i < 20; i++) await Promise.resolve();
};
function fixture() {
  const settings = writable({ security: {}, rpc: {}, appearance: {} });
  const f = {
    native: true,
    mobile: false,
    pending: [],
    reconciled: [],
    subscriptions: [],
    callbacks: new Map(),
    pendingListeners: [],
    removed: 0,
    flushes: 0,
    flushFail: false,
    reconcileFail: false,
  };
  const modules = {
    "@tauri-apps/api/event": {
      listen: (name, callback) => {
        f.subscriptions.push(name);
        f.callbacks.set(name, callback);
        return new Promise((resolve, reject) => {
          f.pendingListeners.push({ resolve, reject });
        });
      },
    },
    "$lib/services/vault": {
      setNativeVaultClosePending: (id, pending) => f.pending.push([id, pending]),
      reconcileNativeWorkspace: async (ids) => {
        f.reconciled.push(ids === undefined ? undefined : [...ids]);
        if (f.reconcileFail) throw new Error("synthetic-unavailable");
      },
    },
    "$lib/services/settings": {
      appSettings: {
        subscribe: settings.subscribe,
        flush: async (strict) => {
          assert.equal(strict, true);
          f.flushes++;
          if (f.flushFail) throw new Error("synthetic-write-refusal");
        },
      },
      isTauriRuntime: () => f.native,
      isMobile: () => f.mobile,
    },
  };
  const context = vm.createContext({
    exports: {},
    require: (name) => {
      assert(name in modules, "unexpected action module " + name);
      return modules[name];
    },
  });
  vm.runInContext(js, context);
  f.install = context.exports.installSystemLock;
  f.ready = () => {
    for (const listener of f.pendingListeners) listener.resolve(() => f.removed++);
    f.pendingListeners = [];
  };
  f.rejectPending = () => {
    for (const listener of f.pendingListeners)
      listener.reject(new Error("synthetic-listen-refusal"));
    f.pendingListeners = [];
  };
  f.event = (payload, name = "background-system-lock") => {
    const callback = f.callbacks.get(name);
    assert(callback, `missing listener ${name}`);
    callback({ payload });
  };
  f.settings = settings;
  return f;
}
test("browser stays inert while mobile subscribes to native close and resume reconciliation", async () => {
  const browser = fixture();
  browser.native = false;
  browser.install()();
  assert.equal(browser.subscriptions.length, 0);
  assert.equal(browser.flushes, 0);

  const mobile = fixture();
  mobile.mobile = true;
  const stop = mobile.install();
  assert.deepEqual(mobile.subscriptions, [
    "background-system-lock",
    "background-system-lock-resumed",
  ]);
  mobile.ready();
  await settle();
  stop();
  await settle();
  assert.equal(mobile.removed, 2);
});
test("actual system listener consumes native phases and non UUID session topology without issuing a lock", async () => {
  const f = fixture(),
    stop = f.install(),
    requestId = randomUUID();
  f.ready();
  await settle();
  assert.deepEqual(f.reconciled, [undefined]);
  f.reconciled.length = 0;
  f.event({ requestId, phase: "closing", closedSessionIds: [] });
  assert.deepEqual(f.pending, [[requestId, true]]);
  const ids = ["remote-slot:non-uuid", "本地会话 A", randomUUID()];
  f.event({ requestId, phase: "closed", closedSessionIds: ids });
  await settle();
  assert.deepEqual(f.pending.at(-1), [requestId, false]);
  assert.deepEqual(f.reconciled, [ids]);
  const retained = randomUUID();
  f.event({ requestId: retained, phase: "closing", closedSessionIds: [] });
  f.event({ requestId: retained, phase: "retained", closedSessionIds: [] });
  await settle();
  assert.deepEqual(f.reconciled.at(-1), []);
  stop();
  await settle();
  assert.equal(f.removed, 1);
});
test("mobile resume reconciles authoritative native topology without fabricating a close phase", async () => {
  const f = fixture();
  f.mobile = true;
  const stop = f.install();
  f.ready();
  await settle();
  f.reconciled.length = 0;
  f.event(null, "background-system-lock-resumed");
  await settle();
  assert.deepEqual(f.reconciled, [undefined]);
  assert.equal(f.pending.length, 0);
  stop();
  await settle();
  assert.equal(f.removed, 2);
});
test("actual system listener rejects malformed phases and native metadata before publication", async () => {
  const f = fixture(),
    stop = f.install(),
    requestId = randomUUID();
  for (const payload of [
    null,
    undefined,
    {},
    { requestId: "synthetic", phase: "closing", closedSessionIds: [] },
    { requestId, phase: "closing", closedSessionIds: ["already-closed"] },
    { requestId, phase: "unknown", closedSessionIds: [] },
    ...[
      null,
      {},
      [""],
      ["control\u0000id"],
      ["x".repeat(129)],
      Array.from({ length: 1025 }, () => "id"),
    ].map((closedSessionIds) => ({ requestId, phase: "closed", closedSessionIds })),
  ])
    f.event(payload);
  assert.equal(f.pending.length, 0);
  assert.equal(f.reconciled.length, 0);
  stop();
  f.ready();
  await settle();
  assert.equal(f.removed, 1);
});
test("actual system listener bounds pending attempts and clears only its own active phases on disposal", async () => {
  const f = fixture(),
    stop = f.install();
  const ids = Array.from({ length: 17 }, () => randomUUID());
  for (const requestId of ids) f.event({ requestId, phase: "closing", closedSessionIds: [] });
  assert.equal(f.pending.length, 16);
  f.event({ requestId: ids[0], phase: "retained", closedSessionIds: [] });
  stop();
  for (const id of ids.slice(0, 16))
    assert(f.pending.some(([pendingId, active]) => pendingId === id && active === false));
  assert(!f.pending.some(([id]) => id === ids[16]));
  const count = f.pending.length;
  f.event({ requestId: randomUUID(), phase: "closing", closedSessionIds: [] });
  assert.equal(f.pending.length, count);
  f.ready();
  await settle();
  assert.equal(f.removed, 1);
});
test("actual system listener strictly flushes only changed native policy signatures", async () => {
  const f = fixture(),
    stop = f.install();
  assert.equal(f.flushes, 1);
  f.settings.update((value) => ({ ...value, appearance: { theme: "dark" } }));
  assert.equal(f.flushes, 1);
  for (const field of [
    "lockOnWindowMinimize",
    "lockOnSessionSwitch",
    "lockOnSuspend",
    "lockOnRemoteControlChange",
    "autoSaveOnClose",
    "clearOnLock",
    "minimizeAfterLocking",
    "rememberPassword",
    "alwaysExitInsteadOfLocking",
  ]) {
    const before = f.flushes;
    f.settings.update((value) => ({ ...value, security: { ...value.security, [field]: true } }));
    assert.equal(f.flushes, before + 1);
  }
  f.flushFail = true;
  f.settings.update((value) => ({ ...value, rpc: { keepSessionAfterLock: true } }));
  await settle();
  stop();
  const before = f.flushes;
  f.settings.update((value) => ({ ...value, security: { lockOnWindowMinimize: false } }));
  assert.equal(f.flushes, before);
  f.ready();
  await settle();
});
test("actual system listener reconciles remount and safely handles registration or native query refusal", async () => {
  const f = fixture(),
    stop = f.install();
  f.reconcileFail = true;
  f.ready();
  await settle();
  assert.equal(f.reconciled.length, 1);
  f.event({ requestId: randomUUID(), phase: "closed", closedSessionIds: ["provider-slot"] });
  await settle();
  assert.deepEqual(f.reconciled.at(-1), ["provider-slot"]);
  stop();
  await settle();
  const g = fixture(),
    end = g.install();
  g.rejectPending();
  await settle();
  end();
  await settle();
  assert.equal(g.reconciled.length, 0);
  assert.match(readFileSync("src/routes/+layout.svelte", "utf8"), /installSystemLock\(\)/);
});
