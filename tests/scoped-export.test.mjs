import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { register } from "node:module";
import test, { after } from "node:test";
import vm from "node:vm";
import ts from "typescript";
import { get, writable } from "svelte/store";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.localStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
globalThis.window = globalThis;
Object.defineProperty(globalThis, "navigator", {
  configurable: true,
  value: { userAgent: "Windows" },
});
const selectedIds = [
  "00000000-0000-0000-0000-000000000067",
  "00000000-0000-0000-0000-000000000068",
];
const groupId = "00000000-0000-0000-0000-000000000003";
const state = {
  path: "C:/synthetic/synthetic.kdbx",
  fileName: "synthetic.kdbx",
  revision: 1,
  dirty: false,
  readOnly: false,
  root: { uuid: "root", name: "Synthetic", children: [], entries: [] },
  customIcons: {},
};
const calls = [];
let setup = false;
let respond = defaultResponse;
function defaultResponse(command, args) {
  if (command === "set_config") return structuredClone(args.config);
  if (command === "plugin:dialog|save") return "C:/synthetic/export.xml";
  if (command === "export_xml") return { postActionFailed: false };
  throw new Error("Unexpected synthetic command: " + command);
}
globalThis.__TAURI_INTERNALS__ = {
  invoke(command, args) {
    if (setup) {
      if (["close_all_vaults", "clear_saved_credential"].includes(command))
        return Promise.resolve();
      if (command === "open_vault")
        return Promise.resolve({ sessionId: "owner", state: structuredClone(state) });
      if (command === "list_sessions")
        return Promise.resolve([
          { sessionId: "owner", path: state.path, fileName: state.fileName, dirty: false },
        ]);
      if (command === "set_config") return Promise.resolve(structuredClone(args.config));
      throw new Error("Unexpected synthetic setup command: " + command);
    }
    calls.push({ command, args: structuredClone(args) });
    return Promise.resolve().then(() => respond(command, args));
  },
};
const { vault } = await import("../src/lib/services/vault.ts");
const { appSettings, DEFAULT_APP_SETTINGS, normalizeSettings } =
  await import("../src/lib/services/settings.ts");
const { SessionViewGuard, awaitCurrentView } = await import("../src/lib/utils/session-state.ts");
const { pickSaveFile } = await import("../src/lib/services/io.ts");
after(() => appSettings.destroy());

async function fixture() {
  respond = defaultResponse;
  setup = true;
  try {
    await vault.closeAll();
    await vault.open(state.path, "synthetic-only");
    appSettings.updateDatabase("exportParentGroups", false);
    await appSettings.flush(true);
  } finally {
    setup = false;
  }
  calls.length = 0;
  const sessionView = new SessionViewGuard();
  sessionView.activate("owner");
  const fileReloadApplying = writable(false);
  const notices = [];
  const context = vm.createContext({
    sessionView,
    awaitCurrentView,
    vault,
    appSettings,
    pickSaveFile,
    get,
    fileReloadApplying,
    $fileReloadApplying: false,
    remoteUploadDraft: null,
    xmlExportDraft: null,
    kdbxExportDraft: null,
    currentVault: { fileName: "synthetic.kdbx" },
    isTcatoOverlay: false,
    busy: false,
    closePending: false,
    isVaultClosePending: () => context.closePending,
    isTauriRuntime: () => true,
    isMobile: () => false,
    browseGroup: groupId,
    selection: { selectedUuids: [...selectedIds, "synthetic-missing"] },
    treeIndex: {
      groupByUuid: new Map([[groupId, {}]]),
      entryByUuid: new Map(selectedIds.map((id) => [id, {}])),
    },
    settings: { general: { language: "en" } },
    window: { confirm: () => true },
    t: (_lang, key) => key,
    flash: (message) => notices.push(message),
    Error,
  });
  const page = await readFile(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
  const names = [
    "handleExportXml",
    "xmlExportCurrent",
    "closeXmlExport",
    "confirmXmlExport",
    "performExportXml",
  ];
  const bodies = names.map((name) => {
    const match = page.match(new RegExp(`^  (?:async )?function ${name}\\([^]*?^  \\}`, "m"));
    assert.ok(match, `extract complete production ${name}`);
    return match[0];
  });
  vm.runInContext(
    ts.transpileModule(`${bodies.join("\n")}\nObject.assign(globalThis, { ${names.join(",")} });`, {
      compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None },
    }).outputText,
    context,
  );
  return { context, sessionView, notices, fileReloadApplying };
}

function deferred() {
  let release;
  const promise = new Promise((resolve) => {
    release = resolve;
  });
  return { promise, release };
}

async function until(predicate) {
  const deadline = Date.now() + 1500;
  while (!predicate()) {
    assert.ok(Date.now() < deadline, "synthetic operation did not reach its boundary");
    await new Promise((resolve) => setImmediate(resolve));
  }
}

test("scoped export draft captures valid IDs, view, epoch and filename without resolving fields", async () => {
  const { context } = await fixture();
  await context.handleExportXml();
  const draft = context.xmlExportDraft;
  assert.equal(draft.groupUuid, groupId);
  assert.deepEqual([...draft.selectedUuids], selectedIds);
  assert.equal(draft.fileName, "synthetic.kdbx");
  assert.equal(draft.epoch, vault.getSessionEpoch("owner"));
  assert.equal(draft.busy, false);
  assert.equal(calls.length, 0);
  assert.deepEqual(Object.keys(draft).sort(), [
    "busy",
    "epoch",
    "fileName",
    "groupUuid",
    "selectedUuids",
    "view",
  ]);
  context.selection.selectedUuids[0] = "synthetic-changed";
  context.browseGroup = "synthetic-changed-group";
  context.currentVault.fileName = "changed.kdbx";
  await context.confirmXmlExport({ kind: "entries", uuids: [...draft.selectedUuids] });
  const write = calls.find((call) => call.command === "export_xml");
  assert.deepEqual(write.args.scope, { kind: "entries", uuids: selectedIds });
  assert.equal(write.args.sessionId, "owner");
  assert.equal(
    calls.find((call) => call.command === "plugin:dialog|save").args.options.defaultPath,
    "synthetic.xml",
  );
  assert.equal(context.xmlExportDraft, null);
});

test("scoped export supports all, captured group and selected entries with the existing picker", async () => {
  for (const scope of [
    { kind: "all" },
    { kind: "group", uuid: groupId },
    { kind: "entries", uuids: selectedIds },
  ]) {
    const { context, notices } = await fixture();
    await context.handleExportXml();
    await context.confirmXmlExport(scope);
    assert.deepEqual(
      calls.filter((call) => call.command === "export_xml").map((call) => call.args.scope),
      [scope],
    );
    assert.equal(
      calls.find((call) => call.command === "export_xml").args.path,
      "C:/synthetic/export.xml",
    );
    assert.deepEqual(notices, ["page.exportedXml"]);
  }
});

test("scoped export rejects altered, empty and oversized renderer selections", async () => {
  for (const scope of [
    { kind: "group", uuid: "synthetic-wrong-group" },
    { kind: "entries", uuids: [] },
    { kind: "entries", uuids: [selectedIds[0]] },
    { kind: "entries", uuids: [...selectedIds].reverse() },
    { kind: "entries", uuids: Array(4097).fill(selectedIds[0]) },
  ]) {
    const { context } = await fixture();
    await context.handleExportXml();
    const draft = context.xmlExportDraft;
    await context.confirmXmlExport(scope);
    assert.equal(calls.length, 0);
    assert.equal(context.xmlExportDraft, draft);
    assert.equal(draft.busy, false);
  }
});

test("scoped export gates loading, close, Auto-Type and busy states before opening and confirmation", async () => {
  for (const key of ["busy", "$fileReloadApplying", "closePending", "isTcatoOverlay"]) {
    const { context } = await fixture();
    context[key] = true;
    await context.handleExportXml();
    assert.equal(context.xmlExportDraft, null);
    context[key] = false;
    await context.handleExportXml();
    context[key] = true;
    await context.confirmXmlExport({ kind: "all" });
    assert.equal(calls.length, 0);
  }
});

test("scoped export rejects captured drafts after view ABA or actual session reopen", async () => {
  for (const reopen of [false, true]) {
    const { context, sessionView } = await fixture();
    await context.handleExportXml();
    const draft = context.xmlExportDraft;
    if (reopen) {
      setup = true;
      try {
        await vault.closeAll();
        await vault.open(state.path, "synthetic-only");
      } finally {
        setup = false;
      }
    } else {
      sessionView.activate("other");
      sessionView.activate("owner");
    }
    assert.equal(context.xmlExportCurrent(draft), false);
    await context.confirmXmlExport({ kind: "all" }, draft);
    assert.equal(calls.length, 0);
  }
});

test("scoped export picker cancellation and stale results never invoke export", async () => {
  for (const mutation of ["cancel", "view", "busy", "reload", "close", "tcato", "replace"]) {
    const { context, sessionView, notices, fileReloadApplying } = await fixture();
    await context.handleExportXml();
    const draft = context.xmlExportDraft;
    const picker = deferred();
    respond = (command) =>
      command === "plugin:dialog|save" ? picker.promise : defaultResponse(command);
    const pending = context.confirmXmlExport({ kind: "all" }, draft);
    await until(() => calls.some((call) => call.command === "plugin:dialog|save"));
    let replacement;
    if (mutation === "view") {
      sessionView.activate("other");
      sessionView.activate("owner");
    }
    if (mutation === "busy") context.busy = true;
    if (mutation === "reload") {
      context.$fileReloadApplying = true;
      fileReloadApplying.set(true);
    }
    if (mutation === "close") context.closePending = true;
    if (mutation === "tcato") context.isTcatoOverlay = true;
    if (mutation === "replace") {
      replacement = { ...draft, busy: false };
      context.xmlExportDraft = replacement;
    }
    picker.release(mutation === "cancel" ? null : "C:/synthetic/stale.xml");
    await pending;
    assert.equal(calls.filter((call) => call.command === "export_xml").length, 0);
    assert.equal(notices.length, 0);
    if (replacement) assert.equal(context.xmlExportDraft, replacement);
  }
});

test("scoped export busy draft blocks duplicate confirmation and close until picker returns", async () => {
  const { context } = await fixture();
  await context.handleExportXml();
  const draft = context.xmlExportDraft;
  const picker = deferred();
  respond = (command) =>
    command === "plugin:dialog|save" ? picker.promise : defaultResponse(command);
  const pending = context.confirmXmlExport({ kind: "all" }, draft);
  await until(() => calls.some((call) => call.command === "plugin:dialog|save"));
  context.closeXmlExport(draft);
  await context.confirmXmlExport({ kind: "all" }, draft);
  assert.equal(context.xmlExportDraft, draft);
  assert.equal(calls.filter((call) => call.command === "plugin:dialog|save").length, 1);
  picker.release(null);
  await pending;
  assert.equal(context.xmlExportDraft, null);
});

test("scoped export service snapshots mutable scope and persists the actual parent setting before invoke", async () => {
  await fixture();
  const saving = deferred();
  appSettings.updateDatabase("exportParentGroups", true);
  respond = (command, args) =>
    command === "set_config" ? saving.promise : defaultResponse(command, args);
  const scope = { kind: "entries", uuids: [...selectedIds] };
  const pending = vault.callInSession("owner", () =>
    vault.exportText("xml", "C:/synthetic/export.xml", false, () => true, scope),
  );
  await until(() => calls.some((call) => call.command === "set_config"));
  const submitted = calls.find((call) => call.command === "set_config").args.config;
  assert.equal(submitted.database.exportParentGroups, true);
  assert.equal(calls.filter((call) => call.command === "export_xml").length, 0);
  scope.uuids.reverse();
  saving.release(structuredClone(submitted));
  await pending;
  assert.deepEqual(
    calls.find((call) => call.command === "export_xml").args.scope.uuids,
    selectedIds,
  );
});

test("scoped export service stops after persistence refusal or a stale view during flush", async () => {
  for (const reject of [false, true]) {
    await fixture();
    appSettings.updateDatabase("exportParentGroups", true);
    let current = true;
    respond = (command, args) => {
      if (command === "set_config") {
        if (reject) throw new Error("synthetic-settings-refusal");
        current = false;
      }
      return defaultResponse(command, args);
    };
    await assert.rejects(
      vault.callInSession("owner", () =>
        vault.exportText("xml", "C:/synthetic/export.xml", false, () => current, { kind: "all" }),
      ),
    );
    assert.equal(calls.filter((call) => call.command === "export_xml").length, 0);
  }
});

test("scoped export obsolete native replies suppress notifications and preserve replacement drafts", async () => {
  for (const failure of [false, true]) {
    const { context, notices } = await fixture();
    await context.handleExportXml();
    const draft = context.xmlExportDraft;
    const reply = deferred();
    respond = (command, args) =>
      command === "export_xml" ? reply.promise : defaultResponse(command, args);
    const pending = context.confirmXmlExport({ kind: "all" }, draft);
    await until(() => calls.some((call) => call.command === "export_xml"));
    const replacement = { ...draft, busy: false };
    context.xmlExportDraft = replacement;
    reply.release({ postActionFailed: failure });
    await pending;
    assert.equal(context.xmlExportDraft, replacement);
    assert.equal(notices.length, 0);
  }
});

test("scoped export parent setting defaults, normalization and acknowledged persistence agree", async () => {
  await fixture();
  assert.equal(DEFAULT_APP_SETTINGS.database.exportParentGroups, false);
  assert.equal(normalizeSettings({}, DEFAULT_APP_SETTINGS).database.exportParentGroups, false);
  for (const enabled of [true, false]) {
    appSettings.updateDatabase("exportParentGroups", enabled);
    await appSettings.flush(true);
    assert.equal(get(appSettings).database.exportParentGroups, enabled);
    assert.equal(
      calls.filter((call) => call.command === "set_config").at(-1).args.config.database
        .exportParentGroups,
      enabled,
    );
  }
});
