import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (path) => readFileSync(join(root, path), "utf8").replaceAll("\r\n", "\n");
const stripTests = (source) => {
  const end = source.indexOf("\n#[cfg(test)]");
  assert(end > 0);
  return source.slice(0, end);
};
let autotype = stripTests(read("src-tauri/src/platform/autotype.rs"));
for (const name of ["comments", "replay", "safety"]) {
  const marker = name === "comments" ? `pub(crate) mod ${name};` : `mod ${name};`;
  assert.equal(autotype.split(marker).length, 2);
  autotype = autotype.replace(
    marker,
    `mod ${name} {\n${stripTests(read(`src-tauri/src/platform/autotype/${name}.rs`)).replace(/^\/\/!.*\n/gm, "")}\n}`,
  );
}
const focus = read("src-tauri/src/platform/focus.rs");
const focusStart = focus.indexOf("pub(crate) fn send_text_to_foreground_admitted(");
assert(focusStart > 0);
const tcato = focus.slice(focusStart);
assert.equal(tcato.match(/pub\(crate\) fn send_text_to_foreground_admitted\(/g)?.length, 1);
const registry = read("src-tauri/src/vault/sessions.rs");
const originStart = registry.indexOf("pub(crate) fn autotype_origin_current(");
const originEnd = registry.indexOf("\n    pub(crate) fn entry_menu_action_allowed", originStart);
assert(originStart > 0 && originEnd > originStart);
const origin = registry.slice(originStart, originEnd);
const security = read("src-tauri/src/vault/security.rs");
const captureStart = security.indexOf("pub(crate) fn autotype_origin(&self)");
const captureEnd = security.indexOf("\n    pub(crate) fn prepare_password_autotype", captureStart);
assert(captureStart > 0 && captureEnd > captureStart);
const capture = security.slice(captureStart, captureEnd);
const typesStart = autotype.indexOf("#[derive(Debug, Clone, Default)]");
const typesEnd = autotype.indexOf("/// Special keys understood", typesStart);
assert(typesStart > 0 && typesEnd > typesStart);
const cleanup = autotype
  .slice(typesStart, typesEnd)
  .replaceAll(": String", ": ObservedText")
  .replace("Text(String)", "Text(ObservedText)");
const adapt = (source) =>
  source
    .replaceAll("tauri::", "crate::tauri::")
    .replaceAll("use enigo::", "use crate::enigo::")
    .replaceAll("windows_sys::", "crate::windows_sys::")
    .replaceAll("#[cfg(desktop)]", '#[cfg(feature = "desktop-fixture")]')
    .replaceAll('target_os = "windows"', 'feature = "windows-fixture"');
let fixture = read("tests/fixtures/autotype-replay.rs");
for (const [marker, source] of [
  ["// PRODUCTION_AUTOTYPE", autotype],
  ["// PRODUCTION_TCATO", tcato],
  ["// PRODUCTION_ORIGIN_CURRENT", origin],
  ["// PRODUCTION_ORIGIN_CAPTURE", capture],
  ["// PRODUCTION_OWNED_CLEANUP", cleanup],
]) {
  assert.equal(fixture.split(marker).length, 2);
  fixture = fixture.replace(marker, adapt(source));
}
const lock = read("src-tauri/Cargo.lock");
const version = (name) => {
  const match = lock.match(new RegExp(`name = "${name}"\\nversion = "([^"]+)"`));
  assert(match, name);
  return match[1];
};
const temporaryRoot = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temporaryRoot, "secpivot-autotype-replay-"));
try {
  writeFileSync(join(workspace, "fixture.rs"), fixture);
  writeFileSync(
    join(workspace, "Cargo.toml"),
    `[package]\nname = "secpivot-autotype-replay-fixture"\nversion = "0.0.0"\nedition = "2021"\n[features]\ndefault = ["desktop-fixture", "windows-fixture"]\ndesktop-fixture = []\nwindows-fixture = []\n[lib]\npath = "fixture.rs"\n[dependencies]\nzeroize = "=${version("zeroize")}"\nregex = "=${version("regex")}"\nuuid = "=${version("uuid")}"\n[profile.dev]\ndebug = 0\nincremental = false\n`,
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
  assert(basename(resolved).startsWith("secpivot-autotype-replay-"));
  rmSync(resolved, { recursive: true });
}
