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
test("collapse defaults off, strictly normalizes booleans and survives actual write/reload", async () => {
  assert.equal(DEFAULT_DATABASE_SETTINGS.recycleBinCollapse, false);
  for (const value of [undefined, null, "true", "false", 0, 1, {}, []]) {
    assert.equal(
      normalizeSettings({ database: { recycleBinCollapse: value } }).database.recycleBinCollapse,
      false,
    );
  }
  for (const collapse of [true, false]) {
    appSettings.updateDatabase("recycleBinCollapse", collapse);
    await appSettings.flush();
    assert.equal(persisted.database.recycleBinCollapse, collapse);
    await appSettings.initialize();
    assert.equal(get(appSettings).database.recycleBinCollapse, collapse);
  }
});
