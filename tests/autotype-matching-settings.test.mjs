import assert from "node:assert/strict";
import { register } from "node:module";
import { after, test } from "node:test";
import { get } from "svelte/store";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { runInNewContext } from "node:vm";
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
const defaults = {
  matchTitle: true,
  matchUrl: false,
  matchHost: false,
  matchTags: false,
  normalizeDashes: true,
  allowExpired: false,
  alwaysShowSelection: false,
};
test("actual page picker consumer admits empty current requests and rejects foreign origins or rows", () => {
  const ts = createRequire(import.meta.url)("typescript");
  const script = readFileSync("src/routes/+page.svelte", "utf8").match(
    /<script lang="ts">([\s\S]*?)<\/script>/,
  )[1];
  const ast = ts.createSourceFile("page.ts", script, ts.ScriptTarget.Latest, true);
  const fn = ast.statements.find(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === "handleAutotypePickRequest",
  );
  assert.ok(fn);
  for (const [sessionId, rows, accepted] of [
    ["origin", [], true],
    ["other", [], false],
    ["origin", [{ sessionId: "other" }], false],
    ["origin", [{ sessionId: "origin" }], true],
  ]) {
    const sentinel = [{ uuid: "untouched" }];
    const context = { vault: { getActiveSessionId: () => "origin" }, autotypePick: sentinel };
    runInNewContext(
      ts.transpileModule(fn.getText(ast), { compilerOptions: { target: ts.ScriptTarget.ES2022 } })
        .outputText,
      context,
    );
    const request = { sessionId, requestId: "synthetic-request", candidates: rows };
    context.handleAutotypePickRequest(request);
    assert.equal(context.autotypePick, accepted ? request : sentinel);
  }
});
test("official Auto-Type matching defaults and independent strict normalization cover old and malformed configuration", () => {
  assert.deepEqual(DEFAULT_APP_SETTINGS.integration.autoTypeMatching, defaults);
  for (const invalid of [undefined, null, 0, "true", {}, []]) {
    const input = Object.fromEntries(Object.keys(defaults).map((key) => [key, invalid]));
    assert.deepEqual(
      normalizeSettings({ integration: { autoTypeMatching: input } }).integration.autoTypeMatching,
      defaults,
    );
  }
  assert.deepEqual(
    normalizeSettings({ integration: { autoTypeMatching: { matchTags: true } } }).integration
      .autoTypeMatching,
    { ...defaults, matchTags: true },
  );
});
test("all 128 options persist through the real settings write and reload path", async () => {
  const keys = Object.keys(defaults);
  for (let mask = 0; mask < 128; mask++) {
    const options = Object.fromEntries(
      keys.map((key, index) => [key, Boolean(mask & (1 << index))]),
    );
    appSettings.updateIntegration("autoTypeMatching", options);
    await appSettings.flush(true);
    await appSettings.initialize();
    assert.deepEqual(persisted.integration.autoTypeMatching, options);
    assert.deepEqual(get(appSettings).integration.autoTypeMatching, options);
  }
});
test("settings and desktop dispatch are wired to the shared native preference-aware preparation", () => {
  const shell = readFileSync("src/lib/components/SettingsDialog.svelte", "utf8");
  assert.match(shell, /integrationsTab === "autoType"/);
  assert.match(shell, /<AutoTypeSettingsPanel/);
  const panel = readFileSync("src/lib/components/settings/AutoTypeSettingsPanel.svelte", "utf8");
  assert.match(panel, /updateIntegration\("autoTypeMatching"/);
  assert.match(panel, /<SettingToggleCard/);
  const native = readFileSync("src-tauri/src/lib.rs", "utf8");
  assert.match(
    native,
    /fn handle_global_hotkey\(app: &tauri::AppHandle\) \{\s*handle_matching_autotype_hotkey\(app, vault::AutoTypeMode::Default\);\s*\}/,
  );
  assert.match(
    native,
    /fn handle_password_hotkey\(app: &tauri::AppHandle\) \{\s*handle_matching_autotype_hotkey\(app, vault::AutoTypeMode::Password\);\s*\}/,
  );
  assert.match(
    native,
    /fn handle_matching_autotype_hotkey\(app: &tauri::AppHandle, mode: vault::AutoTypeMode\) \{\s*let Some\(\(options, flags\)\) = configured_autotype_picker\(app\) else \{\s*return;\s*\};/,
  );
  assert.match(
    native,
    /session\.prepare_global_autotype_with_columns\(\s*&window_title,\s*&options,\s*&session_id,\s*mode,\s*flags,\s*\)/,
  );
  assert.match(
    native,
    /fn configured_autotype_picker\(\s*app: &tauri::AppHandle,\s*\) -> Option<\(config::AutoTypeMatchingSettings, u32\)> \{\s*app\.try_state::<ConfigStore>\(\)\?\.get\(\)\.ok\(\)\.map\(\|settings\| \{\s*\(\s*settings\.integration\.auto_type_matching,\s*settings\.general\.auto_type_ctx_flags,\s*\)\s*\}\)\s*\}/,
  );
  assert.match(native, /guard\.autotype_match_candidates_with_options\(&window_title, &options\)/);
  assert.match(native, /candidates\.len\(\) == 1 && !options\.always_show_selection/);
  assert.match(
    readFileSync("src-tauri/src/commands/vault.rs", "utf8"),
    /target\.prepare_autotype_pick\(&uuid, &options, &request_id\)/,
  );
});
