import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { randomUUID } from "node:crypto";
import { test } from "node:test";
import vm from "node:vm";
import ts from "typescript";

const source = readFileSync("src/lib/services/entry-list-values.ts", "utf8");
const js = ts.transpileModule(source, {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
}).outputText;
const settle = async () => {
  for (let i = 0; i < 8; i++) await Promise.resolve();
};
function fixture() {
  const timers = new Map(),
    calls = [],
    cancellations = [],
    published = [];
  let next = 0;
  const context = vm.createContext({
    exports: {},
    crypto: { randomUUID },
    setTimeout: (callback, delay) => {
      const id = ++next;
      timers.set(id, { callback, delay });
      return id;
    },
    clearTimeout: (id) => timers.delete(id),
  });
  vm.runInContext(js, context);
  const controller = new context.exports.EntryListValuesController({
    read: (...args) => new Promise((resolve, reject) => calls.push({ args, resolve, reject })),
    cancel: async (id) => cancellations.push(id),
    publish: (state) =>
      published.push({ values: new Map(state.values), pending: new Set(state.pending) }),
  });
  const id = randomUUID();
  const input = {
    context: {
      sessionId: "synthetic-owner",
      epoch: Symbol(),
      revision: 7,
      source: {},
      whenCurrent: () => true,
    },
    options: { enabled: true, asynchronous: false, andRefs: false },
    entryIds: [id],
    columnIds: ["username"],
    cells: [context.exports.entryListCellKey(id, "username")],
  };
  const reply = (index, cells = []) =>
    calls[index].resolve({ revision: input.context.revision, options: input.options, cells });
  const tick = () => {
    const [id, timer] = timers.entries().next().value;
    timers.delete(id);
    timer.callback();
    return timer.delay;
  };
  return {
    controller,
    input,
    id,
    calls,
    cancellations,
    published,
    timers,
    tick,
    reply,
    api: context.exports,
  };
}

test("list projection starts synchronously, publishes bounded cells, and deduplicates the same viewport", async () => {
  const f = fixture();
  f.controller.update(f.input);
  assert.equal(f.calls.length, 1);
  assert.deepEqual([...f.published.at(-1).pending], f.input.cells);
  f.controller.update(f.input);
  assert.equal(f.calls.length, 1);
  assert.equal(f.controller.matches(f.input), true);
  f.reply(0, [{ entryId: f.id.toUpperCase(), columnId: "username", value: "synthetic-user" }]);
  await settle();
  assert.deepEqual([...f.published.at(-1).values], [[f.input.cells[0], "synthetic-user"]]);
  assert.equal(f.published.at(-1).pending.size, 0);
  f.controller.dispose();
});

test("asynchronous list policy delays the first read and disposal cancels the timer", async () => {
  const f = fixture();
  f.input.options.asynchronous = true;
  f.controller.update(f.input);
  assert.equal(f.calls.length, 0);
  assert.equal(f.tick(), 24);
  assert.equal(f.calls.length, 1);
  f.controller.dispose();
  assert.deepEqual(f.cancellations, [f.calls[0].args[3]]);
  f.reply(0, [{ entryId: f.id, columnId: "username", value: "discarded" }]);
  await settle();
  assert.equal(f.published.at(-1).values.size, 0);
  const g = fixture();
  g.input.options.asynchronous = true;
  g.controller.update(g.input);
  g.controller.dispose();
  assert.equal(g.timers.size, 0);
  assert.equal(g.calls.length, 0);
});

test("snapshot, session, epoch, revision, viewport and policy replacement reject late results", async () => {
  for (const kind of ["source", "sessionId", "epoch", "revision", "viewport", "policy"]) {
    const f = fixture();
    f.controller.update(f.input);
    const next = { ...f.input, context: { ...f.input.context }, options: { ...f.input.options } };
    if (kind === "source") next.context.source = {};
    if (kind === "sessionId") next.context.sessionId = "synthetic-next";
    if (kind === "epoch") next.context.epoch = Symbol();
    if (kind === "revision") next.context.revision++;
    if (kind === "viewport") next.columnIds = ["notes"];
    if (kind === "policy") next.options.andRefs = true;
    f.controller.update(next);
    assert.equal(f.calls.length, 2);
    assert.equal(f.controller.matches(f.input), false);
    assert.equal(f.calls[0].args[4](), false);
    assert.equal(f.cancellations.length, 1);
    f.reply(0, [{ entryId: f.id, columnId: "username", value: "old" }]);
    await settle();
    assert.equal(f.published.at(-1).values.size, 0);
    f.controller.dispose();
  }
});

test("disabled, empty, disposed and already-stale viewports never read values", () => {
  for (const kind of ["disabled", "empty", "stale", "null", "disposed"]) {
    const f = fixture();
    if (kind === "disabled") f.input.options.enabled = false;
    if (kind === "empty") f.input.cells = [];
    if (kind === "stale") f.input.context.whenCurrent = () => false;
    if (kind === "disposed") f.controller.dispose();
    f.controller.update(kind === "null" ? null : f.input);
    assert.equal(f.calls.length, 0);
    f.controller.dispose();
  }
});

test("foreign, duplicate, oversized and mismatched native replies retain the literal fallback", async () => {
  for (const kind of [
    "revision",
    "enabled",
    "async",
    "refs",
    "array",
    "foreignId",
    "foreignColumn",
    "duplicate",
    "large",
    "valueType",
  ]) {
    const f = fixture();
    f.controller.update(f.input);
    const cell = { entryId: f.id, columnId: "username", value: "synthetic" };
    const result = { revision: 7, options: { ...f.input.options }, cells: [cell] };
    if (kind === "revision") result.revision++;
    if (kind === "enabled") result.options.enabled = false;
    if (kind === "async") result.options.asynchronous = true;
    if (kind === "refs") result.options.andRefs = true;
    if (kind === "array") result.cells = {};
    if (kind === "foreignId") cell.entryId = randomUUID();
    if (kind === "foreignColumn") cell.columnId = "password";
    if (kind === "duplicate") result.cells.push({ ...cell });
    if (kind === "large") cell.value = "a".repeat(4097);
    if (kind === "valueType") cell.value = 1;
    f.calls[0].resolve(result);
    await settle();
    assert.equal(f.published.at(-1).values.size, 0);
    assert.equal(f.published.at(-1).pending.size, 0);
    f.controller.dispose();
  }
});

test("large viewports use serial 256-entry by 32-column chunks", async () => {
  const f = fixture();
  f.input.entryIds = Array.from({ length: 257 }, randomUUID);
  f.input.columnIds = Array.from({ length: 33 }, (_, i) => `custom:synthetic-${i}`);
  f.input.cells = f.input.entryIds.flatMap((id) =>
    f.input.columnIds.map((col) => f.api.entryListCellKey(id, col)),
  );
  f.controller.update(f.input);
  for (let i = 0; i < 4; i++) {
    assert.equal(f.calls.length, i + 1);
    assert(f.calls[i].args[1].length <= 256);
    assert(f.calls[i].args[2].length <= 32);
    f.reply(i);
    await settle();
  }
  assert.equal(f.calls.length, 4);
  assert.equal(f.published.at(-1).pending.size, 0);
  f.controller.dispose();
});

test("busy replies retry only three times with bounded backoff", async () => {
  const f = fixture();
  f.controller.update(f.input);
  for (let i = 0; i < 4; i++) {
    f.calls[i].reject(new Error("ENTRY_LIST_BUSY"));
    await settle();
    if (i < 3) assert.equal(f.tick(), 60 * (i + 1));
  }
  assert.equal(f.calls.length, 4);
  assert.equal(f.timers.size, 0);
  assert.equal(f.published.at(-1).pending.size, 0);
  f.controller.dispose();
});

test("loss of the current lifetime clears a read without publishing its result", async () => {
  const f = fixture();
  let current = true;
  f.input.context.whenCurrent = () => current;
  f.controller.update(f.input);
  current = false;
  f.reply(0, [{ entryId: f.id, columnId: "username", value: "late" }]);
  await settle();
  assert.equal(f.published.at(-1).values.size, 0);
  assert.equal(f.published.at(-1).pending.size, 0);
  assert.equal(f.cancellations.length, 1);
  f.controller.dispose();
});

test("projection columns exclude password and keep custom spelling while IDs are case insensitive", () => {
  const f = fixture();
  for (const name of ["title", "username", "url", "notes", "custom:Shared"])
    assert.equal(f.api.isEntryListProjectionColumn(name), true);
  for (const name of ["password", "totp", "historyCount"])
    assert.equal(f.api.isEntryListProjectionColumn(name), false);
  assert.equal(
    f.api.entryListCellKey(f.id, "custom:Shared"),
    f.api.entryListCellKey(f.id.toUpperCase(), "custom:Shared"),
  );
  assert.notEqual(
    f.api.entryListCellKey(f.id, "custom:Shared"),
    f.api.entryListCellKey(f.id, "custom:shared"),
  );
  f.controller.dispose();
});
