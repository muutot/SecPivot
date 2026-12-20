import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import test from "node:test";
import { get } from "svelte/store";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
globalThis.window = globalThis;
let persisted;
let savedProxySecret = false;
const calls = [];
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    calls.push(command);
    if (command === "set_config") {
      persisted = structuredClone(args.config);
      if (persisted.integration.proxy.password !== "") savedProxySecret = true;
      // Backend masks the password both in the echo and on disk reads.
      persisted.integration.proxy.password = "";
      return structuredClone(persisted);
    }
    if (command === "get_config") return structuredClone(persisted);
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    if (command === "proxy_secret_present") return { saved: savedProxySecret, unreadable: false };
    if (command === "clear_proxy_secret") {
      savedProxySecret = false;
      if (persisted) persisted.integration.proxy.password = "";
      return null;
    }
    throw new Error(`Unexpected command: ${command}`);
  },
};
const {
  appSettings,
  DEFAULT_APP_SETTINGS,
  DEFAULT_PROXY_SETTINGS,
  normalizeProxySettings,
  normalizeSettings,
  proxySecretPresence,
} = await import("../src/lib/services/settings.ts");

test("proxy defaults follow KeePass AceIntegration and survive legacy/malformed config", () => {
  assert.deepEqual(DEFAULT_PROXY_SETTINGS, {
    mode: "system",
    address: "",
    port: "",
    authType: "auto",
    userName: "",
    password: "",
  });
  assert.deepEqual(DEFAULT_APP_SETTINGS.integration.proxy, DEFAULT_PROXY_SETTINGS);
  // Legacy configs without a proxy section normalize to the defaults.
  assert.deepEqual(
    normalizeSettings({ integration: { urlOverride: "x" } }, DEFAULT_APP_SETTINGS).integration
      .proxy,
    DEFAULT_PROXY_SETTINGS,
  );
  const normalized = normalizeProxySettings({
    mode: "Manual",
    address: "  proxy.local ",
    port: " 8080 ",
    authType: "MANUAL",
    userName: " alice ",
    password: "  p@ss ",
  });
  // Case/whitespace on identifiers is normalized; password bytes are exact.
  assert.equal(normalized.mode, "manual");
  assert.equal(normalized.authType, "manual");
  assert.equal(normalized.address, "proxy.local");
  assert.equal(normalized.port, "8080");
  assert.equal(normalized.userName, "alice");
  assert.equal(normalized.password, "  p@ss ");

  for (const invalid of [undefined, null, 0, "manual", [], {}]) {
    assert.deepEqual(normalizeProxySettings(invalid), DEFAULT_PROXY_SETTINGS);
  }
  assert.deepEqual(normalizeProxySettings({ mode: "manual", authType: "none" }), {
    ...DEFAULT_PROXY_SETTINGS,
    mode: "manual",
    authType: "none",
  });
});

test("proxy edits persist through set_config, mask the secret, and track presence", async () => {
  calls.length = 0;
  persisted = undefined;
  savedProxySecret = false;
  appSettings.updateProxy("mode", "manual");
  appSettings.updateProxy("address", "  proxy.local ");
  appSettings.updateProxy("port", " 8080 ");
  appSettings.updateProxy("authType", "manual");
  appSettings.updateProxy("userName", " alice ");
  appSettings.updateProxy("password", "proxy-s3cret");
  assert.equal(get(appSettings).integration.proxy.password, "proxy-s3cret");
  await appSettings.flush(true);

  // Renderer sent the normalized values; backend echoed a masked snapshot.
  assert.equal(persisted.integration.proxy.mode, "manual");
  assert.equal(persisted.integration.proxy.address, "proxy.local");
  assert.equal(persisted.integration.proxy.port, "8080");
  assert.equal(persisted.integration.proxy.authType, "manual");
  assert.equal(persisted.integration.proxy.userName, "alice");
  assert.equal(typeof persisted.integration.proxy.password, "string");
  assert.equal(get(appSettings).integration.proxy.password, "");
  assert.deepEqual(get(proxySecretPresence), { saved: true, unreadable: false });

  // A blank field on subsequent saves keeps the stored secret (presence stays true).
  appSettings.updateProxy("address", "proxy2.local");
  await appSettings.flush(true);
  assert.equal(savedProxySecret, true);
  assert.deepEqual(get(proxySecretPresence), { saved: true, unreadable: false });
  assert.equal(get(appSettings).integration.proxy.password, "");
});

test("clearProxySecret flushes pending edits then clears backend-side", async () => {
  calls.length = 0;
  appSettings.updateProxy("password", "pending-secret");
  await appSettings.clearProxySecret();
  assert.deepEqual(calls, ["set_config", "clear_proxy_secret"]);
  assert.equal(savedProxySecret, false);
  assert.deepEqual(get(proxySecretPresence), { saved: false, unreadable: false });
  assert.equal(get(appSettings).integration.proxy.password, "");
});

test("normalizeSettings applies proxy defaults when source lacks the field and preserves valid values", () => {
  const source = {
    integration: {
      proxy: {
        mode: "none",
        address: "",
        port: "",
        authType: "default",
        userName: "",
        password: "",
      },
    },
  };
  const integration = normalizeSettings(source, DEFAULT_APP_SETTINGS).integration;
  assert.equal(integration.proxy.mode, "none");
  assert.equal(integration.proxy.authType, "default");
});

test("proxy panel and backend wiring cover KeePass proxy controls and secret lifecycle", () => {
  const dialog = readFileSync("src/lib/components/SettingsDialog.svelte", "utf8");
  assert.match(dialog, /ProxySettingsPanel/);
  assert.match(dialog, /integrationsTab === "proxy"/);
  assert.match(dialog, /id: "proxy", label: t\(lang, "nav\.integrations\.proxy"\)/);
  assert.doesNotMatch(dialog, /generalTab/);

  const panel = readFileSync("src/lib/components/settings/ProxySettingsPanel.svelte", "utf8");
  for (const key of [
    "proxy.modeNone",
    "proxy.modeSystem",
    "proxy.modeManual",
    "proxy.authNone",
    "proxy.authDefault",
    "proxy.authManual",
    "proxy.address",
    "proxy.port",
    "proxy.userName",
    "proxy.password",
    "proxy.clearSecret",
    "proxy.limitationNote",
    "proxy.credentialUnreadable",
  ]) {
    assert.ok(panel.includes(key), `proxy panel missing ${key}`);
  }
  assert.match(panel, /disabled=\{!manualEnabled\}/);
  assert.match(panel, /disabled=\{!credentialsEnabled\}/);
  assert.match(panel, /disabled=\{!authEnabled\}/);
  assert.match(panel, /presence\.saved && proxy\.[A-Za-z_]+ === ""/);
  assert.match(panel, /appSettings\.clearProxySecret\(\)/);

  const service = readFileSync("src/lib/services/settings.ts", "utf8");
  assert.match(service, /invoke<ProxySecretPresence>\("proxy_secret_present"\)/);
  assert.match(service, /invoke\("clear_proxy_secret"\)/);
  assert.match(service, /proxy: \{ \.\.\.value\.integration\.proxy, [A-Za-z_]+: "" \}/);

  const rustStore = readFileSync("src-tauri/src/config/store.rs", "utf8");
  assert.match(rustStore, /remote_secret::store/);
  assert.match(rustStore, /remote_secret::load/);
  assert.match(rustStore, /fn clear_proxy_secret/);
  assert.match(rustStore, /fn get_masked/);
  const rustNet = readFileSync("src-tauri/src/net.rs", "utf8");
  assert.match(rustNet, /fn apply_proxy_to_builder/);
  assert.match(rustNet, /fn apply_proxy_to_blocking_builder/);
  assert.match(rustNet, /fn parse_proxy_server/);
  const rustLib = readFileSync("src-tauri/src/lib.rs", "utf8");
  assert.match(rustLib, /commands::proxy_secret_present/);
  assert.match(rustLib, /commands::clear_proxy_secret/);
  const favicon = readFileSync("src-tauri/src/commands/favicon.rs", "utf8");
  assert.match(favicon, /build_favicon_client\(&proxy\)/);
  const entries = readFileSync("src-tauri/src/commands/entries.rs", "utf8");
  assert.match(entries, /apply_proxy_to_builder\(builder, &plan\)/);
  const remote = readFileSync("src-tauri/src/commands/remote.rs", "utf8");
  assert.match(remote, /config\.proxy_settings\(\)\?/);

  const en = readFileSync("src/lib/i18n/en.ts", "utf8");
  const zh = readFileSync("src/lib/i18n/zh-CN.ts", "utf8");
  for (const key of [
    "proxy.title",
    "proxy.modeManual",
    "proxy.clearSecret",
    "proxy.limitationNote",
  ]) {
    assert.ok(en.includes(`"${key}"`), `en missing ${key}`);
    assert.ok(zh.includes(`"${key}"`), `zh missing ${key}`);
  }
});
