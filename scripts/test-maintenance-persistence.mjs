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
const sessions = read("src-tauri/src/vault/sessions.rs");
const gateStart = sessions.indexOf("const PERSISTENCE_WAIT_TIMEOUT:");
const gateEnd = sessions.indexOf("#[derive(Default)]\nstruct SessionsInner {", gateStart);
assert(gateStart >= 0 && gateEnd > gateStart, "full actual gate and permit declarations");
const acquisition = [
  ...sessions.matchAll(/^    pub\(crate\) async fn acquire_persistence_async\([^]*?^    }/gm),
];
assert.equal(acquisition.length, 1);
const command = [
  ...read("src-tauri/src/commands/maintenance.rs").matchAll(
    /^pub\(crate\) async fn maintain_database\([^]*?^}/gm,
  ),
];
assert.equal(command.length, 1);
let fixture =
  read("tests/fixtures/maintenance-persistence.rs") +
  "\n" +
  read("tests/fixtures/entry-batch-command.rs");
const entryCommands = ["entry_tags", "entry_quick_edit"]
  .map((name) => {
    const source = read("src-tauri/src/commands/" + name + ".rs");
    return (
      "pub(crate) mod " +
      name +
      " {\n" +
      source.replaceAll("#[tauri::command]\n", "").replaceAll("tauri::", "crate::tauri::") +
      "\n}"
    );
  })
  .join("\n");
const admission = [
  ...read("src-tauri/src/vault/entry_tags.rs").matchAll(
    /^pub\(crate\) fn validate_tag_request\([^]*?^}/gm,
  ),
];
assert.equal(admission.length, 1);
fixture = fixture.replace("// PRODUCTION_ENTRY_COMMANDS", () => entryCommands);
fixture = fixture.replace("// PRODUCTION_TAG_ADMISSION", () => admission[0][0]);

for (const [marker, body] of [
  ["// PRODUCTION_PERSISTENCE_GATE", sessions.slice(gateStart, gateEnd)],
  ["// PRODUCTION_ASYNC_ACQUISITION", acquisition[0][0]],
  ["// PRODUCTION_MAINTENANCE_COMMAND", command[0][0].replaceAll("tauri::", "crate::tauri::")],
]) {
  assert.equal(fixture.split(marker).length, 2, marker);
  fixture = fixture.replace(marker, body);
}
const lock = read("src-tauri/Cargo.lock");
const version = (name) => {
  const match = new RegExp(
    '\\[\\[package\\]\\]\\nname = "' + name + '"\\nversion = "([^"]+)"',
  ).exec(lock);
  assert(match, name + " locked");
  return match[1];
};
const temporaryRoot = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temporaryRoot, "secpivot-maintenance-persistence-"));
try {
  writeFileSync(join(workspace, "fixture.rs"), fixture);
  copyFileSync(join(root, "src-tauri/Cargo.lock"), join(workspace, "Cargo.lock"));
  writeFileSync(
    join(workspace, "Cargo.toml"),
    `[package]\nname = "secpivot-maintenance-persistence-fixture"\nversion = "0.0.0"\nedition = "2021"\n[lib]\npath = "fixture.rs"\n[dependencies]\nuuid = { version = "=${version("uuid")}" }\ntokio = { version = "=${version("tokio")}", features = ["rt-multi-thread", "sync", "time", "macros"] }\n[profile.dev]\ndebug = 0\nincremental = false\n`,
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
  assert(basename(path).startsWith("secpivot-maintenance-persistence-"));
  rmSync(path, { recursive: true });
}
