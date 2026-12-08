import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const helpers = await import("../src/lib/utils/history-event-find.ts");
const menus = await import("../src/lib/utils/menu-items.ts");
const id = (n) => `12345678-1234-4234-8234-${n.toString(16).padStart(12, "0")}`;
const E = [id(100), id(101), id(102)];
const time = (n) => `2026-01-01T00:00:0${n}.000000000Z`;
function fixture() {
  const entry = (uuid, groupUuid, historyCount) => ({
    uuid,
    groupUuid,
    title: "Current title",
    username: "Current user",
    historyCount,
  });
  const root = {
    uuid: "root",
    parentUuid: null,
    name: "Root",
    entries: [entry(E[0], "root", 2)],
    children: [
      {
        uuid: id(1),
        parentUuid: "root",
        name: "Disabled",
        enableSearching: false,
        entries: [entry(E[1], id(1), 0)],
        children: [],
      },
      {
        uuid: id(2),
        parentUuid: "root",
        name: "Bin",
        isRecycleBin: true,
        entries: [entry(E[2], id(2), 0)],
        children: [],
      },
    ],
  };
  const result = {
    revision: 7,
    events: [
      {
        entryId: E[0],
        ordinal: 2,
        time: time(3),
        created: false,
        changes: [{ kind: "password", name: null, change: "modified" }],
      },
      { entryId: E[0], ordinal: 1, time: time(2), created: false, changes: [] },
      { entryId: E[0], ordinal: 0, time: time(2), created: true, changes: [] },
      { entryId: E[1], ordinal: 0, time: time(2), created: true, changes: [] },
      { entryId: E[2], ordinal: 0, time: time(1), created: true, changes: [] },
    ],
  };
  return {
    root,
    result,
    entries: [root.entries[0], root.children[0].entries[0], root.children[1].entries[0]],
  };
}

test("complete history report uses only current display metadata and includes root disabled and bin events", () => {
  const { root, result, entries } = fixture();
  for (const entry of entries)
    for (const key of [
      "password",
      "history",
      "customFields",
      "attachments",
      "totp",
      "notes",
      "url",
    ])
      Object.defineProperty(entry, key, {
        get() {
          throw Error(`forbidden ${key}`);
        },
      });
  const context = helpers.buildHistoryEventFindContext(root);
  assert.equal(context.total, 5);
  const copy = helpers.copyHistoryEventFindResult(root, result, 7, context);
  assert.deepEqual(copy, result);
  const rows = helpers.historyEventDisplayRows(context, copy);
  assert.equal(rows.length, 5);
  assert.equal(rows[0].entry, entries[0]);
  assert.equal(rows[4].groupName, "Root / Bin");
  result.events[0].changes[0].kind = "notes";
  assert.equal(copy.events[0].changes[0].kind, "password");
});

test("history report refuses incomplete malformed duplicate time order counts and names as a whole", () => {
  const mutate = [
    (v) => v.events.pop(),
    (v) => v.events.push(v.events[0]),
    (v) => (v.events[0].entryId = id(900)),
    (v) => (v.events[0].ordinal = 3),
    (v) => (v.events[0].ordinal = 0.5),
    (v) => (v.events[0].created = true),
    (v) => (v.events[0].time = "2026-02-30T00:00:00.000000000Z"),
    (v) => ([v.events[1], v.events[2]] = [v.events[2], v.events[1]]),
    (v) => (v.events[0].changes[0].name = "password value"),
    (v) => (v.events[0].changes[0].kind = "unexpected"),
    (v) => (v.events[0].changes[0].change = "unchanged"),
    (v) => v.events[0].changes.push(v.events[0].changes[0]),
    (v) => (v.events[1].changes = [{ kind: "customData", name: "", change: "added" }]),
    (v) => (v.events[1].changes = Array(1)),
    (v) => (v.events = Array(5)),
    (v) => (v.revision = 8),
  ];
  for (const change of mutate) {
    const { root, result } = fixture();
    change(result);
    assert.equal(helpers.copyHistoryEventFindResult(root, result, 7), null);
  }
  for (const count of [undefined, null, -1, 0.5, "2", 100_000, Infinity]) {
    const { root } = fixture();
    root.entries[0].historyCount = count;
    assert.equal(helpers.buildHistoryEventFindContext(root), null);
  }
});

test("history report preserves exact subseconds unknown-past semantics and arbitrary unicode names", () => {
  const { root, result } = fixture();
  result.events[0].time = "2026-01-01T00:00:02.000000002Z";
  result.events[1].time = "2026-01-01T00:00:02.000000001Z";
  result.events[4].time = "2999-12-28T12:59:59.000000000Z";
  result.events[0].changes.push(
    { kind: "customField", name: "\uE000", change: "removed" },
    { kind: "customField", name: "😀", change: "added" },
  );
  assert(helpers.copyHistoryEventFindResult(root, result, 7));
  [result.events[0].time, result.events[1].time] = [result.events[1].time, result.events[0].time];
  assert.equal(helpers.copyHistoryEventFindResult(root, result, 7), null);
});

test("history event menu is one exact native-capability leaf independent of history count enhancement", () => {
  for (const locale of ["en", "zh-CN"])
    for (const busy of [false, true])
      for (const canSearch of [false, true])
        for (const canFindHistoryEvents of [undefined, false, true])
          for (const canFindEntriesWithHistory of [false, true]) {
            const search = menus
              .buildToolbarMenuItems({
                locale,
                detailVisible: false,
                busy,
                canSearch,
                canFindHistoryEvents,
                canFindEntriesWithHistory,
              })
              .filter((v) => v.id === "search");
            assert.equal(search.length, 1);
            const leaves = search[0].children.filter((v) => v.id === "find-history-events");
            assert.equal(leaves.length, 1);
            assert.equal(leaves[0].disabled, busy || !canSearch || !canFindHistoryEvents);
            assert.equal(leaves[0].children, undefined);
            assert.notEqual(leaves[0].label, "historyEvents.title");
          }
});

const full = readFileSync("src/routes/+page.svelte", "utf8");
const script = full.match(/<script lang="ts">([^]*?)<\/script>/)[1];
const ast = ts.createSourceFile("page.ts", script, ts.ScriptTarget.Latest, true);
const names = [
  "captureExpiryFindTarget",
  "expirySourceCurrent",
  "expiryFindTargetCurrent",
  "historyEventsDraftCurrent",
  "closeHistoryEvents",
  "openHistoryEvents",
  "selectHistoryEvent",
  "setSingleSelection",
  "handleToolbarMenuAction",
];
const functions = names.map((name) => {
  const nodes = ast.statements.filter((n) => ts.isFunctionDeclaration(n) && n.name?.text === name);
  assert.equal(nodes.length, 1, `complete actual ${name}`);
  return nodes[0].getText(ast);
});
const effects = ast.statements
  .filter(ts.isExpressionStatement)
  .map((n) => n.expression)
  .filter(
    (n) =>
      ts.isCallExpression(n) &&
      n.expression.getText(ast) === "$effect" &&
      n.arguments[0].getText(ast).includes("const draft = historyEventsDraft"),
  );
assert.equal(effects.length, 1, "unique complete history retirement effect");
const code = ts.transpileModule(
  functions.join("\n") +
    `\nexports = {${names.join(",")},retire:${effects[0].arguments[0].getText(ast)}}`,
  { compilerOptions: { target: ts.ScriptTarget.ES2022 } },
).outputText;
function pageFixture() {
  const { root, result, entries } = fixture();
  const raw = { root, revision: 7, readOnly: true, customIcons: {} };
  let source = raw,
    epoch = Symbol("epoch"),
    viewCurrent = true;
  const view = { sessionId: "synthetic-history" },
    pending = [],
    calls = [];
  const c = {
    $state: (v) => v,
    crypto: { randomUUID: () => id(900) },
    exports: {},
    currentVault: raw,
    currentVaultSessionId: view.sessionId,
    expiryFindDisposed: false,
    busy: false,
    $fileReloadApplying: false,
    isFileReloadBlocked: () => false,
    isVaultClosePending: () => false,
    isCommandSurfaceOpen: () => false,
    isTauriRuntime: () => true,
    sessionView: { capture: () => view, isCurrent: (token) => token === view && viewCurrent },
    vault: {
      get: () => source,
      getSessionEpoch: () => epoch,
      callInSession: async (_, fn) => fn(),
      findHistoryEvents: (revision, requestId, current) =>
        new Promise((resolve, reject) =>
          pending.push({ revision, requestId, current, resolve, reject }),
        ),
      cancelAdvancedSearch: async (requestId) => calls.push(["cancel", requestId]),
    },
    historyEventFindContext: helpers.buildHistoryEventFindContext(root),
    copyHistoryEventFindResult: helpers.copyHistoryEventFindResult,
    historyEventDisplayRows: helpers.historyEventDisplayRows,
    historyEventsDraft: null,
    lastPassCsvPrompt: null,
    databaseChangesDraft: null,
    entryFilterOwner: {},
    search: "old",
    advancedQuery: null,
    tagView: null,
    browseGroup: id(1),
    selectedGroup: id(1),
    expiryView: null,
    entryReportView: null,
    selection: {
      selectedEntry: entries[0],
      selectedUuids: new Set([E[0]]),
      setSingleSelection(entry) {
        this.selectedEntry = entry;
        this.selectedUuids = new Set(entry ? [entry.uuid] : []);
      },
    },
    treeIndex: { entryByUuid: new Map(entries.map((e) => [e.uuid, e])) },
    buildToolbarMenuItems: menus.buildToolbarMenuItems,
    layout: { detailVisible: true },
    settings: { general: { language: "en" } },
    tick: async () => {},
    revealGroupUuid: null,
    resultTable: {
      focusResults: async (current) => {
        assert(current());
        calls.push(["focus"]);
      },
    },
  };
  runInNewContext(code, c);
  return {
    c,
    result,
    pending,
    calls,
    entries,
    replaceSource: () => (source = { ...raw }),
    retireEpoch: () => (epoch = Symbol("new")),
    retireView: () => (viewCurrent = false),
  };
}
test("actual Page publishes complete events and locates a current recycle-bin entry with captured focus", async () => {
  const { c, pending, result, calls, entries } = pageFixture();
  const target = c.exports.captureExpiryFindTarget();
  const operation = c.exports.openHistoryEvents(target);
  assert.equal(pending.length, 1);
  const draft = c.historyEventsDraft;
  assert(draft.status.pending);
  pending[0].resolve(result);
  await operation;
  assert.equal(draft.status.rows.length, 5);
  assert.equal(draft.status.rows[4].entry, entries[2]);
  c.exports.selectHistoryEvent(draft, E[2]);
  await new Promise(setImmediate);
  assert.equal(c.historyEventsDraft, null);
  assert.equal(c.browseGroup, id(2));
  assert.equal(c.selectedGroup, id(2));
  assert.equal(c.search, "");
  assert.equal(c.selection.selectedEntry, entries[2]);
  assert(calls.some(([kind]) => kind === "cancel"));
  assert(calls.some(([kind]) => kind === "focus"));
});
test("actual Page rejects late replies and callbacks after source epoch filter view or close retirement", async () => {
  for (const mode of ["source", "epoch", "filter", "view", "close", "revision", "busy"]) {
    const f = pageFixture(),
      { c, result, pending } = f;
    const operation = c.exports.openHistoryEvents(c.exports.captureExpiryFindTarget());
    const draft = c.historyEventsDraft;
    if (mode === "source") f.replaceSource();
    if (mode === "epoch") f.retireEpoch();
    if (mode === "filter") c.entryFilterOwner = {};
    if (mode === "view") f.retireView();
    if (mode === "close") c.exports.closeHistoryEvents(draft);
    if (mode === "revision") c.currentVault.revision++;
    if (mode === "busy") c.busy = true;
    assert.equal(pending[0].current(), false, mode);
    pending[0].resolve(result);
    await operation;
    assert.equal(draft.status.rows.length, 0, mode);
    c.exports.selectHistoryEvent(draft, E[2]);
    assert.notEqual(c.selection.selectedEntry.uuid, E[2], mode);
    if (mode !== "close") {
      const cleanup = c.exports.retire();
      assert.equal(c.historyEventsDraft, null);
      cleanup();
    }
  }
});
test("actual Page keeps malformed result generic and exact direct menu authorization rejects disabled or cascading leaves", async () => {
  const f = pageFixture(),
    { c, pending, result } = f;
  const target = c.exports.captureExpiryFindTarget();
  c.exports.handleToolbarMenuAction("find-history-events", null, null, target);
  assert.equal(pending.length, 1);
  result.events.pop();
  pending[0].resolve(result);
  await new Promise(setImmediate);
  assert.equal(c.historyEventsDraft.status.error, true);
  assert.equal(c.historyEventsDraft.status.rows.length, 0);
  c.exports.closeHistoryEvents(c.historyEventsDraft);
  for (const items of [
    [],
    [{ id: "search", disabled: true }],
    [{ id: "search", children: [{ id: "find-history-events", disabled: true }] }],
    [{ id: "search", children: [{ id: "find-history-events", children: [{ id: "child" }] }] }],
    [{ id: "search", children: [{ id: "find-history-events" }, { id: "find-history-events" }] }],
  ]) {
    c.buildToolbarMenuItems = () => items;
    c.exports.handleToolbarMenuAction("find-history-events", null, null, target);
    assert.equal(pending.length, 1);
  }
});

test("history display images admit only the current own nonempty string without reading other catalog slots", () => {
  const uuid = id(800);
  for (const kind of ["valid", "missing", "empty", "null", "number", "object", "inherited"]) {
    const { root, result, entries } = fixture();
    entries[0].customIcon = uuid;
    entries[0].icon = 0;
    const image = "data:image/png;base64,synthetic-current-icon";
    const icons =
      kind === "inherited"
        ? Object.create({ [uuid]: image })
        : {
            ...(kind === "missing"
              ? {}
              : {
                  [uuid]:
                    kind === "valid"
                      ? image
                      : kind === "empty"
                        ? ""
                        : kind === "null"
                          ? null
                          : kind === "number"
                            ? 7
                            : {},
                }),
          };
    Object.defineProperty(icons, "unrequested", {
      get() {
        throw Error("Unrequested icon must not be read");
      },
    });
    for (const key of [
      "password",
      "history",
      "customFields",
      "attachments",
      "totp",
      "notes",
      "url",
    ]) {
      Object.defineProperty(entries[0], key, {
        get() {
          throw Error("Only current image metadata may be read");
        },
      });
    }
    const context = helpers.buildHistoryEventFindContext(root);
    const copy = helpers.copyHistoryEventFindResult(root, result, 7, context);
    const rows = helpers.historyEventDisplayRows(context, copy, icons);
    assert.equal(rows.length, result.events.length, kind);
    for (let index = 0; index < rows.length; index++) {
      const row = rows[index];
      assert.equal(row.event, copy.events[index], kind);
      assert.equal(row.entry, context.entries.get(row.event.entryId).entry, kind);
      assert.equal(row.iconUrl, index < 3 && kind === "valid" ? image : undefined, kind);
    }
    assert.equal(rows[0].entry.icon, 0, kind);
    assert.equal(entries[0].customIcon, uuid, kind);
    assert.equal(Object.hasOwn(icons, uuid), !["missing", "inherited"].includes(kind), kind);
  }
});

test("history display image snapshots retain order and raw fallback while a new catalog resolves independently", () => {
  const { root, result, entries } = fixture();
  const first = id(800),
    second = id(801);
  Object.assign(entries[0], { customIcon: first, icon: 0 });
  Object.assign(entries[1], { customIcon: second, icon: 68 });
  const context = helpers.buildHistoryEventFindContext(root);
  const copy = helpers.copyHistoryEventFindResult(root, result, 7, context);
  const icons = { [first]: "synthetic-A", [second]: "synthetic-B" };
  const initial = helpers.historyEventDisplayRows(context, copy, icons);
  icons[first] = "synthetic-C";
  delete icons[second];
  const replaced = helpers.historyEventDisplayRows(context, copy, icons);
  assert.deepEqual(
    initial.map((row) => row.iconUrl),
    ["synthetic-A", "synthetic-A", "synthetic-A", "synthetic-B", undefined],
  );
  assert.deepEqual(
    replaced.map((row) => row.iconUrl),
    ["synthetic-C", "synthetic-C", "synthetic-C", undefined, undefined],
  );
  assert.deepEqual(
    replaced.map((row) => row.event),
    copy.events,
  );
  assert.equal(initial[0].entry, replaced[0].entry);
  assert.equal(initial[3].entry.icon, 68);
  assert.equal(replaced[0].entry.icon, 0);
  assert.deepEqual(copy, result);
});

test("actual Page publishes only admitted source catalog images without changing event selection ownership", async () => {
  for (const kind of ["valid", "inherited", "invalid"]) {
    const { c, result, pending, entries } = pageFixture();
    const uuid = id(800),
      image = "synthetic-page-image";
    entries[0].customIcon = uuid;
    entries[0].icon = 37;
    c.currentVault.customIcons =
      kind === "inherited"
        ? Object.create({ [uuid]: image })
        : { [uuid]: kind === "valid" ? image : {} };
    const operation = c.exports.openHistoryEvents(c.exports.captureExpiryFindTarget());
    const draft = c.historyEventsDraft;
    assert.equal(pending.length, 1, kind);
    assert.equal(draft.status.rows.length, 0, kind);
    pending[0].resolve(result);
    await operation;
    assert.equal(draft.status.rows.length, 5, kind);
    assert.equal(draft.status.rows[0].iconUrl, kind === "valid" ? image : undefined, kind);
    assert.equal(draft.status.rows[0].entry, entries[0], kind);
    c.exports.selectHistoryEvent(draft, E[0]);
    await new Promise(setImmediate);
    assert.equal(c.historyEventsDraft, null, kind);
    assert.equal(c.selection.selectedEntry, entries[0], kind);
    assert.equal(entries[0].icon, 37, kind);
  }
});
