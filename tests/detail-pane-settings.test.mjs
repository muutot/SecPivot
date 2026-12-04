import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
import { get } from "svelte/store";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
globalThis.window = globalThis;
let persisted;
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    assert.equal(command, "set_config");
    persisted = structuredClone(args.config);
    return structuredClone(persisted);
  },
};
const { appSettings, normalizeSettings, DEFAULT_APP_SETTINGS } =
  await import("../src/lib/services/settings.ts");

test("legacy and malformed detail settings keep explicit caller fallbacks", () => {
  const fallback = structuredClone(DEFAULT_APP_SETTINGS);
  fallback.general.detailPanePosition = "bottom";
  fallback.general.detailPaneHeight = 310;
  for (const invalid of [
    undefined,
    null,
    false,
    [],
    {},
    "Bottom",
    " bottom ",
    "220",
    119,
    481,
    120.5,
    NaN,
    Infinity,
  ]) {
    const result = normalizeSettings(
      { general: { detailPanePosition: invalid, detailPaneHeight: invalid } },
      fallback,
    );
    assert.equal(result.general.detailPanePosition, "bottom");
    assert.equal(result.general.detailPaneHeight, 310);
  }
  const old = normalizeSettings({ general: {} });
  assert.equal(old.general.detailPanePosition, "right");
  assert.equal(old.general.detailPaneHeight, 220);
});

test("both positions and height boundaries leave the right pane width independent", () => {
  for (const position of ["right", "bottom"]) {
    for (const height of [120, 220, 480]) {
      const result = normalizeSettings({
        general: {
          detailPanePosition: position,
          detailPaneHeight: height,
          panelWidths: { group: 210, detail: 410, urlCol: 190 },
        },
      });
      assert.equal(result.general.detailPanePosition, position);
      assert.equal(result.general.detailPaneHeight, height);
      assert.equal(result.general.panelWidths.detail, 410);
      assert.equal(result.general.panelWidths.group, 210);
      assert.equal(result.general.panelWidths.urlCol, 190);
    }
  }
});

test("actual settings writes survive synthetic IPC and reload without changing dimensions", async (t) => {
  t.after(() => appSettings.destroy());
  appSettings.updateGeneral("panelWidths", { group: 210, detail: 410, urlCol: 190 });
  appSettings.updateGeneral("detailPaneHeight", 310);
  appSettings.updateGeneral("detailPanePosition", "bottom");
  await appSettings.flush();
  assert.equal(persisted.general.detailPanePosition, "bottom");
  assert.equal(persisted.general.detailPaneHeight, 310);
  assert.equal(persisted.general.panelWidths.detail, 410);
  appSettings.merge(persisted);
  assert.equal(get(appSettings).general.detailPanePosition, "bottom");
  appSettings.updateGeneral("detailPanePosition", "right");
  await appSettings.flush();
  assert.equal(persisted.general.detailPanePosition, "right");
  assert.equal(persisted.general.detailPaneHeight, 310);
  assert.equal(persisted.general.panelWidths.detail, 410);
});
