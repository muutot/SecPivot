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
      root: { entries: [entry] },
    },
    currentVaultSessionId: "synthetic-session",
    currentVaultEpoch: 7,
    allEntries: [entry],
    treeIndex: { groupByUuid: new Map([["g", group]]) },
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
      getCustomIconCatalog: (...args) => queue("catalog", args),
      getCustomIconPreviews: (...args) => queue("previews", args),
      renameCustomIcon: (...args) => queue("rename", args),
      deleteCustomIcons: (...args) => queue("delete", args),
      importCustomIcons: (...args) => queue("import", args),
      exportCustomIcons: (...args) => queue("export", args),
      setGroupIconSelection: (...args) => queue("group", args),
    },
  };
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
test("complete picker preview updates preserve draft and chosen icon identity; stale/failed replies cannot reset newer choices", async () => {
  for (const kind of ["entry", "group"])
    for (const stage of ["valid", "owner", "epoch", "revision", "draft", "failure"]) {
      const f = fixture(),
        draft = {
          ...origin(),
          icon: { kind: "builtIn", index: 68 },
          customIcons: {},
          previewLoading: false,
          previewUnavailable: 0,
          previewError: "",
        };
      f.c[kind === "entry" ? "entryIconDraft" : "groupIconDraft"] = draft;
      const run = f.api.loadIconPickerPreviews(draft, kind),
        p = await waiting(f, "previews"),
        icon = draft.icon;
      if (stage === "owner") f.stale();
      if (stage === "epoch") f.replace();
      if (stage === "revision") f.c.currentVault.revision++;
      if (stage === "draft")
        f.c[kind === "entry" ? "entryIconDraft" : "groupIconDraft"] = {
          ...draft,
          previewLoading: true,
        };
      if (stage === "failure") p.reject(Error("synthetic preview refusal"));
      else p.resolve({ token, revision: 11, icons: { [uuid]: png }, unavailable: [other] });
      await run;
      assert.equal(draft.icon, icon);
      assert.equal(draft.icon.index, 68);
      if (stage === "valid") {
        assert.equal(draft.customIcons[uuid], png);
        assert.equal(draft.previewUnavailable, 1);
      } else if (stage === "failure") {
        assert.equal(draft.customIcons, null);
        assert.equal(draft.previewError.key, "entryQuickEdit.iconsUnavailable");
      } else assert.equal(Object.keys(draft.customIcons).length, 0);
      if (stage === "draft")
        assert.equal(
          f.c[kind === "entry" ? "entryIconDraft" : "groupIconDraft"].previewLoading,
          true,
        );
    }
});
test("complete manager loading guards request generations, exact catalog token and source revisions", async () => {
  for (const stage of ["valid", "token", "request", "owner", "revision"]) {
    const f = fixture(),
      draft = ready(f),
      run = f.api.loadCustomIcons(draft),
      p = await waiting(f, "catalog");
    if (stage === "request") draft.request++;
    if (stage === "owner") f.stale();
    if (stage === "revision") f.c.currentVault.revision++;
    p.resolve(catalog());
    if (stage === "valid" || stage === "token")
      (await waiting(f, "previews")).resolve({
        token: stage === "token" ? other : token,
        revision: 11,
        icons: { [uuid]: png },
        unavailable: [other],
      });
    await run;
    if (stage === "valid") {
      assert.equal(draft.catalog.token, token);
      assert.equal(draft.previewUnavailable, 1);
    }
    if (stage === "token") {
      assert.equal(draft.catalog, null);
      assert.equal(draft.error.key, "customIcons.failed");
    }
    if (stage === "request")
      assert.equal(draft.loading, true, "older request cannot clear later request loading");
    assert(!f.pending.some((p) => p.kind === "import" || p.kind === "group"));
  }
});
test("complete standalone manager opens an empty readonly vault and closes without opening a picker", async () => {
  const f = fixture();
  f.c.currentVault.readOnly = true;
  f.c.allEntries = [];
  f.c.currentVault.root.entries = [];
  f.api.openStandaloneCustomIcons();
  const draft = f.c.customIconDraft;
  assert.equal(draft.returnTo, "standalone");
  await loaded(f);
  f.api.closeCustomIcons(draft);
  assert.equal(f.c.customIconDraft, null);
  assert.equal(f.c.entryIconDraft, null);
  assert.equal(f.c.groupIconDraft, null);
  for (const change of [
    (f) => (f.c.busy = true),
    (f) => (f.c.$fileReloadApplying = true),
    (f) => (f.c.isFileReloadBlocked = () => true),
    (f) => (f.c.isCommandSurfaceOpen = () => true),
    (f) => (f.c.isTauriRuntime = () => false),
  ]) {
    const f = fixture();
    change(f);
    f.api.openStandaloneCustomIcons();
    assert.equal(f.c.customIconDraft, null);
  }
});
test("complete group manager preserves pending default separately from explicit 48 and never writes until Apply", async () => {
  for (const pick of [
    null,
    { kind: "builtIn", index: 48 },
    { kind: "builtIn", index: 68 },
    { kind: "custom", uuid },
  ]) {
    const f = fixture();
    f.api.openGroupIconDialog("g");
    const draft = f.c.groupIconDraft;
    assert.equal(draft.icon.index, 7);
    (await waiting(f, "previews")).resolve({
      token,
      revision: 11,
      icons: { [uuid]: png },
      unavailable: [],
    });
    await new Promise((resolve) => setImmediate(resolve));
    f.api.openGroupCustomIcons(draft, pick);
    const manager = f.c.customIconDraft;
    await loaded(f);
    assert.equal(manager.returnDefault, pick === null);
    f.api.closeCustomIcons(manager);
    const returned = f.c.groupIconDraft;
    assert.equal(returned.useDefault, pick === null);
    assert.equal(returned.icon.kind, pick?.kind ?? "builtIn");
    assert(!f.pending.some((p) => p.kind === "group"));
    assert.equal(returned.revision, 11);
    const run = f.api.confirmChangeGroupIcon(returned, returned.useDefault ? null : returned.icon),
      p = await waiting(f, "group");
    assert.equal(p.args[0], "g");
    assert.equal(p.args[2], 11);
    assert.deepEqual(JSON.parse(JSON.stringify(p.args[1])), pick);
    f.c.currentVault.revision = 12;
    p.resolve({ changed: 1, state: { revision: 12 } });
    await run;
    assert.equal(f.c.groupIconDraft, null);
    assert.equal(f.c.groupIconDialogUuid, null);
    assert(f.calls.some((c) => c[0] === "notify"));
  }
});
test("complete manager return reuses current previews only, falls back after deletion, and preserves new revision", async () => {
  for (const returnTo of ["group", "entry"]) {
    const f = fixture(),
      draft = ready(f, returnTo);
    draft.returnIcon = { kind: "custom", uuid: other };
    f.c.currentVault.revision = 12;
    draft.revision = 12;
    draft.catalog = catalog(12);
    f.api.closeCustomIcons(draft);
    const returned = f.c[returnTo === "group" ? "groupIconDraft" : "entryIconDraft"];
    assert.equal(returned.icon.kind, "builtIn");
    assert.equal(returned.icon.index, returnTo === "group" ? 7 : 0);
    assert.equal(returned.revision, 12);
    assert.equal(returned.previewLoading, false);
    assert.equal(returned.previewUnavailable, 1);
    assert(!f.pending.some((p) => p.kind === "previews" || p.kind === "group"));
  }
  for (const stage of ["owner", "epoch", "missing", "busy"]) {
    const f = fixture(),
      draft = ready(f, "group");
    if (stage === "owner") f.stale();
    if (stage === "epoch") f.replace();
    if (stage === "missing") f.c.treeIndex.groupByUuid.clear();
    if (stage === "busy") draft.busy = true;
    f.api.closeCustomIcons(draft);
    assert.equal(f.c.groupIconDraft, null);
    assert.equal(f.c.customIconDraft, stage === "busy" ? draft : null);
  }
});
test("complete manager mutations own copied delete UUIDs and catalog identity and preserve later operation busy state", async () => {
  for (const stage of ["valid", "catalog", "readonly", "failure", "owner", "replacement"]) {
    const f = fixture(),
      draft = ready(f),
      source = draft.catalog,
      action = { kind: "delete", uuids: [uuid] };
    if (stage === "readonly") f.c.currentVault.readOnly = true;
    const run = f.api.mutateCustomIconDraft(
      draft,
      stage === "catalog" ? { ...source } : source,
      action,
    );
    if (stage === "catalog" || stage === "readonly") {
      await run;
      assert(!f.pending.length);
      continue;
    }
    const p = await waiting(f, "delete");
    action.uuids[0] = "changed";
    assert.deepEqual(Array.from(p.args[0]), [uuid]);
    if (stage === "owner") f.stale();
    if (stage === "replacement") {
      f.c.customIconDraft = { ...draft, busy: true };
      f.c.busyOperations.begin();
    }
    if (stage === "failure") p.reject(Error("synthetic refusal"));
    else {
      f.c.currentVault.revision = 12;
      p.resolve({
        changed: 1,
        state: { revision: 12, root: { entries: [{ uuid: "e", title: "Published" }] } },
      });
    }
    if (stage === "valid") await loaded(f, 12);
    await run;
    if (stage === "valid") {
      assert.equal(draft.revision, 12);
      assert.equal(f.c.selection.selectedEntry.title, "Published");
      assert.equal(f.c.busy, false);
    }
    if (stage === "failure") assert.equal(draft.error.key, "customIcons.failed");
    if (stage === "replacement") {
      assert.equal(f.c.customIconDraft.busy, true);
      assert.equal(f.c.busy, true);
    }
  }
});
test("complete import picker cancellation/staleness/read-only never calls native import; valid import selects fresh UUID without Apply", async () => {
  for (const stage of ["valid", "cancel", "owner", "catalog", "readonly", "busy"]) {
    const f = fixture(),
      draft = ready(f, "group"),
      source = draft.catalog;
    if (stage === "busy") f.c.busy = true;
    const run = f.api.customIconFileDraft(draft, source, { kind: "import" });
    if (stage === "busy") {
      await run;
      assert(!f.pending.length);
      continue;
    }
    const p = await waiting(f, "pickImport");
    if (stage === "owner") f.stale();
    if (stage === "catalog") draft.catalog = { ...source };
    if (stage === "readonly") f.c.currentVault.readOnly = true;
    p.resolve(stage === "cancel" ? null : [{ path: "C:/synthetic/icon.png", name: "Synthetic" }]);
    if (stage === "valid") {
      const imported = await waiting(f, "import");
      assert.equal(imported.args[1], source);
      assert.equal(imported.args[2](), true);
      f.c.currentVault.revision = 12;
      f.c.currentVault.customIcons[other] = png;
      imported.resolve({
        uuids: [other],
        state: { revision: 12, root: { entries: [{ uuid: "e", title: "Published" }] } },
      });
      await loaded(f, 12);
    }
    await run;
    assert(!f.pending.some((p) => p.kind === "group"));
    if (stage === "valid") {
      assert.equal(draft.selectUuid, other);
      assert.equal(draft.returnDefault, false);
      assert.equal(draft.returnIcon.uuid, other);
    } else assert(!f.pending.some((p) => p.kind === "import"));
  }
});
test("complete readonly export owns display-order UUIDs across picker and shows exact partial output counts", async () => {
  for (const stage of ["valid", "partial", "archive", "cancel", "catalog", "missing"]) {
    const f = fixture(),
      draft = ready(f),
      source = draft.catalog;
    f.c.currentVault.readOnly = true;
    if (stage === "archive") f.c.isMobile = () => true;
    const ids = stage === "missing" ? ["missing"] : [other, uuid, other],
      run = f.api.customIconFileDraft(draft, source, { kind: "export", uuids: ids });
    if (stage === "missing") {
      await run;
      assert(!f.pending.length);
      continue;
    }
    const p = await waiting(f, "pickExport");
    assert.deepEqual(Array.from(p.args[0]), ["second", "first"]);
    ids[0] = "changed";
    if (stage === "catalog") draft.catalog = { ...source };
    p.resolve(
      stage === "cancel"
        ? null
        : stage === "archive"
          ? {
              kind: "archive",
              path: "content://synthetic/document/archive",
              fallbackName: "Export",
            }
          : { kind: "folder", path: "C:/synthetic/export", fallbackName: "Export" },
    );
    if (stage === "valid" || stage === "partial" || stage === "archive") {
      const exported = await waiting(f, "export");
      assert.deepEqual(Array.from(exported.args[0]), [other, uuid]);
      exported.resolve(
        stage === "partial" ? { exported: 1, failed: 1 } : { exported: 2, failed: 0 },
      );
    }
    await run;
    if (stage === "partial") {
      assert.equal(draft.error.key, "customIcons.exportPartial");
      assert.equal(draft.error.count, 1);
      assert.equal(draft.error.failed, 1);
    }
    if (stage === "archive") {
      const notice = f.calls.findLast((call) => call[0] === "flash");
      assert.equal(notice[1].key, "customIcons.exportedArchive");
      assert.equal(notice[1].count, 2);
      assert.equal(draft.error, "");
    }
    assert.equal(f.c.busy, false);
    assert.equal(draft.busy, false);
    assert(!f.pending.some((p) => p.kind === "import" || p.kind === "group"));
  }
});
test("complete entry manager returns copied pending choice with current revision and cancel performs no mutation", async () => {
  const f = fixture(),
    target = {
      ...origin(),
      icon: { kind: "builtIn", index: 0 },
      customIcons: { [uuid]: png },
      previewUnavailable: 0,
    };
  f.c.entryIconDraft = target;
  const choice = { kind: "builtIn", index: 68 };
  f.api.openCustomIcons(target, choice);
  choice.index = 1;
  target.uuids[0] = "changed";
  const draft = f.c.customIconDraft;
  assert.deepEqual(Array.from(draft.uuids), ["e"]);
  assert.equal(draft.returnIcon.index, 68);
  await loaded(f);
  f.api.closeCustomIcons(draft);
  assert.equal(f.c.entryIconDraft.icon.index, 68);
  assert.equal(f.c.entryIconDraft.revision, 11);
  assert(!f.pending.some((p) => ["group", "delete", "rename", "import"].includes(p.kind)));
});
