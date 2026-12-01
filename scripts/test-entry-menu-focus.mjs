import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const source = readFileSync(join(root, "src-tauri/src/platform/focus/entry_menu.rs"), "utf8")
  .replaceAll("\r\n", "\n")
  .replace(/^\/\/!.*\n/gm, "")
  .replaceAll("windows_sys::", "crate::windows_sys::")
  .replaceAll("tauri::", "crate::tauri::")
  .replaceAll('target_os = "windows"', 'feature = "windows-fixture"');
const fixture = readFileSync(join(root, "tests/fixtures/entry-menu-focus.rs"), "utf8");
assert.equal(fixture.split("// PRODUCTION_ENTRY_MENU_FOCUS").length, 2);
const handoff = readFileSync(join(root, "src-tauri/src/platform/focus/drop_to_back.rs"), "utf8")
  .replaceAll("\r\n", "\n")
  .replace(/^\/\/!.*\n/gm, "")
  .replaceAll("windows_sys::", "crate::windows_sys::")
  .replaceAll("tauri::", "crate::tauri::")
  .replaceAll('target_os = "windows"', 'feature = "windows-fixture"')
  .replace("#[cfg(test)]\nmod tests;", "");
assert.equal(fixture.split("// PRODUCTION_EXACT_HANDOFF").length, 2);
const temporaryRoot = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temporaryRoot, "secpivot-entry-menu-focus-"));
try {
  writeFileSync(
    join(workspace, "fixture.rs"),
    fixture
      .replace("// PRODUCTION_ENTRY_MENU_FOCUS", source)
      .replace("// PRODUCTION_EXACT_HANDOFF", handoff),
  );
  writeFileSync(
    join(workspace, "Cargo.toml"),
    '[package]\nname = "secpivot-entry-menu-focus-fixture"\nversion = "0.0.0"\nedition = "2021"\n[features]\ndefault = ["windows-fixture"]\nwindows-fixture = []\n[lib]\npath = "fixture.rs"\n[profile.dev]\ndebug = 0\nincremental = false\n',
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
      process.env.CARGO_TARGET_DIR ?? join(root, "src-tauri/target"),
      "--lib",
      "--",
      "--test-threads=1",
    ],
    { cwd: root, stdio: "inherit", env: process.env },
  );
  if (result.error) throw result.error;
  process.exitCode = result.status ?? 1;
} finally {
  const resolved = realpathSync(workspace);
  assert.equal(resolved, workspace);
  assert(resolved.startsWith(temporaryRoot + sep));
  assert(basename(resolved).startsWith("secpivot-entry-menu-focus-"));
  rmSync(resolved, { recursive: true });
}
