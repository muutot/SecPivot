import assert from "node:assert/strict";
import { register } from "node:module";
import { test, after } from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
globalThis.localStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
const { DEFAULT_APP_SETTINGS, normalizeSettings, appSettings } =
  await import("../src/lib/services/settings.ts");
after(() => appSettings.destroy());
test("global idle seconds and exit policies have disabled defaults and independent combinations", () => {
  const defaults = DEFAULT_APP_SETTINGS.security;
  assert.equal(defaults.lockAfterGlobalSeconds, 0);
  assert.equal(defaults.exitInsteadOfLockingAfterTime, false);
  assert.equal(defaults.alwaysExitInsteadOfLocking, false);
  for (const seconds of [0, 1, 86400])
    for (const after of [false, true])
      for (const always of [false, true]) {
        const security = {
          lockAfterGlobalSeconds: seconds,
          exitInsteadOfLockingAfterTime: after,
          alwaysExitInsteadOfLocking: always,
        };
        const normalized = normalizeSettings({ security }).security;
        for (const key of Object.keys(security)) assert.equal(normalized[key], security[key]);
      }
});
test("global idle seconds reject malformed values, preserve integers and cap at one day", () => {
  for (const [value, expected] of [
    [1.0, 1],
    [1e3, 1000],
    [86401, 86400],
    [1e100, 86400],
    [undefined, 0],
    [null, 0],
    [-1, 0],
    [0.1, 0],
    ["1", 0],
    [true, 0],
    [[], 0],
    [{}, 0],
    [Infinity, 0],
    [NaN, 0],
  ]) {
    assert.equal(
      normalizeSettings({ security: { lockAfterGlobalSeconds: value, lockOnSuspend: true } })
        .security.lockAfterGlobalSeconds,
      expected,
    );
    assert.equal(
      normalizeSettings({ security: { lockAfterGlobalSeconds: value, lockOnSuspend: true } })
        .security.lockOnSuspend,
      true,
    );
  }
});
