import assert from "node:assert/strict";
import { register, createRequire } from "node:module";
import { after, test } from "node:test";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import { get } from "svelte/store";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
let persisted = {};
const calls = [];
const state = {
  revision: 0,
  path: "synthetic.kdbx",
  fileName: "synthetic.kdbx",
  dirty: false,
  readOnly: false,
  root: { uuid: "root", name: "Root", children: [], entries: [] },
  customIcons: {},
};
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args = {}) => {
    calls.push({ command, args });
    if (command === "set_config") return (persisted = structuredClone(args.config));
    if (command === "get_config") return structuredClone(persisted);
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    if (command === "open_vault") return { sessionId: "owner", state };
    if (command === "list_sessions")
      return [{ sessionId: "owner", path: state.path, fileName: state.fileName, dirty: false }];
    if (command === "auto_type") return { state: null, status: "completed" };
    throw new Error("Unexpected synthetic command " + command);
  },
};
const { appSettings, normalizeSettings, DEFAULT_APP_SETTINGS } =
  await import("../src/lib/services/settings.ts");
const { vault } = await import("../src/lib/services/vault.ts");
const { effectiveShortcuts, dispatchShortcut } = await import("../src/lib/services/keyboard.ts");
after(() => appSettings.destroy());
const ts = createRequire(import.meta.url)("typescript");
function functions(file, names, context) {
  const script = readFileSync(file, "utf8").match(/<script lang="ts">([\s\S]*?)<\/script>/)[1];
  const ast = ts.createSourceFile("component.ts", script, ts.ScriptTarget.Latest, true);
  const declarations = names
    .map((name) => {
      const node = ast.statements.find(
        (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
      );
      assert.ok(node, name);
      return node.getText(ast);
    })
    .join("\n");
  runInNewContext(
    ts.transpileModule(declarations, { compilerOptions: { target: ts.ScriptTarget.ES2022 } })
      .outputText,
    context,
  );
}

test("two global bindings normalize independently and survive actual settings write, reload and removal", async () => {
  const keys = ["autoTypePasswordGlobal", "autoTypeSelectedGlobal"];
  for (const key of keys) {
    assert.equal(DEFAULT_APP_SETTINGS.keyboard[key], "");
    for (const value of [null, 0, false, {}, []])
      assert.equal(normalizeSettings({ keyboard: { [key]: value } }).keyboard[key], "");
    assert.equal(
      normalizeSettings({ keyboard: { [key]: " Ctrl+Alt+A " } }).keyboard[key],
      "Ctrl+Alt+A",
    );
  }
  for (const values of [
    ["Ctrl+Alt+Shift+A", "Ctrl+Alt+S"],
    ["", "Ctrl+Alt+S"],
    ["", ""],
  ]) {
    keys.forEach((key, index) => appSettings.updateKeyboard(key, values[index]));
    await appSettings.flush(true);
    await appSettings.initialize();
    keys.forEach((key, index) => {
      assert.equal(persisted.keyboard[key], values[index]);
      assert.equal(get(appSettings).keyboard[key], values[index]);
    });
  }
});

test("actual vault service carries optional sequence, native request id and explicit session owner", async () => {
  await vault.open("synthetic.kdbx", "synthetic-master");
  for (const [sequence, requestId] of [
    [undefined, undefined],
    ["{PASSWORD}", undefined],
    [undefined, "native-token"],
  ]) {
    await vault.callInSession("parked-owner", () =>
      vault.autoType("synthetic-entry", sequence, requestId),
    );
    const call = calls.findLast((call) => call.command === "auto_type");
    assert.deepEqual(call.args, {
      uuid: "synthetic-entry",
      sequence,
      requestId,
      sessionId: "parked-owner",
    });
  }
});

test("actual selected-request consumer blocks foreign sessions, overlays, dialogs, busy state and ambiguous selections", () => {
  const entry = { uuid: "synthetic-entry" };
  function setup() {
    const dispatched = [];
    const context = {
      vault: { getActiveSessionId: () => "owner" },
      isTauriRuntime: () => true,
      isTcatoOverlay: false,
      currentVault: {},
      busy: false,
      $fileReloadApplying: false,
      isVaultClosePending: () => false,
      $activeContextMenu: null,
      isCommandSurfaceOpen: () => false,
      selection: { selectedEntry: entry, selectedUuids: new Set([entry.uuid]) },
      runAutoType: (...args) => dispatched.push(args),
    };
    functions("src/routes/+page.svelte", ["handleSelectedAutotypeRequest"], context);
    return { context, dispatched };
  }
  for (const guard of ["isTcatoOverlay", "busy", "$fileReloadApplying"]) {
    const { context, dispatched } = setup();
    context[guard] = true;
    context.handleSelectedAutotypeRequest({ sessionId: "owner", requestId: "token" });
    assert.equal(dispatched.length, 0);
  }
  for (const guard of ["isVaultClosePending", "isCommandSurfaceOpen"]) {
    const { context, dispatched } = setup();
    context[guard] = () => true;
    context.handleSelectedAutotypeRequest({ sessionId: "owner", requestId: "token" });
    assert.equal(dispatched.length, 0);
  }
  for (const change of [
    (c) => (c.currentVault = null),
    (c) => (c.$activeContextMenu = {}),
    (c) => (c.isTauriRuntime = () => false),
    (c) => (c.selection.selectedEntry = null),
    (c) => (c.selection.selectedUuids = new Set()),
    (c) => c.selection.selectedUuids.add("other"),
  ]) {
    const { context, dispatched } = setup();
    change(context);
    context.handleSelectedAutotypeRequest({ sessionId: "owner", requestId: "token" });
    assert.equal(dispatched.length, 0);
  }
  const { context, dispatched } = setup();
  context.handleSelectedAutotypeRequest({ sessionId: "foreign", requestId: "token" });
  assert.equal(dispatched.length, 0);
  context.handleSelectedAutotypeRequest({ sessionId: "owner", requestId: "token" });
  assert.deepEqual(dispatched, [[entry, undefined, "token"]]);
});

test("actual manual shortcut dispatch respects input/modal guards and single selection for both modes", () => {
  function setup() {
    const dispatched = [];
    const context = {
      $fileReloadApplying: false,
      isTcatoOverlay: false,
      currentVault: {},
      $activeContextMenu: null,
      busy: false,
      isCommandSurfaceOpen: () => false,
      effectiveShortcuts,
      dispatchShortcut,
      get: () => ({ keyboard: { shortcuts: { "autotype-password": "Ctrl+Alt+P" } } }),
      appSettings: {},
      selection: { selectedEntry: { uuid: "entry" }, selectedUuids: new Set(["entry"]) },
      AUTOTYPE_PASSWORD_SEQUENCE: "{PASSWORD}",
      locateSelectedInTree: () => assert.fail("unrelated shortcut must not dispatch"),
      runAutoType: (...args) => dispatched.push(args),
    };
    functions("src/routes/+page.svelte", ["handleShortcutKeydown"], context);
    return { context, dispatched };
  }
  const event = (password = false) => ({
    key: password ? "p" : "v",
    ctrlKey: true,
    altKey: password,
    shiftKey: false,
    metaKey: false,
    defaultPrevented: false,
    repeat: false,
    target: { tagName: "DIV", closest: () => null },
    preventDefault() {
      this.defaultPrevented = true;
    },
  });
  for (const password of [false, true]) {
    const { context, dispatched } = setup();
    context.handleShortcutKeydown(event(password));
    assert.equal(dispatched.length, 1);
    assert.equal(dispatched[0][1], password ? "{PASSWORD}" : undefined);
    for (const change of [
      (e) => (e.target.tagName = "INPUT"),
      (e) => (e.target.tagName = "TEXTAREA"),
      (e) => (e.target.tagName = "SELECT"),
      (e) => (e.target.isContentEditable = true),
      (e) => (e.repeat = true),
      (e) => (e.defaultPrevented = true),
    ]) {
      const { context, dispatched } = setup();
      const e = event(password);
      change(e);
      context.handleShortcutKeydown(e);
      assert.equal(dispatched.length, 0);
    }
    for (const change of [
      (c) => (c.busy = true),
      (c) => (c.isCommandSurfaceOpen = () => true),
      (c) => (c.$activeContextMenu = {}),
      (c) => c.selection.selectedUuids.add("other"),
    ]) {
      const { context, dispatched } = setup();
      change(context);
      context.handleShortcutKeydown(event(password));
      assert.equal(dispatched.length, 0);
    }
  }
  assert.equal(effectiveShortcuts({}).autotype, "Ctrl+V");
  assert.equal(effectiveShortcuts({})["autotype-password"], "");
});

test("actual runAutoType carries the captured owner and suppresses stale success and failure notices", async () => {
  for (const fails of [false, true]) {
    for (const stale of [false, true]) {
      let settle;
      const notices = [];
      const dispatched = [];
      const context = {
        sessionView: { capture: () => ({ sessionId: "owner" }), isCurrent: () => !stale },
        vault: {
          callInSession: (id, fn) => {
            assert.equal(id, "owner");
            return fn();
          },
          autoType: (...args) => {
            dispatched.push(args);
            return new Promise((resolve, reject) => {
              settle = fails ? () => reject(new Error("synthetic")) : resolve;
            });
          },
        },
        settings: { general: { language: "en" } },
        t: (_lang, key) => key,
        flash: (...args) => notices.push(args),
      };
      functions("src/routes/+page.svelte", ["runAutoType"], context);
      const pending = context.runAutoType({ uuid: "entry" }, undefined, "token");
      settle();
      await pending;
      assert.deepEqual(dispatched, [["entry", undefined, "token"]]);
      assert.equal(notices.length, stale ? 0 : 1);
    }
  }
});

test("actual recording handler routes each new global binding and Escape cancels without writing", () => {
  for (const [target, key] of [
    ["autoTypePassword", "autoTypePasswordGlobal"],
    ["autoTypeSelected", "autoTypeSelectedGlobal"],
  ]) {
    const writes = [];
    const context = {
      recordingTarget: target,
      stopRecording: () => {
        context.recordingTarget = "";
      },
      change: (...args) => writes.push(args),
      setBinding: () => assert.fail("global must use typed config"),
    };
    functions(
      "src/lib/components/settings/KeyboardSettingsPanel.svelte",
      ["onRecordingKey"],
      context,
    );
    const event = {
      key: "a",
      ctrlKey: true,
      altKey: true,
      shiftKey: true,
      metaKey: false,
      preventDefault() {},
      stopPropagation() {},
    };
    context.onRecordingKey(event);
    assert.deepEqual(writes, [[key, "Ctrl+Alt+Shift+A"]]);
    context.recordingTarget = target;
    context.onRecordingKey({ ...event, key: "Escape" });
    assert.equal(writes.length, 1);
  }
  const page = readFileSync("src/routes/+page.svelte", "utf8");
  assert.match(page, /listen<SelectedAutoTypeRequest>\(\s*"autotype-selected-request"/);
  assert.match(page, /unlistenSelectedAutotype\?\.then/);
  assert.match(page, /requestId=\{autotypePick\.requestId\}/);
  const native = readFileSync("src-tauri/src/lib.rs", "utf8");
  const config = readFileSync("src-tauri/src/commands/config.rs", "utf8");
  for (const source of [native, config]) {
    assert.match(source, /auto_type_password_global/);
    assert.match(source, /auto_type_selected_global/);
  }
});
