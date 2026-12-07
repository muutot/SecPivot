import assert from "node:assert/strict";
import { register } from "node:module";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.localStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
globalThis.window = globalThis;
const sessions = new Map(),
  calls = [],
  pending = [];
const configurationWrites = [];
let active,
  sequence = 0;
const token = "12345678-1234-4234-8234-123456789abc";
const snapshot = (id, revision = 1) => ({
  path: `C:/synthetic/${id}.kdbx`,
  fileName: `${id}.kdbx`,
  revision,
  dirty: revision > 1,
  readOnly: false,
  root: { uuid: "root", name: "", children: [], entries: [] },
});
globalThis.__TAURI_INTERNALS__ = {
  invoke(command, args = {}) {
    if (command === "set_config") {
      assert.deepEqual(Object.keys(args), ["config"]);
      assert.ok(args.config && typeof args.config === "object" && !Array.isArray(args.config));
      const config = structuredClone(args.config);
      configurationWrites.push({ command, config });
      return Promise.resolve(structuredClone(config));
    }
    calls.push({ command, args });
    switch (command) {
      case "open_vault": {
        active = `group-import-${++sequence}`;
        const state = snapshot(active);
        sessions.set(active, state);
        return Promise.resolve({ sessionId: active, state });
      }
      case "close_all_vaults":
        sessions.clear();
        active = undefined;
        return Promise.resolve();
      case "list_sessions":
        return Promise.resolve(
          [...sessions.keys()]
            .sort((a, b) => Number(b === active) - Number(a === active))
            .map((id) => ({
              sessionId: id,
              path: sessions.get(id).path,
              fileName: sessions.get(id).fileName,
              dirty: false,
            })),
        );
      case "get_vault_state":
        return Promise.resolve(sessions.get(args.sessionId) ?? null);
      case "set_active_session":
        active = args.sessionId;
        return Promise.resolve(sessions.get(active));
      case "clear_saved_credential":
        return Promise.resolve();
      case "entry_quick_edit_offer":
      case "import_entries_with_group_paths":
        return new Promise((resolve, reject) => pending.push({ command, args, resolve, reject }));
      default:
        return Promise.reject(new Error(`Unexpected synthetic command: ${command}`));
    }
  },
};
const { vault } = await import("../src/lib/services/vault.ts");
const io = await import("../src/lib/services/io.ts");
const { SessionViewGuard, LatestOperationGuard } =
  await import("../src/lib/utils/session-state.ts");
const page = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8").match(
  /<script lang="ts">([\s\S]*?)<\/script>/,
)[1];
const ast = ts.createSourceFile("page.ts", page, ts.ScriptTarget.Latest, true);
const declaration = ast.statements
  .filter(ts.isVariableStatement)
  .flatMap((node) => [...node.declarationList.declarations])
  .find((node) => node.name.getText(ast) === "ioHost");
assert(declaration && ts.isObjectLiteralExpression(declaration.initializer));
const property = declaration.initializer.properties.find(
  (node) => node.name?.getText(ast) === "importGroupPaths",
);
assert(property && ts.isPropertyAssignment(property), "complete actual Page group-import callback");
const js = ts.transpileModule(
  `const callback = ${property.initializer.getText(ast)}; globalThis.callback = callback;`,
  { compilerOptions: { target: ts.ScriptTarget.ES2022 } },
).outputText;
const context = { isTauriRuntime: () => true, vault };
runInNewContext(js, context);

async function fixture() {
  await vault.closeAll();
  await vault.open("C:/synthetic/open.kdbx", "synthetic-master");
  calls.length = 0;
  pending.length = 0;
  return vault.getActiveSessionId();
}
async function waiting(command) {
  for (let n = 0; n < 100; n++) {
    const item = pending.find((item) => item.command === command && !item.used);
    if (item) {
      item.used = true;
      return item;
    }
    await new Promise((resolve) => setImmediate(resolve));
  }
  assert.fail(`Missing bounded synthetic ${command}`);
}
const row = () => ({
  groupParts: [" Padded ", "Child/Name"],
  entry: {
    groupUuid: "root",
    title: "Synthetic",
    username: " user ",
    password: " synthetic-secret ",
    url: "",
    notes: "",
    favorite: true,
    qualityCheck: false,
    customFields: [{ name: "Source", value: "synthetic-archive", protected: true }],
    attachments: [],
  },
});

test("actual Page callback and real service copy the complete group/entry wire before awaiting", async () => {
  const id = await fixture();
  const inputs = [row()];
  const operation = context.callback(id, inputs, 1, () => true);
  const offer = await waiting("entry_quick_edit_offer");
  assert.equal(offer.args.sessionId, id);
  assert.equal(offer.args.expectedRevision, 1);
  inputs[0].groupParts[0] = "changed";
  inputs[0].entry.password = "changed";
  inputs[0].entry.customFields[0].value = "changed";
  offer.resolve({ token, revision: 1 });
  const batch = await waiting("import_entries_with_group_paths");
  assert.equal(batch.args.sessionId, id);
  assert.equal(batch.args.expectedRevision, 1);
  assert.equal(batch.args.token, token);
  assert.deepEqual(batch.args.inputs, [row()]);
  const result = snapshot(id, 2);
  result.root.children.push({ uuid: "created", name: " Padded ", children: [], entries: [] });
  batch.resolve(result);
  await operation;
  assert.equal(vault.get().revision, 2);
  assert.equal(vault.get().root.children[0].name, " Padded ");
  assert.deepEqual(
    calls.map((call) => call.command),
    ["entry_quick_edit_offer", "import_entries_with_group_paths"],
  );
});

test("canceled ownership and malformed offers never dispatch a group or entry mutation", async () => {
  for (const mode of ["cancel", "revision", "token"]) {
    const id = await fixture();
    let current = true;
    const operation = context.callback(id, [row()], 1, () => current);
    const rejected = assert.rejects(operation, /IMPORT_CANCELLED/);
    const offer = await waiting("entry_quick_edit_offer");
    if (mode === "cancel") current = false;
    offer.resolve({
      revision: mode === "revision" ? 2 : 1,
      token: mode === "token" ? "bad" : token,
    });
    await rejected;
    assert.deepEqual(
      calls.map((call) => call.command),
      ["entry_quick_edit_offer"],
    );
    assert.equal(vault.get().revision, 1);
    assert.equal(vault.get().root.children.length, 0);
  }
});

test("failed native batch and late closed-source completion never publish a partial group state", async () => {
  for (const mode of ["failure", "close"]) {
    const id = await fixture();
    const operation = context.callback(id, [row()], 1, () => true);
    const rejected = assert.rejects(operation);
    (await waiting("entry_quick_edit_offer")).resolve({ token, revision: 1 });
    const batch = await waiting("import_entries_with_group_paths");
    if (mode === "failure") batch.reject(new Error("synthetic native refusal"));
    else {
      await vault.closeAll();
      batch.resolve(snapshot(id, 2));
    }
    await rejected;
    if (mode === "failure") {
      assert.equal(vault.get().revision, 1);
      assert.equal(vault.get().root.children.length, 0);
    } else assert.equal(vault.get(), null);
    assert.equal(calls.filter((call) => call.command === "add_group").length, 0);
  }
});

test("real CSV parser, IO and Page callback submit exact LastPass paths in one mutation", async () => {
  const id = await fixture();
  const sessionView = new SessionViewGuard();
  sessionView.activate(id);
  const notices = [];
  const rows = io.csvToImportEntries(
    "url,username,password,extra,name,grouping\nhttps://example.test,user,synthetic,,One, Padded \\Child/Name\nhttps://other.test,user,synthetic,,Two, Padded \\Child/Name\n",
  );
  const operation = io.importEntries(
    {
      sessionView,
      operations: new LatestOperationGuard(),
      setBusy: () => {},
      currentState: () => vault.get(),
      notify: (message) => notices.push(message),
      importGroupPaths: context.callback,
    },
    rows,
    sessionView.capture(),
    null,
  );
  (await waiting("entry_quick_edit_offer")).resolve({ token, revision: 1 });
  const batch = await waiting("import_entries_with_group_paths");
  assert.deepEqual(
    batch.args.inputs.map((row) => row.groupParts),
    [
      [" Padded ", "Child/Name"],
      [" Padded ", "Child/Name"],
    ],
  );
  assert.deepEqual(
    batch.args.inputs.map((row) => row.entry.title),
    ["One", "Two"],
  );
  assert.ok(batch.args.inputs.every((row) => row.entry.groupUuid === "root"));
  batch.resolve(snapshot(id, 2));
  await operation;
  assert.equal(notices.length, 1);
  assert.equal(
    calls.filter((call) => call.command === "import_entries_with_group_paths").length,
    1,
  );
  assert.equal(
    calls.filter((call) => call.command === "add_group" || call.command === "import_entries")
      .length,
    0,
  );
});

test("browser Page keeps the existing local group resolver without a native callback", () => {
  const browser = { isTauriRuntime: () => false, vault };
  runInNewContext(js, browser);
  assert.equal(browser.callback, undefined);
});
