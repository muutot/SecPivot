import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";

const settle = () => new Promise((resolve) => setImmediate(resolve));
function fixture() {
  const timers = new Map(),
    states = [],
    queries = [],
    disables = [];
  let nextTimer = 0;
  const settings = { enabled: true, shortcut: "Ctrl+Alt+A" };
  const flags = { available: true, blocked: false };
  const warning = { layoutId: "synthetic-polish", character: "ą", shortcut: "Ctrl+Alt+A" };
  const source = readFileSync(
    new URL("../src/lib/services/hotkey-conflict.ts", import.meta.url),
    "utf8",
  );
  const context = {
    exports: {},
    setTimeout: (callback, delay) => {
      const id = ++nextTimer;
      timers.set(id, { callback, delay });
      return id;
    },
    clearTimeout: (id) => timers.delete(id),
  };
  runInNewContext(
    ts.transpileModule(source, {
      compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
    }).outputText,
    context,
  );
  const controller = new context.exports.HotkeyConflictController({
    settings: () => settings,
    available: () => flags.available,
    blocked: () => flags.blocked,
    query: () => new Promise((resolve, reject) => queries.push({ resolve, reject })),
    disable: (current) =>
      new Promise((resolve, reject) => disables.push({ current, resolve, reject })),
    publish: (value) => states.push(value),
  });
  return {
    controller,
    timers,
    states,
    queries,
    disables,
    settings,
    flags,
    warning,
    advance: async () => {
      assert.equal(timers.size, 1);
      const [id, timer] = [...timers][0];
      timers.delete(id);
      assert.equal(timer.delay, 250);
      timer.callback();
      await settle();
    },
    admit: async () => {
      controller.sync();
      assert.equal(timers.size, 1);
      const [id, timer] = [...timers][0];
      timers.delete(id);
      timer.callback();
      await settle();
      queries.at(-1).resolve(warning);
      await settle();
      assert.equal(states.at(-1).request, warning);
    },
  };
}

test("hotkey warning defers behind modal ownership and stops after bounded attempts", async () => {
  const f = fixture();
  f.flags.blocked = true;
  f.controller.sync();
  for (let index = 0; index < 241; index++) await f.advance();
  assert.equal(f.timers.size, 0);
  assert.equal(f.queries.length, 0);
  f.flags.blocked = false;
  f.controller.wake();
  await f.advance();
  f.queries[0].resolve(f.warning);
  await settle();
  assert.equal(f.states.at(-1).request, f.warning);
  f.controller.dispose();
});

test("hotkey warning rejects obsolete layout replies after settings, focus or disposal", async () => {
  for (const action of ["shortcut", "disable", "focus", "dispose", "different-result"]) {
    const f = fixture();
    f.controller.sync();
    await f.advance();
    if (action === "shortcut") {
      f.settings.shortcut = "Ctrl+Alt+B";
      f.controller.sync();
    }
    if (action === "disable") {
      f.settings.enabled = false;
      f.controller.sync();
    }
    if (action === "focus") {
      f.flags.available = false;
      f.controller.invalidate();
    }
    if (action === "dispose") f.controller.dispose();
    f.queries[0].resolve(
      action === "different-result" ? { ...f.warning, shortcut: "Ctrl+Alt+B" } : f.warning,
    );
    await settle();
    assert.equal(f.states.at(-1).request, null, action);
    f.controller.dispose();
  }
});

test("dismissed warning is suppressed until its settings identity changes", async () => {
  const f = fixture();
  await f.admit();
  f.controller.dismiss();
  f.controller.wake();
  await f.advance();
  f.queries.at(-1).resolve(f.warning);
  await settle();
  assert.equal(f.states.at(-1).request, null);
  f.settings.enabled = false;
  f.controller.sync();
  f.settings.enabled = true;
  f.controller.sync();
  await f.advance();
  f.queries.at(-1).resolve(f.warning);
  await settle();
  assert.equal(f.states.at(-1).request, f.warning);
  f.controller.dispose();
});

test("confirmation requires the same current layout before any preference write", async () => {
  for (const latest of [
    null,
    { layoutId: "another-layout", character: "ą", shortcut: "Ctrl+Alt+A" },
  ]) {
    const f = fixture();
    await f.admit();
    const pending = f.controller.confirm(true);
    assert.equal(f.states.at(-1).busy, true);
    f.queries.at(-1).resolve(latest);
    await pending;
    assert.equal(f.disables.length, 0);
    assert.equal(f.states.at(-1).request, null);
    f.controller.dispose();
  }
  const f = fixture();
  await f.admit();
  const pending = f.controller.confirm(false);
  f.queries.at(-1).resolve(f.warning);
  await pending;
  assert.equal(f.disables.length, 0);
  assert.equal(f.states.at(-1).request, null);
  f.controller.dispose();
});

test("failed preference persistence retains the warning and a later successful confirmation closes it", async () => {
  const f = fixture();
  await f.admit();
  const first = f.controller.confirm(true);
  f.queries.at(-1).resolve(f.warning);
  await settle();
  assert.equal(f.disables[0].current(), true);
  f.disables[0].reject(new Error("synthetic failure"));
  await first;
  assert.equal(f.states.at(-1).request, f.warning);
  assert.equal(f.states.at(-1).busy, false);
  assert.equal(f.states.at(-1).error, true);
  const second = f.controller.confirm(true);
  f.queries.at(-1).resolve(f.warning);
  await settle();
  f.disables[1].resolve(true);
  await second;
  assert.equal(f.states.at(-1).request, null);
  f.controller.dispose();
});

test("pending preference write loses admission on shortcut replacement and cannot republish its warning", async () => {
  const f = fixture();
  await f.admit();
  const pending = f.controller.confirm(true);
  f.queries.at(-1).resolve(f.warning);
  await settle();
  assert.equal(f.disables[0].current(), true);
  f.settings.shortcut = "Ctrl+Alt+B";
  f.controller.sync();
  assert.equal(f.disables[0].current(), false);
  f.disables[0].resolve(true);
  await pending;
  assert.equal(f.states.at(-1).request, null);
  f.controller.dispose();
});
