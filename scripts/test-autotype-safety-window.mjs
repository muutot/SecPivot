import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const current = readFileSync(
  join(root, "src-tauri/src/platform/autotype/safety.rs"),
  "utf8",
).replaceAll("\r\n", "\n");
const typeStart = current.indexOf("#[derive(Clone, PartialEq, Eq)]");
const typeEnd = current.indexOf("\nenum Filter", typeStart);
const bodyStart = current.indexOf("pub(super) fn foreground_snapshot()");
const bodyEnd = current.indexOf("\n#[cfg(test)]", bodyStart);
assert(typeStart >= 0 && typeEnd > typeStart && bodyStart >= 0 && bodyEnd > bodyStart);
const source = [current.slice(typeStart, typeEnd), current.slice(bodyStart, bodyEnd)]
  .join("\n")
  .replaceAll("windows_sys::", "crate::windows_sys::")
  .replaceAll('target_os = "windows"', 'feature = "windows-fixture"');
const fixture = readFileSync(join(root, "tests/fixtures/autotype-safety-window.rs"), "utf8");
assert.equal(fixture.split("// PRODUCTION_AUTOTYPE_SNAPSHOT").length, 2);
const temporaryRoot = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temporaryRoot, "secpivot-autotype-safety-window-"));
try {
  writeFileSync(
    join(workspace, "fixture.rs"),
    fixture.replace("// PRODUCTION_AUTOTYPE_SNAPSHOT", source),
  );
  writeFileSync(
    join(workspace, "Cargo.toml"),
    '[package]\nname = "secpivot-autotype-safety-window-fixture"\nversion = "0.0.0"\nedition = "2021"\n[features]\ndefault = ["windows-fixture"]\nwindows-fixture = []\n[lib]\npath = "fixture.rs"\n[profile.dev]\ndebug = 0\nincremental = false\n',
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
  assert(basename(resolved).startsWith("secpivot-autotype-safety-window-"));
  rmSync(resolved, { recursive: true });
}
