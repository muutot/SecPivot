import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const read = (file) => readFileSync(join(root, file), "utf8").replaceAll("\r\n", "\n");
const complete = (source, expression, label) => {
  const matches = [...source.matchAll(expression)];
  assert.equal(matches.length, 1, `Expected one complete production ${label}`);
  return matches[0][0];
};
const fn = (source, name) =>
  complete(
    source,
    new RegExp(`^(?:pub(?:\\(crate\\))? )?(?:async )?fn ${name}(?:<[^\\n>]+>)?\\([^]*?^}`, "gm"),
    name,
  );
const declaration = (source, name, kind) =>
  complete(
    source,
    new RegExp(`^(?:#\\[[^\\n]+\\]\\n)*(?:pub(?:\\(crate\\))? )?${kind} ${name}\\b[^]*?^}`, "gm"),
    name,
  );
const implementation = (source, name, trait = "") =>
  complete(
    source,
    new RegExp(`^impl ${trait ? `${trait} for ` : ""}${name} \\{[^]*?^}`, "gm"),
    `${trait} ${name}`,
  );
const commands = read("src-tauri/src/commands/vault.rs");
const commandModule = read("src-tauri/src/commands/mod.rs");
const native = read("src-tauri/src/lib.rs");
const menu = read("src-tauri/src/entry_menu.rs");
const matching = read("src-tauri/src/vault/autotype_matching.rs");
const dto = read("src-tauri/src/vault/dto.rs");
const autotype = read("src-tauri/src/platform/autotype.rs");
const contextStart = autotype.indexOf("#[derive(Debug, Clone, Default)]");
const contextEnd = autotype.indexOf("/// One resolved auto-type action.", contextStart);
assert(contextStart > 0 && contextEnd > contextStart);
const context = autotype.slice(contextStart, contextEnd);
const secretContext = complete(menu, /^struct SecretContext\([^\n]+;/gm, "SecretContext");
const menuShapes = [
  declaration(menu, "Action", "enum"),
  declaration(menu, "Target", "struct"),
  declaration(menu, "Request", "struct"),
  declaration(menu, "FocusPhase", "enum"),
  declaration(menu, "FocusActivity", "struct"),
  implementation(menu, "FocusActivity"),
  declaration(menu, "FocusLeaseEvent", "struct"),
  declaration(menu, "EntryMenuState", "struct"),
  declaration(menu, "ActivityPermit", "struct"),
  implementation(menu, "ActivityPermit", "Drop"),
  declaration(menu, "Prepared", "enum"),
  secretContext,
  implementation(menu, "SecretContext", "Drop"),
].join("\n\n");
const sources = [
  ["// PRODUCTION_CONTEXT", context],
  [
    "// PRODUCTION_AUTOTYPE_SHAPES",
    [
      `mod autotype_matching {\n${[
        declaration(matching, "AutoTypeMode", "enum"),
        declaration(matching, "AutoTypeAction", "enum"),
        declaration(matching, "AutoTypePickRequest", "struct"),
      ].join(
        "\n\n",
      )}\n}\npub(crate) use autotype_matching::{AutoTypeMode, AutoTypeAction, AutoTypePickRequest};`,
      declaration(dto, "AutotypeCandidate", "struct"),
      declaration(dto, "AutoTypeOtpStatus", "enum"),
      declaration(dto, "AutoTypeOtpResult", "struct"),
    ].join("\n\n"),
  ],
  ["// PRODUCTION_WITH_VAULT_SESSION", fn(commandModule, "with_vault_session")],
  ["// PRODUCTION_AUTO_TYPE", fn(commands, "auto_type")],
  ["// PRODUCTION_AUTOTYPE_PICK", fn(commands, "autotype_pick")],
  ["// PRODUCTION_GLOBAL", fn(native, "handle_matching_autotype_hotkey")],
  ["// PRODUCTION_CONFIGURED_PICKER", fn(native, "configured_autotype_picker")],
  ["// PRODUCTION_MENU_SHAPES", menuShapes],
  ["// PRODUCTION_ACTION_CURRENT", fn(menu, "action_activity_current")],
  ["// PRODUCTION_RELEASE_ACTIVITY", fn(menu, "release_activity")],
  ["// PRODUCTION_EMIT_ACTIVITY", fn(menu, "emit_activity")],
  ["// PRODUCTION_PERFORM", fn(menu, "perform")],
  ["// PRODUCTION_FINISH_COPY", fn(menu, "finish_copy")],
];
const adapt = (source) =>
  source
    .replaceAll("tauri::", "crate::tauri::")
    .replaceAll("#[cfg(desktop)]", '#[cfg(feature = "desktop-fixture")]')
    .replaceAll('target_os = "windows"', 'feature = "windows-fixture"');
let fixture = read("tests/fixtures/autotype-values-command.rs");
for (const [marker, original] of sources) {
  assert.equal(fixture.split(marker).length, 2, marker);
  fixture = fixture.replace(marker, adapt(original));
}
const lockBytes = readFileSync(join(root, "src-tauri/Cargo.lock"));
const lock = lockBytes.toString("utf8").replaceAll("\r\n", "\n");
const version = (name) => {
  const match = lock.match(new RegExp(`^name = "${name}"\\nversion = "([^"]+)"$`, "m"));
  assert(match, `Missing locked ${name}`);
  return match[1];
};
const temporaryRoot = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temporaryRoot, "secpivot-autotype-values-command-"));
try {
  writeFileSync(join(workspace, "fixture.rs"), fixture);
  writeFileSync(join(workspace, "Cargo.lock"), lockBytes);
  writeFileSync(
    join(workspace, "Cargo.toml"),
    `[package]\nname = "secpivot-autotype-values-command-fixture"\nversion = "0.0.0"\nedition = "2021"\n[features]\ndefault = ["desktop-fixture"]\ndesktop-fixture = []\nwindows-fixture = []\n[lib]\npath = "fixture.rs"\n[dependencies]\nzeroize = "=${version("zeroize")}"\nuuid = "=${version("uuid")}"\nserde = { version = "=${version("serde")}", features = ["derive"] }\nserde_json = "=${version("serde_json")}"\n[profile.dev]\ndebug = 0\nincremental = false\n`,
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
  assert(basename(resolved).startsWith("secpivot-autotype-values-command-"));
  rmSync(resolved, { recursive: true });
}
