import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import test from "node:test";
import { runInNewContext } from "node:vm";
import ts from "typescript";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { applyEntryInputIcon, resolveEntryInputIcon, resolveEntryPatchIcon } =
  await import("../src/lib/utils/entry-input-icon.ts");
const { collectGroups, findEntry, findGroup } = await import("../src/lib/utils/tree.ts");
const { resolveDemoGroupSearching } = await import("../src/lib/utils/group-search.ts");
const { editableTagDisplay } = await import("../src/lib/utils/editable-tags.ts");
const source = readFileSync("src/lib/services/vault.ts", "utf8");
const ast = ts.createSourceFile("vault.ts", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
assert.equal(ast.parseDiagnostics.length, 0);
const names = ["deepClone", "applyEdit", "pushEntry"];
const functions = names.map((name) => {
  const matches = ast.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert.equal(matches.length, 1, "Unique complete production function " + name);
  return matches[0].getText(ast);
});
const declarations = ast.statements.filter(
  (node) =>
    ts.isVariableStatement(node) &&
    node.declarationList.declarations.some(
      (decl) => ts.isIdentifier(decl.name) && decl.name.text === "vault",
    ),
);
assert.equal(declarations.length, 1);
const store = declarations[0].declarationList.declarations.find(
  (decl) => ts.isIdentifier(decl.name) && decl.name.text === "vault",
).initializer;
assert.ok(ts.isObjectLiteralExpression(store));
const methodNames = ["saveEntry", "addEntry", "addEntries", "updateEntry", "updateEntries"];
const methods = methodNames.map((name) => {
  const matches = store.properties.filter(
    (node) => ts.isMethodDeclaration(node) && node.name.getText(ast) === name,
  );
  assert.equal(matches.length, 1, "Unique complete production method " + name);
  return matches[0].getText(ast);
});
const code = ts.transpileModule(functions.join("\n") + "\n({" + methods.join(",\n") + "})", {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;
const A = "abcdef01-1234-4234-8234-000000000001";
const B = "abcdef02-1234-4234-8234-000000000002";
const E = "12345678-1234-4234-8234-000000000101";
const G = "12345678-1234-4234-8234-000000000201";
const image = "data:image/png;base64,AQID";
const input = () => ({
  groupUuid: "root",
  title: "Synthetic edit",
  username: "",
  password: "",
  url: "",
  notes: "",
});
function fixture(native = false) {
  const snapshot = {
    dirty: false,
    root: {
      uuid: "root",
      parentUuid: null,
      name: "Root",
      enableSearching: true,
      children: [
        {
          uuid: G,
          parentUuid: "root",
          name: "Destination",
          enableSearching: true,
          children: [],
          entries: [],
        },
      ],
      entries: [
        {
          uuid: E,
          groupUuid: "root",
          title: "Before",
          username: "",
          password: "",
          url: "",
          notes: "",
          icon: 37,
          customIcon: A,
        },
      ],
    },
    customIcons: { [A]: image, [B]: image },
  };
  const published = [];
  const calls = [];
  let sequence = 0;
  const context = {
    browserState: structuredClone(snapshot),
    buildDemoVaultState: () => {
      throw Error("unexpected demo initialization");
    },
    applyEntryInputIcon,
    resolveEntryInputIcon,
    resolveEntryPatchIcon,
    resolveDemoGroupSearching,
    editableTagDisplay,
    collectAllGroups: collectGroups,
    findEntry,
    findGroup,
    newUuid: () => "synthetic-created-" + ++sequence,
    isTauriRuntime: () => native,
    state: { set: (value) => published.push(structuredClone(value)) },
    applyBackendState: (value) => value,
    lang: () => "en",
    t: (_lang, key) => key,
    browserUnsupported: (key) => Error(key),
    captureSessionId: () => "synthetic-owner",
    captureSessionEpoch: () => context.epoch,
    currentSessionEpoch: () => context.epoch,
    epoch: 7,
    invokeSessionState: async (command, args) => {
      calls.push({ command, args });
      return structuredClone(snapshot);
    },
    invokeSession: async (command, args, sessionId) => {
      calls.push({ command, args, sessionId });
      return { uuid: E, state: structuredClone(snapshot) };
    },
    commitSessionStateAtEpoch: (sessionId, epoch, value) => {
      assert.equal(sessionId, "synthetic-owner");
      assert.equal(epoch, 7);
      return value;
    },
  };
  const api = runInNewContext(code, context);
  return {
    api,
    context,
    published,
    calls,
    original: structuredClone(context.browserState),
    entry: () => findEntry(context.browserState.root, E),
  };
}

test("icon input admission rejects conflicts, unknown/inherited/duplicate UUIDs and invalid built-ins", () => {
  const catalog = { [A]: image };
  for (const selection of [
    { icon: null, customIcon: A },
    { icon: 1, customIcon: A },
    { customIcon: "invalid" },
    { customIcon: B },
    { customIcon: "a".repeat(37) },
    { icon: -1 },
    { icon: 69 },
    { icon: 1.5 },
    { icon: NaN },
  ])
    assert.throws(() => resolveEntryInputIcon(selection, catalog));
  assert.throws(() => resolveEntryInputIcon({ customIcon: A }, Object.create(catalog)));
  assert.throws(() =>
    resolveEntryInputIcon({ customIcon: A }, { [A]: image, [A.toUpperCase()]: image }),
  );
  assert.throws(() => resolveEntryInputIcon({ customIcon: A }, { [A]: "" }));
  assert.deepEqual(resolveEntryInputIcon({ customIcon: A.toUpperCase() }, catalog), {
    kind: "custom",
    uuid: A,
  });
  for (const icon of [0, 68])
    assert.deepEqual(resolveEntryInputIcon({ icon }, catalog), { kind: "builtIn", index: icon });
});

test("complete browser save applies custom icon, move and flags through one draft publication", async () => {
  const f = fixture();
  await f.api.saveEntry({
    target: { mode: "edit", uuid: E },
    input: { ...input(), groupUuid: G, customIcon: B },
    flags: { qualityCheck: false },
  });
  assert.equal(f.published.length, 1);
  assert.equal(f.entry().customIcon, B);
  assert.equal(f.entry().icon, 37);
  assert.equal(f.entry().groupUuid, G);
  assert.equal(f.entry().qualityCheck, false);
  assert.equal(f.context.browserState.root.entries.length, 0);
  assert.equal(findGroup(f.context.browserState.root, G).entries.length, 1);
  assert.equal(f.original.root.entries[0].customIcon, A);
  assert.equal(f.calls.length, 0);
});

test("complete browser edit routes preserve untouched icons and remove overrides on builtin/default", async () => {
  for (const modern of [false, true]) {
    const f = fixture();
    const submit = (value) =>
      modern
        ? f.api.saveEntry({ target: { mode: "edit", uuid: E }, input: value })
        : f.api.updateEntry(E, value);
    await submit(input());
    assert.equal(f.entry().customIcon, A);
    assert.equal(f.entry().icon, 37);
    await submit({ ...input(), customIcon: B });
    assert.equal(f.entry().customIcon, B);
    assert.equal(f.entry().icon, 37);
    await submit({ ...input(), icon: 68 });
    assert.equal(f.entry().icon, 68);
    assert.equal(Object.hasOwn(f.entry(), "customIcon"), false);
    await submit({ ...input(), icon: null });
    assert.equal(Object.hasOwn(f.entry(), "icon"), false);
    assert.equal(Object.hasOwn(f.entry(), "customIcon"), false);
    assert.equal(f.published.length, 4);
  }
});

test("complete browser create/add/import routes accept custom icons in one publication", async () => {
  for (const route of ["create", "add", "batch"]) {
    const f = fixture();
    const value = { ...input(), groupUuid: G, customIcon: B };
    if (route === "create") await f.api.saveEntry({ target: { mode: "create" }, input: value });
    if (route === "add") await f.api.addEntry(value);
    if (route === "batch") await f.api.addEntries([{ ...value, customIcon: A }, value]);
    const entries = findGroup(f.context.browserState.root, G).entries;
    assert.equal(entries.length, route === "batch" ? 2 : 1);
    assert.equal(entries.at(-1).customIcon, B);
    assert.equal(f.published.length, 1);
    assert.equal(f.entry().customIcon, A);
  }
});

test("complete browser icon refusal leaves every route and a later invalid batch row unpublished", async () => {
  for (const route of ["edit", "update", "create", "add", "batch"]) {
    const f = fixture();
    const value = { ...input(), customIcon: B, icon: null };
    const operation =
      route === "edit"
        ? () => f.api.saveEntry({ target: { mode: "edit", uuid: E }, input: value })
        : route === "create"
          ? () => f.api.saveEntry({ target: { mode: "create" }, input: value })
          : route === "update"
            ? () => f.api.updateEntry(E, value)
            : route === "add"
              ? () => f.api.addEntry(value)
              : () => f.api.addEntries([{ ...input(), customIcon: A }, value]);
    await assert.rejects(operation);
    assert.deepEqual(JSON.parse(JSON.stringify(f.context.browserState)), f.original);
    assert.equal(f.published.length, 0);
    assert.equal(f.calls.length, 0);
  }
});

test("complete native service branches forward custom UUID in the existing captured save/add/import calls", async () => {
  const f = fixture(true);
  const value = { ...input(), customIcon: B };
  const request = { target: { mode: "edit", uuid: E }, input: value };
  await f.api.saveEntry(request);
  await f.api.addEntry(value);
  await f.api.addEntries([value]);
  await f.api.updateEntry(E, value);
  assert.deepEqual(
    f.calls.map((call) => call.command),
    ["save_entry", "add_entry", "import_entries", "update_entry"],
  );
  assert.equal(f.calls[0].args.request, request);
  assert.equal(f.calls[0].sessionId, "synthetic-owner");
  assert.equal(f.calls[1].args.input, value);
  assert.equal(f.calls[2].args.inputs[0], value);
  assert.equal(f.calls[3].args.input, value);
  assert.equal(f.calls[3].args.uuid, E);
  assert.equal(f.published.length, 0);
});

test("custom fallback admission is paired, strict and independently applied", () => {
  const catalog = { [A]: image };
  for (const selection of [
    { customIconFallback: 1 },
    { icon: 1, customIconFallback: null },
    { customIcon: A, customIconFallback: -1 },
    { customIcon: A, customIconFallback: 69 },
    { customIcon: A, customIconFallback: 1.5 },
    { customIcon: A, customIconFallback: NaN },
  ])
    assert.throws(() => resolveEntryInputIcon(selection, catalog));
  const entry = { icon: 37, customIcon: B };
  applyEntryInputIcon(
    entry,
    resolveEntryInputIcon({ customIcon: A, customIconFallback: 68 }, catalog),
  );
  assert.deepEqual(entry, { icon: 68, customIcon: A });
  applyEntryInputIcon(
    entry,
    resolveEntryInputIcon({ customIcon: A, customIconFallback: null }, catalog),
  );
  assert.deepEqual(entry, { customIcon: A });
});

test("complete browser edit/create/import preserve explicit custom fallback atomically", async () => {
  for (const route of ["edit", "update", "create", "add", "batch"]) {
    const f = fixture();
    const submit = (value) =>
      route === "edit"
        ? f.api.saveEntry({ target: { mode: "edit", uuid: E }, input: value })
        : route === "update"
          ? f.api.updateEntry(E, value)
          : route === "create"
            ? f.api.saveEntry({ target: { mode: "create" }, input: value })
            : route === "add"
              ? f.api.addEntry(value)
              : f.api.addEntries([{ ...input(), customIcon: A, customIconFallback: 5 }, value]);
    const value = { ...input(), customIcon: B, customIconFallback: 68 };
    await submit(value);
    const target =
      route === "edit" || route === "update"
        ? f.entry()
        : f.context.browserState.root.entries.at(-1);
    assert.equal(target.customIcon, B, route);
    assert.equal(target.icon, 68, route);
    assert.equal(Object.hasOwn(target, "customIconFallback"), false, route);
    assert.equal(f.published.length, 1, route);
    const before = structuredClone(f.context.browserState);
    await assert.rejects(submit({ ...value, customIconFallback: 69 }));
    assert.deepEqual(structuredClone(f.context.browserState), before, route);
    assert.equal(f.published.length, 1, route);
    assert.equal(f.calls.length, 0, route);
  }
});

test("complete browser batch custom icons preserve per-entry fallbacks and builtin/reset clear overrides", async () => {
  const f = fixture();
  const second = { ...f.entry(), uuid: G, icon: undefined };
  f.context.browserState.root.entries.push(second);
  await f.api.updateEntries([E, G, E], { customIcon: B, title: "Synthetic batch" });
  for (const [uuid, fallback] of [
    [E, 37],
    [G, undefined],
  ]) {
    const entry = findEntry(f.context.browserState.root, uuid);
    assert.equal(entry.title, "Synthetic batch");
    assert.equal(entry.customIcon, B);
    assert.equal(entry.icon, fallback);
    assert.equal(Object.hasOwn(entry, "customIconFallback"), false);
  }
  assert.equal(f.published.length, 1);
  await f.api.updateEntries([E, G], { icon: 68 });
  for (const entry of f.context.browserState.root.entries) {
    assert.equal(entry.icon, 68);
    assert.equal(entry.customIcon, undefined);
  }
  await f.api.updateEntries([E, G], { clearIcon: true });
  for (const entry of f.context.browserState.root.entries) {
    assert.equal(entry.icon, undefined);
    assert.equal(entry.customIcon, undefined);
  }
  assert.equal(f.calls.length, 0);
});

test("complete batch icon refusal preserves all targets and native forwarding stays atomic", async () => {
  const f = fixture();
  const before = structuredClone(f.context.browserState);
  for (const patch of [
    { customIcon: B, icon: 1 },
    { customIcon: B, clearIcon: true },
    { customIcon: "missing" },
    { icon: 69 },
  ]) {
    await assert.rejects(f.api.updateEntries([E], { title: "Refused", ...patch }));
    assert.deepEqual(f.context.browserState, before);
    assert.equal(f.published.length, 0);
  }
  await assert.rejects(f.api.updateEntries([E, "missing-target"], { customIcon: B }));
  assert.deepEqual(f.context.browserState, before);
  assert.equal(f.published.length, 0);
  const native = fixture(true);
  const patch = { customIcon: B, title: "Synthetic complete patch" };
  await native.api.updateEntries([E], patch);
  assert.deepEqual(structuredClone(native.calls), [
    { command: "update_entries", args: { uuids: [E], patch } },
  ]);
  assert.equal(native.calls[0].args.patch, patch);
  assert.equal(native.published.length, 0);
});

test("host DTO comparison preserves undefined properties and arrays across the VM boundary", () => {
  const value = runInNewContext(
    "({ optional: undefined, nested: { value: 'synthetic' }, rows: [undefined, null] })",
  );
  const copied = structuredClone(value);
  assert.notEqual(Object.getPrototypeOf(value), Object.getPrototypeOf(copied));
  assert.deepEqual(copied, {
    optional: undefined,
    nested: { value: "synthetic" },
    rows: [undefined, null],
  });
  assert.equal(Object.hasOwn(copied, "optional"), true);
  assert.equal(Object.hasOwn(copied.rows, 0), true);
  assert.deepEqual(structuredClone(value), copied);
});
