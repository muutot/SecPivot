import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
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
const read = (path) => readFileSync(join(root, path), "utf8").replaceAll("\r\n", "\n");
const block = (source, start) => {
  const offset = source.indexOf(start);
  assert(offset >= 0, start);
  let depth = 0;
  for (let cursor = source.indexOf("{", offset); cursor < source.length; cursor++) {
    if (source[cursor] === "{") depth++;
    if (source[cursor] === "}" && --depth === 0) return source.slice(offset, cursor + 1);
  }
  assert.fail("complete production block " + start);
};
const platform = (source) => source.replaceAll('target_os = "windows"', 'feature = "windows"');
const tray = platform(read("src-tauri/src/tray_preferences.rs"))
  .replace(/^\/\/!.*$/gm, "")
  .replaceAll("tauri::", "crate::tauri::");
let visibility = read("src-tauri/src/tray_settings/windows.rs");
const declarations = [
  ...visibility.matchAll(/^#\[link\(name = "comctl32"\)\]\nunsafe extern "system" \{[^]*?^\}/gm),
];
assert.equal(declarations.length, 1, "exact tray subclass declaration");
visibility = visibility
  .replace(declarations[0][0], "")
  .replace(
    "use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};",
    "use crate::fake_tray_windows::{HWND, LPARAM, LRESULT, WPARAM, SetWindowSubclass, RemoveWindowSubclass, DefSubclassProc};",
  );
let traySettings = read("src-tauri/src/tray_settings.rs");
assert.equal(traySettings.split("mod windows;").length, 2);
traySettings = platform(
  traySettings.replace(
    "mod windows;",
    `mod windows {\n${visibility.replace(/^\/\/!.*\n/gm, "")}\n}`,
  ),
)
  .replace(/^\/\/!.*$/gm, "")
  .replaceAll("#[tauri::command]", "")
  .replaceAll("tauri::", "crate::tauri::");
const paths = platform(read("src-tauri/src/platform/autotype/paths.rs"))
  .replace(/^\/\/!.*$/gm, "")
  .replaceAll("std::env::current_exe", "crate::path_api::current_exe")
  .replaceAll("std::env::var_os", "crate::path_api::var_os")
  .replaceAll("std::path::MAIN_SEPARATOR", "crate::path_api::MAIN_SEPARATOR")
  .replaceAll("windows_sys::", "crate::path_api::windows_sys::");
const flags = block(read("src-tauri/src/config/store.rs"), "pub(crate) struct TrayPreferences");
const getter = block(
  read("src-tauri/src/config/store.rs"),
  "pub(crate) fn tray_preferences(&self)",
);
const capability = block(
  read("src-tauri/src/commands/config.rs"),
  "pub(crate) fn tray_preferences_supported(",
)
  .replaceAll("tauri::", "crate::tauri::")
  .replaceAll("#[cfg(desktop)]", '#[cfg(feature = "desktop")]')
  .replaceAll("#[cfg(not(desktop))]", '#[cfg(not(feature = "desktop"))]');
let fixture = read("tests/fixtures/tray-paths.rs");
for (const [marker, value] of [
  ["// PRODUCTION_TRAY", tray],
  ["// PRODUCTION_TRAY_SETTINGS", traySettings],
  ["// PRODUCTION_PATHS", paths],
  ["// PRODUCTION_FLAGS", flags],
  ["// PRODUCTION_GETTER", getter],
  ["// PRODUCTION_CAPABILITY", capability],
]) {
  assert.equal(fixture.split(marker + "\n").length, 2);
  fixture = fixture.replace(marker + "\n", value + "\n");
}
const lock = read("src-tauri/Cargo.lock");
const version = (name) => {
  const match = new RegExp(
    '\\[\\[package\\]\\]\\nname = "' + name + '"\\nversion = "([^"]+)"',
  ).exec(lock);
  assert(match, "locked " + name);
  return match[1];
};
const temp = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temp, "secpivot-tray-paths-"));
try {
  writeFileSync(join(workspace, "fixture.rs"), fixture);
  copyFileSync(join(root, "src-tauri/Cargo.lock"), join(workspace, "Cargo.lock"));
  writeFileSync(
    join(workspace, "Cargo.toml"),
    `[package]\nname="secpivot-tray-paths-fixture"\nversion="0.0.0"\nedition="2021"\n[lib]\npath="fixture.rs"\n[features]\ndefault=["windows","desktop"]\nwindows=[]\ndesktop=[]\n[dependencies]\nzeroize="=${version("zeroize")}"\nserde={version="=${version("serde")}",features=["derive"]}\ntokio={version="=${version("tokio")}",features=["time"]}\n[profile.dev]\ndebug=0\nincremental=false\n`,
  );
  for (const features of [[], ["--no-default-features"]]) {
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
        join(root, "src-tauri/target"),
        "--lib",
        ...features,
        "--",
        "--test-threads=1",
      ],
      { cwd: root, stdio: "inherit", env: { ...process.env, CARGO_BUILD_JOBS: "1" } },
    );
    if (result.error) throw result.error;
    if (result.status !== 0) {
      process.exitCode = result.status ?? 1;
      break;
    }
  }
} finally {
  const target = realpathSync(workspace);
  assert.equal(target, workspace);
  assert(target.startsWith(temp + sep));
  assert(basename(target).startsWith("secpivot-tray-paths-"));
  rmSync(target, { recursive: true });
}
