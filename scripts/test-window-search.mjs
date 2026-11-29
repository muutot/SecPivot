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
const source = readFileSync(join(root, "src-tauri/src/window_search.rs"), "utf8")
  .replaceAll("\r\n", "\n")
  .replaceAll("#[tauri::command]", "")
  .replaceAll("tauri::", "crate::tauri::");
const signal = readFileSync(join(root, "src-tauri/src/vault/session_end.rs"), "utf8").replaceAll(
  "\r\n",
  "\n",
);
const setup = readFileSync(join(root, "src-tauri/src/lib.rs"), "utf8").replaceAll("\r\n", "\n");
const startupStart = setup.indexOf("if config.general.start_minimized_and_locked {");
assert(startupStart >= 0, "current startup branch");
let depth = 0,
  startupEnd = -1;
for (let cursor = setup.indexOf("{", startupStart); cursor < setup.length; cursor++) {
  if (setup[cursor] === "{") depth++;
  if (setup[cursor] === "}" && --depth === 0) {
    startupEnd = cursor + 1;
    break;
  }
}
assert(startupEnd > startupStart);
const startup = setup.slice(startupStart, startupEnd);
let fixture = readFileSync(join(root, "tests/fixtures/window-search.rs"), "utf8");
for (const [marker, body] of [
  ["// PRODUCTION_WINDOW_SEARCH", source],
  ["// PRODUCTION_SESSION_END", signal],
  ["// PRODUCTION_STARTUP", startup],
]) {
  assert.equal(fixture.split(marker).length, 2);
  fixture = fixture.replace(marker, body);
}
const lock = readFileSync(join(root, "src-tauri/Cargo.lock"), "utf8");
const version = (name) => {
  const match = new RegExp(
    '\\[\\[package\\]\\]\\r?\\nname = "' + name + '"\\r?\\nversion = "([^"]+)"',
  ).exec(lock);
  assert(match, "repository locked dependency " + name);
  return match[1];
};
const temporaryRoot = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temporaryRoot, "secpivot-window-search-"));
try {
  writeFileSync(join(workspace, "fixture.rs"), fixture);
  copyFileSync(join(root, "src-tauri/Cargo.lock"), join(workspace, "Cargo.lock"));
  writeFileSync(
    join(workspace, "Cargo.toml"),
    `[package]\nname = "secpivot-window-search-fixture"\nversion = "0.0.0"\nedition = "2021"\n[lib]\npath = "fixture.rs"\n[dependencies]\nserde = { version = "=${version("serde")}", features = ["derive"] }\nserde_json = "=${version("serde_json")}"\nuuid = { version = "=${version("uuid")}", features = ["v4"] }\n[profile.dev]\ndebug = 0\nincremental = false\n`,
  );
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
      "--",
      "--test-threads=1",
    ],
    { cwd: root, stdio: "inherit", env: { ...process.env, CARGO_BUILD_JOBS: "1" } },
  );
  if (result.error) throw result.error;
  process.exitCode = result.status ?? 1;
} finally {
  const resolved = realpathSync(workspace);
  assert.equal(resolved, workspace);
  assert(resolved.startsWith(temporaryRoot + sep));
  assert(basename(resolved).startsWith("secpivot-window-search-"));
  rmSync(resolved, { recursive: true });
}
