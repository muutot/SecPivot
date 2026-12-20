// Exercise the actual Android net.rs bodies on the host with real reqwest,
// rustls and webpki. Only the Android cfg selector is substituted; no API stubs.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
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
const format = spawnSync(
  "rustfmt",
  [
    "--check",
    "--edition",
    "2021",
    "--config",
    "skip_children=true",
    join(root, "tests/fixtures/android-tls.rs"),
  ],
  { cwd: root, stdio: "inherit" },
);
if (format.error) throw format.error;
assert.equal(format.status, 0, "Android TLS fixture must be formatted");
const provenance = JSON.parse(
  readFileSync(join(root, "tests/fixtures/tls-public-fixtures.json"), "utf8"),
);
for (const sample of provenance.sources) {
  const bytes = readFileSync(join(root, "tests/fixtures", sample.file));
  assert.equal(createHash("sha256").update(bytes).digest("hex"), sample.sha256);
}
const lock = readFileSync(join(root, "src-tauri/Cargo.lock"), "utf8");
function version(name) {
  const entries = lock
    .split("[[package]]")
    .filter((entry) => entry.includes(`\nname = "${name}"\n`));
  assert.equal(entries.length, 1, `Expected one locked ${name}`);
  return entries[0].match(/\nversion = "([\d.]+)"/)[1];
}
const readSource = (path) => readFileSync(join(root, path), "utf8").replaceAll("\r\n", "\n");
const source = readSource("src-tauri/src/net.rs").replaceAll(
  'target_os = "android"',
  'feature = "android-fixture"',
);
assert.equal((source.match(/feature = "android-fixture"/g) ?? []).length, 5);
const settings = readSource("src-tauri/src/config/settings.rs");
const proxyStart = settings.indexOf(
  "#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]\n" +
    '#[serde(rename_all = "camelCase", default)]\npub struct ProxySettings {',
);
assert(proxyStart >= 0, "actual ProxySettings declaration");
const proxyDefault = settings.indexOf("impl Default for ProxySettings {", proxyStart);
assert(proxyDefault > proxyStart, "actual ProxySettings default impl");
let proxyDepth = 0,
  proxyEnd = -1;
for (let i = settings.indexOf("{", proxyDefault); i < settings.length; i += 1) {
  if (settings[i] === "{") proxyDepth += 1;
  else if (settings[i] === "}" && --proxyDepth === 0) {
    proxyEnd = i + 1;
    break;
  }
}
assert(proxyEnd > 0, "complete ProxySettings default impl");
const proxySettings = settings.slice(proxyStart, proxyEnd);
const crypto = readSource("src-tauri/src/crypto/primitives.rs");
const cryptoBoundary = crypto.indexOf("\n#[cfg(test)]\nmod tests");
assert(cryptoBoundary > 0, "actual crypto primitives without test module");
const cryptoBody = crypto
  .slice(0, cryptoBoundary)
  .replaceAll("cfg(desktop)", 'cfg(feature = "desktop-fixture")');
let fixture = readSource("tests/fixtures/android-tls.rs");
for (const [marker, body] of [
  ["// PRODUCTION_PROXY_SETTINGS", proxySettings],
  ["// PRODUCTION_CRYPTO", cryptoBody],
]) {
  assert.equal(fixture.split(marker).length, 2, marker);
  fixture = fixture.replace(marker, () => body);
}
for (const [name, pinned] of [
  ["base64", "0.22.1"],
  ["getrandom", "0.2.17"],
  ["hmac", "0.12.1"],
  ["sha1", "0.10.7"],
  ["sha2", "0.10.9"],
  ["windows-sys", "0.59.0"],
]) {
  assert(
    lock.includes(`\nname = "${name}"\nversion = "${pinned}"\n`),
    `Expected locked ${name} ${pinned}`,
  );
}
const temporaryRoot = realpathSync(tmpdir());
const workspace = mkdtempSync(join(temporaryRoot, "secpivot-android-tls-"));
try {
  writeFileSync(join(workspace, "net.rs"), source);
  writeFileSync(join(workspace, "fixture.rs"), fixture);
  for (const file of [
    "tls-removed-emsign-g3.der",
    "tls-distrusted-spkis.der",
    "tls-localhost-cert.der",
    "tls-localhost-key.der",
  ]) {
    copyFileSync(join(root, "tests/fixtures", file), join(workspace, file));
  }
  writeFileSync(join(workspace, "Cargo.lock"), lock);
  writeFileSync(
    join(workspace, "Cargo.toml"),
    `[package]\nname = "secpivot-android-tls-fixture"\nversion = "0.0.0"\nedition = "2021"\n` +
      `[features]\ndefault = ["android-fixture"]\nandroid-fixture = []\ndesktop-fixture = []\n` +
      `[dependencies]\nreqwest = { version = "=${version("reqwest")}", features = ["rustls", "blocking"] }\n` +
      `rustls = "=${version("rustls")}"\nrustls-webpki = "=${version("rustls-webpki")}"\n` +
      `rustls-pki-types = "=${version("rustls-pki-types")}"\nwebpki-root-certs = "=${version("webpki-root-certs")}"\n` +
      `tokio = { version = "=${version("tokio")}", features = ["rt-multi-thread", "macros"] }\n` +
      `serde = { version = "=${version("serde")}", features = ["derive"] }\n` +
      `url = "=${version("url")}"\n` +
      `base64 = "=0.22.1"\ngetrandom = "=0.2.17"\nhmac = "=0.12.1"\n` +
      `sha1 = "=0.10.7"\nsha2 = "=0.10.9"\n` +
      `[target.'cfg(windows)'.dependencies]\nwindows-sys = { version = "=0.59.0", features = ["Win32_Foundation", "Win32_System_Registry"] }\n` +
      `[lib]\npath = "fixture.rs"\n[profile.dev]\ndebug = 0\nincremental = false\n`,
  );
  // Android-only dependencies are absent from a fresh host Cargo registry
  // cache. Prefetch the exact locked graph first; the test stays offline.
  const prefetch = spawnSync("cargo", ["fetch", "--manifest-path", join(workspace, "Cargo.toml")], {
    cwd: root,
    stdio: "inherit",
    env: process.env,
  });
  if (prefetch.error) throw prefetch.error;
  assert.equal(prefetch.status, 0, "Android TLS fixture dependency prefetch failed");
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
    { cwd: root, stdio: "inherit" },
  );
  if (result.error) throw result.error;
  process.exitCode = result.status ?? 1;
} finally {
  const resolved = realpathSync(workspace);
  assert.equal(resolved, workspace);
  assert(resolved.startsWith(temporaryRoot + sep));
  assert(basename(resolved).startsWith("secpivot-android-tls-"));
  rmSync(resolved, { recursive: true });
}
