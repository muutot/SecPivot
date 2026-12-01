import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";
import ts from "typescript";
const source = readFileSync("src/lib/services/char-picker.ts", "utf8");
const js = ts.transpileModule(source, {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
}).outputText;
const clone = (value) => JSON.parse(JSON.stringify(value));
const settle = async () => {
  for (let i = 0; i < 20; i++) await Promise.resolve();
};
function fixture() {
  const f = {
    request: { id: randomUUID(), length: 6, count: 0, hidden: true, remainingMs: 1000 },
    states: [],
    calls: [],
    waiting: [],
    cancelled: [],
    timers: new Map(),
    reveal: false,
    pendingQuery: undefined,
    defer: false,
    fail: false,
  };
  let next = 0;
  const context = vm.createContext({
    exports: {},
    setTimeout: (callback, delay) => {
      const id = ++next;
      f.timers.set(id, { callback, delay });
      return id;
    },
    clearTimeout: (id) => f.timers.delete(id),
  });
  vm.runInContext(js, context);
  f.controller = new context.exports.CharPickerController({
    query: () => f.pendingQuery ?? Promise.resolve(f.request),
    reply: (id, indices, hidden, accept) => {
      f.calls.push({ id, indices: clone(indices), hidden, accept });
      if (f.defer) return new Promise((resolve, reject) => f.waiting.push({ resolve, reject }));
      if (f.fail) return Promise.reject(new Error("synthetic-refusal"));
      return Promise.resolve({
        selected: hidden ? null : "abcdef".slice(0, indices.length),
        source: hidden ? null : "abcdef",
      });
    },
    cancel: async (id) => f.cancelled.push(id),
    canRevealSource: () => f.reveal,
    publish: (state) => f.states.push(clone(state)),
  });
  f.state = () => f.states.at(-1);
  f.expire = async () => {
    const timer = [...f.timers.values()].find((item) => item.delay === f.request.remainingMs);
    assert(timer);
    timer.callback();
    await settle();
  };
  return f;
}

function confirmationFixture() {
  const f = fixture();
  f.request = {
    id: randomUUID(),
    length: 0,
    count: 0,
    hidden: true,
    remainingMs: 1000,
    kind: "passwordReference",
  };
  return f;
}

test("password-reference confirmation accepts only empty hidden explicit approval without any preview", async () => {
  const f = confirmationFixture();
  f.reveal = true;
  await f.controller.sync();
  assert.deepEqual(f.state().indices, []);
  for (const action of [
    () => f.controller.select(0, 0, 0),
    () => f.controller.remove(0, 0),
    () => f.controller.setHidden(false),
    () => f.controller.clear(),
  ])
    await action();
  assert.deepEqual(f.calls, []);
  assert.equal(f.state().selected, null);
  assert.equal(f.state().source, null);
  await f.controller.confirm();
  assert.deepEqual(f.calls, [{ id: f.request.id, indices: [], hidden: true, accept: true }]);
  assert.equal(f.state().request, null);
  assert.equal(f.timers.size, 0);
  f.controller.dispose();
});

test("password-reference request validation rejects foreign kinds and nonempty or visible metadata", async () => {
  for (const patch of [
    { kind: "unknown" },
    { kind: "passwordReference", length: 1 },
    { kind: "passwordReference", count: 1 },
    { kind: "passwordReference", hidden: false },
    { remainingMs: 0 },
    { remainingMs: 120001 },
  ]) {
    const f = confirmationFixture();
    Object.assign(f.request, patch);
    await f.controller.sync();
    await f.controller.confirm();
    assert.equal(f.state().request, null);
    assert.deepEqual(f.calls, []);
    f.controller.dispose();
  }
});

test("password-reference pending approval blocks duplicates and cannot close a replacement request", async () => {
  const f = confirmationFixture();
  await f.controller.sync();
  f.defer = true;
  const pending = f.controller.confirm();
  await settle();
  await f.controller.confirm();
  assert.equal(f.calls.length, 1);
  assert.equal(f.state().busy, true);
  f.request = { ...f.request, id: randomUUID() };
  await f.controller.sync();
  f.waiting[0].resolve({
    selected: "synthetic-refused-renderer-value",
    source: "synthetic-refused-renderer-value",
  });
  await pending;
  assert.equal(f.state().request.id, f.request.id);
  assert.equal(f.state().selected, null);
  assert.equal(f.state().source, null);
  f.controller.dispose();
});

test("password-reference failure keeps metadata concealed and allows a fresh explicit retry", async () => {
  const f = confirmationFixture();
  await f.controller.sync();
  f.fail = true;
  await f.controller.confirm();
  assert.equal(f.state().error, true);
  assert.equal(f.state().busy, false);
  assert.equal(f.state().source, null);
  f.fail = false;
  await f.controller.confirm();
  assert.equal(f.calls.length, 2);
  assert(f.calls.every((call) => call.accept && call.hidden && call.indices.length === 0));
  f.controller.dispose();
});

test("password-reference expiry cancel close and disposal invalidate pending approvals", async () => {
  for (const mode of ["expiry", "dismiss", "dispose", "closed"]) {
    const f = confirmationFixture();
    await f.controller.sync();
    f.defer = true;
    const pending = f.controller.confirm();
    await settle();
    if (mode === "expiry") await f.expire();
    else if (mode === "dismiss") f.controller.dismiss();
    else if (mode === "dispose") f.controller.dispose();
    else f.controller.closed(f.request.id);
    f.waiting[0].resolve({ selected: null, source: null });
    await pending;
    assert.equal(f.state().request, null);
    assert.equal(f.state().source, null);
    assert.equal(f.timers.size, 0);
    if (mode !== "closed") assert.deepEqual(f.cancelled, [f.request.id]);
    f.controller.dispose();
  }
});

test("password-reference events and polling retain only the expected nonsecret request shape", async () => {
  const f = confirmationFixture();
  await f.controller.sync();
  assert.deepEqual(Object.keys(f.state().request).sort(), [
    "count",
    "hidden",
    "id",
    "kind",
    "length",
    "remainingMs",
  ]);
  assert(
    f.states.every(
      (state) => state.source === null && state.selected === null && state.indices.length === 0,
    ),
  );
  assert.equal(f.calls.length, 0);
  f.controller.closed("foreign-id");
  assert.equal(f.state().request.id, f.request.id);
  f.controller.dispose();
});

test("hidden character picker sends positions only and explicit reveal obeys source preference", async () => {
  const f = fixture();
  await f.controller.sync();
  assert.equal(f.state().selected, null);
  assert.equal(f.state().source, null);
  await f.controller.select(2, 0, 0);
  assert.deepEqual(f.calls[0], { id: f.request.id, indices: [2], hidden: true, accept: false });
  await f.controller.setHidden(false);
  assert.equal(f.state().selected, "a");
  assert.equal(f.state().source, null);
  f.reveal = true;
  await f.controller.setHidden(false);
  assert.equal(f.state().source, "abcdef");
  f.reveal = false;
  f.controller.concealSource();
  assert.equal(f.state().source, null);
  await f.controller.setHidden(true);
  assert.equal(f.state().source, null);
  assert.equal(f.state().selected, null);
  f.controller.dispose();
  assert.equal(f.timers.size, 0);
});

test("counted character selection preserves order and duplicate positions before automatic accept", async () => {
  const f = fixture();
  f.request.count = 2;
  await f.controller.sync();
  await f.controller.select(2, 0, 0);
  assert.equal(f.calls.length, 1);
  await f.controller.select(2, 1, 1);
  assert.deepEqual(
    f.calls.map((x) => x.indices),
    [[2], [2, 2], [2, 2]],
  );
  assert.equal(f.calls[2].accept, true);
  assert.equal(f.state().request, null);
  assert.equal(f.timers.size, 0);
  f.controller.dispose();
});

test("picker rejects out-of-bounds positions and incomplete accept without native calls", async () => {
  const f = fixture();
  f.request.count = 2;
  await f.controller.sync();
  for (const index of [-1, 6, 0.5, NaN, Infinity]) await f.controller.select(index, 0, 0);
  await f.controller.confirm();
  assert.equal(f.calls.length, 0);
  await f.controller.select(1, 0, 0);
  await f.controller.remove(0, 1);
  assert.deepEqual(f.calls.at(-1).indices, []);
  f.controller.dispose();
});

test("replacement request suppresses late preview and failure without revealing old text", async () => {
  for (const rejection of [false, true]) {
    const f = fixture();
    await f.controller.sync();
    f.defer = true;
    const pending = f.controller.setHidden(false);
    assert.equal(f.state().busy, true);
    const newId = randomUUID();
    f.request = { ...f.request, id: newId };
    await f.controller.sync();
    assert.equal(f.state().request.id, newId);
    if (rejection) f.waiting[0].reject(new Error("synthetic-old-refusal"));
    else f.waiting[0].resolve({ selected: "synthetic-old", source: "abcdef" });
    await pending;
    assert.equal(f.state().request.id, newId);
    assert.equal(f.state().selected, null);
    assert.equal(f.state().source, null);
    assert.equal(f.state().error, false);
    assert.equal(f.state().busy, false);
    f.controller.dispose();
  }
});

test("expiry, dismissal and disposal cancel current IDs and suppress stale completions", async () => {
  for (const action of ["expiry", "dismiss", "dispose"]) {
    const f = fixture();
    await f.controller.sync();
    f.defer = true;
    const pending = f.controller.select(1, 0, 0),
      id = f.request.id;
    if (action === "expiry") await f.expire();
    else if (action === "dismiss") f.controller.dismiss();
    else f.controller.dispose();
    f.waiting[0].resolve({ selected: "synthetic-old", source: "abcdef" });
    await pending;
    assert.deepEqual(f.cancelled, [id]);
    assert.equal(f.state().request, null);
    assert.equal(f.state().selected, null);
    assert.equal(f.timers.size, 0);
    f.controller.dispose();
  }
});

test("invalid requests and malformed preview lengths are refused with bounded polling", async () => {
  for (const patch of [
    { length: 0 },
    { length: 4097 },
    { count: -1 },
    { count: 4097 },
    { remainingMs: 0 },
    { remainingMs: 120001 },
    { hidden: "true" },
    { id: "bad" },
  ]) {
    const f = fixture();
    Object.assign(f.request, patch);
    await f.controller.sync();
    assert.equal(f.calls.length, 0);
    assert.equal(f.state().request, null);
    assert.equal(f.timers.size, 0);
    f.controller.dispose();
  }
  const f = fixture();
  await f.controller.sync();
  f.defer = true;
  const pending = f.controller.setHidden(false);
  f.waiting[0].resolve({ selected: "x".repeat(4097), source: "abcdef" });
  await pending;
  assert.equal(f.state().request, null);
  assert.deepEqual(f.cancelled, [f.request.id]);
  f.controller.dispose();
});

test("concurrent picker queries coalesce and disposal cannot install late timers", async () => {
  const f = fixture();
  let resolve;
  f.pendingQuery = new Promise((done) => {
    resolve = done;
  });
  const query = f.controller.sync();
  await f.controller.sync();
  f.controller.dispose();
  resolve(f.request);
  await query;
  await settle();
  assert.equal(f.timers.size, 0);
  assert.equal(f.calls.length, 0);
});
