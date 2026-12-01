import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";
import ts from "typescript";

function load(path, modules = {}) {
  const js = ts.transpileModule(readFileSync(path, "utf8"), {
    compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
  }).outputText;
  const context = vm.createContext({
    exports: {},
    require: (name) => {
      assert(modules[name], name);
      return modules[name];
    },
  });
  vm.runInContext(js, context);
  return context.exports;
}
const helpers = load("src/lib/utils/password-hiding.ts");
const settle = async () => {
  for (let i = 0; i < 20; i++) await Promise.resolve();
};

test("new workspace opens reset hiding while tab switches and remembered choices retain it", () => {
  const workspace = new helpers.PasswordHidingWorkspace();
  assert.equal(workspace.observe([], false), false);
  assert.equal(workspace.observe(["a"], false), true);
  assert.equal(workspace.observe(["a"], false), false);
  assert.equal(workspace.observe(["a", "b"], true), false);
  assert.equal(workspace.observe(["b", "a"], false), false);
  assert.equal(workspace.observe(["a"], false), false);
  assert.equal(workspace.observe(["a", "b"], false), true);
  assert.equal(workspace.observe([], false), false);
  assert.equal(workspace.observe(["a"], false), true);
});

test("entry hiding uses separate preferences or main hiding and password-column availability", () => {
  for (const separate of [false, true])
    for (const main of [false, true])
      for (const entry of [false, true])
        for (const visible of [false, true]) {
          assert.equal(
            helpers.entryWindowPasswordHidden(
              {
                separateHidingSettings: separate,
                hidePasswordsMain: main,
                hideInEntryWindow: entry,
              },
              visible,
            ),
            separate ? entry : main || !visible,
          );
        }
  assert.equal(helpers.hiddenPasswordText(true, true), "");
  for (const empty of [false, true])
    for (const unhide of [false, true])
      if (!empty || !unhide) assert.equal(helpers.hiddenPasswordText(empty, unhide), "••••••");
  assert.equal(helpers.entryPasswordEmpty({ hasPassword: false, password: "masked" }), true);
  assert.equal(helpers.entryPasswordEmpty({ hasPassword: true, password: "" }), false);
  assert.equal(helpers.entryPasswordEmpty({ password: "" }), true);
  assert.equal(helpers.entryPasswordEmpty({}), false);
});

test("one lifetime observer persists across initialization and sees only newly opened session IDs", () => {
  let subscriber,
    subscriptions = 0,
    remember = false,
    updates = 0;
  const service = load("src/lib/services/password-hiding.ts", {
    "svelte/store": { get: () => ({ security: { rememberHidingPasswordsMain: remember } }) },
    "$lib/services/settings": {
      appSettings: {
        updateSecurity: (key, value) => {
          assert.equal(key, "hidePasswordsMain");
          assert.equal(value, true);
          updates++;
        },
      },
    },
    "$lib/services/vault": {
      vault: {
        tabs: {
          subscribe: (callback) => {
            subscriptions++;
            subscriber = callback;
            callback([]);
          },
        },
      },
    },
    "$lib/utils/password-hiding": helpers,
  });
  service.initializePasswordHiding();
  service.initializePasswordHiding();
  assert.equal(subscriptions, 1);
  subscriber([{ sessionId: "a" }]);
  assert.equal(updates, 1);
  subscriber([{ sessionId: "a" }]);
  assert.equal(updates, 1);
  remember = true;
  subscriber([{ sessionId: "a" }, { sessionId: "b" }]);
  assert.equal(updates, 1);
  remember = false;
  subscriber([{ sessionId: "b" }, { sessionId: "a" }]);
  assert.equal(updates, 1);
  subscriber([{ sessionId: "a" }]);
  subscriber([{ sessionId: "a" }, { sessionId: "b" }]);
  assert.equal(updates, 2);
});

test("visible password reads retain exact entry identity and enforce four in-flight readers", async () => {
  let changes = 0;
  const cache = new helpers.VisiblePasswordCache(() => changes++);
  const entries = Array.from({ length: 7 }, (_, i) => ({ uuid: String(i), hasPassword: true }));
  const waiting = [];
  const read = (entry) =>
    new Promise((resolve, reject) => waiting.push({ entry, resolve, reject }));
  cache.synchronize([...entries, entries[0]], false, read);
  assert.equal(waiting.length, 4);
  waiting[0].resolve("synthetic-value-a");
  await settle();
  assert.equal(waiting.length, 5);
  assert.equal(cache.value(entries[0]), "synthetic-value-a");
  assert.equal(cache.value({ ...entries[0] }), undefined);
  waiting[1].reject(new Error("synthetic-refusal"));
  await settle();
  assert.equal(waiting.length, 6);
  assert.equal(cache.value(entries[1]), undefined);
  waiting[2].resolve(null);
  await settle();
  assert.equal(waiting.length, 7);
  for (const waiter of waiting.slice(3)) waiter.resolve("synthetic-value-b");
  await settle();
  assert.equal(cache.value(entries[6]), "synthetic-value-b");
  assert(changes >= 5);
  cache.clear();
  assert.equal(cache.value(entries[0]), undefined);
});

test("scroll, replacement, hide and clear invalidate late reads without starting extra workers", async () => {
  for (const action of ["scroll", "replace", "hide", "clear"]) {
    const cache = new helpers.VisiblePasswordCache(() => {}),
      waiting = [];
    const old = Array.from({ length: 6 }, (_, i) => ({ uuid: String(i), hasPassword: true }));
    const fresh = { uuid: "0", hasPassword: true };
    const read = (entry) => new Promise((resolve) => waiting.push({ entry, resolve }));
    cache.synchronize(old, false, read);
    assert.equal(waiting.length, 4);
    if (action === "clear") cache.clear();
    else cache.synchronize(action === "scroll" ? [old[5]] : [fresh], action === "hide", read);
    assert.equal(waiting.length, 4);
    waiting.slice(0, 4).forEach((waiter) => waiter.resolve("synthetic-old"));
    await settle();
    assert.equal(cache.value(old[0]), undefined);
    if (action === "hide" || action === "clear") assert.equal(waiting.length, 4);
    else {
      assert.equal(waiting.length, 5);
      waiting[4].resolve("synthetic-new");
      await settle();
      assert.equal(cache.value(action === "scroll" ? old[5] : fresh), "synthetic-new");
      assert.equal(cache.value(old[0]), undefined);
    }
    cache.clear();
  }
});

test("empty entries never request plaintext and reentrant hide cannot restore a completed value", async () => {
  let cache,
    shouldClear = false,
    reads = 0;
  cache = new helpers.VisiblePasswordCache(() => {
    if (shouldClear) cache.clear();
  });
  const entry = { hasPassword: true },
    empty = { hasPassword: false };
  cache.synchronize([empty], false, async () => {
    reads++;
    return "synthetic";
  });
  await settle();
  assert.equal(reads, 0);
  let resolve;
  cache.synchronize(
    [entry],
    false,
    () =>
      new Promise((done) => {
        resolve = done;
      }),
  );
  shouldClear = true;
  resolve("synthetic");
  await settle();
  assert.equal(cache.value(entry), undefined);
});

test("actual table reveal handler requires the exact session, epoch and entry object before and after IPC", async () => {
  const source = readFileSync("src/routes/+page.svelte", "utf8");
  const handler = source.match(/^  async function revealEntryPassword\([^]*?^  \}/m)?.[0];
  assert(handler);
  for (const changed of [
    "none",
    "view",
    "epoch",
    "busy",
    "reload",
    "close",
    "replacement",
    "removed",
    "failure",
  ]) {
    const entry = { uuid: "synthetic-entry" },
      epoch = Symbol();
    let complete,
      requested = 0;
    const context = vm.createContext({
      busy: false,
      $fileReloadApplying: false,
      currentVault: {},
      currentEntry: entry,
      close: false,
      sameView: true,
      epoch,
      sessionView: {
        capture: () => ({ sessionId: "synthetic-owner" }),
        isCurrent: () => context.sameView,
      },
      isVaultClosePending: () => context.close,
      findEntryByUuid: () => context.currentEntry,
      vault: {
        getSessionEpoch: () => context.epoch,
        callInSession: (id, action) => {
          assert.equal(id, "synthetic-owner");
          return action();
        },
        getEntryPassword: (uuid) => {
          assert.equal(uuid, entry.uuid);
          requested++;
          return new Promise((resolve, reject) => {
            complete =
              changed === "failure" ? () => reject(new Error("synthetic-refusal")) : resolve;
          });
        },
      },
    });
    vm.runInContext(
      ts.transpileModule(handler, { compilerOptions: { target: ts.ScriptTarget.ES2022 } })
        .outputText,
      context,
    );
    const pending = context.revealEntryPassword(entry);
    if (changed === "view") context.sameView = false;
    if (changed === "epoch") context.epoch = Symbol();
    if (changed === "busy") context.busy = true;
    if (changed === "reload") context.$fileReloadApplying = true;
    if (changed === "close") context.close = true;
    if (changed === "replacement") context.currentEntry = { ...entry };
    if (changed === "removed") context.currentEntry = null;
    complete("synthetic-value");
    assert.equal(await pending, changed === "none" ? "synthetic-value" : null, changed);
    assert.equal(requested, 1);
    for (const blocked of ["busy", "$fileReloadApplying", "close"]) {
      context[blocked] = true;
      assert.equal(await context.revealEntryPassword(entry), null);
      assert.equal(requested, 1);
      context[blocked] = false;
    }
  }
});
