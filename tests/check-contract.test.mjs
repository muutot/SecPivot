import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("../", import.meta.url));
const SCRIPT = join(ROOT, "scripts/check-contract.mjs");
const SEARCH = "src/lib/utils/entry-search.ts";
const RUST = "src-tauri/src/config/settings.rs";
const SOURCES = new Map(
  ["src/lib/types/settings.ts", "src/lib/types/theme.ts", SEARCH, RUST].map((path) => [
    path,
    readFileSync(join(ROOT, path), "utf8"),
  ]),
);

// Exercise the actual CLI against current source copies. No compiler, config
// store, vault, provider or native API is needed for these extraction controls.
function runContract(changes = {}) {
  const parent = realpathSync(tmpdir());
  const root = mkdtempSync(join(parent, "secpivot-contract-"));
  try {
    for (const [path, source] of SOURCES) {
      const destination = join(root, path);
      mkdirSync(dirname(destination), { recursive: true });
      writeFileSync(destination, changes[path] ?? source);
    }
    const result = spawnSync(process.execPath, [SCRIPT], {
      cwd: root,
      encoding: "utf8",
      timeout: 30_000,
    });
    assert.ifError(result.error);
    return result;
  } finally {
    const resolved = realpathSync(root);
    assert.equal(dirname(resolved), parent, "cleanup must stay inside the created temp parent");
    assert.ok(basename(resolved).startsWith("secpivot-contract-"));
    rmSync(resolved, { recursive: true, force: true });
  }
}

function replaceOnce(source, pattern, replacement) {
  assert.equal([...source.matchAll(new RegExp(pattern.source, "gm"))].length, 1);
  return source.replace(pattern, replacement);
}

function assertPass(result) {
  assert.equal(result.status, 0, result.stderr || result.stdout);
  assert.match(result.stdout, /settings contract OK/);
}

function assertDrift(result, side, key) {
  assert.equal(result.status, 1, result.stderr || result.stdout);
  assert.match(result.stderr, new RegExp(`^${side}: .*\\b${key}\\b`, "m"));
  assert.match(result.stderr, /settings contract DRIFT/);
}

test("contract CLI accepts actual query members without runtime helper keys", () => {
  assertPass(runContract());
});

test("query extraction handles optional, readonly, quoted, multiline and nested types", () => {
  let source = replaceOnce(
    SOURCES.get(SEARCH),
    /^[ \t]+fields\?: SearchFieldScope\[\];/m,
    '  readonly "fields"?:\n    { nestedRuntimeOnly: string; }[];',
  );
  source = replaceOnce(
    source,
    /^[ \t]+caseSensitive\?: boolean;/m,
    '  readonly "caseSensitive"\n    ?: boolean;',
  );
  source += `
/* A comment is not a second declaration:
export interface AdvancedSearchQuery {
  commentOnly: string;
}
*/
interface ContractRuntimeHelper {
  runtimeOnly: string;
}
namespace ContractNestedHelper {
  export interface AdvancedSearchQuery {
    nestedInterfaceOnly: string;
  }
}
function contractRuntimeHelper(
  parameterOnly: string,
): ContractRuntimeHelper {
  return {
    runtimeOnly: parameterOnly,
  };
}
`;
  assertPass(runContract({ [SEARCH]: source }));
});

for (const [key, rustKey] of [
  ["fields", "fields"],
  ["matchAllTerms", "match_all_terms"],
  ["caseSensitive", "case_sensitive"],
]) {
  test(`contract CLI rejects a missing actual TypeScript ${key} query member`, () => {
    const source = replaceOnce(
      SOURCES.get(SEARCH),
      new RegExp(`^[ \\t]+${key}\\?:[^;]+;\\r?\\n`, "m"),
      "",
    );
    assertDrift(runContract({ [SEARCH]: source }), "Rust-only keys missing from TS types", key);
  });

  test(`contract CLI rejects a missing Rust ${rustKey} settings key`, () => {
    // The existing guard compares unions across DTOs. Remove every native
    // declaration of this key, including LastUsedSearchOptions, for that oracle.
    const pattern = new RegExp(`^[ \\t]*pub ${rustKey}:[^\\r\\n]*\\r?\\n`, "gm");
    const source = SOURCES.get(RUST);
    assert.ok([...source.matchAll(pattern)].length > 0);
    assertDrift(
      runContract({ [RUST]: source.replace(pattern, "") }),
      "TS-only keys missing from Rust config",
      key,
    );
  });
}

test("contract CLI detects an unknown quoted direct query member", () => {
  const source = replaceOnce(
    SOURCES.get(SEARCH),
    /export interface AdvancedSearchQuery \{/,
    'export interface AdvancedSearchQuery {\n  "wrongRealMember"?: boolean;',
  );
  assertDrift(
    runContract({ [SEARCH]: source }),
    "TS-only keys missing from Rust config",
    "wrongRealMember",
  );
});

test("contract CLI retains Rust-only drift detection", () => {
  const source = replaceOnce(
    SOURCES.get(RUST),
    /pub struct AdvancedSearchQuery \{/,
    "pub struct AdvancedSearchQuery {\n    pub wrong_real_member: bool,",
  );
  assertDrift(
    runContract({ [RUST]: source }),
    "Rust-only keys missing from TS types",
    "wrongRealMember",
  );
});

for (const path of ["src/lib/types/settings.ts", "src/lib/types/theme.ts"]) {
  test(`contract CLI still scans all settings DTOs in ${path}`, () => {
    const source =
      SOURCES.get(path) + "\ninterface ContractExtraDto {\n  extraDtoMember: boolean;\n}\n";
    assertDrift(
      runContract({ [path]: source }),
      "TS-only keys missing from Rust config",
      "extraDtoMember",
    );
  });
}

test("contract CLI refuses a missing top-level query interface", () => {
  const source = replaceOnce(
    SOURCES.get(SEARCH),
    /export interface AdvancedSearchQuery \{/,
    "export interface RenamedQuery {",
  );
  const result = runContract({ [SEARCH]: source });
  assert.equal(result.status, 1, result.stderr);
  assert.match(
    result.stderr,
    /Expected exactly one top-level AdvancedSearchQuery interface.*found 0/,
  );
});

test("contract CLI refuses ambiguous top-level query declarations", () => {
  const source =
    SOURCES.get(SEARCH) + "\nexport interface AdvancedSearchQuery { extra: string; }\n";
  const result = runContract({ [SEARCH]: source });
  assert.equal(result.status, 1, result.stderr);
  assert.match(
    result.stderr,
    /Expected exactly one top-level AdvancedSearchQuery interface.*found 2/,
  );
});

test("contract CLI refuses unsupported query members instead of silently dropping them", () => {
  const source = replaceOnce(
    SOURCES.get(SEARCH),
    /export interface AdvancedSearchQuery \{/,
    "export interface AdvancedSearchQuery {\n  method(): void;",
  );
  const result = runContract({ [SEARCH]: source });
  assert.equal(result.status, 1, result.stderr);
  assert.match(
    result.stderr,
    /Unsupported settings member in AdvancedSearchQuery: method\(\): void;/,
  );
});
