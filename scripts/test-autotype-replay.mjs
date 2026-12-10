import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (path) => readFileSync(join(root, path), "utf8").replaceAll("\r\n", "\n");
const stripTests = (source) => {
  source = source.replace(/\n#\[cfg\(test\)\]\nmod [a-z0-9_]+;/g, "\n");
  const end = source.indexOf("\n#[cfg(test)]");
  return end < 0 ? source : source.slice(0, end);
};
let autotype = stripTests(read("src-tauri/src/platform/autotype.rs"));
// Include each complete production module; only tests and inner documentation
// are removed. Value substitution, metadata and REF parsing are never stubbed.
for (const name of [
  "comments",
  "metadata",
  "paths",
  "values",
  "picking",
  "timing",
  "keys",
  "modifiers",
  "syntax",
  "input",
  "replay",
  "safety",
  "layout",
  "window",
]) {
  const marker = [
    "comments",
    "metadata",
    "paths",
    "values",
    "picking",
    "timing",
    "keys",
    "modifiers",
    "syntax",
    "layout",
    "window",
  ].includes(name)
    ? `pub(crate) mod ${name};`
    : `mod ${name};`;
  assert.equal(autotype.split(marker).length, 2);
  let production = stripTests(read(`src-tauri/src/platform/autotype/${name}.rs`)).replace(
    /^\/\/!.*\n/gm,
    "",
  );
  if (name === "values") {
    for (const child of ["transforms", "regex_replace"]) {
      const body = stripTests(read(`src-tauri/src/platform/autotype/values/${child}.rs`)).replace(
        /^\/\/!.*\n/gm,
        "",
      );
      const declaration = `mod ${child};`;
      assert.equal(production.split(declaration).length, 2);
      production = production.replace(declaration, () => `mod ${child} {\n${body}\n}`);
    }
  }
  if (name === "picking") {
    const prompt = read("src-tauri/src/platform/autotype/picking/prompt.rs").replace(
      /^\/\/!.*\n/gm,
      "",
    );
    assert.equal(production.split("pub(crate) mod prompt;").length, 2);
    production = production.replace(
      "pub(crate) mod prompt;",
      () => `pub(crate) mod prompt {\n${prompt}\n// PRODUCTION_PROMPT_CONTROLS\n}`,
    );
  }
  if (name === "input") {
    production += `\n#[cfg(all(test, feature = "windows-fixture"))] mod fixture_tests {\n${read("tests/fixtures/autotype-owned-input.rs")}\n}`;
    production += `\n#[cfg(all(test, not(feature = "windows-fixture")))] mod other_fixture_tests {\n${read("tests/fixtures/autotype-owned-input-other.rs")}\n}`;
  }
  const visibility = marker.startsWith("pub(crate) ") ? "pub(crate) " : "";
  // Production replacement parsing contains dollar char literals. A function
  // replacer prevents JavaScript from interpreting $'/$`/$& inside Rust bytes.
  autotype = autotype.replace(marker, () => `${visibility}mod ${name} {\n${production}\n}`);
}
const focus = read("src-tauri/src/platform/focus.rs");
const focusStart = focus.indexOf("pub(crate) fn send_text_to_foreground_admitted(");
assert(focusStart > 0);
const tcato = focus.slice(focusStart);
assert.equal(tcato.match(/pub\(crate\) fn send_text_to_foreground_admitted\(/g)?.length, 1);
const destination = read("src-tauri/src/platform/focus/tcato_destination.rs").replace(
  /^\/\/!.*\n/gm,
  "",
);
const menuFocus = read("src-tauri/src/platform/focus/entry_menu.rs").replace(/^\/\/!.*\n/gm, "");
const handoff = stripTests(read("src-tauri/src/platform/focus/drop_to_back.rs")).replace(
  /^\/\/!.*\n/gm,
  "",
);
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
const cleanupObserver = `use crate::platform::autotype::modifiers;\n${cleanup}`;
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
  ["// PRODUCTION_TCATO_DESTINATION", destination],
  ["// PRODUCTION_MENU_FOCUS", menuFocus],
  ["// PRODUCTION_EXACT_HANDOFF", handoff],
  ["// PRODUCTION_ORIGIN_CURRENT", origin],
  ["// PRODUCTION_ORIGIN_CAPTURE", capture],
  ["// PRODUCTION_OWNED_CLEANUP", cleanupObserver],
]) {
  assert.equal(fixture.split(marker + "\n").length, 2);
  fixture = fixture.replace(marker + "\n", () => adapt(source) + "\n");
}
const controls = fixture.match(/\/\/ BEGIN_PROMPT_CONTROLS\n([^]*?)\/\/ END_PROMPT_CONTROLS/)?.[1];
assert(controls);
assert.equal(fixture.split("// PRODUCTION_PROMPT_CONTROLS").length, 2);
fixture = fixture.replace("// PRODUCTION_PROMPT_CONTROLS", () => controls);
fixture = fixture.replace(/\/\/ BEGIN_PROMPT_CONTROLS\n[^]*?\/\/ END_PROMPT_CONTROLS/, "");
const lockBytes = readFileSync(join(root, "src-tauri/Cargo.lock"));
const lock = lockBytes.toString("utf8").replaceAll("\r\n", "\n");
const version = (name) => {
  const match = lock.match(new RegExp(`^name = "${name}"\\nversion = "([^"]+)"$`, "m"));
  assert(match, name);
  return match[1];
};
// The lock contains several base64 releases; use the production 0.22 series.
const base64Version = lock.match(/^name = "base64"\nversion = "(0\.22\.[^"]+)"$/m)?.[1];
assert(base64Version, "Missing locked production base64 0.22");
const temporaryRoot = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temporaryRoot, "secpivot-autotype-replay-"));
try {
  writeFileSync(join(workspace, "fixture.rs"), fixture);
  // Cargo may update its disposable copy for the fixture package; the complete
  // repository lock and installed dependencies remain untouched.
  writeFileSync(join(workspace, "Cargo.lock"), lockBytes);
  writeFileSync(
    join(workspace, "Cargo.toml"),
    `[package]\nname = "secpivot-autotype-replay-fixture"\nversion = "0.0.0"\nedition = "2021"\n[features]\ndefault = ["desktop-fixture", "windows-fixture"]\ndesktop-fixture = []\nwindows-fixture = []\n[lib]\npath = "fixture.rs"\n[dependencies]\nzeroize = "=${version("zeroize")}"\nregex = "=${version("regex")}"\nuuid = { version = "=${version("uuid")}", features = ["v4"] }\nserde = { version = "=${version("serde")}", features = ["derive"] }\nserde_json = "=${version("serde_json")}"\nchrono = "=${version("chrono")}"\nurl = "=${version("url")}"\nbase64 = "=${base64Version}"\n[profile.dev]\ndebug = 0\nincremental = false\n`,
  );
  // A clean CI runner has not downloaded every transitive crate in the copied
  // repository lock. Prefetch the exact graph first; both assertion runs below
  // still execute with --offline and cannot silently change dependencies.
  const prefetch = spawnSync("cargo", ["fetch", "--manifest-path", join(workspace, "Cargo.toml")], {
    cwd: root,
    stdio: "inherit",
    env: process.env,
  });
  if (prefetch.error) throw prefetch.error;
  assert.equal(prefetch.status, 0, "autotype replay dependency prefetch failed");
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
  if (result.status === 0) {
    const other = spawnSync(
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
        "--no-default-features",
        "--features",
        "desktop-fixture",
        "--lib",
        "non_windows_modified_text_refusal",
        "--",
        "--test-threads=1",
      ],
      { cwd: root, stdio: "inherit", env: process.env },
    );
    if (other.error) throw other.error;
    process.exitCode = other.status ?? 1;
  }
} finally {
  const resolved = realpathSync(workspace);
  assert.equal(resolved, workspace);
  assert(resolved.startsWith(temporaryRoot + sep));
  assert(basename(resolved).startsWith("secpivot-autotype-replay-"));
  rmSync(resolved, { recursive: true });
}
