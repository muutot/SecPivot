import assert from "node:assert/strict";
import { register } from "node:module";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const literal = await import("../src/lib/utils/autotype-sequence.ts");
const { buildVaultTreeIndex } = await import("../src/lib/utils/tree.ts");
function script(name) {
  return readFileSync(`src/lib/components/${name}.svelte`, "utf8").match(
    /<script lang="ts">([^]*?)<\/script>/,
  )[1];
}
function executable(name, selected) {
  const ast = ts.createSourceFile(`${name}.ts`, script(name), ts.ScriptTarget.Latest, true);
  const functions = ast.statements
    .filter(ts.isFunctionDeclaration)
    .filter((n) => !selected || selected.includes(n.name?.text));
  if (selected) assert.equal(functions.length, selected.length);
  return ts.transpileModule(functions.map((n) => n.getText(ast)).join("\n"), {
    compilerOptions: { target: ts.ScriptTarget.ES2022 },
  }).outputText;
}
const editorCode = executable("AutoTypeSequenceDialog");
function editorFixture(value = "A🙂B") {
  const applied = [],
    ticks = [],
    document = { activeElement: { kind: "button" } };
  const c = {
    ...literal,
    document,
    busy: false,
    disposed: false,
    mode: "override",
    customDraft: value,
    original: { inheritedSequence: "{PASSWORD}", customInsertions: [] },
    operationInvalid: false,
    panel: "insert",
    category: "fields",
    tokenId: "TITLE",
    parameterDraft: "1",
    modifierMask: 0,
    modifierCursor: "control",
    transformSourceId: "USERNAME",
    transformId: "u",
    recipeId: literal.AUTO_TYPE_SEQUENCE_RECIPES[0].id,
    suggestionIndex: 0,
    suggestions: [" \t ", "{HMACOTP}"],
    loading: false,
    request: 0,
    categories: literal.AUTO_TYPE_SEQUENCE_CATEGORIES,
    insertionCatalog: literal.AUTO_TYPE_SEQUENCE_INSERTIONS,
    selectionStart: 1,
    selectionEnd: 3,
    tick: () => new Promise((resolve) => ticks.push(resolve)),
    onapply: (value) => applied.push({ ...value }),
    onclose: () => applied.push("closed"),
  };
  Object.defineProperties(c, {
    displayedSequence: {
      get: () => (c.mode === "inherit" ? c.original.inheritedSequence : c.customDraft),
    },
    tokens: {
      get: () => c.insertionCatalog.filter((t) => t.category === c.category),
    },
    transformSources: {
      get: () =>
        c.insertionCatalog.filter((t) => t.category === "fields" || t.category === "customFields"),
    },
    selectedToken: { get: () => c.tokens.find((t) => t.id === c.tokenId) ?? c.tokens[0] },
    insertionPreview: {
      get: () => {
        const p = c.parseInsertionParameter(c.parameterDraft, c.selectedToken.parameterKind);
        return p === null ? null : c.insertionLiteral(c.selectedToken, p);
      },
    },
    selectedRecipe: {
      get: () => literal.AUTO_TYPE_SEQUENCE_RECIPES.find((r) => r.id === c.recipeId),
    },
    selectedSuggestion: { get: () => c.suggestions[c.suggestionIndex] ?? c.suggestions[0] },
  });
  const listeners = new Map();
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
    addEventListener: (name, cb) => listeners.set(name, cb),
    removeEventListener: (name) => listeners.delete(name),
  };
  c.editor = target;
  runInNewContext(editorCode, c);
  return {
    c,
    target,
    applied,
    listeners,
    settle: async () => {
      while (ticks.length) ticks.shift()();
      await new Promise((resolve) => setImmediate(resolve));
    },
  };
}
test("actual sequence editor inserts selected token and keeps scalar caret after repeated insertion", async () => {
  const f = editorFixture();
  f.c.insertToken();
  assert.equal(f.c.customDraft, "A{TITLE}B");
  await f.settle();
  assert.equal(f.target.selectionStart, 8);
  f.c.selectCategory("keys");
  f.c.selectToken("TAB");
  f.c.parameterDraft = "3";
  f.c.insertToken();
  await f.settle();
  assert.equal(f.c.customDraft, "A{TITLE}{TAB 3}B");
  assert.equal(f.target.selectionStart, 15);
  assert.equal(f.c.document.activeElement, f.target);
});
test("actual numeric editor keeps every invalid raw value visible while Apply uses independent main text", () => {
  const f = editorFixture("valid");
  f.c.selectCategory("keys");
  for (const value of [
    "",
    "-1",
    "+1",
    "1.1",
    "1e2",
    " 1",
    "1 ",
    "１",
    "١",
    "4097",
    "9007199254740992",
  ]) {
    f.c.editParameter({ currentTarget: { value, isConnected: true } });
    assert.equal(f.c.parameterDraft, value);
    assert.equal(f.c.insertionPreview, null);
    f.c.insertToken();
    assert.equal(f.c.customDraft, "valid");
    f.c.apply();
    assert.equal(f.applied.at(-1).sequence, "valid");
  }
  for (const [value, expected] of [
    ["0", 0],
    ["0002", 2],
    ["4096", 4096],
  ])
    assert.equal(f.c.parseInsertionParameter(value, "repeat"), expected);
  assert.equal(f.c.parseInsertionParameter("2147483647", "milliseconds"), 2147483647);
  assert.equal(f.c.parseInsertionParameter("2147483648", "milliseconds"), null);
  assert.equal(f.c.parseInsertionParameter("any raw", "none"), undefined);
});
test("actual category and token changes reset defaults and reject forged panel callbacks", () => {
  const f = editorFixture();
  for (const category of literal.AUTO_TYPE_SEQUENCE_CATEGORIES) {
    f.c.selectCategory(category);
    assert.equal(f.c.category, category);
    for (const token of f.c.tokens) {
      f.c.selectToken(token.id);
      assert.equal(f.c.tokenId, token.id);
      assert.equal(f.c.insertionPreview, token.sequence);
    }
  }
  f.c.selectPanel("recipes");
  f.c.selectCategory("keys");
  assert.equal(f.c.category, "timing");
  f.c.selectToken("TITLE");
  assert.equal(f.c.tokenId, "DELAY=200");
  f.c.selectPanel("insert");
  f.c.selectCategory("forged");
  assert.equal(f.c.category, "timing");
  f.c.parameterDraft = "2";
  f.c.editParameter({ currentTarget: { value: "3", isConnected: false } });
  assert.equal(f.c.parameterDraft, "2");
});
test("actual editor retains dormant custom sequence across inherit and Cancel", () => {
  const f = editorFixture(" \t ");
  f.c.selectMode("inherit");
  assert.equal(f.c.displayedSequence, "{PASSWORD}");
  f.c.apply();
  assert.deepEqual(f.applied.at(-1), { mode: "inherit", sequence: " \t " });
  f.c.selectMode("override");
  assert.equal(f.c.displayedSequence, " \t ");
  f.c.close();
  assert.equal(f.applied.at(-1), "closed");
});
test("actual asynchronous focus restoration refuses changed request, owner, focus and disabled source", async () => {
  for (const stage of [
    "busy",
    "disposed",
    "request",
    "editor",
    "disconnect",
    "disabled",
    "focus",
    "value",
  ]) {
    const f = editorFixture();
    const oldFocus = f.c.document.activeElement;
    f.c.insertToken();
    if (stage === "busy") f.c.busy = true;
    if (stage === "disposed") f.c.disposed = true;
    if (stage === "request") f.c.request++;
    if (stage === "editor") f.c.editor = { ...f.target };
    if (stage === "disconnect") f.target.isConnected = false;
    if (stage === "disabled") f.target.disabled = true;
    if (stage === "focus") f.c.document.activeElement = {};
    if (stage === "value") f.c.customDraft = "newer";
    await f.settle();
    assert.notEqual(f.c.document.activeElement, f.target, stage);
    if (stage !== "focus") assert.equal(f.c.document.activeElement, oldFocus, stage);
  }
});
test("actual selection action binds only its textarea and releases listeners and queued ownership", () => {
  const f = editorFixture();
  const action = f.c.trackSelection({ querySelector: () => f.target });
  assert.equal(f.listeners.size, 4);
  assert.equal(f.target.selectionStart, f.target.value.length);
  const request = f.c.request;
  f.c.captureSelection({ selectionStart: 0, selectionEnd: 0 });
  assert.equal(f.c.selectionStart, f.target.value.length);
  f.c.edit({ currentTarget: { value: "forged" } });
  assert.notEqual(f.c.customDraft, "forged");
  action.destroy();
  assert.equal(f.listeners.size, 0);
  assert.equal(f.c.editor, null);
  assert.equal(f.c.request, request + 1);
});
test("actual recipes and suggestions preserve complete raw literals and refuse stale choices", async () => {
  const f = editorFixture();
  f.c.selectPanel("suggestions");
  f.c.selectSuggestion(1);
  f.c.useSuggestion("forged");
  assert.equal(f.c.customDraft, "A🙂B");
  f.c.loading = true;
  f.c.useSuggestion("{HMACOTP}");
  assert.equal(f.c.customDraft, "A🙂B");
  f.c.loading = false;
  f.c.useSuggestion("{HMACOTP}");
  await f.settle();
  assert.equal(f.c.customDraft, "{HMACOTP}");
  f.c.selectPanel("recipes");
  f.c.useRecipe(f.c.selectedRecipe.id);
  await f.settle();
  assert.equal(f.c.customDraft, f.c.selectedRecipe.sequence);
  const label = "x".repeat(95) + "🙂" + "tail";
  assert.equal(f.c.preview(label), "x".repeat(95) + "…");
});

test("actual modifier choices change only preview until insertion and survive value/timing switches", async () => {
  const f = editorFixture();
  f.c.selectCategory("characters");
  for (let mask = 0; mask < 8; mask++) {
    f.c.selectModifiers(
      literal.AUTO_TYPE_SEQUENCE_MODIFIERS.filter((m) => mask & m.flag).map((m) => m.id),
    );
    assert.equal(f.c.modifierMask, mask);
    assert.equal(f.c.customDraft, "A🙂B");
    assert.equal(f.c.insertionPreview, literal.buildAutoTypeSequenceInsertion("a", 1, mask));
  }
  f.c.selectModifiers(["forged"]);
  assert.equal(f.c.modifierMask, 7);
  f.c.selectCategory("fields");
  assert.equal(f.c.insertionPreview, "{TITLE}");
  f.c.selectModifiers([]);
  assert.equal(f.c.modifierMask, 7);
  f.c.selectCategory("timing");
  assert.equal(f.c.insertionPreview, "{DELAY 1000}");
  f.c.selectCategory("keys");
  f.c.selectToken("TAB");
  f.c.parameterDraft = "2";
  const preview = f.c.insertionPreview;
  f.c.insertToken();
  await f.settle();
  assert.equal(f.c.customDraft, `A${preview}B`);
  const ownedMask = f.c.modifierMask;
  f.c.busy = true;
  f.c.selectModifiers([]);
  assert.equal(f.c.modifierMask, ownedMask);
});

const groupCode = executable("GroupPropertiesDialog", [
  "accept",
  "openSequenceEditor",
  "closeSequenceEditor",
  "applySequenceEditor",
]);
test("actual group nested sequence edits retain outer draft and commit through combined Save", async () => {
  const calls = [],
    c = {
      ...literal,
      readOnly: false,
      busy: false,
      iconsLoading: false,
      iconPicker: null,
      sequenceEditor: null,
      input: { name: "changed", autoTypeSequenceMode: "inherit", autoTypeSequence: "dormant" },
      original: {},
      patch: {},
      onrequestsequences: () => calls.push("read"),
      buildGroupPropertiesPatch: (_source, draft) => ({ ...draft }),
      onconfirm: async (patch) => calls.push(patch),
    };
  runInNewContext(groupCode, c);
  c.openSequenceEditor();
  const owned = c.sequenceEditor;
  await c.accept();
  assert.deepEqual(calls, ["read"]);
  c.applySequenceEditor({ ...owned }, { mode: "override", sequence: "forged" });
  assert.equal(c.sequenceEditor, owned);
  c.closeSequenceEditor(owned);
  assert.equal(c.input.autoTypeSequence, "dormant");
  c.openSequenceEditor();
  c.applySequenceEditor(c.sequenceEditor, { mode: "override", sequence: "  {TAB 3}  " });
  assert.equal(c.input.name, "changed");
  assert.equal(c.input.autoTypeSequence, "  {TAB 3}  ");
  await c.accept();
  assert.equal(calls.at(-1).autoTypeSequence, "  {TAB 3}  ");
  c.readOnly = true;
  c.openSequenceEditor();
  assert.equal(c.sequenceEditor, null);
  await c.accept();
  assert.equal(calls.length, 3);
});

const entryCode = executable("EntryEditorDialog", [
  "sequenceOwnerCurrent",
  "effectiveGroupSequence",
  "openEntrySequenceEditor",
  "loadEntrySequenceSuggestions",
  "closeEntrySequenceEditor",
  "applyEntrySequenceEditor",
]);
function entryFixture() {
  const pending = [],
    association = { window: "exact", sequence: "" };
  const state = {
    revision: 9,
    readOnly: false,
    path: "synthetic",
    root: {
      uuid: "root",
      name: "root",
      entries: [],
      autoType: { defaultSequence: " inherited " },
      children: [],
    },
  };
  const c = {
    ...literal,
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
    editorSessionId: "synthetic",
    editorSequenceEpoch: 3,
    editorSequenceRevision: 9,
    editorPath: "synthetic",
    epoch: 3,
    active: "synthetic",
    closed: false,
    reload: false,
    fileReloadApplying: {},
    lang: "en",
    autoTypeDefaultSeq: "default",
    autoTypeAssociations: [association],
    visibleCustomFields: [],
    isTauriRuntime: () => false,
    isVaultClosePending: () => c.closed,
    get: (value) => (value === c.fileReloadApplying ? c.reload : c.state),
    t: (_lang, key) => key,
    vault: {
      getActiveSessionId: () => c.active,
      getSessionEpoch: () => c.epoch,
      callInSession: (_id, action) => action(),
      getAutoTypeSequenceSuggestions: () =>
        new Promise((resolve, reject) => pending.push({ resolve, reject })),
    },
  };
  runInNewContext(entryCode, c);
  return { c, association, pending };
}
test("actual entry nested Apply changes only the captured default or exact association object", () => {
  for (const associationMode of [false, true]) {
    const f = entryFixture(),
      c = f.c;
    c.openEntrySequenceEditor(associationMode ? f.association : null);
    const draft = c.sequenceDraft;
    assert(draft);
    assert.equal(draft.inheritedSequence, associationMode ? "default" : " inherited ");
    c.applyEntrySequenceEditor(draft, { mode: "override", sequence: " \t{PASSWORD} " });
    assert.equal(associationMode ? f.association.sequence : c.autoTypeDefaultSeq, " \t{PASSWORD} ");
    assert.equal(
      associationMode ? c.autoTypeDefaultSeq : f.association.sequence,
      associationMode ? "default" : "",
    );
    assert.equal(c.sequenceDraft, null);
    c.openEntrySequenceEditor(associationMode ? f.association : null);
    c.applyEntrySequenceEditor(c.sequenceDraft, { mode: "inherit", sequence: "dormant" });
    assert.equal(associationMode ? f.association.sequence : c.autoTypeDefaultSeq, "");
  }
});
test("actual entry owned draft refuses stale session, epoch, revision, group, template and replaced member", () => {
  for (const stage of [
    "draft",
    "alive",
    "current",
    "saving",
    "template",
    "reload",
    "closed",
    "session",
    "epoch",
    "path",
    "readonly",
    "revision",
    "group",
    "operation",
    "association",
  ]) {
    const f = entryFixture(),
      c = f.c;
    c.openEntrySequenceEditor(f.association);
    const draft = c.sequenceDraft;
    if (stage === "draft") c.sequenceDraft = { ...draft };
    if (stage === "alive") c.templateAlive = false;
    if (stage === "current") c.editorCurrent = false;
    if (stage === "saving") c.saving = true;
    if (stage === "template") c.templateLoading = true;
    if (stage === "reload") c.reload = true;
    if (stage === "closed") c.closed = true;
    if (stage === "session") c.active = "other";
    if (stage === "epoch") c.epoch++;
    if (stage === "path") c.state.path = "other";
    if (stage === "readonly") c.state.readOnly = true;
    if (stage === "revision") c.state.revision++;
    if (stage === "group") c.targetGroupUuid = "other";
    if (stage === "operation") c.templateOperation++;
    if (stage === "association") c.autoTypeAssociations = [{ ...f.association }];
    assert.equal(c.sequenceOwnerCurrent(draft), false, stage);
    c.applyEntrySequenceEditor(draft, { mode: "override", sequence: "changed" });
    assert.equal(f.association.sequence, "", stage);
  }
});
test("actual entry late suggestion completion cannot populate a reopened draft", async () => {
  const f = entryFixture(),
    c = f.c;
  c.openEntrySequenceEditor();
  const old = c.sequenceDraft;
  const operation = c.loadEntrySequenceSuggestions(old);
  assert.equal(old.loading, true);
  c.closeEntrySequenceEditor(old);
  c.openEntrySequenceEditor(f.association);
  const current = c.sequenceDraft;
  f.pending[0].resolve({ sequences: ["old"] });
  await operation;
  assert.equal(c.sequenceDraft, current);
  assert.equal(current.suggestions.length, 0);
  assert.equal(current.loading, false);
});
test("actual entry source refusal and batch mode do not start a nested editor", () => {
  for (const stage of ["multi", "readonly", "revision", "member"]) {
    const f = entryFixture(),
      c = f.c;
    if (stage === "multi") c.multi = true;
    if (stage === "readonly") c.state.readOnly = true;
    if (stage === "revision") c.state.revision++;
    c.openEntrySequenceEditor(stage === "member" ? { ...f.association } : null);
    assert.equal(c.sequenceDraft, null, stage);
  }
});
