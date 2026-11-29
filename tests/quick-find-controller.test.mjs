import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";

const settle = () => new Promise((resolve) => setImmediate(resolve));
function fixture() {
  const timers = new Map(),
    publications = [],
    cancelled = [],
    queries = [];
  let timerId = 0,
    requestId = 0,
    valid = true;
  const source = readFileSync(
    new URL("../src/lib/services/quick-find.ts", import.meta.url),
    "utf8",
  );
  const context = {
    exports: {},
    crypto: { randomUUID: () => `synthetic-request-${++requestId}` },
    setTimeout: (callback, delay) => {
      const id = ++timerId;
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
  const controller = new context.exports.QuickFindController({
    query: (owner, id, current) =>
      new Promise((resolve, reject) => queries.push({ owner, id, current, resolve, reject })),
    cancel: async (id) => cancelled.push(id),
    publish: (state) => publications.push(state),
  });
  const owner = {
    sessionId: "synthetic-session",
    epoch: Symbol(),
    revision: 1,
    query: "synthetic query",
    options: { searchInPasswords: false, derefData: false, excludeExpired: false },
    whenCurrent: () => valid,
  };
  return {
    controller,
    owner,
    timers,
    publications,
    cancelled,
    queries,
    invalidate: () => {
      valid = false;
    },
    advance: async () => {
      assert.equal(timers.size, 1);
      const [id, item] = [...timers][0];
      timers.delete(id);
      item.callback();
      await settle();
    },
    result: (query, entryIds = ["synthetic-current-entry"]) => ({
      revision: query.owner.revision,
      options: query.owner.options,
      entryIds,
    }),
  };
}

test("quick-find synchronously invalidates old IDs and resolves old readiness before a later result", async () => {
  const f = fixture();
  f.controller.update(f.owner);
  const oldReady = f.controller.ready();
  assert.equal([...f.timers.values()][0].delay, 120);
  await f.advance();
  assert.equal(f.queries.length, 1);
  const next = { ...f.owner, query: "next query" };
  assert.equal(f.controller.matches(next), false);
  f.controller.update(next);
  assert.equal(await oldReady, false);
  assert.deepEqual(f.cancelled, [f.queries[0].id]);
  assert.equal(f.publications.at(-1).pending, true);
  assert.equal(f.publications.at(-1).entryIds.size, 0);
  f.queries[0].resolve(f.result(f.queries[0], ["synthetic-obsolete-entry"]));
  await settle();
  assert.equal(f.publications.at(-1).entryIds.size, 0);
  await f.advance();
  f.queries[1].resolve(f.result(f.queries[1]));
  assert.equal(await f.controller.ready(), true);
  assert.deepEqual([...f.publications.at(-1).entryIds], ["synthetic-current-entry"]);
});

test("quick-find matches rejects changed session, epoch, revision, query and policy before the next effect", () => {
  const f = fixture();
  f.controller.update(f.owner);
  assert.equal(f.controller.matches(f.owner), true);
  for (const change of [
    { sessionId: "another" },
    { epoch: Symbol() },
    { revision: 2 },
    { query: "another" },
    { options: { ...f.owner.options, searchInPasswords: true } },
    { options: { ...f.owner.options, derefData: true } },
    { options: { ...f.owner.options, excludeExpired: true } },
  ])
    assert.equal(f.controller.matches({ ...f.owner, ...change }), false);
  f.invalidate();
  assert.equal(f.controller.matches(f.owner), false);
  f.controller.dispose();
});

test("quick-find invalid source, refusal and disposal resolve readiness without publishing stale entries", async () => {
  for (const outcome of [
    "invalid-before",
    "invalid-after",
    "error",
    "revision",
    "policy",
    "dispose",
  ]) {
    const f = fixture();
    f.controller.update(f.owner);
    const ready = f.controller.ready();
    if (outcome === "invalid-before") f.invalidate();
    await f.advance();
    if (outcome === "invalid-before") assert.equal(f.queries.length, 0);
    else {
      const query = f.queries[0];
      if (outcome === "invalid-after") f.invalidate();
      if (outcome === "dispose") f.controller.dispose();
      if (outcome === "error") query.reject(new Error("synthetic failure"));
      else
        query.resolve({
          ...f.result(query),
          ...(outcome === "revision" ? { revision: 2 } : {}),
          ...(outcome === "policy" ? { options: { ...f.owner.options, derefData: true } } : {}),
        });
    }
    assert.equal(await ready, false, outcome);
    await settle();
    const state = f.publications.at(-1);
    assert.equal(state.pending, false);
    assert.equal(state.entryIds?.size ?? 0, 0);
  }
});

test("quick-find busy retries retain pending readiness and stop at the bounded retry count", async () => {
  const f = fixture();
  f.controller.update(f.owner);
  const ready = f.controller.ready();
  for (let index = 0; index < 11; index++) {
    await f.advance();
    f.queries[index].reject(new Error("QUICK_FIND_BUSY"));
    await settle();
    if (index < 10) {
      assert.equal([...f.timers.values()][0].delay, 100);
      assert.equal(f.publications.at(-1).pending, true);
    }
  }
  assert.equal(await ready, false);
  assert.equal(f.timers.size, 0);
  assert.equal(f.publications.at(-1).error, true);
});
