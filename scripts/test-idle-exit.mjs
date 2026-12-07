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
const adapt = (text) =>
  text
    .replaceAll("\r\n", "\n")
    .replaceAll("#[tauri::command]", "")
    .replaceAll("tauri::", "crate::tauri::")
    .replaceAll("#[cfg(desktop)]", '#[cfg(feature = "fixture-desktop")]')
    .replaceAll("#[cfg(not(desktop))]", '#[cfg(not(feature = "fixture-desktop"))]')
    .replaceAll("cfg!(desktop)", 'cfg!(feature = "fixture-desktop")')
    .replaceAll('target_os = "windows"', 'feature = "fixture-windows"');
const core = readFileSync(join(root, "src-tauri/src/system_lock.rs"), "utf8");
let windows = readFileSync(join(root, "src-tauri/src/system_lock/windows.rs"), "utf8").replaceAll(
  "\r\n",
  "\n",
);
const externs = [
  ...windows.matchAll(
    /^#\[link\(name = "(?:comctl32|wtsapi32)"\)\]\nunsafe extern "system" \{[^]*?^\}/gm,
  ),
];
assert.equal(externs.length, 2, "exact native API declarations");
for (const match of externs) windows = windows.replace(match[0], "");
windows = windows.replace(
  "use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};",
  "use crate::fake_windows::{HWND, LPARAM, LRESULT, WPARAM, SetWindowSubclass, RemoveWindowSubclass, DefSubclassProc, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification};",
);
assert.equal(core.split("mod windows;").length, 2);
const systemWorker = readFileSync(join(root, "src-tauri/src/system_lock/worker.rs"), "utf8")
  .replaceAll("\r\n", "\n")
  .replace(/^\/\/!.*\n/gm, "");
assert.equal(core.split("mod worker;").length, 2);
const systemLock = adapt(
  core
    .replace("mod windows;", `mod windows {\n${windows}\n// PRODUCTION_WINDOWS_TESTS\n}`)
    .replace("mod worker;", `mod worker {\n${systemWorker}\n}`),
);
const command = adapt(readFileSync(join(root, "src-tauri/src/commands/entry_list.rs"), "utf8"));
// Include the complete final app.run call. Only the already established
// platform/import seams adapt; the real event callback is not reconstructed.
const library = readFileSync(join(root, "src-tauri/src/lib.rs"), "utf8").replaceAll("\r\n", "\n");
const runPrefix = "    app.run(|_app_handle, event| {\n";
const runSuffix = "    });\n}\n";
assert.equal(library.split(runPrefix).length, 2);
assert(library.endsWith(runSuffix));
const runEvent = adapt(library.slice(library.indexOf(runPrefix), -"}\n".length));
// These two complete adapter bodies contain no string-literal braces. Preserve
// their signatures and admission closures; only platform/API roots adapt.
function functionSource(path, name) {
  const source = readFileSync(join(root, path), "utf8").replaceAll("\r\n", "\n");
  const match = new RegExp(`pub\\(crate\\) (?:async )?fn ${name}\\(`).exec(source);
  const start = match?.index ?? -1;
  assert(start >= 0);
  const brace = source.indexOf("{", start);
  let depth = 1,
    end = brace + 1;
  while (depth && end < source.length) {
    if (source[end] === "{") depth++;
    if (source[end] === "}") depth--;
    end++;
  }
  assert.equal(depth, 0);
  return adapt(source.slice(start, end));
}
let fixture = readFileSync(join(root, "tests/fixtures/idle-exit.rs"), "utf8").replaceAll(
  "\r\n",
  "\n",
);
for (const [marker, body] of [
  ["// PRODUCTION_SYSTEM_LOCK", systemLock],
  ["// PRODUCTION_ENTRY_LIST_COMMAND", command],
  ["// PRODUCTION_RUN_EVENT", runEvent],
  [
    "// PRODUCTION_CLOSE_SYSTEM_NATIVE",
    functionSource("src-tauri/src/commands/vault_close.rs", "close_workspace_for_system_native"),
  ],
  [
    "// PRODUCTION_BACKGROUND_FINISH",
    functionSource("src-tauri/src/commands/vault_close.rs", "finish_background_lock"),
  ],
  [
    "// PRODUCTION_BACKGROUND_FAILURE",
    functionSource("src-tauri/src/commands/vault_close.rs", "show_background_lock_failure"),
  ],
  [
    "// PRODUCTION_CLOSE_SYSTEM_ADAPTER",
    functionSource("src-tauri/src/commands/vault_close.rs", "close_workspace_for_system"),
  ],
  [
    "// PRODUCTION_CLOSE_ALL_COMMAND",
    functionSource("src-tauri/src/commands/vault.rs", "close_all_vaults"),
  ],
]) {
  assert.equal(fixture.split(marker + "\n").length, 2);
  fixture = fixture.replace(marker + "\n", body + "\n");
}
const windowsTests = fixture.match(/\/\/ BEGIN_WINDOWS_TESTS\n([^]*?)\/\/ END_WINDOWS_TESTS/)?.[1];
assert(windowsTests);
assert.equal(fixture.split("// PRODUCTION_WINDOWS_TESTS").length, 2);
fixture = fixture.replace("// PRODUCTION_WINDOWS_TESTS", windowsTests);
fixture = fixture.replace(/\/\/ BEGIN_WINDOWS_TESTS\n[^]*?\/\/ END_WINDOWS_TESTS/, "");
let idle = readFileSync(join(root, "src-tauri/src/idle_lock.rs"), "utf8").replaceAll("\r\n", "\n");
// Include the complete native timer and activity admission modules. Their OS,
// managed-state and scheduling boundaries are supplied by the fixture.
for (const name of ["application", "worker"]) {
  const marker = `mod ${name};`;
  assert.equal(idle.split(marker).length, 2);
  let body = readFileSync(join(root, `src-tauri/src/idle_lock/${name}.rs`), "utf8")
    .replaceAll("\r\n", "\n")
    .replace(/^\/\/!.*\n/gm, "")
    .replaceAll("use tauri_plugin_dialog::", "use crate::tauri_plugin_dialog::");
  if (name === "worker") body += "\n// PRODUCTION_IDLE_WORKER_CONTROLS\n";
  idle = idle.replace(marker, `mod ${name} {\n${body}\n}`);
}
const inputExterns = [
  ...idle.matchAll(
    /#\[link\(name = "(?:user32|kernel32)"\)\]\n\s*unsafe extern "system" \{[^]*?\n\s*\}/g,
  ),
];
assert.equal(inputExterns.length, 2);
for (const match of inputExterns) idle = idle.replace(match[0], "");
idle =
  "use crate::fake_input::{GetLastInputInfo, GetTickCount64};\n" + idle.replace(/^\/\/!.*\n/gm, "");
const exit = readFileSync(join(root, "src-tauri/src/exit.rs"), "utf8")
  .replaceAll("\r\n", "\n")
  .replace(/^\/\/!.*\n/gm, "")
  .replace("use tauri_plugin_dialog::", "use crate::tauri_plugin_dialog::");
for (const [marker, body] of [
  ["// PRODUCTION_IDLE_LOCK", adapt(idle)],
  ["// PRODUCTION_EXIT", adapt(exit)],
  [
    "// PRODUCTION_CLOSE_IDLE_ADAPTER",
    functionSource("src-tauri/src/commands/vault_close.rs", "close_workspace_for_idle"),
  ],
]) {
  assert.equal(fixture.split(marker + "\n").length, 2);
  fixture = fixture.replace(marker + "\n", body + "\n");
}
// Move the private test controls into the real worker module after insertion.
const controls = fixture.match(
  /\/\/ BEGIN_IDLE_WORKER_CONTROLS\n([^]*?)\/\/ END_IDLE_WORKER_CONTROLS/,
)?.[1];
assert(controls);
assert.equal(fixture.split("// PRODUCTION_IDLE_WORKER_CONTROLS").length, 2);
fixture = fixture.replace("// PRODUCTION_IDLE_WORKER_CONTROLS", controls);
fixture = fixture.replace(
  /\/\/ BEGIN_IDLE_WORKER_CONTROLS\n[^]*?\/\/ END_IDLE_WORKER_CONTROLS/,
  "",
);
const lock = readFileSync(join(root, "src-tauri/Cargo.lock"), "utf8");
const version = (name) => {
  const match = new RegExp(
    '\\[\\[package\\]\\]\\r?\\nname = "' + name + '"\\r?\\nversion = "([^"]+)"',
  ).exec(lock);
  assert(match);
  return match[1];
};
const temporaryRoot = realpathSync(tmpdir()),
  workspace = mkdtempSync(join(temporaryRoot, "secpivot-idle-exit-"));
try {
  writeFileSync(join(workspace, "fixture.rs"), fixture);
  copyFileSync(join(root, "src-tauri/Cargo.lock"), join(workspace, "Cargo.lock"));
  writeFileSync(
    join(workspace, "Cargo.toml"),
    `[package]\nname = "secpivot-idle-exit-fixture"\nversion = "0.0.0"\nedition = "2021"\n[lib]\npath = "fixture.rs"\n[features]\nfixture-windows = []\nfixture-desktop = []\n[dependencies]\nserde = { version = "=${version("serde")}", features = ["derive"] }\nserde_json = "=${version("serde_json")}"\nuuid = { version = "=${version("uuid")}", features = ["v4"] }\ntokio = { version = "=${version("tokio")}", features = ["rt-multi-thread", "sync", "time", "macros"] }\n[profile.dev]\ndebug = 0\nincremental = false\n`,
  );
  for (const args of [["--features", "fixture-windows,fixture-desktop"], []]) {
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
        ...args,
        "--",
        "--test-threads=1",
        "idle_exit_tests",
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
  const resolved = realpathSync(workspace);
  assert.equal(resolved, workspace);
  assert(resolved.startsWith(temporaryRoot + sep));
  assert(basename(resolved).startsWith("secpivot-idle-exit-"));
  rmSync(resolved, { recursive: true });
}
