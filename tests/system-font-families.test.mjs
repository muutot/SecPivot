import assert from "node:assert/strict";
import { register } from "node:module";
import { after, test } from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);

const calls = [];
let result = ["Segoe UI", "Arial"];
const platform = { userAgent: "Windows NT 10.0", platform: "Win32" };
Object.defineProperty(globalThis, "navigator", { configurable: true, value: platform });
globalThis.window = {
  __TAURI_INTERNALS__: {
    invoke: async (command, args) => {
      calls.push({ command, args });
      if (command !== "list_system_font_families") throw Error("Unexpected synthetic command");
      if (result instanceof Error) throw result;
      return result;
    },
  },
  addEventListener() {},
  removeEventListener() {},
};
const {
  getSystemFontFamiliesSupport,
  loadSystemFontFamilies,
  normalizeSystemFontFamilies,
  SYSTEM_FONT_FAMILY_LIMIT,
} = await import("../src/lib/services/system-font-families.ts");
const { appSettings, DEFAULT_APP_SETTINGS } = await import("../src/lib/services/settings.ts");
const { get } = await import("svelte/store");
after(() => appSettings.destroy());

test("complete installed-font catalogs retain Unicode distinct families and refuse malformed or oversized results", () => {
  assert.equal(normalizeSystemFontFamilies(null), null);
  const fonts = normalizeSystemFontFamilies([
    "思源宋体",
    "Segoe UI",
    "Arial Unicode MS",
    "Arial",
    "Segoe UI",
  ]);
  assert.deepEqual(fonts, ["Arial", "Arial Unicode MS", "Segoe UI", "思源宋体"]);
  assert(Object.isFrozen(fonts));
  assert.deepEqual(normalizeSystemFontFamilies([]), []);
  assert.deepEqual(normalizeSystemFontFamilies(["  Segoe UI  ", "Segoe UI"]), ["Segoe UI"]);
  for (const invalid of [
    undefined,
    false,
    12,
    "Arial",
    {},
    [""],
    ["@Arial"],
    ["bad\nfont"],
    ["x".repeat(129)],
    ["Font\ud800"],
    ["Arial", null],
  ])
    assert.throws(() => normalizeSystemFontFamilies(invalid), /Invalid installed font catalog/);
  const full = Array.from({ length: SYSTEM_FONT_FAMILY_LIMIT }, (_, i) => `Font ${i}`);
  assert.equal(normalizeSystemFontFamilies(full).length, SYSTEM_FONT_FAMILY_LIMIT);
  assert.throws(
    () => normalizeSystemFontFamilies([...full, "One more family"]),
    /Invalid installed font catalog/,
  );
});

test("browser mobile and unsupported desktop hints never enumerate or write presentation settings", async () => {
  const before = structuredClone(get(appSettings));
  const bridge = window.__TAURI_INTERNALS__;
  delete window.__TAURI_INTERNALS__;
  assert.equal(getSystemFontFamiliesSupport(), false);
  assert.equal(await loadSystemFontFamilies(), null);
  window.__TAURI_INTERNALS__ = bridge;
  for (const [userAgent, name] of [
    ["Android Windows", "Win32"],
    ["Macintosh", "MacIntel"],
    ["Linux x86_64", "Linux"],
  ]) {
    platform.userAgent = userAgent;
    platform.platform = name;
    assert.equal(getSystemFontFamiliesSupport(), false);
    assert.equal(await loadSystemFontFamilies(), null);
  }
  assert.deepEqual(calls, []);
  assert.deepEqual(get(appSettings), before);
  assert.deepEqual(before.general.standardFont, DEFAULT_APP_SETTINGS.general.standardFont);
});

test("explicit native font loading has no cached or partial success and never persists the names", async () => {
  platform.userAgent = "Windows NT 10.0";
  platform.platform = "Win32";
  const before = structuredClone(get(appSettings));
  assert.equal(getSystemFontFamiliesSupport(), true);
  for (const catalog of [["Arial"], ["Consolas", "思源宋体"], null, []]) {
    result = catalog;
    assert.deepEqual(await loadSystemFontFamilies(), normalizeSystemFontFamilies(catalog));
  }
  for (const invalid of [["Arial", {}], [""], new Error("Synthetic native failure")]) {
    result = invalid;
    await assert.rejects(() => loadSystemFontFamilies());
  }
  assert.equal(calls.length, 7);
  assert(
    calls.every(
      (call) =>
        call.command === "list_system_font_families" &&
        (call.args === undefined || Object.keys(call.args).length === 0),
    ),
  );
  assert.deepEqual(get(appSettings), before);
});
