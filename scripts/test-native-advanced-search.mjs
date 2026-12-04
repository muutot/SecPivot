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
assert.equal(process.argv.length, 2);
const read = (path) => readFileSync(join(root, path), "utf8").replaceAll("\r\n", "\n");
const module = read("src-tauri/src/commands/advanced_search.rs");
assert.equal((module.match(/#\[tauri::command\]/g) || []).length, 4);
const body = module.replaceAll("#[tauri::command]\n", "").replaceAll("tauri::", "crate::tauri::");
let fixture = read("tests/fixtures/native-advanced-search.rs");
assert.equal(fixture.split("// PRODUCTION_ADVANCED_SEARCH_MODULE").length, 2);
fixture = fixture.replace("// PRODUCTION_ADVANCED_SEARCH_MODULE", body);
const expiryModule = read("src-tauri/src/vault/expiry_find.rs");
const expiryStart = expiryModule.indexOf("#[derive(Clone, Copy, serde::Deserialize)]");
const expiryEnd = expiryModule.indexOf("impl VaultSession {");
assert(expiryStart > 0 && expiryEnd > expiryStart, "complete actual expiry enum and window");
const expiryBody =
  "use chrono::{DateTime, Datelike, Duration as DateDuration, Local, Months, NaiveDateTime, TimeZone, Utc};\n" +
  expiryModule.slice(expiryStart, expiryEnd);
assert.equal(fixture.split("// PRODUCTION_EXPIRY_WINDOW_MODULE").length, 2);
fixture = fixture.replace("// PRODUCTION_EXPIRY_WINDOW_MODULE", expiryBody);
const lock = read("src-tauri/Cargo.lock");
const version = (name) => {
  const match = new RegExp(
    '\\[\\[package\\]\\]\\nname = "' + name + '"\\nversion = "([^"]+)"',
  ).exec(lock);
  assert(match, name + " locked");
  return match[1];
};
const temporaryRoot = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temporaryRoot, "secpivot-native-advanced-search-"));
try {
  writeFileSync(join(workspace, "fixture.rs"), fixture);
  copyFileSync(join(root, "src-tauri/Cargo.lock"), join(workspace, "Cargo.lock"));
  writeFileSync(
    join(workspace, "Cargo.toml"),
    `[package]\nname = "secpivot-native-advanced-search-fixture"\nversion = "0.0.0"\nedition = "2021"\n[lib]\npath = "fixture.rs"\n[dependencies]\nchrono = { version = "=${version("chrono")}" }\nserde = { version = "=${version("serde")}", features = ["derive"] }\nuuid = { version = "=${version("uuid")}", features = ["v4"] }\ntokio = { version = "=${version("tokio")}", features = ["rt-multi-thread", "sync", "time", "macros"] }\n[profile.dev]\ndebug = 0\nincremental = false\n`,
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
      process.env.CARGO_TARGET_DIR || join(root, "src-tauri/target"),
      "--lib",
      "--",
      "--test-threads=1",
    ],
    { cwd: root, stdio: "inherit", env: { ...process.env, CARGO_BUILD_JOBS: "1" } },
  );
  if (result.error) throw result.error;
  process.exitCode = result.status ?? 1;
} finally {
  const path = realpathSync(workspace);
  assert.equal(path, workspace);
  assert(path.startsWith(temporaryRoot + sep));
  assert(basename(path).startsWith("secpivot-native-advanced-search-"));
  rmSync(path, { recursive: true });
}
