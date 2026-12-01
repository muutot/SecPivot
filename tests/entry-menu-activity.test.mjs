import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import { test } from "node:test";
import { runInNewContext } from "node:vm";
import { get, writable } from "svelte/store";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { ActivityLeaseGuard } = await import("../src/lib/utils/session-state.ts");
const ts = createRequire(import.meta.url)("typescript");
const source = readFileSync("src/lib/services/security.ts", "utf8");
const ast = ts.createSourceFile("security.ts", source, ts.ScriptTarget.Latest, true);
const fn = ast.statements.find(
  (node) => ts.isFunctionDeclaration(node) && node.name?.text === "installFocusLock",
);
assert(fn);
const code = ts.transpileModule(fn.getText(ast).replace(/^export /, ""), {
  compilerOptions: { target: ts.ScriptTarget.ES2022 },
}).outputText;
const settle = () => new Promise(setImmediate);

function fixture(characterLease = null) {
  const listeners = new Map();
  const events = new Map();
  const timers = new Map();
  const requests = [];
  const activeId = writable("synthetic-a");
  const settings = writable({ security: { lockOnFocusLoss: true } });
  const epochs = new Map([
    ["synthetic-a", 1],
    ["synthetic-b", 1],
  ]);
  let nextTimer = 0,
    locks = 0,
    stopped = 0,
    open = true;
  const context = {
    get,
    appSettings: settings,
    vault: {
      activeId,
      get: () => (open ? {} : null),
      getActiveSessionId: () => get(activeId),
      getSessionEpoch: (id) => epochs.get(id),
    },
    isTauriRuntime: () => true,
    isVaultClosePending: () => false,
    tcatoOverlayActivity: new ActivityLeaseGuard(),
    screenCaptureActivity: new ActivityLeaseGuard(),
    nativeCloseDialogActivity: new ActivityLeaseGuard(),
    setTcatoOverlayOpen: (value) => context.tcatoOverlayActivity.setConfirmed(value),
    lockVaultAutomatically: async () => {
      locks++;
    },
    invoke: (command, args) => {
      if (command === "char_picker_focus_lease") return Promise.resolve(characterLease);
      if (command === "autotype_focus_lease") {
        assert.equal(args.sessionId, get(activeId));
        return Promise.resolve(null);
      }
      assert.equal(command, "entry_menu_focus_lease");
      return new Promise((resolve, reject) => requests.push({ args, resolve, reject }));
    },
    window: {
      addEventListener: (name, handler) => listeners.set(name, handler),
      removeEventListener: (name) => listeners.delete(name),
    },
    listen: (name, handler) => {
      events.set(name, handler);
      return Promise.resolve(() => {
        events.delete(name);
        stopped++;
      });
    },
    setTimeout: (handler, delay) => {
      const id = ++nextTimer;
      timers.set(id, { handler, delay });
      return id;
    },
    clearTimeout: (id) => timers.delete(id),
  };
  runInNewContext(code, context);
  const stop = context.installFocusLock();
  return {
    context,
    requests,
    timers,
    listeners,
    events,
    activeId,
    epochs,
    settings,
    characterLease: (value) => {
      characterLease = value;
    },
    locks: () => locks,
    stopped: () => stopped,
    blur: () => listeners.get("blur")(),
    focus: () => listeners.get("focus")(),
    close: () => {
      open = false;
      activeId.set(null);
    },
    fire: (delay) => {
      const item = [...timers].find(([, timer]) => timer.delay === delay);
      assert(item, `Missing ${delay} ms timer`);
      timers.delete(item[0]);
      item[1].handler();
    },
    stop,
  };
}

test("valid native lease delays focus lock and rechecks foreground within 250 ms", async () => {
  const f = fixture();
  f.blur();
  assert.deepEqual(f.requests[0].args.sessionId, "synthetic-a");
  assert.equal(f.locks(), 0);
  f.requests[0].resolve({ id: "synthetic-lease", remainingMs: 10000 });
  await settle();
  assert.equal(f.locks(), 0);
  f.fire(250);
  assert.equal(f.requests.length, 2);
  f.requests[1].resolve(null);
  await settle();
  assert.equal(f.locks(), 1);
  f.stop();
});

test("missing rejected or malformed native lease never grants a focus-lock exemption", async () => {
  for (const lease of [
    null,
    { id: "", remainingMs: 10 },
    { id: "x", remainingMs: 0 },
    { id: "x", remainingMs: -1 },
    { id: "x", remainingMs: NaN },
    { id: "x", remainingMs: Infinity },
    { id: "x", remainingMs: 120001 },
    "reject",
  ]) {
    const f = fixture();
    f.blur();
    if (lease === "reject") f.requests[0].reject(new Error("synthetic unavailable"));
    else f.requests[0].resolve(lease);
    await settle();
    assert.equal(f.locks(), 1);
    assert.equal(f.timers.size, 0);
    f.stop();
  }
});

test("stalled native lease query locks at watchdog and ignores its late reply", async () => {
  const f = fixture();
  f.blur();
  f.fire(1000);
  assert.equal(f.locks(), 1);
  f.requests[0].resolve({ id: "late-lease", remainingMs: 120000 });
  await settle();
  assert.equal(f.locks(), 1);
  assert.equal(f.timers.size, 0);
  f.stop();
});

test("focus return close unmount and same-owner epoch changes discard in-flight responses", async () => {
  for (const [index, action] of [
    (f) => f.focus(),
    (f) => f.close(),
    (f) => f.stop(),
    (f) => f.epochs.set("synthetic-a", 2),
  ].entries()) {
    const f = fixture();
    f.blur();
    action(f);
    f.requests[0].resolve(null);
    await settle();
    assert.equal(f.locks(), 0);
    if (index !== 2) f.stop();
  }
});

test("A to B to A and release events cannot apply old lease replies to new attempts", async () => {
  const f = fixture();
  f.blur();
  f.activeId.set("synthetic-b");
  f.activeId.set("synthetic-a");
  assert.equal(f.requests.length, 3);
  f.requests[0].resolve(null);
  f.requests[1].resolve(null);
  f.events.get("entry-menu-focus-lease")({ payload: { id: "old", active: false } });
  assert.equal(f.requests.length, 4);
  f.requests[2].resolve(null);
  f.requests[3].resolve({ id: "current", remainingMs: 100 });
  await settle();
  assert.equal(f.locks(), 0);
  f.fire(100);
  f.requests[4].resolve(null);
  await settle();
  assert.equal(f.locks(), 1);
  f.stop();
});

test("native close TCATO capture or disabled focus-lock settings do not request menu leases", async () => {
  for (const activity of [
    "nativeCloseDialogActivity",
    "tcatoOverlayActivity",
    "screenCaptureActivity",
    "disabled",
  ]) {
    const f = fixture();
    if (activity === "disabled") f.settings.set({ security: { lockOnFocusLoss: false } });
    else f.context[activity].setConfirmed(true);
    f.blur();
    assert.equal(f.requests.length, 0);
    assert.equal(f.locks(), 0);
    f.stop();
  }
});

test("cleanup owns pending native event listeners and clears focus recheck timers", async () => {
  const f = fixture();
  assert.deepEqual(
    [...f.events.keys()].sort(),
    [
      "autotype-focus-lease",
      "entry-menu-focus-lease",
      "tcato-overlay-open",
      "tcato-overlay-close",
      "vault-close-dialog",
    ].sort(),
  );
  f.blur();
  f.requests[0].resolve({ id: "synthetic-lease", remainingMs: 120000 });
  await settle();
  f.stop();
  await settle();
  assert.equal(f.listeners.size, 0);
  assert.equal(f.events.size, 0);
  assert.equal(f.timers.size, 0);
  assert.deepEqual([...f.events.keys()].sort(), []);
  assert.equal(f.stopped(), 5);
});

test("current character selection lease preserves focus lock only until native revalidation refuses it", async () => {
  const f = fixture({ id: "synthetic-character-lease", remainingMs: 500 });
  f.blur();
  f.requests[0].resolve(null);
  await settle();
  assert.equal(f.locks(), 0);
  f.characterLease(null);
  f.fire(250);
  f.requests[1].resolve(null);
  await settle();
  assert.equal(f.locks(), 1);
  f.stop();
});
