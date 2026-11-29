import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { databaseSaveDefaultPath } = await import("../src/lib/utils/database-save-path.ts");
const { SessionViewGuard, awaitCurrentView } = await import("../src/lib/utils/session-state.ts");
const { t } = await import("../src/lib/i18n/index.ts");
function compile(path, names) {
  const source = readFileSync(new URL(path, import.meta.url), "utf8");
  const script = source.match(/<script lang="ts">([\s\S]*?)<\/script>/)[1];
  const ast = ts.createSourceFile(path, script, ts.ScriptTarget.Latest, true);
  return ts.transpileModule(
    names
      .map((name) => {
        const node = ast.statements.find(
          (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
        );
        assert(node, "complete current " + name);
        return node.getText(ast);
      })
      .join("\n"),
    { compilerOptions: { target: ts.ScriptTarget.ES2022 } },
  ).outputText;
}
const saveAsBody = compile("../src/routes/+page.svelte", ["handleSaveAs"]);
const createBodies = compile("../src/lib/components/VaultWelcome.svelte", [
  "pickCreatePath",
  "confirmCreate",
]);
function fixture(directory, android = false, native = true) {
  const dialogs = [],
    documents = [],
    saves = [],
    creates = [],
    notices = [];
  const sessionView = new SessionViewGuard();
  sessionView.activate("synthetic-owner");
  const settings = {
    database: {
      fileSaveAsDirectory: directory,
      fileExtension: "kdbx",
      kdf: "Aes",
      cipher: "Aes256",
      compression: "None",
    },
    general: { language: "en", recentFileNames: { "synthetic-source.kdbx": "friendly.old" } },
    security: { repeatPasswordOnlyWhenHidden: false },
  };
  const response = {
    save: async () => "synthetic-selected.kdbx",
    document: async () => ({
      uri: "content://synthetic/new",
      name: "provider-name.kdbx",
      persisted: false,
    }),
  };
  const context = {
    currentVault: { path: "synthetic-source.kdbx", fileName: "source.kdbx" },
    settings,
    sessionView,
    get: (value) => value,
    appSettings: settings,
    isAndroid: () => android,
    isTauriRuntime: () => native,
    t,
    databaseSaveDefaultPath,
    awaitCurrentView,
    save: (options) => {
      dialogs.push(options);
      return response.save();
    },
    createDocument: (name) => {
      documents.push(name);
      return response.document();
    },
    flash: (message) => notices.push(message),
    vault: {
      callInSession: async (id, action) => {
        assert.equal(id, "synthetic-owner");
        return action();
      },
      saveAs: async (path, options) => saves.push({ path, options }),
      create: async (params, options) => creates.push({ path: params.path, options }),
    },
    path: "",
    pendingName: null,
    pendingPersistable: undefined,
    password: "",
    confirm: "",
    showPassword: false,
    keyfilePath: "synthetic-keyfile",
    passwordRepeatMatches: () => true,
    rememberCredential: () =>
      assert.fail("synthetic keyfile creation must not remember credentials"),
    modal: "create",
    error: "",
    busy: false,
    lang: "en",
    onopened: () => notices.push("opened"),
  };
  runInNewContext(saveAsBody + createBodies, context);
  return { context, settings, sessionView, response, dialogs, documents, saves, creates, notices };
}

test("actual Save As joins the native directory hint while preserving the picked destination", async () => {
  for (const [directory, expected] of [
    ["", "friendly.kdbx"],
    ["C:\\synthetic vaults", "C:\\synthetic vaults\\friendly.kdbx"],
    ["\\\\synthetic-server\\share", "\\\\synthetic-server\\share\\friendly.kdbx"],
    ["/synthetic/vaults", "/synthetic/vaults/friendly.kdbx"],
  ]) {
    const f = fixture(directory);
    await f.context.handleSaveAs();
    assert.equal(f.dialogs[0].defaultPath, expected);
    assert.deepEqual(Array.from(f.dialogs[0].filters[0].extensions), ["kdbx"]);
    assert.equal(f.saves[0].path, "synthetic-selected.kdbx");
    assert.equal(f.documents.length, 0);
  }
});

test("actual Save As cancellation and replaced views cannot persist an old selection", async () => {
  const cancelled = fixture("C:\\synthetic vaults");
  cancelled.response.save = async () => null;
  await cancelled.context.handleSaveAs();
  assert.equal(cancelled.saves.length, 0);
  assert.equal(cancelled.notices.length, 0);
  const stale = fixture("C:\\synthetic vaults");
  let release;
  stale.response.save = () =>
    new Promise((resolve) => {
      release = resolve;
    });
  const pending = stale.context.handleSaveAs();
  stale.sessionView.activate("another");
  stale.sessionView.activate("synthetic-owner");
  release("synthetic-obsolete.kdbx");
  await pending;
  assert.equal(stale.saves.length, 0);
  assert.equal(stale.notices.length, 0);
});

test("actual Android Save As uses SAF name and persistence metadata without the desktop hint", async () => {
  const f = fixture("C:\\synthetic vaults", true);
  await f.context.handleSaveAs();
  assert.deepEqual(f.documents, ["friendly.kdbx"]);
  assert.equal(f.dialogs.length, 0);
  assert.equal(f.saves[0].path, "content://synthetic/new");
  assert.equal(f.saves[0].options.name, "provider-name.kdbx");
  assert.equal(f.saves[0].options.persistable, false);
  const browser = fixture("C:\\synthetic vaults", false, false);
  await browser.context.handleSaveAs();
  assert.equal(browser.dialogs.length, 0);
  assert.equal(browser.saves.length, 0);
  assert.equal(browser.notices.length, 1);
});

test("both actual creation picker paths use the hint and preserve explicit selected paths", async () => {
  for (const name of ["pickCreatePath", "confirmCreate"]) {
    const f = fixture("C:\\synthetic vaults");
    await f.context[name]();
    assert.equal(f.dialogs[0].defaultPath, "C:\\synthetic vaults\\new-vault.kdbx");
    if (name === "pickCreatePath") {
      assert.equal(f.context.path, "synthetic-selected.kdbx");
      assert.equal(f.creates.length, 0);
    } else {
      assert.equal(f.creates[0].path, "synthetic-selected.kdbx");
      assert.equal(f.context.busy, false);
    }
  }
  const selected = fixture("C:\\synthetic vaults");
  selected.context.path = "synthetic-explicit.kdbx";
  await selected.context.confirmCreate();
  assert.equal(selected.dialogs.length, 0);
  assert.equal(selected.creates[0].path, "synthetic-explicit.kdbx");
});

test("actual creation cancellation and SAF branches retain separate destination contracts", async () => {
  const cancelled = fixture("C:\\synthetic vaults");
  cancelled.response.save = async () => null;
  await cancelled.context.confirmCreate();
  assert.equal(cancelled.creates.length, 0);
  assert.equal(cancelled.context.busy, false);
  for (const name of ["pickCreatePath", "confirmCreate"]) {
    const f = fixture("C:\\synthetic vaults", true);
    await f.context[name]();
    assert.deepEqual(f.documents, ["new-vault.kdbx"]);
    assert.equal(f.dialogs.length, 0);
    if (name === "pickCreatePath") {
      assert.equal(f.context.path, "content://synthetic/new");
      assert.equal(f.context.pendingPersistable, false);
    } else {
      assert.equal(f.creates[0].path, "content://synthetic/new");
      assert.equal(f.creates[0].options.persistable, false);
    }
  }
});
