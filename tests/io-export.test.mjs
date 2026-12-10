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
  value: { userAgent: "Android" },
});
let respond;
let setup = false;
const configurationCalls = [];
const syntheticState = {
  path: "C:/synthetic/synthetic.kdbx",
  fileName: "synthetic.kdbx",
  revision: 1,
  dirty: false,
  readOnly: false,
  root: { uuid: "root", name: "", children: [], entries: [] },
  customIcons: {},
};
const calls = [];
globalThis.__TAURI_INTERNALS__ = {
  invoke: (command, args) => {
    if (command === "set_config") {
      configurationCalls.push({ command, args });
      return Promise.resolve(structuredClone(args.config));
    }
    if (setup) {
      if (command === "close_all_vaults" || command === "clear_saved_credential")
        return Promise.resolve();
      if (command === "open_vault")
        return Promise.resolve({ sessionId: "owner", state: structuredClone(syntheticState) });
      if (command === "list_sessions")
        return Promise.resolve([
          {
            sessionId: "owner",
            path: syntheticState.path,
            fileName: syntheticState.fileName,
            dirty: false,
          },
        ]);
      throw new Error("Unexpected synthetic setup command " + command);
    }
    calls.push({ command, args });
    if (["export_csv", "export_xml", "export_emergency_sheet"].includes(command))
      return Promise.resolve(respond(command, args)).then(() => ({ postActionFailed: false }));
    return respond(command, args);
  },
};
const { save } = await import("@tauri-apps/plugin-dialog");
const { invoke } = await import("@tauri-apps/api/core");
const io = await import("../src/lib/services/io.ts");
const { vault } = await import("../src/lib/services/vault.ts");
const { appSettings } = await import("../src/lib/services/settings.ts");
after(() => appSettings.destroy());
const { SessionViewGuard, KeyedViewGuard, awaitCurrentView } =
  await import("../src/lib/utils/session-state.ts");

const cases = [
  ["routes/+page.svelte", "handleExportCsv", "export_csv", "text/csv"],
  ["routes/+page.svelte", "handleExportXml", "export_xml", "application/xml"],
  ["routes/+page.svelte", "confirmExportEmergency", "export_emergency_sheet", "text/html"],
  [
    "lib/components/EntryDetail.svelte",
    "saveAttachment",
    "save_attachment",
    "application/octet-stream",
  ],
  [
    "lib/components/AttachmentPreviewDialog.svelte",
    "saveToDisk",
    "save_attachment",
    "application/octet-stream",
  ],
];

async function fixture(file, name, agent = "Android") {
  setup = true;
  try {
    await vault.closeAll();
    await vault.open(syntheticState.path, "synthetic-only");
    await appSettings.flush(true);
  } finally {
    setup = false;
  }
  assert.equal(vault.getActiveSessionId(), "owner");
  assert(vault.getSessionEpoch("owner"));
  calls.length = 0;
  configurationCalls.length = 0;
  navigator.userAgent = agent;
  const source = await readFile(new URL(`../src/${file}`, import.meta.url), "utf8");
  const names =
    name === "handleExportXml"
      ? [
          name,
          "groupExportSourceCurrent",
          "xmlExportCurrent",
          "closeXmlExport",
          "confirmXmlExport",
          "performExportXml",
        ]
      : [name];
  const bodies = names.map((handler) => {
    const match = source.match(new RegExp(`^  (?:async )?function ${handler}\\([^]*?^  \\}`, "m"));
    assert.ok(match, `complete production ${handler} handler must be extracted`);
    return match[0];
  });
  const sessionView = new SessionViewGuard();
  sessionView.activate("owner");
  const detailView = new KeyedViewGuard();
  detailView.activate("owner:entry");
  const dialogView = new KeyedViewGuard();
  dialogView.activate("owner:entry:attachment");
  const notices = [];
  const fileReloadApplying = writable(false);
  const context = vm.createContext({
    sessionView,
    detailView,
    dialogView,
    awaitCurrentView,
    vault,
    invoke,
    save,
    saveDialog: save,
    pickSaveFile: io.pickSaveFile,
    isTauriRuntime: () => true,
    isAndroid: () => true,
    isMobile: () => agent === "Android",
    isTcatoOverlay: false,
    busy: false,
    isVaultClosePending: () => false,
    get,
    fileReloadApplying,
    $fileReloadApplying: false,
    remoteUploadDraft: null,
    xmlExportDraft: null,
    kdbxExportDraft: null,
    browseGroup: null,
    selection: { selectedUuids: [] },
    treeIndex: { groupByUuid: new Map(), entryByUuid: new Map() },
    currentVault: { fileName: "synthetic.kdbx", root: vault.get().root },
    currentVaultSessionId: "owner",
    settings: { general: { language: "en" } },
    window: { confirm: () => true },
    t: (_lang, key) => key,
    lang: "en",
    flash: (message) => notices.push(message),
    sessionId: "owner",
    detailSessionId: () => "owner",
    entry: { uuid: "entry" },
    entryUuid: "entry",
    attachment: { name: "synthetic.bin" },
    savingToDisk: false,
    externalError: "",
    onsaved: () => {},
    emergencyIncludePasswords: true,
    emergencyExportOpen: true,
  });
  vm.runInContext(
    ts.transpileModule(
      `${bodies.join("\n")}\nObject.assign(globalThis, { ${names.join(",")} });\nglobalThis.run = ${name};`,
      {
        compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None },
      },
    ).outputText,
    context,
  );
  return { context, sessionView, detailView, dialogView, notices };
}

function runExport(context, name) {
  return name === "handleExportXml" ? context.run() : context.run("synthetic.bin");
}

for (const [file, name, command, mime] of cases) {
  test(`${name} uses SAF and writes only the captured session and selected URI`, async () => {
    const { context, notices } = await fixture(file, name);
    respond = async (call) =>
      call === "plugin:saf|create_document"
        ? { uri: "content://synthetic/document/42" }
        : call === "plugin:dialog|save"
          ? "synthetic-export.bin"
          : null;
    await runExport(context, name);
    assert.equal(calls[0].command, "plugin:saf|create_document");
    assert.ok(calls[0].args.mimeTypes.includes(mime));
    const write = calls.find((call) => call.command === command);
    assert.ok(write);
    assert.equal(write.args.sessionId, "owner");
    assert.equal(write.args.path ?? write.args.dest, "content://synthetic/document/42");
    if (command === "export_emergency_sheet") assert.equal(write.args.includePasswords, true);
    assert.ok(notices.length <= 1);
  });

  test(`${name} cancels obsolete picker results before secret extraction or write`, async () => {
    const { context, sessionView, detailView, dialogView, notices } = await fixture(file, name);
    let release;
    respond = () =>
      new Promise((resolve) => {
        release = resolve;
      });
    const pending = runExport(context, name);
    sessionView.activate("other");
    sessionView.activate("owner");
    detailView.activate("other");
    detailView.activate("owner:entry");
    dialogView.activate("other");
    dialogView.activate("owner:entry:attachment");
    context.emergencyIncludePasswords = false;
    release(
      calls[0].command === "plugin:saf|create_document"
        ? { uri: "content://synthetic/document/42" }
        : "synthetic-export.bin",
    );
    await pending;
    assert.equal(calls.length, 1);
    assert.equal(notices.length, 0);
    assert.equal(context.emergencyExportOpen, true);
  });

  test(`${name} treats user cancellation as no export`, async () => {
    const { context, notices } = await fixture(file, name);
    respond = async () => null;
    await runExport(context, name);
    assert.equal(calls.length, 1);
    assert.equal(notices.length, 0);
    assert.equal(context.emergencyExportOpen, true);
    assert.equal(context.savingToDisk, false);
  });

  test(`${name} keeps the desktop save dialog and selected path`, async () => {
    const { context } = await fixture(file, name, "Windows");
    respond = async (call) => (call === "plugin:dialog|save" ? "synthetic-export.bin" : null);
    await runExport(context, name);
    if (name === "handleExportXml") {
      assert.equal(calls.length, 0, "XML scope selection must precede the desktop picker");
      assert.ok(context.xmlExportDraft);
      await context.confirmXmlExport({ kind: "all" });
      assert.equal(context.xmlExportDraft, null);
    }
    assert.equal(calls[0].command, "plugin:dialog|save");
    assert.equal(typeof calls[0].args.options.defaultPath, "string");
    const write = calls.find((call) => call.command === command);
    assert.ok(write);
    assert.equal(write.args.sessionId, "owner");
    assert.equal(write.args.path ?? write.args.dest, "synthetic-export.bin");
  });
}

test("XML refuses event-shaped arguments before opening a scope or picker", async () => {
  for (const agent of ["Android", "Windows"]) {
    const { context, notices } = await fixture(cases[1][0], cases[1][1], agent);
    respond = async () => {
      throw new Error("event must not invoke");
    };
    await context.run({ type: "click", currentTarget: null, target: null });
    assert.equal(calls.length, 0);
    assert.equal(context.xmlExportDraft, null);
    assert.equal(notices.length, 0);
  }
});

test("CSV and XML refusal never opens a chooser or resolves secrets", async () => {
  for (const [file, name] of cases.slice(0, 2)) {
    const { context } = await fixture(file, name);
    context.window.confirm = () => false;
    respond = async () => {
      throw new Error("must not invoke");
    };
    await context.run();
    assert.equal(calls.length, 0);
  }
});

test("emergency export snapshots password opt-in before the native picker", async () => {
  const { context } = await fixture(cases[2][0], cases[2][1]);
  let release;
  respond = (call) =>
    call === "plugin:saf|create_document"
      ? new Promise((resolve) => {
          release = resolve;
        })
      : Promise.resolve(null);
  const pending = context.run();
  context.emergencyIncludePasswords = false;
  release({ uri: "content://synthetic/document/42" });
  await pending;
  const write = calls.find((call) => call.command === "export_emergency_sheet");
  assert.ok(write);
  assert.equal(write.args.includePasswords, true);
});

test("vault creation retains the KDBX MIME default", async () => {
  const { createDocument } = await import("../src/lib/services/saf.ts");
  calls.length = 0;
  respond = async () => null;
  await createDocument("vault.kdbx");
  assert.equal(calls[0].command, "plugin:saf|create_document");
  assert.deepEqual(calls[0].args.mimeTypes, ["application/octet-stream", "application/x-keepass2"]);
});
