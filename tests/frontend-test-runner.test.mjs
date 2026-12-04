import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { posix, win32 } from "node:path";
import test from "node:test";
import { runInNewContext } from "node:vm";

// Run the entire production CLI with filesystem/process observations. The
// process seam records argv; it never launches another frontend test suite.
const source = readFileSync(new URL("../scripts/run-frontend-tests.mjs", import.meta.url), "utf8");
const imports = [
  'import { spawnSync } from "node:child_process";',
  'import { readdirSync } from "node:fs";',
  'import { dirname, join, relative, resolve } from "node:path";',
  'import { fileURLToPath } from "node:url";',
];
let executable = source;
for (const declaration of imports) {
  assert.equal(executable.split(declaration).length, 2, `Unique complete ${declaration}`);
  executable = executable.replace(declaration, "");
}
assert.equal(executable.split("import.meta.url").length, 2, "Unique complete runner URL");
executable = executable.replace("import.meta.url", "RUNNER_URL");
assert.doesNotMatch(executable, /^import\s/m, "Every production import has an explicit seam");

function runRunner(paths, options = {}) {
  const pathApi = options.windows ? win32 : posix;
  const root = options.root ?? (options.windows ? "B:\\SecPivot" : "/workspace/SecPivot");
  const directories = new Map();
  function directory(path) {
    if (!directories.has(path)) directories.set(path, new Map());
    return directories.get(path);
  }
  const testDir = pathApi.join(root, "tests");
  directory(testDir);
  for (const path of paths) {
    const parts = path.split("/");
    let parent = testDir;
    for (const [index, name] of parts.entries()) {
      const isDirectory = index < parts.length - 1;
      directory(parent).set(name, { name, isDirectory: () => isDirectory });
      if (isDirectory) {
        parent = pathApi.join(parent, name);
        directory(parent);
      }
    }
  }
  const calls = [];
  const logs = [];
  const errors = [];
  const exit = {};
  let status;
  const execPath = options.windows ? "C:\\Node Runtime\\node.exe" : "/runtime/node";
  try {
    runInNewContext(executable, {
      ...pathApi,
      RUNNER_URL: "fixture:complete-frontend-runner",
      fileURLToPath: () => pathApi.join(root, "scripts", "run-frontend-tests.mjs"),
      readdirSync(path, flags) {
        assert.equal(flags.withFileTypes, true, "Production directory-entry discovery");
        if (options.readError) throw options.readError;
        const entries = directories.get(path);
        assert.ok(entries, `Only declared test directories are read: ${path}`);
        return [...entries.values()].reverse();
      },
      spawnSync(command, argv, flags) {
        calls.push({ command, argv: Array.from(argv), flags: structuredClone(flags) });
        return options.result ?? { status: 0 };
      },
      console: {
        log: (message) => logs.push(message),
        error: (message) => errors.push(message),
      },
      process: {
        execPath,
        exit(code) {
          status = code;
          throw exit;
        },
      },
    });
    assert.fail("Complete runner must exit with the actual child or refusal status");
  } catch (error) {
    if (error !== exit) throw error;
  }
  return { status, calls, logs, errors, root, execPath, pathApi };
}

const twenty = Array.from(
  { length: 20 },
  (_, index) => `case${String(index).padStart(3, "0")}.test.mjs`,
);

test("217 explicit files keep their exact set under a long Windows workspace", () => {
  const paths = Array.from(
    { length: 217 },
    (_, index) => `case${String(index).padStart(3, "0")}.test.mjs`,
  );
  const root = win32.join("B:\\", ...Array(12).fill("long workspace"), "SecPivot");
  const result = runRunner(paths, { windows: true, root });
  assert.equal(result.status, 0);
  assert.equal(result.calls.length, 1);
  const call = result.calls[0];
  assert.equal(call.command, result.execPath);
  assert.deepEqual(call.flags, { cwd: root, stdio: "inherit" });
  assert.deepEqual(call.argv, ["--test", ...paths.map((path) => win32.join("tests", path))]);
  assert.equal(new Set(call.argv.slice(1)).size, 217);
  for (const [index, path] of call.argv.slice(1).entries()) {
    assert.equal(win32.isAbsolute(path), false);
    assert.equal(win32.resolve(root, path), win32.join(root, "tests", paths[index]));
  }
  const oldLength = paths.map((path) => win32.join(root, "tests", path)).join(" ").length;
  assert.ok(oldLength > 32767, "Retained absolute argv would exceed the Windows limit");
  assert.ok(call.argv.join(" ").length < 32767, "Relative argv fits the same complete suite");
  assert.deepEqual(result.logs, ["test:frontend: running 217 test files"]);
  assert.equal(result.errors.length, 0);
});

test("recursive discovery preserves entry-name order, exact suffix and literal filenames", () => {
  const paths = [
    "z-last.test.mjs",
    "a.test.mjs",
    "a/z-deep.test.mjs",
    "a/A deep.test.mjs",
    "a/子组.test.mjs",
    ...twenty,
    "skip.test.MJS",
    "skip.test.mjs.backup",
    "skip.txt",
  ];
  for (const windows of [false, true]) {
    const result = runRunner(paths, { windows });
    assert.equal(result.status, 0);
    assert.equal(result.calls.length, 1);
    const expected = [
      "a/A deep.test.mjs",
      "a/z-deep.test.mjs",
      "a/子组.test.mjs",
      "a.test.mjs",
      ...twenty,
      "z-last.test.mjs",
    ].map((path) => result.pathApi.join("tests", ...path.split("/")));
    assert.deepEqual(result.calls[0].argv, ["--test", ...expected]);
    assert.deepEqual(result.calls[0].flags, { cwd: result.root, stdio: "inherit" });
    assert.deepEqual(result.logs, ["test:frontend: running 25 test files"]);
  }
});

test("unreadable discovery refuses before any child process is started", () => {
  const result = runRunner(twenty, { readError: new Error("synthetic directory denial") });
  assert.equal(result.status, 1);
  assert.equal(result.calls.length, 0);
  assert.deepEqual(result.errors, ["test:frontend: cannot read tests: synthetic directory denial"]);
});

test("empty and truncated test discovery keep the original fail-closed floor", () => {
  for (const paths of [[], twenty.slice(0, 19)]) {
    const result = runRunner(paths);
    assert.equal(result.status, 1);
    assert.equal(result.calls.length, 0);
    assert.equal(result.logs.length, 0);
    if (paths.length === 0) {
      assert.deepEqual(result.errors, ["test:frontend: no *.test.mjs files under tests"]);
    } else {
      assert.match(result.errors[0], /only 19 test files discovered, expected at least 20/);
      assert.match(result.errors[0], /suite was truncated/);
    }
  }
});

test("startup errors include their code and message and refuse a misleading child status", () => {
  for (const code of ["E2BIG", "ENOENT", "EACCES"]) {
    const error = Object.assign(new Error("synthetic spawn refusal"), { code });
    const result = runRunner(twenty, { result: { status: 0, error } });
    assert.equal(result.status, 1);
    assert.equal(result.calls.length, 1);
    assert.deepEqual(result.errors, [
      `test:frontend: cannot start node --test: ${code}: synthetic spawn refusal`,
    ]);
  }
  const unnamed = runRunner(twenty, { result: { status: null, error: new Error("refused") } });
  assert.equal(unnamed.status, 1);
  assert.deepEqual(unnamed.errors, ["test:frontend: cannot start node --test: Error: refused"]);
});

test("the complete child suite retains successful, nonzero and missing exit statuses", () => {
  for (const [status, expected] of [
    [0, 0],
    [17, 17],
    [null, 1],
  ]) {
    const result = runRunner(twenty, { result: { status } });
    assert.equal(result.status, expected);
    assert.equal(result.calls.length, 1);
    assert.equal(result.calls[0].argv.length, 21);
    assert.equal(result.errors.length, 0);
  }
});
