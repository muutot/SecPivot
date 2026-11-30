import assert from "node:assert/strict";
import { register, createRequire } from "node:module";
import { after, test } from "node:test";
import { readFileSync } from "node:fs";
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
const keys = ["traySingleClickDefault", "trayGrayIcon", "trayShowOnlyIfTrayed"];
const project = (settings) => Object.fromEntries(keys.map((key) => [key, settings.general[key]]));

test("tray preference defaults and malformed values use independent strict boolean fallbacks", () => {
  const disabled = Object.fromEntries(keys.map((key) => [key, false]));
  assert.deepEqual(project(DEFAULT_APP_SETTINGS), disabled);
  for (const input of [{}, { general: {} }, { general: null }]) {
    assert.deepEqual(project(normalizeSettings(input)), disabled);
  }
  const fallback = structuredClone(DEFAULT_APP_SETTINGS);
  for (const key of keys) fallback.general[key] = true;
  for (const malformed of [null, 0, 1, "false", "true", [], {}]) {
    const general = Object.fromEntries(keys.map((key) => [key, malformed]));
    general.trayShowOnlyIfTrayed = false;
    const expected = Object.fromEntries(keys.map((key) => [key, key !== "trayShowOnlyIfTrayed"]));
    assert.deepEqual(project(normalizeSettings({ general }, fallback)), expected);
  }
});

test("all eight options combinations survive actual settings writes and reload", async () => {
  appSettings.updateGeneral("language", "en");
  appSettings.updateSecurity("minimizeAfterLocking", true);
  for (let mask = 0; mask < 8; mask++) {
    const expected = Object.fromEntries(
      keys.map((key, index) => [key, Boolean(mask & (1 << index))]),
    );
    for (const key of keys) appSettings.updateGeneral(key, expected[key]);
    await appSettings.flush(true);
    assert.deepEqual(project(persisted), expected);
    await appSettings.initialize();
    assert.deepEqual(project(get(appSettings)), expected);
    assert.equal(get(appSettings).general.language, "en");
    assert.equal(get(appSettings).security.minimizeAfterLocking, true);
  }
});

test("actual tray capability effect rejects browser/mobile/failure and late unmounted replies", async () => {
  const ts = createRequire(import.meta.url)("typescript");
  const panel = readFileSync("src/lib/components/settings/AppearanceSettingsPanel.svelte", "utf8");
  const script = panel.match(/<script lang="ts">([\s\S]*?)<\/script>/)[1];
  const source = ts.createSourceFile("tray-panel.ts", script, ts.ScriptTarget.Latest, true);
  const effect = source.statements.find(
    (node) =>
      ts.isExpressionStatement(node) &&
      node.getText(source).includes('invoke<boolean>("tray_preferences_supported")'),
  );
  assert(effect, "complete current capability effect");
  const harness = (native, mobile) => {
    let cleanup;
    const requests = [];
    const context = {
      copyWindowSupported: false,
      trayPreferencesSupported: false,
      isTauriRuntime: () => native,
      isMobile: () => mobile,
      $effect: (fn) => {
        cleanup = fn();
      },
      invoke: (command) =>
        new Promise((resolve, reject) => requests.push({ command, resolve, reject })),
    };
    runInNewContext(ts.transpile(effect.getText(source)), context);
    return { context, requests, dispose: () => cleanup() };
  };
  for (const [native, mobile] of [
    [false, false],
    [true, true],
  ]) {
    const h = harness(native, mobile);
    assert.deepEqual(h.requests, []);
    assert.equal(h.context.trayPreferencesSupported, false);
    h.dispose();
  }
  const h = harness(true, false);
  assert.deepEqual(
    h.requests.map((x) => x.command),
    ["copy_window_action_supported", "tray_preferences_supported"],
  );
  for (const x of h.requests) x.resolve(true);
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(h.context.trayPreferencesSupported, true);
  h.dispose();
  const late = harness(true, false);
  late.dispose();
  for (const x of late.requests) x.resolve(true);
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(late.context.trayPreferencesSupported, false);
  const failed = harness(true, false);
  for (const x of failed.requests) x.reject(new Error("synthetic capability refusal"));
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(failed.context.trayPreferencesSupported, false);
  failed.dispose();
  for (const key of keys) {
    assert(panel.includes("checked={general." + key + "}"));
    assert(panel.includes('change("' + key + '", checked)'));
  }
  assert.equal((panel.match(/disabled=\{!trayPreferencesSupported\}/g) || []).length, 3);
});
