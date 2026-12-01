import assert from "node:assert/strict";
import { register } from "node:module";
import { after, test } from "node:test";
import { get } from "svelte/store";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
let persisted = {},
  getConfig;
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    if (command === "set_config") return (persisted = structuredClone(args.config));
    if (command === "get_config") return getConfig ?? structuredClone(persisted);
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    throw new Error("Unexpected synthetic command " + command);
  },
};
const { appSettings, normalizeSettings, DEFAULT_APP_SETTINGS } =
  await import("../src/lib/services/settings.ts");
after(() => appSettings.destroy());
const hidingDefaults = {
  rememberHidingPasswordsMain: false,
  hidePasswordsMain: true,
  separateHidingSettings: false,
  hideInEntryWindow: true,
  unhideEmptyData: false,
  unhideButtonAlsoUnhidesSource: false,
};

test("hiding flags have conservative defaults and strict malformed fallbacks", () => {
  for (const [key, value] of Object.entries(hidingDefaults)) {
    assert.equal(DEFAULT_APP_SETTINGS.security[key], value);
    for (const invalid of [undefined, null, "true", 1, [], {}]) {
      assert.equal(
        normalizeSettings({ security: { [key]: invalid, clearOnLock: true } }).security[key],
        value,
      );
      assert.equal(
        normalizeSettings({ security: { [key]: invalid, clearOnLock: true } }).security.clearOnLock,
        true,
      );
    }
  }
});

test("all hiding combinations survive real settings writes and reload normalization", async () => {
  const keys = Object.keys(hidingDefaults);
  for (let mask = 0; mask < 64; mask++) {
    const options = Object.fromEntries(keys.map((key, index) => [key, !!(mask & (1 << index))]));
    for (const [key, value] of Object.entries(options)) appSettings.updateSecurity(key, value);
    await appSettings.flush(true);
    for (const [key, value] of Object.entries(options)) {
      assert.equal(persisted.security[key], value);
      assert.equal(normalizeSettings(persisted).security[key], value);
      assert.equal(get(appSettings).security[key], value);
    }
  }
});

test("replay delay sentinel, zero and integral ranges persist independently of other policies", async () => {
  assert.equal(DEFAULT_APP_SETTINGS.integration.autoTypeInterKeyDelay, -1);
  for (const [value, expected] of [
    [-1, -1],
    [-2, -1],
    [0, 0],
    [1.0, 1],
    [1e3, 1000],
    [2147483648, 2147483647],
    [1e100, 2147483647],
    [1.5, -1],
    [undefined, -1],
    [null, -1],
    ["35", -1],
    [true, -1],
    [[], -1],
    [{}, -1],
    [Infinity, -1],
    [NaN, -1],
  ]) {
    assert.equal(
      normalizeSettings({ integration: { autoTypeInterKeyDelay: value } }).integration
        .autoTypeInterKeyDelay,
      expected,
    );
  }
  for (const value of [-1, 0, 1, 35, 1000, 2147483647]) {
    appSettings.updateIntegration("autoTypeInterKeyDelay", value);
    await appSettings.flush(true);
    assert.equal(persisted.integration.autoTypeInterKeyDelay, value);
    assert.equal(normalizeSettings(persisted).integration.autoTypeInterKeyDelay, value);
  }
});

test("delayed native configuration resets main hiding before first loaded publication", async () => {
  appSettings.updateSecurity("rememberHidingPasswordsMain", false);
  appSettings.updateSecurity("hidePasswordsMain", false);
  await appSettings.flush(true);
  let resolve;
  getConfig = new Promise((done) => {
    resolve = done;
  });
  const published = [],
    stop = appSettings.subscribe((value) => published.push(value.security.hidePasswordsMain));
  const initialization = appSettings.initialize();
  resolve(structuredClone(persisted));
  await initialization;
  assert.equal(get(appSettings).security.hidePasswordsMain, true);
  assert.equal(published.at(-1), true);
  stop();
});
