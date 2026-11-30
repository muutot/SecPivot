import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (path) => readFileSync(join(root, path), "utf8").replaceAll("\r\n", "\n");
const production = read("src-tauri/src/commands/autotype_otp.rs")
  .replace(/^\/\/!.*\n/gm, "")
  .replace("#[tauri::command]\n", "")
  .replaceAll("tauri::", "crate::tauri::");
assert(!production.includes("#[tauri::command]"));
let fixture = read("tests/fixtures/autotype-otp-command.rs");
assert.equal(fixture.split("// PRODUCTION_COMMAND").length, 2);
fixture = fixture.replace("// PRODUCTION_COMMAND", production);
const temporaryRoot = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temporaryRoot, "secpivot-autotype-otp-command-"));
try {
  writeFileSync(join(workspace, "fixture.rs"), fixture);
  writeFileSync(
    join(workspace, "Cargo.toml"),
    '[package]\nname="secpivot-autotype-otp-command-fixture"\nversion="0.0.0"\nedition="2021"\n[lib]\npath="fixture.rs"\n[profile.dev]\ndebug=0\nincremental=false\n',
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
    { cwd: root, stdio: "inherit", env: process.env },
  );
  if (result.error) throw result.error;
  process.exitCode = result.status ?? 1;
} finally {
  const resolved = realpathSync(workspace);
  assert.equal(resolved, workspace);
  assert(resolved.startsWith(temporaryRoot + sep));
  assert(basename(resolved).startsWith("secpivot-autotype-otp-command-"));
  rmSync(resolved, { recursive: true });
}
