import assert from "node:assert/strict";
import { register } from "node:module";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
import { get } from "svelte/store";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.localStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
globalThis.window = globalThis;
Object.defineProperty(globalThis, "navigator", {
  configurable: true,
  value: { userAgent: "Windows" },
});
const calls = [];
let respond;
globalThis.__TAURI_INTERNALS__ = {
  invoke: (command, args) => {
    calls.push({ command, args });
    return respond(command, args);
  },
};
const io = await import("../src/lib/services/io.ts");
const { vault } = await import("../src/lib/services/vault.ts");
const { appSettings } = await import("../src/lib/services/settings.ts");
const { SessionViewGuard, LatestOperationGuard } =
  await import("../src/lib/utils/session-state.ts");
const script = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8").match(
  /<script lang="ts">([\s\S]*?)<\/script>/,
)[1];
const ast = ts.createSourceFile("page.ts", script, ts.ScriptTarget.Latest, true);
const ioHostDeclaration = ast.statements
  .filter(ts.isVariableStatement)
  .flatMap((node) => [...node.declarationList.declarations])
  .find((node) => node.name.getText(ast) === "ioHost");
assert(ioHostDeclaration && ts.isObjectLiteralExpression(ioHostDeclaration.initializer));
const setter = ioHostDeclaration.initializer.properties.find(
  (node) => node.name?.getText(ast) === "setImportStatus",
);
assert(setter && ts.isPropertyAssignment(setter), "complete current page import-status setter");
const invalidator = ast.statements
  .filter(ts.isExpressionStatement)
  .map((node) => node.expression)
  .filter((node) => ts.isCallExpression(node) && node.expression.getText(ast) === "$effect")
  .map((node) => node.arguments[0])
  .find((node) => node.getText(ast).includes("const status = importStatus;"));
assert(invalidator, "complete current status lifetime effect");
const compile = (value) =>
  ts.transpileModule(value, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
const row = {
  group: "",
  title: "synthetic-entry",
  username: "synthetic-user",
  password: "synthetic-value",
  url: "",
  notes: "synthetic-notes",
  customFields: [],
};
function fixture(enabled = true) {
  calls.length = 0;
  get(appSettings).general.showImportStatusDialog = enabled;
  navigator.userAgent = "Windows";
  let epoch = Symbol("synthetic-epoch");
  vault.getSessionEpoch = () => epoch;
  const state = {
    revision: 1,
    path: "synthetic.kdbx",
    fileName: "synthetic.kdbx",
    dirty: true,
    readOnly: false,
    root: { uuid: "root", name: "", children: [], entries: [] },
  };
  const sessionView = new SessionViewGuard();
  sessionView.activate("owner");
  const operations = new LatestOperationGuard(),
    events = [],
    busy = [],
    notices = [];
  const context = {
    importStatus: null,
    sessionView,
    busyOperations: operations,
    vault,
    currentVault: state,
    currentVaultSessionId: "owner",
  };
  runInNewContext(
    compile(
      `globalThis.setCurrentImportStatus = ${setter.initializer.getText(ast)}; globalThis.invalidateCurrentImportStatus = ${invalidator.getText(ast)};`,
    ),
    context,
  );
  const f = {
    state,
    sessionView,
    operations,
    events,
    busy,
    notices,
    context,
    onPhase: null,
    replaceEpoch: () => {
      epoch = Symbol("replacement");
    },
    invalidate: (action) => {
      if (action === "switch") {
        sessionView.activate("other");
        sessionView.activate("owner");
      } else if (action === "supersede") operations.begin();
      else if (action === "replace") f.replaceEpoch();
    },
  };
  const host = {
    sessionView,
    operations,
    setBusy: (value) => busy.push(value),
    notify: (message, kind) => notices.push({ message, kind }),
    currentState: () => state,
    setImportStatus: (owner, phase) => {
      context.setCurrentImportStatus(owner, phase);
      events.push({ owner, phase });
      f.onPhase?.(owner, phase);
    },
    requestBitwardenSettings: async () => ({ defaultMatch: 0, equivalentDomains: [] }),
  };
  f.host = host;
  respond = async (command) =>
    command === "plugin:dialog|open"
      ? "synthetic.csv"
      : command === "read_text_file"
        ? "synthetic-text"
        : command === "import_entries" || command === "add_group"
          ? state
          : {
              state,
              counts: {
                items: 1,
                folders: 0,
                collections: 0,
                unresolvedMemberships: 0,
                unreferencedFiles: 0,
              },
            };
  f.runText = (parse = () => [row]) =>
    io.importTextFile(host, sessionView.capture(), null, {
      filters: [{ name: "synthetic CSV", extensions: ["csv"] }],
      parse,
      emptyMessage: "synthetic empty",
    });
  f.runNative = (name) => io[name](host, sessionView.capture(), "root");
  return f;
}
const phases = (f) => f.events.filter((event) => event.phase !== null).map((event) => event.phase);
const mutations = () =>
  calls.filter((call) =>
    [
      "add_group",
      "import_entries",
      "import_bitwarden_file",
      "import_keepass_xml_file",
      "import_1pux_file",
      "import_1pif_file",
    ].includes(call.command),
  );
async function until(predicate) {
  const deadline = Date.now() + 1000;
  while (!predicate()) {
    assert(Date.now() < deadline, "bounded synthetic promise setup");
    await new Promise((resolve) => setImmediate(resolve));
  }
}

test("text import renders only generic phases after selection and retains one opaque owner", async () => {
  const f = fixture();
  let reads = 0;
  const fallback = respond;
  respond = async (command, args) => {
    if (command === "plugin:dialog|open")
      assert.equal(f.context.importStatus, null, "picker must not be covered");
    if (command === "read_text_file") {
      reads++;
      assert.equal(f.context.importStatus.phase, "reading");
    }
    return fallback(command, args);
  };
  await f.runText((text) => {
    assert.equal(text, "synthetic-text");
    assert.equal(f.context.importStatus.phase, "parsing");
    return [row];
  });
  assert.equal(reads, 1);
  assert.deepEqual(phases(f), ["reading", "parsing", "groups", "applying"]);
  assert.equal(new Set(f.events.map((event) => event.owner.id)).size, 1);
  for (const event of f.events) {
    assert.equal(typeof event.owner.id, "symbol");
    assert.deepEqual(Object.keys(event.owner).sort(), ["epoch", "id", "operation", "view"]);
  }
  assert.equal(f.context.importStatus, null);
  assert.deepEqual(f.busy, [true, false]);
  assert.equal(mutations().length, 1);
});

test("status-disabled text import keeps the actual pipeline and emits no nonnull status", async () => {
  const f = fixture(false);
  await f.runText();
  assert.deepEqual(phases(f), []);
  assert.equal(mutations().length, 1);
  assert.deepEqual(f.busy, [true, false]);
  assert.equal(f.notices.length, 1);
});

test("cancelled picker and failed read cannot parse or submit entries", async () => {
  for (const outcome of ["cancel", "read-error"]) {
    const f = fixture();
    let parses = 0;
    respond = async (command) => {
      if (command === "plugin:dialog|open") return outcome === "cancel" ? null : "synthetic.csv";
      throw new Error("synthetic-sensitive-read-detail");
    };
    await f.runText(() => {
      parses++;
      return [row];
    });
    assert.equal(parses, 0);
    assert.equal(mutations().length, 0);
    assert.equal(f.context.importStatus, null);
    assert.deepEqual(f.busy, [true, false]);
    assert.equal(f.notices.length, outcome === "cancel" ? 0 : 1);
    assert(f.notices.every((notice) => !notice.message.includes("synthetic-sensitive")));
  }
});

test("parser refusal and empty rows close status without leaking input or starting groups", async () => {
  for (const outcome of ["parser-error", "empty"]) {
    const f = fixture();
    await f.runText(() => {
      if (outcome === "parser-error") throw new Error("synthetic-sensitive-parser-detail");
      return [];
    });
    assert.deepEqual(phases(f), ["reading", "parsing"]);
    assert.equal(mutations().length, 0);
    assert.equal(f.context.importStatus, null);
    assert.equal(f.notices.length, 1);
    assert(f.notices.every((notice) => !notice.message.includes("synthetic-sensitive")));
  }
});

test("each yielded text phase rechecks switch, same-view supersession and native epoch before the next work", async () => {
  for (const phase of ["reading", "parsing", "groups", "applying"])
    for (const action of ["switch", "supersede", "replace"]) {
      const f = fixture();
      let parses = 0;
      f.onPhase = (_owner, currentPhase) => {
        if (currentPhase === phase) f.invalidate(action);
      };
      await f.runText(() => {
        parses++;
        return [row];
      });
      assert.equal(mutations().length, 0, phase + ":" + action);
      assert.equal(f.notices.length, 0);
      assert.equal(f.context.importStatus, null);
      assert.equal(parses, ["groups", "applying"].includes(phase) ? 1 : 0);
      if (phase === "reading")
        assert.equal(calls.filter((call) => call.command === "read_text_file").length, 0);
    }
});

test("native imports use only processing status after their selection and reject stale phase before IPC", async () => {
  for (const name of ["importBitwarden", "importKeePassXml", "importOnePux"]) {
    const f = fixture();
    await f.runNative(name);
    assert.deepEqual(phases(f), ["processing"]);
    assert.equal(mutations().length, 1);
    assert.equal(f.context.importStatus, null);
    for (const action of ["switch", "supersede", "replace"]) {
      const stale = fixture();
      stale.onPhase = (_owner, phase) => {
        if (phase === "processing") stale.invalidate(action);
      };
      await stale.runNative(name);
      assert.equal(mutations().length, 0);
      assert.equal(stale.notices.length, 0);
    }
  }
});

test("Bitwarden source settings wait is not covered by processing status and cancellation cannot import", async () => {
  const f = fixture();
  let release;
  f.host.requestBitwardenSettings = () =>
    new Promise((resolve) => {
      release = resolve;
    });
  const pending = f.runNative("importBitwarden");
  await until(() => release);
  assert.equal(f.context.importStatus, null);
  assert.deepEqual(phases(f), []);
  release(null);
  await pending;
  assert.equal(mutations().length, 0);
  assert.deepEqual(f.busy, [true, false]);
});

test("nested group creation stops on source changes before creating descendants or entries", async () => {
  for (const action of ["switch", "supersede", "replace"]) {
    const f = fixture();
    const fallback = respond;
    respond = async (command, args) => {
      if (command !== "add_group") return fallback(command, args);
      const state = {
        ...f.state,
        root: {
          ...f.state.root,
          children: [
            { uuid: "synthetic-created-group", name: "Parent", entries: [], children: [] },
          ],
        },
      };
      f.invalidate(action);
      return state;
    };
    await f.runText(() => [
      { ...row, group: "Parent/Child" },
      { ...row, group: "Other" },
    ]);
    assert.deepEqual(
      mutations().map((call) => call.command),
      ["add_group"],
      action,
    );
    assert.equal(f.notices.length, 0);
    assert.equal(f.context.importStatus, null);
  }
});

test("late native rejection has generic current feedback and suppresses stale feedback", async () => {
  for (const [name, command] of [
    ["importBitwarden", "import_bitwarden_file"],
    ["importKeePassXml", "import_keepass_xml_file"],
    ["importOnePux", "import_1pux_file"],
    ["importOnePif", "import_1pif_file"],
  ]) {
    for (const action of ["current", "switch", "supersede", "replace"]) {
      const f = fixture();
      const fallback = respond;
      let reject;
      respond = (called, args) =>
        called === command
          ? new Promise((_resolve, refuse) => {
              reject = refuse;
            })
          : fallback(called, args);
      const pending = f.runNative(name);
      await until(() => reject);
      if (action !== "current") f.invalidate(action);
      reject(new Error("synthetic-sensitive-native-detail"));
      await pending;
      assert.equal(f.notices.length, action === "current" ? 1 : 0, name + ":" + action);
      assert(f.notices.every((notice) => !notice.message.includes("synthetic-sensitive")));
      assert.equal(f.context.importStatus, null);
    }
  }
});

test("old native finally cannot clear a newer owner's processing status or busy flag", async () => {
  const f = fixture();
  let releaseOld,
    releaseNew,
    imports = 0;
  const fallback = respond;
  respond = (command, args) =>
    command === "import_1pux_file"
      ? new Promise((resolve) => {
          if (++imports === 1) releaseOld = resolve;
          else releaseNew = resolve;
        })
      : fallback(command, args);
  const old = f.runNative("importOnePux");
  await until(() => releaseOld);
  const oldId = f.context.importStatus.owner.id;
  const current = f.runNative("importOnePux");
  await until(() => releaseNew);
  const newId = f.context.importStatus.owner.id;
  assert.notEqual(oldId, newId);
  releaseOld({ state: f.state, counts: { items: 1, unreferencedFiles: 0 } });
  await old;
  assert.equal(f.context.importStatus.owner.id, newId);
  assert.deepEqual(f.busy, [true, true]);
  assert.equal(f.notices.length, 0);
  releaseNew({ state: f.state, counts: { items: 1, unreferencedFiles: 0 } });
  await current;
  assert.equal(f.context.importStatus, null);
  assert.deepEqual(f.busy, [true, true, false]);
  assert.equal(f.notices.length, 1);
});

test("actual page status setter and effect reject stale epoch/view/operation and preserve a newer ID", () => {
  for (const action of ["switch", "supersede", "replace"]) {
    const f = fixture();
    const old = {
      id: Symbol(),
      view: f.sessionView.capture(),
      operation: f.operations.begin(),
      epoch: vault.getSessionEpoch("owner"),
    };
    f.context.setCurrentImportStatus(old, "processing");
    assert.equal(f.context.importStatus.owner.id, old.id);
    f.invalidate(action);
    f.context.invalidateCurrentImportStatus();
    assert.equal(f.context.importStatus, null);
    f.context.setCurrentImportStatus(old, "processing");
    assert.equal(f.context.importStatus, null);
    const current = {
      id: Symbol(),
      view: f.sessionView.capture(),
      operation: f.operations.begin(),
      epoch: vault.getSessionEpoch("owner"),
    };
    f.context.setCurrentImportStatus(current, "processing");
    f.context.setCurrentImportStatus(old, null);
    assert.equal(f.context.importStatus.owner.id, current.id);
    f.context.setCurrentImportStatus(current, null);
    assert.equal(f.context.importStatus, null);
  }
});

test("interactive text source preparation suspends status then resumes the same owner only when accepted", async () => {
  for (const accepted of [true, false]) {
    const f = fixture();
    let release;
    let parses = 0;
    const pending = io.importTextFile(f.host, f.sessionView.capture(), null, {
      filters: [{ name: "synthetic CSV", extensions: ["csv"] }],
      prepare: async (text, current) => {
        assert.equal(text, "synthetic-text");
        assert.equal(f.context.importStatus, null);
        assert.equal(current(), true);
        return await new Promise((resolve) => {
          release = resolve;
        });
      },
      parse: () => {
        parses++;
        return [row];
      },
      emptyMessage: "synthetic empty",
    });
    await until(() => typeof release === "function");
    assert.deepEqual(phases(f), ["reading"]);
    assert.equal(f.context.importStatus, null);
    assert.deepEqual(f.busy, [true]);
    assert.equal(mutations().length, 0);
    release(accepted);
    await pending;
    assert.equal(parses, accepted ? 1 : 0);
    assert.equal(mutations().length, accepted ? 1 : 0);
    assert.deepEqual(
      phases(f),
      accepted ? ["reading", "parsing", "groups", "applying"] : ["reading"],
    );
    assert.equal(new Set(f.events.map((event) => event.owner.id)).size, 1);
    assert.equal(f.context.importStatus, null);
    assert.deepEqual(f.busy, [true, false]);
    assert.equal(f.notices.length, accepted ? 1 : 0);
  }
});

test("a retired source preparation cannot parse, publish or clear a newer activity", async () => {
  for (const change of ["switch", "supersede", "replace"]) {
    const f = fixture();
    let release;
    let current;
    let parses = 0;
    const pending = io.importTextFile(f.host, f.sessionView.capture(), null, {
      filters: [{ name: "synthetic CSV", extensions: ["csv"] }],
      prepare: (_text, valid) => {
        current = valid;
        return new Promise((resolve) => {
          release = resolve;
        });
      },
      parse: () => {
        parses++;
        return [row];
      },
      emptyMessage: "synthetic empty",
    });
    await until(() => typeof release === "function");
    f.invalidate(change);
    assert.equal(current(), false);
    const newOwner = {
      id: Symbol("new-import"),
      view: f.sessionView.capture(),
      epoch: vault.getSessionEpoch("owner"),
      operation: f.operations.begin(),
    };
    f.host.setImportStatus(newOwner, "processing");
    release(true);
    await pending;
    assert.equal(parses, 0);
    assert.equal(mutations().length, 0);
    assert.equal(f.context.importStatus.owner.id, newOwner.id);
    assert.equal(f.notices.length, 0);
    assert.deepEqual(f.busy, [true]);
  }
});
