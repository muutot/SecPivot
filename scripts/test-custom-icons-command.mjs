import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  mkdirSync,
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
const read = (p) => readFileSync(join(root, p), "utf8").replaceAll("\r\n", "\n");
const adapted = (s) =>
  s.replaceAll("#[tauri::command]\n", "").replaceAll("tauri::", "crate::tauri::");
const sessions = read("src-tauri/src/vault/sessions.rs");
const start = sessions.indexOf("const PERSISTENCE_WAIT_TIMEOUT:"),
  end = sessions.indexOf("#[derive(Default)]\nstruct SessionsInner {", start);
assert(start >= 0 && end > start);
const acquisition = [
  ...sessions.matchAll(/^    pub\(crate\) async fn acquire_persistence_async\([^]*?^    }/gm),
];
assert.equal(acquisition.length, 1);
const opening = read("src-tauri/src/commands/vault_open.rs");
const openStart = opening.indexOf("#[derive(Clone)]\npub(crate) struct OpenOrigin"),
  openEnd = opening.indexOf("static DIALOG_SLOT:", openStart);
assert(openStart >= 0 && openEnd > openStart);
const group = [
  ...read("src-tauri/src/commands/groups.rs").matchAll(
    /^pub\(crate\) async fn set_group_icon_selection\([^]*?^}/gm,
  ),
];
assert.equal(group.length, 1);
const groupProperties = read("src-tauri/src/vault/group_properties.rs");
const propertyStart = groupProperties.indexOf("#[derive(Clone, Copy, serde::Deserialize)]"),
  propertyEnd = groupProperties.indexOf("impl VaultSession {");
assert(propertyStart >= 0 && propertyEnd > propertyStart);
const propertyCommands = [
  "get_group_properties",
  "update_group_properties",
  "get_auto_type_sequence_suggestions",
].map((name) => {
  const matches = [
    ...read("src-tauri/src/commands/groups.rs").matchAll(
      new RegExp("^pub\\(crate\\) async fn " + name + "\\([^]*?^}", "gm"),
    ),
  ];
  assert.equal(matches.length, 1, name);
  return adapted(matches[0][0]);
});
const dto = read("src-tauri/src/vault/dto.rs"),
  dataAt = dto.indexOf("pub struct CustomDataEntry {");
const dataStart = dto.lastIndexOf("#[derive(", dataAt),
  dataEnd = dto.indexOf("\n#[derive(", dataAt);
assert(dataAt >= 0 && dataStart >= 0 && dataEnd > dataAt);
const dataDto = dto
  .slice(dataStart, dataEnd)
  .replace("Clone, Serialize)", "Clone, serde::Serialize)");

const reorderSource = read("src-tauri/src/vault/group_reorder.rs");
const reorderTypes = reorderSource.slice(
  reorderSource.indexOf("#[derive("),
  reorderSource.indexOf("impl VaultSession {"),
);
const reorderCommand = [
  ...read("src-tauri/src/commands/groups.rs").matchAll(
    /^pub\(crate\) async fn reorder_group\([^]*?^}/gm,
  ),
];
assert.equal(reorderCommand.length, 1);

const commandSource = read("src-tauri/src/commands/groups.rs");
const batchCommands = [
  "duplicate_group",
  "sort_groups",
  "move_group_previous_parent",
  "group_expansion_offer",
  "set_group_subtree_expanded",
].map((name) => {
  const matches = [
    ...commandSource.matchAll(
      new RegExp("^pub\\(crate\\) (?:async )?fn " + name + "\\([^]*?^}", "gm"),
    ),
  ];
  assert.equal(matches.length, 1, name);
  return adapted(matches[0][0]);
});
const sorting = read("src-tauri/src/vault/group_sorting.rs"),
  sortStart = sorting.indexOf("#[derive("),
  // Anchor on the whole declaration line so a visibility change on SortName
  // cannot leave a dangling modifier behind in the extracted slice.
  sortEnd = sorting.lastIndexOf("\n", sorting.indexOf("struct SortName")) + 1;
assert(sortStart >= 0 && sortEnd > sortStart);
const sortType = sorting.slice(sortStart, sortEnd);
const vaultMod = read("src-tauri/src/vault/mod.rs"),
  dupAt = vaultMod.indexOf("pub struct GroupDuplicationResult {"),
  dupStart = vaultMod.lastIndexOf("#[derive(", dupAt),
  // End at the struct's own closing brace so neighbouring module declarations
  // such as `mod database_journal;` never leak into the fixture.
  dupEnd = vaultMod.indexOf("\n}\n", dupAt) + 2;
assert(dupStart >= 0 && dupEnd > dupAt);
const dupType = vaultMod.slice(dupStart, dupEnd);
const expansion = read("src-tauri/src/vault/group_expansion.rs"),
  expStart = expansion.indexOf("#[derive("),
  expEnd = expansion.indexOf("impl VaultSession");
assert(expStart >= 0 && expEnd > expStart);
const expType = expansion.slice(expStart, expEnd);
const settings = read("src-tauri/src/config/settings.rs"),
  settingsAt = settings.indexOf("pub struct EntryDuplicationSettings {"),
  settingsStart = settings.lastIndexOf("#[derive(", settingsAt),
  settingsEnd = settings.indexOf("/// Favicon", settingsAt);
assert(settingsStart >= 0 && settingsEnd > settingsAt);
const settingsType = settings.slice(settingsStart, settingsEnd);

const entryReorderSource = read("src-tauri/src/vault/entry_reorder.rs");
const entryReorderTypes = entryReorderSource.slice(
  entryReorderSource.indexOf("#[derive("),
  entryReorderSource.indexOf("impl VaultSession {"),
);

let fixture = read("tests/fixtures/custom-icons-command.rs");
const sequenceSource = read("src-tauri/src/vault/autotype_sequences.rs");
const sequenceStart = sequenceSource.indexOf("#[derive(serde::Serialize)]"),
  sequenceEnd = sequenceSource.indexOf("fn refusal()");
assert(sequenceStart >= 0 && sequenceEnd > sequenceStart);
// A slice that ends on a bare modifier or with unbalanced braces means an
// anchor drifted into unrelated text; fail here instead of at Rust compile time.
const assertInsertable = (body, marker) => {
  // A line that holds only a visibility modifier is a slice that cut the
  // declaration in half; no real item looks like this.
  assert(
    !/^\s*pub(?:\([a-z]+\))?\s*$/m.test(body),
    marker + " contains a line with only a visibility modifier",
  );
  let depth = 0;
  for (const ch of body) {
    if (ch === "{") depth += 1;
    else if (ch === "}") depth -= 1;
    assert(depth >= 0, marker + " closes more braces than it opens");
  }
  assert.equal(depth, 0, marker + " has unbalanced braces");
};

for (const [marker, body] of [
  ["// PRODUCTION_ENTRY_REORDER_TYPES", entryReorderTypes],
  ...[
    ["REORDER", "entry_reorder"],
    ["PREVIOUS_PARENT", "entry_previous_parent"],
    ["MOVE_GROUP", "entry_move_group"],
  ].map(([marker, name]) => [
    "// PRODUCTION_ENTRY_" + marker + "_COMMAND",
    adapted(read("src-tauri/src/commands/" + name + ".rs")).replace(/^\/\/!([^\n]*)/gm, "//$1"),
  ]),
  ["// PRODUCTION_GROUP_BATCH_TYPES", sortType + "\n" + dupType + "\n" + expType],
  ["// PRODUCTION_GROUP_BATCH_COMMANDS", batchCommands.join("\n")],
  ["// PRODUCTION_GROUP_DUPLICATION_SETTINGS", settingsType],
  ["// PRODUCTION_GROUP_REORDER_TYPES", reorderTypes],
  ["// PRODUCTION_GROUP_REORDER_COMMAND", adapted(reorderCommand[0][0])],
  ["// PRODUCTION_CUSTOM_DATA_DTO", dataDto],
  ["// PRODUCTION_GROUP_PROPERTY_TYPES", groupProperties.slice(propertyStart, propertyEnd)],
  ["// PRODUCTION_GROUP_READ_COMMAND", propertyCommands[0]],
  ["// PRODUCTION_GROUP_WRITE_COMMAND", propertyCommands[1]],
  ["// PRODUCTION_SEQUENCE_DTO", sequenceSource.slice(sequenceStart, sequenceEnd)],
  ["// PRODUCTION_SEQUENCE_COMMAND", propertyCommands[2]],
  ["// PRODUCTION_PERSISTENCE_GATE", sessions.slice(start, end)],
  ["// PRODUCTION_ASYNC_ACQUISITION", acquisition[0][0]],
  ["// PRODUCTION_OPEN_GUARD", opening.slice(openStart, openEnd)],
  ["// PRODUCTION_ICON_IMAGES", read("src-tauri/src/vault/custom_icon_images.rs")],
  ["// PRODUCTION_CUSTOM_ICONS", adapted(read("src-tauri/src/commands/custom_icons.rs"))],
  [
    "// PRODUCTION_CUSTOM_ICON_FILES",
    adapted(read("src-tauri/src/commands/custom_icon_files.rs")).replace(
      /^\/\/!([^\n]*)/gm,
      "//$1",
    ),
  ],
  [
    "// PRODUCTION_CUSTOM_ICON_PREVIEWS",
    adapted(read("src-tauri/src/commands/custom_icon_previews.rs")).replace(
      /^\/\/!([^\n]*)/gm,
      "//$1",
    ),
  ],
  ["// PRODUCTION_GROUP_ICON_COMMAND", adapted(group[0][0])],
]) {
  assert.equal(fixture.split(marker).length, 2, marker);
  assertInsertable(body, marker);
  fixture = fixture.replace(marker, () => body);
}
const lock = read("src-tauri/Cargo.lock");
const version = (name) => {
  const match = new RegExp(
    '\\[\\[package\\]\\]\\nname = "' + name + '"\\nversion = "([^"]+)"',
  ).exec(lock);
  assert(match, name);
  return match[1];
};
const temporaryRoot = realpathSync(tmpdir()),
  workspace = mkdtempSync(join(temporaryRoot, "secpivot-custom-icons-command-"));
try {
  const decoder = join(workspace, "decoder");
  mkdirSync(decoder);
  for (const name of [
    "custom_icon_images.rs",
    "custom_icon_metafiles.rs",
    "custom_icon_metafile_native.rs",
    "custom_icon_metafile_tests.rs",
  ]) {
    copyFileSync(join(root, "src-tauri/src/vault", name), join(decoder, name));
  }
  copyFileSync(join(root, "tests/fixtures/custom-icons-decoder.rs"), join(decoder, "lib.rs"));
  const decoderManifest = `[package]\nname = "secpivot-custom-icon-decoder"\nversion = "0.0.0"\nedition = "2021"\n[lib]\npath = "lib.rs"\n[dependencies]\nimage = { version = "=${version("image")}", default-features = false, features = ["png", "jpeg", "gif", "bmp", "ico", "tiff", "webp"] }\n[target.'cfg(windows)'.dependencies]\nwindows-sys = { version = "=0.59.0", features = ["Win32_Foundation", "Win32_Graphics_Gdi", "Win32_Graphics_GdiPlus"] }\n`;
  assert(lock.includes('name = "windows-sys"\nversion = "0.59.0"'));
  writeFileSync(join(decoder, "Cargo.toml"), decoderManifest);
  writeFileSync(join(workspace, "fixture.rs"), fixture);
  copyFileSync(join(root, "src-tauri/Cargo.lock"), join(workspace, "Cargo.lock"));
  const manifest = `[package]\nname = "secpivot-custom-icons-command-fixture"\nversion = "0.0.0"\nedition = "2021"\n[lib]\npath = "fixture.rs"\n[dependencies]\nsecpivot-custom-icon-decoder = { path = "decoder" }\nuuid = { version = "=${version("uuid")}", features = ["v4"] }\ntokio = { version = "=${version("tokio")}", features = ["rt-multi-thread", "sync", "time", "macros"] }\nserde = { version = "=${version("serde")}", features = ["derive"] }\nserde_json = "=${version("serde_json")}"
chrono = "=${version("chrono")}"\nbase64 = "=0.22.1"\nzeroize = "=${version("zeroize")}"\nimage = { version = "=${version("image")}", default-features = false, features = ["png", "jpeg", "gif", "bmp", "ico", "tiff", "webp"] }\ntempfile = "=${version("tempfile")}"\nzip = { version = "=${version("zip")}", default-features = false }\n[target.'cfg(windows)'.dependencies]\nwindows-sys = { version = "=0.61.2", features = ["Win32_Storage_FileSystem"] }\n[profile.dev]\ndebug = 0\nincremental = false\n`;
  assert(lock.includes('name = "windows-sys"\nversion = "0.61.2"'));
  writeFileSync(join(workspace, "Cargo.toml"), manifest);
  // Populate the registry cache before the offline assertion run; the fixture's
  // private lock is otherwise unavailable on a fresh GitHub runner.
  const prefetch = spawnSync("cargo", ["fetch", "--manifest-path", join(workspace, "Cargo.toml")], {
    cwd: root,
    stdio: "inherit",
    env: process.env,
  });
  if (prefetch.error) throw prefetch.error;
  assert.equal(prefetch.status, 0, "custom-icons dependency prefetch failed");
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
  assert(basename(path).startsWith("secpivot-custom-icons-command-"));
  rmSync(path, { recursive: true });
}
