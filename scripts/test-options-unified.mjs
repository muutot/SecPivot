import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const sources = [];
const sha = (value) => createHash("sha256").update(value).digest("hex");
function read(path) {
  const bytes = readFileSync(join(root, path));
  sources.push({ path, sha256: sha(bytes) });
  return bytes.toString("utf8").replaceAll("\r\n", "\n");
}
function production(source) {
  const start = source.indexOf("#[cfg(test)]\nmod tests");
  return start < 0 ? source : source.slice(0, start);
}
// Keep complete bodies, skipping comments and quoted literals while locating
// their closing brace. This also handles format strings containing braces.
function functionSource(source, name) {
  const pattern = new RegExp("(?:pub(?:\\([^)]*\\))?\\s+)?(?:async\\s+)?fn\\s+" + name + "\\s*\\(");
  const match = pattern.exec(source);
  assert(match, "complete production function " + name);
  const start = match.index;
  let depth = 0,
    entered = false,
    string = false,
    comment = 0;
  for (let i = source.indexOf("{", start); i < source.length; i++) {
    const ch = source[i],
      next = source[i + 1];
    if (comment === 1) {
      if (ch === "\n") comment = 0;
      continue;
    }
    if (comment === 2) {
      if (ch === "*" && next === "/") {
        comment = 0;
        i++;
      }
      continue;
    }
    if (string) {
      if (ch === "\\") i++;
      else if (ch === '"') string = false;
      continue;
    }
    if (ch === "/" && next === "/") {
      comment = 1;
      i++;
      continue;
    }
    if (ch === "/" && next === "*") {
      comment = 2;
      i++;
      continue;
    }
    if (ch === '"') {
      string = true;
      continue;
    }
    if (ch === "'") {
      const quoted = /^'(?:\\.|[^'\\\n])'/.exec(source.slice(i));
      if (quoted) {
        i += quoted[0].length - 1;
        continue;
      }
    }
    if (ch === "{") {
      depth++;
      entered = true;
    }
    if (ch === "}" && --depth === 0 && entered) return source.slice(start, i + 1);
  }
  throw new Error("unclosed production function " + name);
}
const adapt = (source) =>
  source
    .replaceAll("#[tauri::command]", "")
    .replaceAll('target_os = "windows"', 'feature = "windows"')
    .replaceAll("#[cfg(desktop)]", '#[cfg(feature = "desktop")]')
    .replaceAll("#[cfg(not(desktop))]", '#[cfg(not(feature = "desktop"))]')
    .replaceAll("cfg!(desktop)", 'cfg!(feature = "desktop")')
    .replaceAll("tauri::", "crate::tauri::")
    .replaceAll("windows_sys::", "crate::windows_sys::")
    .replaceAll("tauri_plugin_dialog::", "crate::dialog::")
    .replaceAll("tauri_plugin_opener::", "crate::tauri_plugin_opener::")
    .replaceAll("pub(super)", "pub(crate)");

const settings = production(read("src-tauri/src/config/settings.rs"));
const store = read("src-tauri/src/config/store.rs");
const close = read("src-tauri/src/commands/vault_close.rs");
const activityStart = close.indexOf("static DIALOG_COUNT:");
const activityEnd = close.indexOf("fn decision(", activityStart);
assert(activityStart >= 0 && activityEnd > activityStart);
const activity = close.slice(activityStart, activityEnd);
const system = production(read("src-tauri/src/system_lock.rs"));
const windowActivityStart = system.indexOf("#[cfg(desktop)]\nstatic WINDOW_ACTIVITY");
assert(windowActivityStart >= 0);
const windowActivity = system.slice(windowActivityStart);
const systemCore = system
  .slice(0, windowActivityStart)
  .replace(/#\[cfg\(target_os = "windows"\)\]\nmod windows;/, "")
  .replace(/#\[cfg\(target_os = "windows"\)\]\nmod worker;/, "");
let systemWindows = read("src-tauri/src/system_lock/windows.rs");
const nativeDeclarations = [
  ...systemWindows.matchAll(
    /^#\[link\(name = "(?:comctl32|wtsapi32)"\)\]\nunsafe extern "system" \{[^]*?^\}/gm,
  ),
];
assert.equal(nativeDeclarations.length, 2, "complete native ABI seams");
for (const declaration of nativeDeclarations)
  systemWindows = systemWindows.replace(declaration[0], "");
systemWindows = systemWindows.replace(
  "use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};",
  "use crate::synthetic_windows::{HWND, LPARAM, LRESULT, WPARAM, SetWindowSubclass, RemoveWindowSubclass, DefSubclassProc, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification};",
);
const reload = read("src-tauri/src/vault/file_reload.rs");
const cacheStart = reload.indexOf("enum Source {");
const cacheEnd = reload.indexOf("pub(crate) struct ReloadJob", cacheStart);
assert(cacheStart >= 0 && cacheEnd > cacheStart);
const urlSource = production(read("src-tauri/src/platform/url_override.rs"));
const browserDetection = functionSource(urlSource, "detect_browser_paths");
const urlOverride = urlSource.replace(
  browserDetection,
  "pub fn detect_browser_paths() -> HashMap<String, String> { HashMap::new() }",
);
const exportsSource = read("src-tauri/src/commands/entries.rs");
const exportsStart = exportsSource.indexOf(
  "#[derive(Debug, Clone, Copy, Default, serde::Serialize)]",
  exportsSource.indexOf("pub(crate) fn get_entry_storage"),
);
const exportsEnd = exportsSource.indexOf("/// Read a user-picked", exportsStart);
assert(exportsStart >= 0 && exportsEnd > exportsStart);
const scopedSource = read("src-tauri/src/vault/scoped_export.rs");
const scopeStart = scopedSource.indexOf("#[derive(Clone, Debug, Deserialize)]");
const scopeEnd = scopedSource.indexOf("impl VaultSession", scopeStart);
assert(scopeStart >= 0 && scopeEnd > scopeStart);
const bodies = [
  ["SETTINGS_SOURCE", settings],
  [
    "CONFIG_SCALARS",
    [
      "export_post_preferences",
      "export_parent_groups",
      "encrypted_export_preferences",
      "autotype_window_preferences",
      "password_reference_confirmation",
      "native_dialog_english",
      "native_lock_preferences",
      "system_lock_preferences",
      "try_system_lock_preferences",
    ]
      .map((name) => functionSource(store, name).replace(/self\s*\.\s*config\b/g, "self.value"))
      .join("\n"),
  ],
  ["OPEN_FILE_SOURCE", production(read("src-tauri/src/vault/open_file.rs"))],
  ["LAYOUT_SOURCE", production(read("src-tauri/src/platform/autotype/layout.rs"))],
  ["WINDOW_SOURCE", production(read("src-tauri/src/platform/autotype/window.rs"))],
  ["URL_OVERRIDE_SOURCE", urlOverride],
  ["VAULT_OPEN_SOURCE", production(read("src-tauri/src/commands/vault_open.rs"))],
  [
    "URL_OPEN_SOURCE",
    production(read("src-tauri/src/commands/url_open.rs"))
      .replace("use std::process::Command;", "use crate::synthetic::Command;")
      .replaceAll("std::env::current_exe()", "crate::synthetic::current_exe()"),
  ],
  ["EXPORT_SOURCE", exportsSource.slice(exportsStart, exportsEnd)],
  ["EXPORT_CREDENTIALS_SOURCE", production(read("src-tauri/src/commands/credentials.rs"))],
  [
    "ENCRYPTED_EXPORT_COMMAND_SOURCE",
    production(read("src-tauri/src/commands/export_kdbx.rs")).replace(
      "password: VaultPassword,",
      "password: VaultPassword<crate::ObservedPassword>,",
    ),
  ],
  [
    "XML_EXPORT_SCOPE_SOURCE",
    scopedSource
      .slice(scopeStart, scopeEnd)
      .replace("Debug, Deserialize", "Debug, serde::Deserialize"),
  ],
  ["DIALOG_ACTIVITY_SOURCE", activity],
  [
    "CLOSE_PROMPT_SOURCE",
    functionSource(close, "prompt") + "\n" + functionSource(close, "decision"),
  ],
  ["CLOSE_SYSTEM_SOURCE", functionSource(close, "close_workspace_for_system_native")],
  ["BACKGROUND_FINISH_SOURCE", functionSource(close, "finish_background_lock")],
  ["BACKGROUND_FAILURE_SOURCE", functionSource(close, "show_background_lock_failure")],
  ["SYSTEM_CORE_SOURCE", systemCore],
  ["SYSTEM_WORKER_SOURCE", production(read("src-tauri/src/system_lock/worker.rs"))],
  ["SYSTEM_WINDOWS_SOURCE", systemWindows],
  [
    "RELOAD_CACHE_SOURCE",
    reload.slice(cacheStart, cacheEnd).replaceAll("super::open_file", "crate::vault::open_file"),
  ],
  ["AUTO_MINIMIZE_SOURCE", windowActivity],
];
let fixture = read("tests/fixtures/options-unified-native.rs");
for (const [name, source] of bodies) {
  const marker = "/* " + name + " */";
  assert.equal(fixture.split(marker).length, 2, name);
  const body = adapt(source);
  fixture = fixture.replace(marker, body);
  sources.push({ extracted: name, productionSha256: sha(source), executableSha256: sha(body) });
}
assert(!/\/\* [A-Z_]+_SOURCE \*\//.test(fixture), "every production marker resolved");
const lock = readFileSync(join(root, "src-tauri/Cargo.lock"), "utf8");
const version = (name) => {
  const match = new RegExp(
    '\\[\\[package\\]\\]\\r?\\nname = "' + name + '"\\r?\\nversion = "([^"]+)"',
  ).exec(lock);
  assert(match, "locked dependency " + name);
  return match[1];
};
const temporaryRoot = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temporaryRoot, "secpivot-options-unified-"));
try {
  mkdirSync(join(workspace, "outputs"));
  writeFileSync(join(workspace, "fixture.rs"), fixture);
  const provenance = {
    sources,
    fixtureSha256: sha(fixture),
    cargoLockSha256: sha(lock),
    seams: [
      "native Win32/Tauri/dialog/opener/process APIs",
      "vault session/storage/KDF callbacks",
      "browser-path discovery",
      "receiver field and fixture visibility only",
    ],
  };
  writeFileSync(join(workspace, "sources.json"), JSON.stringify(provenance, null, 2));
  console.log("OPTIONS_UNIFIED_PROVENANCE " + JSON.stringify(provenance));
  copyFileSync(join(root, "src-tauri/Cargo.lock"), join(workspace, "Cargo.lock"));
  const keepassPath = /keepass\s*=\s*\{[^}]*path\s*=\s*"([^"]+)"/.exec(
    readFileSync(join(root, "src-tauri/Cargo.toml"), "utf8"),
  )?.[1];
  assert(keepassPath, "repository KeePass path");
  const actualVendor = resolve(join(root, "src-tauri"), keepassPath).replaceAll("\\", "/");
  const quickXmlPath = /quick-xml\s*=\s*\{[^}]*path\s*=\s*"([^"]+)"/.exec(
    readFileSync(join(root, "src-tauri/Cargo.toml"), "utf8"),
  )?.[1];
  assert(quickXmlPath, "repository QuickXML path");
  const actualQuickXml = resolve(join(root, "src-tauri"), quickXmlPath).replaceAll("\\", "/");
  const dependencyLines = [
    `serde = { version = "=${version("serde")}", features = ["derive"] }`,
    `serde_json = "=${version("serde_json")}"`,
    `uuid = { version = "=${version("uuid")}", features = ["v4"] }`,
    `tokio = { version = "=${version("tokio")}", features = ["rt-multi-thread", "sync", "time", "macros"] }`,
    `zeroize = { version = "=${version("zeroize")}", features = ["derive"] }`,
    `url = "=${version("url")}"`,
    `regex = "=${version("regex")}"`,
    `base64 = "=${version("base64")}"`,
    `keepass = { path = "${actualVendor}" }`,
  ];
  writeFileSync(
    join(workspace, "Cargo.toml"),
    `[package]\nname = "secpivot-options-unified-fixture"\nversion = "0.0.0"\nedition = "2021"\n[lib]\npath = "fixture.rs"\n[features]\nwindows = []\ndesktop = []\n[dependencies]\n${dependencyLines.join("\n")}\n[patch.crates-io]\nquick-xml = { path = "${actualQuickXml}" }\n[profile.dev]\ndebug = 0\nincremental = false\n`,
  );
  // Host feature selection can omit dependencies that remain in the copied
  // lock. Prefetch the exact locked graph first; the assertions stay offline.
  const prefetch = spawnSync("cargo", ["fetch", "--manifest-path", join(workspace, "Cargo.toml")], {
    cwd: root,
    stdio: "inherit",
    env: process.env,
  });
  if (prefetch.error) throw prefetch.error;
  assert.equal(prefetch.status, 0, "options-unified fixture dependency prefetch failed");
  // This command runs only from the final unified verify. Both synthetic OS
  // selectors execute even if one fails, preserving the uncovered branch.
  for (const selector of ["windows,desktop", "desktop"]) {
    const result = spawnSync(
      "cargo",
      [
        "test",
        "--offline",
        "-j",
        "1",
        "--manifest-path",
        join(workspace, "Cargo.toml"),
        "--target-dir",
        process.env.CARGO_TARGET_DIR ?? join(root, "src-tauri/target"),
        "--lib",
        "--features",
        selector,
        "--",
        "--test-threads=1",
      ],
      {
        cwd: root,
        stdio: "inherit",
        env: {
          ...process.env,
          CARGO_BUILD_JOBS: "1",
          SECPIVOT_FIXTURE_DIR: join(workspace, "outputs"),
        },
      },
    );
    if (result.error) throw result.error;
    if (result.status !== 0) process.exitCode = result.status ?? 1;
  }
} finally {
  const created = realpathSync(workspace);
  assert.equal(created, workspace);
  assert(created.startsWith(temporaryRoot + sep));
  assert(basename(created).startsWith("secpivot-options-unified-"));
  rmSync(created, { recursive: true });
}
