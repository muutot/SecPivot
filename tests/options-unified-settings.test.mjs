import assert from "node:assert/strict";
import { register } from "node:module";
import { after, test } from "node:test";
import { get } from "svelte/store";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
let saved, loaded;
let nativeLoads = 0;
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    if (command === "set_config") {
      saved = structuredClone(args.config);
      return saved;
    }
    if (command === "get_config") {
      nativeLoads++;
      return structuredClone(loaded ?? saved);
    }
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    throw new Error("Unexpected synthetic command " + command);
  },
};
const { appSettings, normalizeSettings, DEFAULT_APP_SETTINGS } =
  await import("../src/lib/services/settings.ts");
const stores = [appSettings];
let fixtureSequence = 0;
async function loadedStore(config) {
  loaded = structuredClone(config);
  const { appSettings: isolated } = await import(
    `../src/lib/services/settings.ts?unified-fixture=${++fixtureSequence}`
  );
  stores.push(isolated);
  const before = nativeLoads;
  await isolated.initialize();
  assert.equal(nativeLoads, before + 1, "each isolated fixture loads actual native settings");
  return isolated;
}
after(() => stores.forEach((store) => store.destroy()));
const fields = [
  ["general", "minimizeAfterAutoType", false],
  ["general", "dropToBackAfterClipboardCopy", false],
  ["general", "minimizeAfterClipboardCopy", false],
  ["general", "optimizeForScreenReader", false],
  ["general", "showDbOpenUnkVerDialog", true],
  ["general", "showCmdUriConfirmDialog", true],
  ["integration", "autoTypeAdjustKeyboardLayout", true],
  ["database", "exportPostOpen", false],
  ["database", "exportPostShow", false],
  ["security", "lockOnWindowMinimize", false],
];
const methods = {
  general: "updateGeneral",
  integration: "updateIntegration",
  database: "updateDatabase",
  security: "updateSecurity",
};

test("password-reference setting has strict true defaults and preserves explicit fallback policy", () => {
  assert.equal(DEFAULT_APP_SETTINGS.general.showRefPPlhConfirmDialog, true);
  assert.equal(normalizeSettings({}).general.showRefPPlhConfirmDialog, true);
  for (const value of [undefined, null, "true", "false", 0, 1, [], {}]) {
    assert.equal(
      normalizeSettings({ general: { showRefPPlhConfirmDialog: value } }).general
        .showRefPPlhConfirmDialog,
      true,
    );
    const fallback = structuredClone(DEFAULT_APP_SETTINGS);
    fallback.general.showRefPPlhConfirmDialog = false;
    assert.equal(
      normalizeSettings({ general: { showRefPPlhConfirmDialog: value } }, fallback).general
        .showRefPPlhConfirmDialog,
      false,
    );
  }
  for (const value of [false, true])
    assert.equal(
      normalizeSettings({ general: { showRefPPlhConfirmDialog: value } }).general
        .showRefPPlhConfirmDialog,
      value,
    );
});

test("actual password-reference setting saves and reloads both policies without credential-shaped data", async () => {
  for (const enabled of [false, true, false]) {
    appSettings.updateGeneral("showRefPPlhConfirmDialog", enabled);
    await appSettings.flush(true);
    assert.equal(saved.general.showRefPPlhConfirmDialog, enabled);
    const reloaded = await loadedStore(saved);
    assert.equal(get(reloaded).general.showRefPPlhConfirmDialog, enabled);
    assert.equal(typeof saved.general.showRefPPlhConfirmDialog, "boolean");
    assert(
      !Object.keys(saved.general).some((key) =>
        /passwordReferenceUsed|referenceExpression|referencePassword/i.test(key),
      ),
    );
  }
});

test("legacy settings retain independent conservative defaults for the complete 61–84 batch", () => {
  for (const [section, key, expected] of fields) {
    assert.equal(DEFAULT_APP_SETTINGS[section][key], expected, section + "." + key);
    assert.equal(normalizeSettings({})[section][key], expected);
    for (const invalid of [undefined, null, "true", "false", 0, 1, [], {}]) {
      assert.equal(normalizeSettings({ [section]: { [key]: invalid } })[section][key], expected);
    }
    for (const boolean of [false, true])
      assert.equal(normalizeSettings({ [section]: { [key]: boolean } })[section][key], boolean);
  }
});

test("actual settings writes and native reload retain true/false combinations without changing neighboring policies", async () => {
  for (const pattern of [0, 1, 2, 3]) {
    for (const [index, [section, key]] of fields.entries())
      appSettings[methods[section]](
        key,
        pattern === 1 || (pattern === 2 && index % 2 === 0) || (pattern === 3 && index % 2 === 1),
      );
    await appSettings.flush(true);
    const persisted = structuredClone(saved);
    const reloaded = await loadedStore(persisted);
    for (const [index, [section, key]] of fields.entries()) {
      const expected =
        pattern === 1 || (pattern === 2 && index % 2 === 0) || (pattern === 3 && index % 2 === 1);
      assert.equal(persisted[section][key], expected);
      assert.equal(get(reloaded)[section][key], expected);
    }
    assert.equal(persisted.integration.autoTypeInterKeyDelay, -1);
    assert.equal(persisted.security.hidePasswordsMain, true);
  }
});

test("changing one saved policy does not synthesize another batch action", async () => {
  for (const [section, key, value] of fields) {
    const isolated = await loadedStore(DEFAULT_APP_SETTINGS);
    for (const [defaultSection, defaultKey, defaultValue] of fields)
      assert.equal(get(isolated)[defaultSection][defaultKey], defaultValue);
    isolated[methods[section]](key, !value);
    await isolated.flush(true);
    for (const [otherSection, otherKey, otherValue] of fields)
      assert.equal(
        saved[otherSection][otherKey],
        section === otherSection && key === otherKey ? !value : otherValue,
      );
  }
});
