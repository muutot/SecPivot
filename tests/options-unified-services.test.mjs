import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import vm from "node:vm";
import ts from "typescript";

const text = readFileSync("src/lib/services/vault.ts", "utf8");
const ast = ts.createSourceFile("vault.ts", text, ts.ScriptTarget.Latest, true);
const declaration = ast.statements
  .flatMap((node) => (ts.isVariableStatement(node) ? [...node.declarationList.declarations] : []))
  .find((node) => node.name.getText(ast) === "vault");
assert(declaration && ts.isObjectLiteralExpression(declaration.initializer));
const names = ["openEntryUrl", "exportText", "refreshRemote", "mergeRemote", "open", "openRemote"];
const methods = names.map((name) => {
  const node = declaration.initializer.properties.find(
    (node) => ts.isMethodDeclaration(node) && node.name.getText(ast) === name,
  );
  assert(node, "complete actual service method " + name);
  return node.getText(ast);
});
const helper = ast.statements.find(
  (node) => ts.isFunctionDeclaration(node) && node.name?.text === "invokeSessionState",
);
assert(helper);
const js = ts.transpileModule(
  helper.getText(ast) + "\nexports.methods={" + methods.join(",\n") + "};",
  { compilerOptions: { target: ts.ScriptTarget.ES2022 } },
).outputText;
const settle = async () => {
  for (let i = 0; i < 30; i++) await Promise.resolve();
};
const plain = (value) => JSON.parse(JSON.stringify(value));
function fixture() {
  const calls = [],
    writes = [],
    epochs = new Map([
      ["synthetic-A", Symbol()],
      ["synthetic-B", Symbol()],
    ]);
  let releaseFlush, releaseInvoke;
  const context = {
    exports: {},
    activeSessionId: "synthetic-A",
    topologyRevision: 0,
    sessionEpochs: epochs,
    topologyQueue: { enqueue: (fn) => fn() },
    isTauriRuntime: () => true,
    captureSessionId: () => context.activeSessionId,
    captureSessionEpoch: (id) => epochs.get(id),
    currentSessionEpoch: (id) => epochs.get(id),
    appSettings: {
      flush: (strict) => {
        calls.push({ type: "flush", strict });
        return new Promise((resolve, reject) => {
          releaseFlush = { resolve, reject };
        });
      },
    },
    invokeSession: (command, args, sessionId) => {
      calls.push({ type: "invoke", command, args: plain(args), sessionId });
      return new Promise((resolve, reject) => {
        releaseInvoke = { resolve, reject };
      });
    },
    backendInvoke: (command, args) => {
      calls.push({ type: "backend", command, args: plain(args) });
      return new Promise((resolve, reject) => {
        releaseInvoke = { resolve, reject };
      });
    },
    commitSessionStateAtEpoch: (id, epoch, state) => {
      assert.equal(epochs.get(id), epoch, "closed origin refused");
      writes.push({ id, state });
      return state;
    },
    replaceSessionState: (id, state) => {
      epochs.set(id, Symbol());
      writes.push({ id, state });
      return state;
    },
    commitSessionState: (id, state) => writes.push({ id, state }),
    refreshTabs: async () => calls.push({ type: "tabs" }),
    remembered: { set: (value) => calls.push({ type: "remembered", value }) },
    rememberRecent: (path) => calls.push({ type: "recent", path }),
    get: () => ({ activeRemote: "synthetic-profile" }),
    lang: () => "en",
    t: (_lang, key) => key,
    browserUnsupported: (key) => new Error(key),
  };
  vm.runInNewContext(js, context);
  return {
    context,
    calls,
    writes,
    epochs,
    methods: context.exports.methods,
    flush: () => releaseFlush,
    invoke: () => releaseInvoke,
  };
}

test("actual URL and export services flush saved policy before dispatch and bind the captured source", async () => {
  for (const [name, args, command, payload] of [
    ["openEntryUrl", ["synthetic-entry"], "open_entry_url", { uuid: "synthetic-entry" }],
    ["exportText", ["csv", "synthetic.csv"], "export_csv", { path: "synthetic.csv" }],
    ["exportText", ["xml", "synthetic.xml"], "export_xml", { path: "synthetic.xml" }],
    [
      "exportText",
      ["html", "synthetic.html", true],
      "export_emergency_sheet",
      { path: "synthetic.html", includePasswords: true },
    ],
  ]) {
    const f = fixture(),
      pending = f.methods[name](...args);
    assert.deepEqual(f.calls, [{ type: "flush", strict: true }]);
    f.flush().resolve();
    await settle();
    assert.deepEqual(f.calls[1], {
      type: "invoke",
      command,
      args: payload,
      sessionId: "synthetic-A",
    });
    const value = name === "openEntryUrl" ? { handled: false } : { postActionFailed: true };
    f.invoke().resolve(value);
    assert.deepEqual(plain(await pending), value);
    assert.equal(f.writes.length, 0);
  }
});
test("actual URL and export services reject caller, tab and source changes at every asynchronous boundary", async () => {
  for (const name of ["openEntryUrl", "exportText"])
    for (const phase of ["before", "flush", "reply"])
      for (const change of ["caller", "tab", "epoch"]) {
        const f = fixture();
        let current = true;
        const changeOrigin = () => {
          if (change === "caller") current = false;
          if (change === "tab") f.context.activeSessionId = "synthetic-B";
          if (change === "epoch") f.epochs.set("synthetic-A", Symbol());
        };
        if (phase === "before") changeOrigin();
        const pending =
          name === "openEntryUrl"
            ? f.methods.openEntryUrl("synthetic-entry", () => current)
            : f.methods.exportText("csv", "synthetic.csv", false, () => current);
        const result = Promise.allSettled([pending]);
        if (phase === "before") {
          // A tab selected before the call becomes its captured source; the caller
          // predicate and an invalidated capture are the actual rejection cases.
          if (change !== "caller") {
            f.flush().resolve();
            await settle();
            f.invoke().resolve({ handled: true, postActionFailed: false });
          }
        } else {
          if (phase === "flush") changeOrigin();
          f.flush().resolve();
          await settle();
          if (phase === "reply") {
            changeOrigin();
            f.invoke().resolve({ handled: true, postActionFailed: false });
          }
        }
        const [outcome] = await result;
        assert.equal(
          outcome.status,
          phase === "before" && change !== "caller" ? "fulfilled" : "rejected",
          `${name}/${phase}/${change}`,
        );
        if (phase === "flush")
          assert.equal(
            f.calls.some((call) => call.type === "invoke"),
            false,
          );
      }
});
test("actual strict flush failures refuse URL, export, local and remote opens before native IPC", async () => {
  for (const [name, args] of [
    ["openEntryUrl", ["entry"]],
    ["exportText", ["csv", "file"]],
    ["open", ["synthetic.kdbx", "synthetic-only"]],
    ["openRemote", ["synthetic-object", "synthetic-only", null, "memory"]],
  ]) {
    const f = fixture(),
      pending = f.methods[name](...args),
      rejected = assert.rejects(pending, /synthetic-write-refusal/);
    f.flush().reject(new Error("synthetic-write-refusal"));
    await rejected;
    assert.equal(
      f.calls.some((call) => call.type === "invoke" || call.type === "backend"),
      false,
    );
  }
});
test("actual refresh and merge guard captured epochs before native read and before publishing its result", async () => {
  for (const name of ["refreshRemote", "mergeRemote"])
    for (const late of [false, true]) {
      const f = fixture(),
        pending = f.methods[name](),
        result = Promise.allSettled([pending]);
      assert.deepEqual(f.calls[0], { type: "flush", strict: true });
      if (!late) f.epochs.delete("synthetic-A");
      f.flush().resolve();
      await settle();
      if (late) {
        assert.equal(f.calls[1].sessionId, "synthetic-A");
        f.epochs.delete("synthetic-A");
        f.invoke().resolve({ revision: 2 });
      }
      assert.equal((await result)[0].status, "rejected");
      assert.equal(f.writes.length, 0);
    }
});
