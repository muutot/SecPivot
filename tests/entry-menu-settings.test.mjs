import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register, createRequire } from "node:module";
import { after, test } from "node:test";
import { runInNewContext } from "node:vm";
import { get } from "svelte/store";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
let persisted = {};
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    if (command === "set_config") return (persisted = structuredClone(args.config));
    if (command === "get_config") return structuredClone(persisted);
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    throw new Error("Unexpected synthetic command " + command);
  },
};
const { appSettings, normalizeSettings, DEFAULT_APP_SETTINGS } =
  await import("../src/lib/services/settings.ts");
after(() => appSettings.destroy());

test("entry menu shortcut defaults empty, normalizes strictly and persists independently", async () => {
  assert.equal(DEFAULT_APP_SETTINGS.keyboard.entryMenuGlobal, "");
  for (const value of [undefined, null, false, 1, {}, []]) {
    assert.equal(
      normalizeSettings({ keyboard: { entryMenuGlobal: value } }).keyboard.entryMenuGlobal,
      "",
    );
  }
  const normalized = normalizeSettings({
    keyboard: {
      entryMenuGlobal: " Ctrl+Alt+M ",
      autoTypePasswordGlobal: "Ctrl+Alt+Shift+A",
      autoTypeSelectedGlobal: "Ctrl+Alt+S",
    },
  }).keyboard;
  assert.equal(normalized.entryMenuGlobal, "Ctrl+Alt+M");
  assert.equal(normalized.autoTypePasswordGlobal, "Ctrl+Alt+Shift+A");
  assert.equal(normalized.autoTypeSelectedGlobal, "Ctrl+Alt+S");
  appSettings.updateKeyboard("autoTypePasswordGlobal", "Ctrl+Alt+Shift+A");
  appSettings.updateKeyboard("autoTypeSelectedGlobal", "Ctrl+Alt+S");
  for (const binding of ["Ctrl+Alt+M", "Ctrl+Alt+Shift+M", ""]) {
    appSettings.updateKeyboard("entryMenuGlobal", binding);
    await appSettings.flush(true);
    await appSettings.initialize();
    assert.equal(persisted.keyboard.entryMenuGlobal, binding);
    assert.equal(get(appSettings).keyboard.entryMenuGlobal, binding);
    assert.equal(get(appSettings).keyboard.autoTypePasswordGlobal, "Ctrl+Alt+Shift+A");
    assert.equal(get(appSettings).keyboard.autoTypeSelectedGlobal, "Ctrl+Alt+S");
  }
});

test("actual recorder routes entry-menu globally and cancels modifier or Escape attempts correctly", () => {
  const ts = createRequire(import.meta.url)("typescript");
  const component = readFileSync(
    "src/lib/components/settings/KeyboardSettingsPanel.svelte",
    "utf8",
  );
  assert.equal(
    component.match(/\{#each extraGlobals\b/g)?.length,
    1,
    "the global password, selected-entry and menu cards each render only once",
  );
  const source = component.match(/<script lang="ts">([\s\S]*?)<\/script>/)[1];
  const ast = ts.createSourceFile("keyboard.ts", source, ts.ScriptTarget.Latest, true);
  const names = ["startRecording", "stopRecording", "onRecordingKey"];
  const functions = names
    .map((name) => {
      const node = ast.statements.find(
        (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
      );
      assert(node, name);
      return node.getText(ast);
    })
    .join("\n");
  const listeners = new Set();
  const changes = [];
  const context = {
    recordingTarget: "",
    recordingTimer: undefined,
    window: {
      addEventListener: (_, handler) => listeners.add(handler),
      removeEventListener: (_, handler) => listeners.delete(handler),
    },
    setTimeout: () => 17,
    clearTimeout: () => {},
    change: (...args) => changes.push(args),
    setBinding: () => assert.fail("global menu shortcut must not enter app shortcut overrides"),
  };
  runInNewContext(
    ts.transpileModule(functions, { compilerOptions: { target: ts.ScriptTarget.ES2022 } })
      .outputText,
    context,
  );
  const event = (key) => ({
    key,
    ctrlKey: true,
    altKey: true,
    shiftKey: false,
    metaKey: false,
    preventDefault() {},
    stopPropagation() {},
  });
  context.startRecording("entryMenu");
  context.onRecordingKey(event("Control"));
  assert.equal(context.recordingTarget, "entryMenu");
  assert.equal(changes.length, 0);
  context.onRecordingKey(event("Escape"));
  assert.equal(context.recordingTarget, "");
  assert.equal(listeners.size, 0);
  assert.equal(changes.length, 0);
  context.startRecording("entryMenu");
  context.onRecordingKey(event("m"));
  assert.deepEqual(changes, [["entryMenuGlobal", "Ctrl+Alt+M"]]);
  assert.equal(context.recordingTarget, "");
  assert.equal(listeners.size, 0);
});

test("native menu registration, workspace ownership and guarded dispatch remain integrated", () => {
  const native = readFileSync("src-tauri/src/lib.rs", "utf8");
  assert.match(native, /EntryMenu/);
  assert.match(native, /keyboard\.entry_menu_global/);
  assert.match(native, /EntryMenuState::default\(\)/);
  assert.match(native, /entry_menu::handle_event/);
  const menu = readFileSync("src-tauri/src/entry_menu.rs", "utf8");
  assert.match(menu, /uuid::Uuid::new_v4\(\)/);
  assert.match(menu, /Duration::from_secs\(120\)/);
  assert.match(menu, /Action::AutoType/);
  assert.match(menu, /Action::Username/);
  assert.match(menu, /Action::Password/);
  assert.match(menu, /close_with_save_admitted/);
  assert.match(
    menu,
    /matches!\(target\.action, Action::Password\) && config\.security\.lock_after_action/,
  );
  const perform = menu.match(/^async fn perform\([^]*?^}/m)?.[0];
  assert(perform, "the complete native action body remains integrated");
  assert.match(perform, /ReplaySession::new\(app\)/);
  assert.match(perform, /run_sequence_admitted_with_prompt_guard\(/);
  assert.match(perform, /let _activity = &activity/);
  assert.match(
    perform,
    /!action_activity_current\(&guarded_app, activity\.id\) \|\| !focus\.is_current\(\)/,
  );
  assert.match(
    perform,
    /entry_menu_origin_current\(\s*&active,\s*&target\.session_id,\s*target\.origin,\s*\)/,
  );
  assert.match(perform, /action_activity_current\(&prompt_app, prompt_activity\)/);
  assert.match(perform, /entry_menu_origin_current\(&active, &prompt_owner, prompt_origin\)/);
});
