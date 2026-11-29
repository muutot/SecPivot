import assert from "node:assert/strict";
import { register } from "node:module";
import { after, test } from "node:test";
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
const keys = [
  "focusResultsAfterQuickFind",
  "focusQuickFindOnRestore",
  "focusQuickFindOnUntray",
  "minimizeAfterOpeningDatabase",
  "startMinimizedAndLocked",
];
const project = (settings) => Object.fromEntries(keys.map((key) => [key, settings.general[key]]));

test("window/search defaults and malformed values use independent strict boolean fallbacks", () => {
  const disabled = Object.fromEntries(keys.map((key) => [key, false]));
  assert.deepEqual(project(DEFAULT_APP_SETTINGS), disabled);
  for (const input of [{}, { general: {} }, { general: null }]) {
    assert.deepEqual(project(normalizeSettings(input)), disabled);
  }
  const fallback = structuredClone(DEFAULT_APP_SETTINGS);
  for (const key of keys) fallback.general[key] = true;
  for (const malformed of [null, 0, 1, "false", "true", [], {}]) {
    const general = Object.fromEntries(keys.map((key) => [key, malformed]));
    general.focusQuickFindOnUntray = false;
    const expected = Object.fromEntries(keys.map((key) => [key, key !== "focusQuickFindOnUntray"]));
    assert.deepEqual(project(normalizeSettings({ general }, fallback)), expected);
  }
});

test("all thirty-two options combinations survive actual settings writes and reload", async () => {
  appSettings.updateGeneral("language", "en");
  appSettings.updateSecurity("minimizeAfterLocking", true);
  for (let mask = 0; mask < 32; mask++) {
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
