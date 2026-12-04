import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (path) => readFileSync(join(root, path), "utf8").replaceAll("\r\n", "\n");
const original = read("src-tauri/src/commands/clipboard.rs");
const boundary = original.indexOf("#[cfg(test)]\nmod tests");
assert(boundary > 0);
const schedulerOriginal = read("src-tauri/src/commands/clipboard/scheduler.rs");
const schedulerBoundary = schedulerOriginal.indexOf("#[cfg(test)]\nmod tests");
assert(schedulerBoundary > 0);
const scheduler =
  schedulerOriginal.slice(0, schedulerBoundary) +
  "\n#[cfg(test)]\nimpl<T: Send + 'static> LatestDeadline<T> { pub(super) fn reset_fixture(&self) { let mut state = self.state.lock().unwrap(); state.generation = state.generation.wrapping_add(1); state.pending = None; state.stopped = false; self.wake.notify_one(); } }\n";
const adapt = (body) =>
  body
    .replaceAll("#[tauri::command]", "")
    .replaceAll("tauri::", "crate::tauri::")
    .replaceAll("windows_sys::", "crate::windows_sys::")
    .replaceAll('target_os = "windows"', 'feature = "windows-fixture"')
    .replaceAll("all(desktop, ", 'all(feature = "desktop-fixture", ')
    .replaceAll("#[cfg(desktop)]", '#[cfg(feature = "desktop-fixture")]')
    .replaceAll("#[cfg(not(desktop))]", '#[cfg(not(feature = "desktop-fixture"))]')
    .replaceAll("#[cfg(any(desktop, test))]", '#[cfg(any(feature = "desktop-fixture", test))]');
const source = adapt(
  original.slice(0, boundary).replace("mod scheduler;", `mod scheduler {\n${scheduler}\n}`),
);
const exitBody = original.match(/^pub\(crate\) fn clear_our_copy_on_exit[\s\S]*?^\}/m)?.[0];
assert(exitBody, "Current complete exit cleanup body must be included");
assert(
  source.includes(adapt(exitBody)),
  "Adapt only platform/import seams; preserve complete exit cleanup body",
);
const fixture = read("tests/fixtures/entry-menu-publication.rs");
assert.equal(fixture.split("// PRODUCTION_CLIPBOARD_COMMANDS").length, 2);
const lock = read("src-tauri/Cargo.lock");
const version = (name) => {
  const match = lock.match(new RegExp(`^name = "${name}"\\nversion = "([0-9.]+)"$`, "m"));
  assert(match, `Missing locked ${name}`);
  return match[1];
};
const temporaryRoot = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temporaryRoot, "secpivot-entry-menu-publication-"));
try {
  writeFileSync(
    join(workspace, "fixture.rs"),
    fixture.replace("// PRODUCTION_CLIPBOARD_COMMANDS", source),
  );
  writeFileSync(join(workspace, "Cargo.lock"), lock);
  writeFileSync(
    join(workspace, "Cargo.toml"),
    `[package]\nname = "secpivot-entry-menu-publication-fixture"\nversion = "0.0.0"\nedition = "2021"\n[features]\ndefault = ["windows-fixture", "desktop-fixture"]\nwindows-fixture = []\ndesktop-fixture = []\n[dependencies]\nzeroize = "=${version("zeroize")}"\nserde = { version = "=${version("serde")}", features = ["derive"] }\nsha2 = "=${version("sha2")}"\n[lib]\npath = "fixture.rs"\n[profile.dev]\ndebug = 0\nincremental = false\n`,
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
  assert(basename(resolved).startsWith("secpivot-entry-menu-publication-"));
  rmSync(resolved, { recursive: true });
}
