import assert from "node:assert/strict";
import { register } from "node:module";
import { test, after } from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
globalThis.localStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
const { DEFAULT_APP_SETTINGS, normalizeSettings, appSettings } =
  await import("../src/lib/services/settings.ts");
after(() => appSettings.destroy());
const groups = [
  [
    "general",
    ["entryListShowDerefData", "entryListShowDerefDataAsync", "entryListShowDerefDataAndRefs"],
    [false, false, true],
  ],
  [
    "security",
    ["lockOnSessionSwitch", "lockOnSuspend", "lockOnRemoteControlChange"],
    [false, false, false],
  ],
];
for (const [section, keys, defaults] of groups) {
  test(`${section} batch preferences retain official defaults and all eight boolean masks`, () => {
    keys.forEach((key, i) => assert.equal(DEFAULT_APP_SETTINGS[section][key], defaults[i]));
    for (let mask = 0; mask < 8; mask++) {
      const input = Object.fromEntries(keys.map((key, i) => [key, Boolean(mask & (1 << i))]));
      const result = normalizeSettings({ [section]: input });
      for (const key of keys) assert.equal(result[section][key], input[key]);
    }
  });
  test(`${section} malformed preferences use explicit caller fallbacks and old-config defaults`, () => {
    for (const invalid of [undefined, null, "true", 1, [], {}]) {
      for (const [key, i] of keys.map((key, i) => [key, i])) {
        assert.equal(
          normalizeSettings({ [section]: { [key]: invalid } })[section][key],
          defaults[i],
        );
        for (const fallback of [false, true]) {
          const explicit = structuredClone(DEFAULT_APP_SETTINGS);
          explicit[section][key] = fallback;
          assert.equal(
            normalizeSettings({ [section]: { [key]: invalid } }, explicit)[section][key],
            fallback,
          );
        }
      }
    }
  });
}
