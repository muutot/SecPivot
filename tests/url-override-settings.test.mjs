import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
import { get } from "svelte/store";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
globalThis.window = globalThis;
let persisted;
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    if (command === "set_config") {
      persisted = structuredClone(args.config);
      return structuredClone(persisted);
    }
    if (command === "get_config") return structuredClone(persisted);
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    throw new Error(`Unexpected command: ${command}`);
  },
};
const { appSettings, normalizeSettings, DEFAULT_APP_SETTINGS } =
  await import("../src/lib/services/settings.ts");

test("keyfile search preferences default to drive-root suggestions and preserve explicit choices", async () => {
  assert.equal(DEFAULT_APP_SETTINGS.integration.searchKeyFiles, true);
  assert.equal(DEFAULT_APP_SETTINGS.integration.searchKeyFilesOnRemovableMedia, false);
  for (const value of [null, 0, "true", {}]) {
    const normalized = normalizeSettings({
      integration: { searchKeyFiles: value, searchKeyFilesOnRemovableMedia: value },
    }).integration;
    assert.equal(normalized.searchKeyFiles, true);
    assert.equal(normalized.searchKeyFilesOnRemovableMedia, false);
  }
  for (const [enabled, removable] of [
    [true, true],
    [false, true],
    [false, false],
    [true, false],
  ]) {
    appSettings.updateIntegration("searchKeyFiles", enabled);
    appSettings.updateIntegration("searchKeyFilesOnRemovableMedia", removable);
    await appSettings.flush();
    await appSettings.initialize();
    assert.equal(get(appSettings).integration.searchKeyFiles, enabled);
    assert.equal(get(appSettings).integration.searchKeyFilesOnRemovableMedia, removable);
  }
});

test("legacy integration config loads an empty global template without changing rules", () => {
  const integration = {
    urlOverrideEnabled: false,
    builtInOverridesEnabled: 8,
    customOverrides: [{ enabled: true, scheme: "ssh", urlOverride: "cmd://client {BASE}" }],
  };
  assert.deepEqual(normalizeSettings({ integration }, DEFAULT_APP_SETTINGS).integration, {
    ...integration,
    autoTypeInterKeyDelay: -1,
    autoTypeAdjustKeyboardLayout: true,
    autoTypeSafety: DEFAULT_APP_SETTINGS.integration.autoTypeSafety,
    autoTypeMatching: DEFAULT_APP_SETTINGS.integration.autoTypeMatching,
    searchKeyFiles: true,
    searchKeyFilesOnRemovableMedia: false,
    checkHotKeys: true,
    urlOverride: "",
    proxy: DEFAULT_APP_SETTINGS.integration.proxy,
  });
  assert.equal(
    normalizeSettings({ integration: { urlOverride: 42 } }, DEFAULT_APP_SETTINGS).integration
      .urlOverride,
    "",
  );
});

test("hotkey warnings default enabled, reject malformed values and persist independently of URL rules", async () => {
  assert.equal(DEFAULT_APP_SETTINGS.integration.checkHotKeys, true);
  for (const value of [undefined, null, 0, "false", {}]) {
    assert.equal(
      normalizeSettings({ integration: { checkHotKeys: value } }).integration.checkHotKeys,
      true,
    );
  }
  const rules = get(appSettings).integration.customOverrides;
  const template = get(appSettings).integration.urlOverride;
  for (const enabled of [false, true]) {
    appSettings.updateIntegration("checkHotKeys", enabled);
    await appSettings.flush();
    await appSettings.initialize();
    assert.equal(persisted.integration.checkHotKeys, enabled);
    assert.equal(get(appSettings).integration.checkHotKeys, enabled);
    assert.deepEqual(get(appSettings).integration.customOverrides, rules);
    assert.equal(get(appSettings).integration.urlOverride, template);
  }
});

test("global template publishes immediately and survives disabled persistence/reload exactly", async () => {
  const template = '  cmd://"C:\\Program Files\\client.exe"  "{BASE}"  "{URL}"  ';
  const seen = [];
  const unsubscribe = appSettings.subscribe((value) => seen.push(value.integration));
  try {
    appSettings.updateIntegration("urlOverride", template);
    appSettings.updateIntegration("urlOverrideEnabled", false);
    assert.equal(seen.at(-1).urlOverride, template);
    await appSettings.flush();
    assert.equal(persisted.integration.urlOverride, template);
    assert.equal(persisted.integration.urlOverrideEnabled, false);
    await appSettings.initialize();
    assert.equal(get(appSettings).integration.urlOverride, template);
    assert.equal(get(appSettings).integration.urlOverrideEnabled, false);
    appSettings.updateIntegration("urlOverrideEnabled", true);
    assert.equal(get(appSettings).integration.urlOverride, template);
    appSettings.updateIntegration("urlOverride", "");
    await appSettings.flush();
    await appSettings.initialize();
    assert.equal(get(appSettings).integration.urlOverride, "");
  } finally {
    unsubscribe();
    appSettings.destroy();
  }
});
