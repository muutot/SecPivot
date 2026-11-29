import assert from "node:assert/strict";
import { register } from "node:module";
import test, { after } from "node:test";
import { get } from "svelte/store";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
let persisted;
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    if (command === "set_config") return (persisted = structuredClone(args.config));
    if (command === "get_config") return structuredClone(persisted);
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    throw new Error(`Unexpected synthetic command ${command}`);
  },
};
const { appSettings, DEFAULT_DATABASE_SETTINGS, normalizeSettings } =
  await import("../src/lib/services/settings.ts");
after(() => appSettings.destroy());
test("duplication defaults match KeePass and malformed or partial values normalize independently", () => {
  const defaults = { extendTitle: true, createFieldReferences: false, copyHistory: true };
  assert.deepEqual(DEFAULT_DATABASE_SETTINGS.duplication, defaults);
  for (const invalid of [undefined, null, "true", 0, 1, {}, []]) {
    assert.deepEqual(
      normalizeSettings({ database: { duplication: invalid } }).database.duplication,
      defaults,
    );
    for (const key of Object.keys(defaults)) {
      assert.deepEqual(
        normalizeSettings({ database: { duplication: { [key]: invalid } } }).database.duplication,
        defaults,
      );
    }
  }
  assert.deepEqual(
    normalizeSettings({ database: { duplication: { copyHistory: false } } }).database.duplication,
    { ...defaults, copyHistory: false },
  );
});
test("every duplication preference combination persists and reloads through actual settings service", async () => {
  for (let mask = 0; mask < 8; mask++) {
    const options = {
      extendTitle: Boolean(mask & 1),
      createFieldReferences: Boolean(mask & 2),
      copyHistory: Boolean(mask & 4),
    };
    appSettings.updateDatabase("duplication", options);
    await appSettings.flush(true);
    assert.deepEqual(persisted.database.duplication, options);
    await appSettings.initialize();
    assert.deepEqual(get(appSettings).database.duplication, options);
  }
});
