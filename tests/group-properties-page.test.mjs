import assert from "node:assert/strict";
import { register } from "node:module";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { buildEntryCustomIconChoices } = await import("../src/lib/utils/entry-quick-edit.ts");
const { LatestOperationGuard } = await import("../src/lib/utils/session-state.ts");
const source = readFileSync("src/routes/+page.svelte", "utf8").match(
  /<script lang="ts">([^]*?)<\/script>/,
)[1];
const ast = ts.createSourceFile("page.ts", source, ts.ScriptTarget.Latest, true);
const names = [
  "groupPropertiesOwnerCurrent",
  "canReadGroupProperties",
  "loadGroupSequenceSuggestions",
  "groupPropertiesTargetCurrent",
  "openGroupProperties",
  "closeGroupProperties",
  "loadGroupProperties",
  "saveGroupProperties",
  "loadGroupPropertyIconPreviews",
  "entryTagOwnerCurrent",
  "entryTagTargetCurrent",
  "canMutateEntryTags",
  "canMutateGroupIcons",
  "customIconSourceCurrent",
  "loadIconPickerPreviews",
  "loadCustomIcons",
  "openCustomIcons",
  "closeCustomIcons",
  "openStandaloneCustomIcons",
  "mutateCustomIconDraft",
  "customIconFileDraft",
  "groupIconOwnerCurrent",
  "groupIconTargetCurrent",
  "openGroupIconDialog",
  "closeGroupIconDialog",
  "openGroupCustomIcons",
  "confirmChangeGroupIcon",
];
function complete(tree, name) {
  const nodes = tree.statements.filter((n) => ts.isFunctionDeclaration(n) && n.name?.text === name);
  assert.equal(nodes.length, 1, name);
  return nodes[0].getText(tree);
}
const flowTree = ts.createSourceFile(
  "group.ts",
  readFileSync("src/lib/services/group-flows.ts", "utf8"),
  ts.ScriptTarget.Latest,
  true,
);
const code = ts.transpileModule(
  names.map((name) => complete(ast, name)).join("\n") +
    "\n" +
    complete(flowTree, "lang") +
    "\n" +
    complete(flowTree, "changeGroupIconFlow") +
    "\nexports.api={" +
    names.join(",") +
    "};",
  { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } },
).outputText;
const uuid = "12345678-1234-1234-1234-123456789abc",
  other = "12345678-1234-1234-1234-123456789abd";
const token = "12345678-1234-1234-1234-123456789abe",
  png = "data:image/png;base64,AQID";
const origin = () => ({
  view: { sessionId: "synthetic-session" },
  epoch: 7,
  revision: 11,
  uuids: ["e"],
});
const catalog = (revision = 11) => ({
  token,
  revision,
  icons: [
    { uuid, name: "first", currentReferences: 1, historicalReferences: 65, groupReferences: 1 },
    {
      uuid: other,
      name: "second",
      currentReferences: 0,
      historicalReferences: 0,
      groupReferences: 0,
    },
  ],
});
function fixture() {
  const calls = [],
    pending = [];
  let current = true,
    epoch = 7;
  const entry = { uuid: "e", title: "Synthetic", icon: 0 },
    group = { uuid: "g", name: "Synthetic group", icon: 7 };
  const queue = (kind, args) =>
    new Promise((resolve, reject) => pending.push({ kind, args, resolve, reject }));
  const c = {
    exports: {},
    currentVault: {
      revision: 11,
      readOnly: false,
      customIcons: { [uuid]: png },
      root: { uuid: "root", name: "Synthetic root", children: [group], entries: [entry] },
    },
    currentVaultSessionId: "synthetic-session",
    currentVaultEpoch: 7,
    allEntries: [entry],
    treeIndex: { groupByUuid: new Map([["g", group]]) },
    groupPropertiesDraft: null,
    groupMetaUuid: null,
    groupAutoTypeUuid: null,
    busy: false,
    $fileReloadApplying: false,
    isFileReloadBlocked: () => false,
    isVaultClosePending: () => false,
    isCommandSurfaceOpen: () => false,
    isTauriRuntime: () => true,
    isMobile: () => false,
    sessionView: { isCurrent: () => current, capture: () => ({ sessionId: "synthetic-session" }) },
    entryIconDraft: null,
    groupIconDraft: null,
    groupIconDialogUuid: null,
    groupIconSaving: false,
    customIconDraft: null,
    selection: { selectedEntry: entry, selectedUuids: new Set(["e"]) },
    settings: { general: { language: "en" } },
    busyOperations: new LatestOperationGuard(),
    buildEntryCustomIconChoices,
    t: (_, key, values) => ({ key, ...values }),
    flash: (...args) => calls.push(["flash", ...args]),
    findEntryByUuid: (state, id) => state.root.entries.find((e) => e.uuid === id) ?? null,
    get: () => c.settings,
    appSettings: {},
    pickCustomIconFiles: () => queue("pickImport", []),
    pickCustomIconExportDestination: (...args) => queue("pickExport", args),
    vault: {
      getSessionEpoch: () => epoch,
      callInSession: (id, op) => {
        calls.push(["owner", id]);
        return op();
      },
      getGroupProperties: (...args) => queue("properties", args),
      getAutoTypeSequenceSuggestions: (...args) => queue("sequences", args),
      updateGroupProperties: (...args) => queue("propertySave", args),
      getCustomIconCatalog: (...args) => queue("catalog", args),
      getCustomIconPreviews: (...args) => queue("previews", args),
      renameCustomIcon: (...args) => queue("rename", args),
      deleteCustomIcons: (...args) => queue("delete", args),
      importCustomIcons: (...args) => queue("import", args),
      exportCustomIcons: (...args) => queue("export", args),
      setGroupIconSelection: (...args) => queue("group", args),
    },
  };
  c.treeIndex.groupByUuid.set("root", c.currentVault.root);
  c.groupFlowHost = {
    sessionView: c.sessionView,
    iconOperations: new LatestOperationGuard(),
    notify: (...args) => calls.push(["notify", ...args]),
  };
  runInNewContext(code, c);
  return {
    c,
    calls,
    pending,
    api: c.exports.api,
    stale: () => {
      current = false;
    },
    replace: () => {
      epoch++;
    },
  };
}
async function waiting(f, kind) {
  for (let i = 0; i < 100; i++) {
    const p = f.pending.find((p) => p.kind === kind && !p.used);
    if (p) {
      p.used = true;
      return p;
    }
    await new Promise((resolve) => setImmediate(resolve));
  }
  assert.fail("No pending synthetic " + kind);
}
async function loaded(f, revision = 11) {
  (await waiting(f, "catalog")).resolve(catalog(revision));
  (await waiting(f, "previews")).resolve({
    token,
    revision,
    icons: { [uuid]: png },
    unavailable: [other],
  });
  await new Promise((resolve) => setImmediate(resolve));
}
function ready(f, returnTo = "standalone") {
  const draft = {
    ...origin(),
    returnTo,
    returnIcon: { kind: "builtIn", index: 48 },
    returnDefault: true,
    groupUuid: "g",
    catalog: catalog(),
    customIcons: { [uuid]: png },
    previewUnavailable: 1,
    loading: false,
    busy: false,
    error: "",
    request: 0,
    selectUuid: null,
  };
  f.c.customIconDraft = draft;
  return draft;
}
const propertiesOffer = () => ({
  token,
  revision: 11,
  group: {
    uuid,
    name: " stored ",
    notes: null,
    tags: [],
    inheritedTags: [],
    searchingSetting: null,
    expiryEnabled: null,
    expiry: null,
    autoTypeSetting: null,
    autoTypeSequence: null,
    searchingInherited: true,
    autoTypeInherited: true,
    autoTypeInheritedSequence: "",
    iconIndex: null,
    customIcon: null,
    customData: [{ key: "", value: "" }],
  },
});
async function propertyReady(f, target = "g", section = "general") {
  f.api.openGroupProperties(target, section);
  const draft = f.c.groupPropertiesDraft;
  assert(draft);
  const p = await waiting(f, "properties");
  p.resolve(propertiesOffer());
  await new Promise((resolve) => setImmediate(resolve));
  assert(draft.offer);
  return draft;
}
test("complete page captures root or normal source and initial section before reading", async () => {
  for (const target of ["root", "g"])
    for (const section of ["general", "autoType"]) {
      const f = fixture();
      f.api.openGroupProperties(target, section);
      const draft = f.c.groupPropertiesDraft;
      assert.equal(draft.uuid, target);
      assert.equal(draft.initialTab, section);
      assert.equal(draft.epoch, 7);
      assert.equal(draft.revision, 11);
      assert.equal(draft.loading, true);
      assert.equal(draft.customIcons, null);
      const p = await waiting(f, "properties");
      assert.equal(p.args[0], target);
      assert.equal(p.args[1], 11);
      p.resolve(propertiesOffer());
      await new Promise((resolve) => setImmediate(resolve));
      assert.equal(draft.loading, false);
      assert(draft.offer);
      assert.equal(f.pending.filter((p) => p.kind === "previews").length, 0);
    }
});
test("complete page cancellation and replaced drafts cannot receive late reads or cleanup", async () => {
  const f = fixture();
  f.api.openGroupProperties("g");
  const old = f.c.groupPropertiesDraft,
    p = await waiting(f, "properties");
  f.api.closeGroupProperties(old);
  assert.equal(f.c.groupPropertiesDraft, null);
  f.api.openGroupProperties("root", "autoType");
  const current = f.c.groupPropertiesDraft,
    next = await waiting(f, "properties");
  p.resolve(propertiesOffer());
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(f.c.groupPropertiesDraft, current);
  assert.equal(current.loading, true);
  assert.equal(current.offer, null);
  next.resolve(propertiesOffer());
  await new Promise((resolve) => setImmediate(resolve));
  assert(current.offer);
  f.api.closeGroupProperties(old);
  assert.equal(f.c.groupPropertiesDraft, current);
});
test("complete page read errors are fixed and retry is owned by the same draft", async () => {
  const f = fixture();
  f.api.openGroupProperties("g");
  const draft = f.c.groupPropertiesDraft;
  (await waiting(f, "properties")).reject(new Error("synthetic group value must not appear"));
  await new Promise((resolve) => setImmediate(resolve));
  assert.equal(draft.error.key, "groupmeta.readFailed");
  assert.equal(draft.loading, false);
  const operation = f.api.loadGroupProperties(draft);
  (await waiting(f, "properties")).resolve(propertiesOffer());
  await operation;
  assert.equal(draft.error, "");
  assert(draft.offer);
});
test("complete page rejects forged, loading, preview-owned, stale and readonly saves", async () => {
  for (const stage of [
    "forged",
    "loading",
    "preview",
    "readonly",
    "revision",
    "epoch",
    "view",
    "missing",
  ]) {
    const f = fixture(),
      draft = await propertyReady(f);
    let offer = draft.offer;
    if (stage === "forged") offer = { ...offer };
    if (stage === "loading") draft.loading = true;
    if (stage === "preview") draft.previewLoading = true;
    if (stage === "readonly") f.c.currentVault.readOnly = true;
    if (stage === "revision") f.c.currentVault.revision++;
    if (stage === "epoch") f.replace();
    if (stage === "view") f.stale();
    if (stage === "missing") f.c.treeIndex.groupByUuid.delete("g");
    await f.api.saveGroupProperties(draft, offer, { name: "changed" });
    assert.equal(f.pending.filter((p) => p.kind === "propertySave").length, 0, stage);
  }
});
test("complete page one owned combined mutation closes after its revision publication and reports no-op separately", async () => {
  for (const changed of [0, 1]) {
    const f = fixture(),
      draft = await propertyReady(f),
      offer = draft.offer,
      patch = {
        name: "changed",
        autoType: { sequence: { kind: "override", value: " " } },
        icon: { kind: "builtIn", index: 68 },
        customDataRemove: [""],
      };
    const operation = f.api.saveGroupProperties(draft, offer, patch);
    assert.equal(draft.busy, true);
    f.api.closeGroupProperties(draft);
    assert.equal(f.c.groupPropertiesDraft, draft);
    const p = await waiting(f, "propertySave");
    assert.equal(p.args[0], "g");
    assert.equal(p.args[1], patch);
    assert.equal(p.args[2], offer);
    f.c.currentVault.revision = 11 + changed;
    p.resolve({ changed, state: { revision: 11 + changed } });
    await operation;
    assert.equal(f.c.groupPropertiesDraft, null);
    assert(
      f.calls.some(
        (c) =>
          c[0] === "flash" &&
          c[1].key === (changed ? "groupflow.metaSaved" : "groupmeta.unchanged"),
      ),
    );
  }
});
test("complete page failed mutation retains its complete draft and rejects obsolete success", async () => {
  const f = fixture(),
    draft = await propertyReady(f);
  const operation = f.api.saveGroupProperties(draft, draft.offer, { name: "changed" });
  (await waiting(f, "propertySave")).reject(new Error("synthetic value"));
  await operation;
  assert.equal(f.c.groupPropertiesDraft, draft);
  assert.equal(draft.error.key, "groupmeta.saveFailed");
  assert.equal(draft.busy, false);
  const next = f.api.saveGroupProperties(draft, draft.offer, { name: "changed" });
  const p = await waiting(f, "propertySave");
  f.replace();
  p.resolve({ changed: 1, state: { revision: 12 } });
  await next;
  assert.equal(f.c.groupPropertiesDraft, draft);
  assert(!f.calls.some((c) => c[0] === "flash"));
});
test("complete page lazy previews copy partial results, block owned saves and reuse successful requests", async () => {
  const f = fixture(),
    draft = await propertyReady(f);
  assert.equal(f.pending.filter((p) => p.kind === "previews").length, 0);
  const operation = f.api.loadGroupPropertyIconPreviews(draft);
  assert.equal(draft.previewLoading, true);
  await f.api.saveGroupProperties(draft, draft.offer, {});
  assert.equal(f.pending.filter((p) => p.kind === "propertySave").length, 0);
  const p = await waiting(f, "previews"),
    reply = { token, revision: 11, icons: { [uuid]: png }, unavailable: [other] };
  p.resolve(reply);
  await operation;
  reply.icons[uuid] = "changed";
  assert.equal(draft.customIcons[uuid], png);
  assert.equal(draft.previewUnavailable, 1);
  assert.equal(draft.previewLoading, false);
  await f.api.loadGroupPropertyIconPreviews(draft);
  assert.equal(f.pending.filter((p) => p.kind === "previews").length, 1);
});
test("complete page preview failure retries and old source completion cannot alter reopened editor", async () => {
  const f = fixture(),
    draft = await propertyReady(f);
  const initial = f.api.loadGroupPropertyIconPreviews(draft);
  (await waiting(f, "previews")).reject(new Error("synthetic pixels"));
  await initial;
  assert.equal(draft.customIcons, null);
  assert.equal(draft.previewError.key, "entryQuickEdit.iconsUnavailable");
  const retry = f.api.loadGroupPropertyIconPreviews(draft),
    p = await waiting(f, "previews");
  f.api.closeGroupProperties(draft);
  const current = await propertyReady(f, "root");
  p.resolve({ token, revision: 11, icons: { [uuid]: png }, unavailable: [] });
  await retry;
  assert.equal(f.c.groupPropertiesDraft, current);
  assert.equal(current.customIcons, null);
  assert.equal(current.previewLoading, false);
});
test("complete page browser preview retains reduced forms and missing sources do not open drafts", () => {
  const f = fixture();
  f.c.isTauriRuntime = () => false;
  f.api.openGroupProperties("root", "autoType");
  assert.equal(f.c.groupAutoTypeUuid, "root");
  assert.equal(f.c.groupPropertiesDraft, null);
  f.api.openGroupProperties("g");
  assert.equal(f.c.groupMetaUuid, "g");
  f.api.openGroupProperties("missing");
  assert.equal(f.c.groupPropertiesDraft, null);
});

test("actual readonly group page reads owned properties and rejects writes and sequence requests", async () => {
  const f = fixture();
  f.c.currentVault.readOnly = true;
  const draft = await propertyReady(f);
  assert.equal(draft.readOnly, true);
  await f.api.saveGroupProperties(draft, draft.offer, { name: "changed" });
  await f.api.loadGroupSequenceSuggestions(draft);
  assert.equal(
    f.pending.filter((p) => p.kind === "propertySave" || p.kind === "sequences").length,
    0,
  );
});
test("actual group sequence suggestions reuse successful owned reads and reject reopened completion", async () => {
  const f = fixture(),
    draft = await propertyReady(f);
  const operation = f.api.loadGroupSequenceSuggestions(draft);
  (await waiting(f, "sequences")).resolve({ sequences: ["raw"] });
  await operation;
  await f.api.loadGroupSequenceSuggestions(draft);
  assert.equal(f.pending.filter((p) => p.kind === "sequences").length, 1);
  draft.sequences = null;
  const next = f.api.loadGroupSequenceSuggestions(draft),
    pending = await waiting(f, "sequences");
  f.api.closeGroupProperties(draft);
  const current = await propertyReady(f, "root");
  pending.resolve({ sequences: ["old"] });
  await next;
  assert.equal(current.sequences, null);
  assert.equal(current.sequencesLoading, false);
});
