import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const api = await import("../src/lib/utils/autotype-sequence.ts");
const { buildVaultTreeIndex } = await import("../src/lib/utils/tree.ts");

function source(name) {
  const script = readFileSync("src/lib/components/" + name + ".svelte", "utf8").match(
    /<script[^>]*>([^]*?)<\/script>/,
  )[1];
  return ts.createSourceFile(name + ".ts", script, ts.ScriptTarget.Latest, true);
}
function declaration(ast, name) {
  const declarations = ast.statements
    .filter(ts.isVariableStatement)
    .flatMap((statement) => [...statement.declarationList.declarations]);
  const found = declarations.filter(
    (item) => ts.isIdentifier(item.name) && item.name.text === name,
  );
  assert.equal(found.length, 1, name);
  return found[0];
}
function compile(text) {
  return ts.transpileModule(text, { compilerOptions: { target: ts.ScriptTarget.ES2022 } })
    .outputText;
}
const dialogAst = source("AutoTypeSequenceDialog");
const initial = ["original", "insertionCatalog", "categories"]
  .map((name) => "const " + declaration(dialogAst, name).getText(dialogAst) + ";")
  .join("\n");
const dialogFunctions = dialogAst.statements
  .filter(ts.isFunctionDeclaration)
  .map((item) => item.getText(dialogAst))
  .join("\n");
const derivedNames = [
  "displayedSequence",
  "tokens",
  "selectedToken",
  "insertionParameter",
  "insertionPreview",
  "selectedRecipe",
  "selectedSuggestion",
];
const derived = derivedNames
  .map((name) => {
    const expression = declaration(dialogAst, name).initializer;
    assert(ts.isCallExpression(expression), name);
    return (
      "function __" +
      name +
      "(){return " +
      (expression.expression.getText(dialogAst) === "$derived.by"
        ? "(" + expression.arguments[0].getText(dialogAst) + ")()"
        : expression.arguments[0].getText(dialogAst)) +
      ";}"
    );
  })
  .join("\n");
const dialogCode = compile(
  initial +
    "\n" +
    dialogFunctions +
    "\n" +
    derived +
    "\nglobalThis.captured=original;globalThis.capturedCatalog=insertionCatalog;globalThis.capturedCategories=categories;",
);

function dialogFixture(names = ["PIN", "账户😀:name"], value = "A😀B") {
  const pending = [],
    applied = [],
    fixedCalls = [],
    document = { activeElement: {} };
  const c = {
    ...api,
    document,
    untrack: (callback) => callback(),
    initialMode: "override",
    initialSequence: value,
    inheritedSequence: "inherited",
    customFieldNames: names,
    busy: false,
    disposed: false,
    mode: "override",
    customDraft: value,
    panel: "insert",
    category: "fields",
    tokenId: "TITLE",
    parameterDraft: "1",
    modifierMask: 0,
    request: 0,
    operationInvalid: false,
    selectionStart: 1,
    selectionEnd: 3,
    suggestions: [" suggestion "],
    suggestionIndex: 0,
    activeSuggestionIndex: 0,
    recipeId: api.AUTO_TYPE_SEQUENCE_RECIPES[0].id,
    loading: false,
    buildAutoTypeSequenceInsertion: (...args) => {
      fixedCalls.push(args[0]);
      return api.buildAutoTypeSequenceInsertion(...args);
    },
    tick: () => new Promise((resolve) => pending.push(resolve)),
    onapply: (edit) => applied.push({ ...edit }),
    onclose: () => applied.push("closed"),
  };
  const target = {
    value,
    selectionStart: 1,
    selectionEnd: 3,
    disabled: false,
    isConnected: true,
    focus: () => {
      document.activeElement = target;
    },
    setSelectionRange: (start, end) => {
      target.selectionStart = start;
      target.selectionEnd = end;
    },
  };
  c.editor = target;
  runInNewContext(dialogCode, c);
  for (const name of derivedNames) Object.defineProperty(c, name, { get: () => c["__" + name]() });
  return {
    c,
    target,
    names,
    applied,
    fixedCalls,
    settle: async () => {
      while (pending.length) pending.shift()();
      await new Promise((resolve) => setImmediate(resolve));
    },
  };
}

test("actual guide snapshots custom names and conditionally places their category after fields", () => {
  for (const names of [[], ["{TAB}", "TITLE"], ["PIN", "账户😀:name"]]) {
    const f = dialogFixture(names);
    const expected = api.buildAutoTypeCustomFieldInsertions(names);
    assert.deepEqual(
      Array.from(f.c.captured.customInsertions, (item) => item.sequence),
      expected.map((item) => item.sequence),
    );
    assert.deepEqual(
      Array.from(f.c.capturedCategories),
      expected.length
        ? ["fields", "customFields", ...api.AUTO_TYPE_SEQUENCE_CATEGORIES.slice(1)]
        : api.AUTO_TYPE_SEQUENCE_CATEGORIES,
    );
    names.push("late");
    f.c.customFieldNames = ["replacement"];
    assert.deepEqual(
      Array.from(f.c.captured.customInsertions, (item) => item.sequence),
      expected.map((item) => item.sequence),
    );
    assert.equal(f.c.customDraft, "A😀B");
  }
});

test("actual custom preview and Insert agree without calling the fixed builder or reading values", async () => {
  const f = dialogFixture();
  f.c.selectCategory("customFields");
  f.c.selectToken("S:账户😀:name");
  f.c.modifierMask = 7;
  f.c.parameterDraft = "invalid dormant";
  const preview = f.c.insertionPreview;
  assert.equal(preview, "{S:账户😀:name}");
  assert.deepEqual(f.fixedCalls, []);
  f.c.insertToken();
  await f.settle();
  assert.equal(f.c.customDraft, "A" + preview + "B");
  assert.equal(f.target.selectionStart, 1 + preview.length);
  assert.deepEqual(f.fixedCalls, []);
  f.c.apply();
  assert.equal(f.applied[0].sequence, f.c.customDraft);
});

test("actual custom literal CLEARFIELD PICKCHARS and repeat switching retain dormant modifiers and drafts", () => {
  const f = dialogFixture();
  f.c.selectCategory("keys");
  f.c.selectToken("TAB");
  f.c.selectModifiers(["control", "alt", "shift"]);
  assert.equal(f.c.insertionPreview, "^%+{TAB}");
  for (const [category, id] of [
    ["customFields", "S:PIN"],
    ["keys", "CLEARFIELD"],
    ["literals", "{"],
    ["selection", "PICKCHARS:Password:C=3"],
  ]) {
    f.c.selectCategory(category);
    f.c.selectToken(id);
    f.c.parameterDraft = "1e2";
    assert.equal(f.c.selectedToken.parameterKind, "none");
    assert.equal(f.c.insertionPreview, f.c.selectedToken.sequence);
    f.c.selectModifiers([]);
    assert.equal(f.c.modifierMask, 7);
    assert.equal(f.c.customDraft, "A😀B");
  }
  f.c.selectCategory("characters");
  assert.equal(f.c.insertionPreview, "^%+{a}");
  f.c.selectToken("S:forged");
  assert.equal(f.c.tokenId, "a");
});

test("actual custom insertion refuses stale busy disconnected disabled and split-scalar ownership", async () => {
  for (const stage of ["busy", "disposed", "disconnected", "disabled", "split"]) {
    const f = dialogFixture();
    f.c.selectCategory("customFields");
    if (stage === "busy") f.c.busy = true;
    if (stage === "disposed") f.c.disposed = true;
    if (stage === "disconnected") f.target.isConnected = false;
    if (stage === "disabled") f.target.disabled = true;
    if (stage === "split") f.target.selectionStart = f.target.selectionEnd = 2;
    f.c.insertToken();
    await f.settle();
    assert.equal(f.c.customDraft, "A😀B", stage);
  }
  const f = dialogFixture();
  f.c.selectCategory("customFields");
  f.c.insertToken();
  f.c.request++;
  await f.settle();
  assert.notEqual(f.c.document.activeElement, f.target);
});

const entryAst = source("EntryEditorDialog");
const entryNames = [
  "sequenceOwnerCurrent",
  "effectiveGroupSequence",
  "openEntrySequenceEditor",
  "closeEntrySequenceEditor",
  "applyEntrySequenceEditor",
];
const entryMethods = entryAst.statements
  .filter(ts.isFunctionDeclaration)
  .filter((item) => entryNames.includes(item.name?.text));
assert.equal(entryMethods.length, entryNames.length);
const visible = declaration(entryAst, "visibleCustomFields").initializer;
assert(ts.isCallExpression(visible));
const entryCode = compile(
  "const " +
    declaration(entryAst, "KPRPC_FIELD").getText(entryAst) +
    ";\n" +
    entryMethods.map((item) => item.getText(entryAst)).join("\n") +
    "\nfunction __visible(){return " +
    visible.arguments[0].getText(entryAst) +
    ";}",
);
function entryFixture(creating = false) {
  const association = { window: "exact", sequence: "" },
    reads = [];
  const field = (name) =>
    Object.defineProperties(
      { name },
      {
        value: {
          get() {
            reads.push("value");
            throw Error("value read forbidden");
          },
        },
        protected: {
          get() {
            reads.push("protected");
            throw Error("protection read forbidden");
          },
        },
      },
    );
  const state = {
    revision: 9,
    path: "synthetic",
    readOnly: false,
    root: {
      uuid: "root",
      name: "root",
      parentUuid: null,
      entries: [],
      children: [],
      autoType: { defaultSequence: " inherited " },
    },
  };
  const c = {
    ...api,
    buildVaultTreeIndex,
    state,
    sequenceDraft: null,
    templateAlive: true,
    editorCurrent: true,
    multi: false,
    saving: false,
    templateLoading: false,
    templateOperation: 2,
    targetGroupUuid: "root",
    editorSessionId: creating ? undefined : "synthetic",
    editorSequenceEpoch: creating ? undefined : 3,
    editorSequenceRevision: 9,
    editorPath: "synthetic",
    autoTypeDefaultSeq: "default",
    autoTypeAssociations: [association],
    customFields: [field(" PIN "), field("KPRPC JSON"), field("账户 : 号码")],
    fileReloadApplying: {},
    isTauriRuntime: () => false,
    isVaultClosePending: () => false,
    get: (store) => (store === c.fileReloadApplying ? false : state),
    vault: {
      getActiveSessionId: () => (creating ? undefined : "synthetic"),
      getSessionEpoch: () => 3,
    },
  };
  runInNewContext(entryCode, c);
  Object.defineProperty(c, "visibleCustomFields", { get: () => c.__visible() });
  return { c, association, reads };
}

test("actual new existing default and association drafts capture visible trimmed names with no values or IPC", () => {
  for (const creating of [false, true])
    for (const associated of [false, true]) {
      const f = entryFixture(creating);
      f.c.openEntrySequenceEditor(associated ? f.association : null);
      const draft = f.c.sequenceDraft;
      assert(draft);
      assert.deepEqual(Array.from(draft.customFieldNames), ["PIN", "账户 : 号码"]);
      f.c.customFields[0].name = "late";
      f.c.customFields.push({ name: "new" });
      assert.deepEqual(Array.from(draft.customFieldNames), ["PIN", "账户 : 号码"]);
      assert.deepEqual(f.reads, []);
      f.c.applyEntrySequenceEditor(draft, { mode: "override", sequence: "{S:PIN}" });
      assert.equal(associated ? f.association.sequence : f.c.autoTypeDefaultSeq, "{S:PIN}");
      assert.equal(f.c.customFields[0].name, "late");
      assert.deepEqual(f.reads, []);
    }
});

test("actual names snapshot retains surrounding source template association and Cancel boundaries", () => {
  for (const stage of ["readonly", "template", "revision", "association", "closedDraft"]) {
    const f = entryFixture();
    f.c.openEntrySequenceEditor(f.association);
    const draft = f.c.sequenceDraft;
    if (stage === "readonly") f.c.state.readOnly = true;
    if (stage === "template") f.c.templateOperation++;
    if (stage === "revision") f.c.state.revision++;
    if (stage === "association") f.c.autoTypeAssociations = [{ ...f.association }];
    if (stage === "closedDraft") f.c.closeEntrySequenceEditor(draft);
    f.c.applyEntrySequenceEditor(draft, { mode: "override", sequence: "{S:PIN}" });
    assert.equal(f.association.sequence, "", stage);
    assert.deepEqual(f.reads, []);
  }
});
