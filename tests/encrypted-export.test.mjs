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
  if (command === "plugin:dialog|save") return "C:/synthetic/export.kdbx";
  if (command === "export_kdbx") return { postActionFailed: false };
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
    appSettings.updateDatabase("exportMasterKeySpec", false);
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
    kdbxExportDraft: null,
    remoteUploadDraft: null,
    xmlExportDraft: null,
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
  const names = ["handleExportKdbx", "kdbxExportCurrent", "closeKdbxExport", "confirmKdbxExport"];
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

function confirm(context, scope, draft) {
  return context.confirmKdbxExport(scope, null, draft);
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

test("encrypted export draft captures valid IDs, view, epoch and filename without resolving fields", async () => {
  const { context } = await fixture();
  await context.handleExportKdbx();
  const draft = context.kdbxExportDraft;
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
  await confirm(context, { kind: "entries", uuids: [...draft.selectedUuids] });
  const write = calls.find((call) => call.command === "export_kdbx");
  assert.deepEqual(write.args.scope, { kind: "entries", uuids: selectedIds });
  assert.equal(write.args.sessionId, "owner");
  assert.equal(
    calls.find((call) => call.command === "plugin:dialog|save").args.options.defaultPath,
    "synthetic-export.kdbx",
  );
  assert.equal(context.kdbxExportDraft, null);
});

test("encrypted export supports all, captured group and selected entries with the existing picker", async () => {
  for (const scope of [
    { kind: "all" },
    { kind: "group", uuid: groupId },
    { kind: "entries", uuids: selectedIds },
  ]) {
    const { context, notices } = await fixture();
    await context.handleExportKdbx();
    await confirm(context, scope);
    assert.deepEqual(
      calls.filter((call) => call.command === "export_kdbx").map((call) => call.args.scope),
      [scope],
    );
    assert.equal(
      calls.find((call) => call.command === "export_kdbx").args.path,
      "C:/synthetic/export.kdbx",
    );
    assert.deepEqual(notices, ["kdbxExport.exported"]);
  }
});

test("encrypted export rejects altered, empty and oversized renderer selections", async () => {
  for (const scope of [
    { kind: "group", uuid: "synthetic-wrong-group" },
    { kind: "entries", uuids: [] },
    { kind: "entries", uuids: [selectedIds[0]] },
    { kind: "entries", uuids: [...selectedIds].reverse() },
    { kind: "entries", uuids: Array(4097).fill(selectedIds[0]) },
  ]) {
    const { context } = await fixture();
    await context.handleExportKdbx();
    const draft = context.kdbxExportDraft;
    await confirm(context, scope);
    assert.equal(calls.length, 0);
    assert.equal(context.kdbxExportDraft, draft);
    assert.equal(draft.busy, false);
  }
});

test("encrypted export gates loading, close, Auto-Type and busy states before opening and confirmation", async () => {
  for (const key of ["busy", "$fileReloadApplying", "closePending", "isTcatoOverlay"]) {
    const { context } = await fixture();
    context[key] = true;
    await context.handleExportKdbx();
    assert.equal(context.kdbxExportDraft, null);
    context[key] = false;
    await context.handleExportKdbx();
    context[key] = true;
    await confirm(context, { kind: "all" });
    assert.equal(calls.length, 0);
  }
});

test("encrypted export rejects captured drafts after view ABA or actual session reopen", async () => {
  for (const reopen of [false, true]) {
    const { context, sessionView } = await fixture();
    await context.handleExportKdbx();
    const draft = context.kdbxExportDraft;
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
    assert.equal(context.kdbxExportCurrent(draft), false);
    await confirm(context, { kind: "all" }, draft);
    assert.equal(calls.length, 0);
  }
});

test("encrypted export picker cancellation and stale results never invoke export", async () => {
  for (const mutation of ["cancel", "view", "busy", "reload", "close", "tcato", "replace"]) {
    const { context, sessionView, notices, fileReloadApplying } = await fixture();
    await context.handleExportKdbx();
    const draft = context.kdbxExportDraft;
    const picker = deferred();
    respond = (command) =>
      command === "plugin:dialog|save" ? picker.promise : defaultResponse(command);
    const pending = confirm(context, { kind: "all" }, draft);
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
      context.kdbxExportDraft = replacement;
    }
    picker.release(mutation === "cancel" ? null : "C:/synthetic/stale.kdbx");
    await pending;
    assert.equal(calls.filter((call) => call.command === "export_kdbx").length, 0);
    assert.equal(notices.length, 0);
    if (replacement) assert.equal(context.kdbxExportDraft, replacement);
  }
});

test("encrypted export busy draft blocks duplicate confirmation and close until picker returns", async () => {
  const { context } = await fixture();
  await context.handleExportKdbx();
  const draft = context.kdbxExportDraft;
  const picker = deferred();
  respond = (command) =>
    command === "plugin:dialog|save" ? picker.promise : defaultResponse(command);
  const pending = confirm(context, { kind: "all" }, draft);
  await until(() => calls.some((call) => call.command === "plugin:dialog|save"));
  context.closeKdbxExport(draft);
  await confirm(context, { kind: "all" }, draft);
  assert.equal(context.kdbxExportDraft, draft);
  assert.equal(calls.filter((call) => call.command === "plugin:dialog|save").length, 1);
  picker.release(null);
  await pending;
  assert.equal(context.kdbxExportDraft, null);
});

test("encrypted export service snapshots mutable scope and persists the actual parent setting before invoke", async () => {
  await fixture();
  const saving = deferred();
  appSettings.updateDatabase("exportParentGroups", true);
  respond = (command, args) =>
    command === "set_config" ? saving.promise : defaultResponse(command, args);
  const scope = { kind: "entries", uuids: [...selectedIds] };
  const pending = vault.callInSession("owner", () =>
    vault.exportKdbx("C:/synthetic/export.kdbx", scope, null, () => true),
  );
  await until(() => calls.some((call) => call.command === "set_config"));
  const submitted = calls.find((call) => call.command === "set_config").args.config;
  assert.equal(submitted.database.exportParentGroups, true);
  assert.equal(calls.filter((call) => call.command === "export_kdbx").length, 0);
  scope.uuids.reverse();
  saving.release(structuredClone(submitted));
  await pending;
  assert.deepEqual(
    calls.find((call) => call.command === "export_kdbx").args.scope.uuids,
    selectedIds,
  );
});

test("encrypted export service stops after persistence refusal or a stale view during flush", async () => {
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
        vault.exportKdbx("C:/synthetic/export.kdbx", { kind: "all" }, null, () => current),
      ),
    );
    assert.equal(calls.filter((call) => call.command === "export_kdbx").length, 0);
  }
});

test("encrypted export obsolete native replies suppress notifications and preserve replacement drafts", async () => {
  for (const failure of [false, true]) {
    const { context, notices } = await fixture();
    await context.handleExportKdbx();
    const draft = context.kdbxExportDraft;
    const reply = deferred();
    respond = (command, args) =>
      command === "export_kdbx" ? reply.promise : defaultResponse(command, args);
    const pending = confirm(context, { kind: "all" }, draft);
    await until(() => calls.some((call) => call.command === "export_kdbx"));
    const replacement = { ...draft, busy: false };
    context.kdbxExportDraft = replacement;
    reply.release({ postActionFailed: failure });
    await pending;
    assert.equal(context.kdbxExportDraft, replacement);
    assert.equal(notices.length, 0);
  }
});

test("encrypted export parent setting defaults, normalization and acknowledged persistence agree", async () => {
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

test("encrypted export output-key policy has strict frontend normalization and acknowledged save", async () => {
  await fixture();
  assert.equal(DEFAULT_APP_SETTINGS.database.exportMasterKeySpec, false);
  for (const invalid of [undefined, null, "true", 1, [], {}])
    assert.equal(
      normalizeSettings({ database: { exportMasterKeySpec: invalid } }, DEFAULT_APP_SETTINGS)
        .database.exportMasterKeySpec,
      false,
    );
  for (const value of [true, false]) {
    appSettings.updateDatabase("exportMasterKeySpec", value);
    await appSettings.flush(true);
    assert.equal(get(appSettings).database.exportMasterKeySpec, value);
    assert.equal(
      calls.filter((c) => c.command === "set_config").at(-1).args.config.database
        .exportMasterKeySpec,
      value,
    );
  }
});

test("encrypted export copies key and scope before settings await, never writes credentials into config", async () => {
  await fixture();
  appSettings.updateDatabase("exportMasterKeySpec", true);
  const saving = deferred();
  respond = (command, args) =>
    command === "set_config" ? saving.promise : defaultResponse(command, args);
  const scope = { kind: "entries", uuids: [...selectedIds] },
    key = { password: "synthetic-output-only", keyfile: "C:/synthetic/output.keyx" };
  const pending = vault.callInSession("owner", () =>
    vault.exportKdbx("C:/synthetic/export.kdbx", scope, key, () => true),
  );
  await until(() => calls.some((c) => c.command === "set_config"));
  const submitted = calls.find((c) => c.command === "set_config").args.config;
  assert.equal(JSON.stringify(submitted).includes(key.password), false);
  assert.equal(JSON.stringify(submitted).includes(key.keyfile), false);
  scope.uuids.reverse();
  key.password = "synthetic-changed";
  key.keyfile = null;
  saving.release(structuredClone(submitted));
  await pending;
  const output = calls.find((c) => c.command === "export_kdbx").args;
  assert.deepEqual(output.scope.uuids, selectedIds);
  assert.equal(output.key.password === "synthetic-output-only", true);
  assert.equal(output.key.keyfile === "C:/synthetic/output.keyx", true);
});

test("encrypted export page clears submitted key on cancellation/refusal and duplicate finally never clears another admitted draft", async () => {
  for (const mode of ["cancel", "refuse", "duplicate"]) {
    const { context } = await fixture();
    await context.handleExportKdbx();
    const draft = context.kdbxExportDraft,
      key = { password: "synthetic-only", keyfile: "C:/synthetic/output.keyx" };
    if (mode === "cancel")
      respond = (command, args) =>
        command === "plugin:dialog|save" ? null : defaultResponse(command, args);
    if (mode === "refuse")
      respond = (command, args) => {
        if (command === "export_kdbx") throw Error("EXPORT_KEY_INVALID");
        return defaultResponse(command, args);
      };
    if (mode === "duplicate") {
      const picker = deferred();
      respond = (command, args) =>
        command === "plugin:dialog|save" ? picker.promise : defaultResponse(command, args);
      const pending = context.confirmKdbxExport({ kind: "all" }, null, draft);
      await until(() => calls.some((c) => c.command === "plugin:dialog|save"));
      await context.confirmKdbxExport({ kind: "all" }, key, draft);
      assert.equal(context.kdbxExportDraft, draft);
      assert.equal(draft.busy, true);
      assert.equal(key.password, "");
      assert.equal(key.keyfile, null);
      picker.release(null);
      await pending;
    } else {
      await context.confirmKdbxExport({ kind: "all" }, key, draft);
      assert.equal(key.password, "");
      assert.equal(key.keyfile, null);
      assert.equal(context.kdbxExportDraft, null);
    }
  }
});

test("encrypted export browser/mobile and other draft admission never invokes native output", async () => {
  for (const mode of ["mobile", "browser", "xml"]) {
    const { context } = await fixture();
    if (mode === "mobile") context.isMobile = () => true;
    if (mode === "browser") context.isTauriRuntime = () => false;
    if (mode === "xml") context.xmlExportDraft = { busy: false };
    context.handleExportKdbx();
    assert.equal(context.kdbxExportDraft, null);
    assert.equal(calls.length, 0);
  }
});
async function dialogFixture() {
  await fixture();
  const source = await readFile(
      new URL("../src/lib/components/KdbxExportDialog.svelte", import.meta.url),
      "utf8",
    ),
    names = ["clearKey", "pickKeyfile", "confirm"];
  const context = vm.createContext({
    scope: "all",
    password: "",
    confirmPassword: "",
    showPassword: false,
    keyfile: null,
    picking: false,
    submitting: false,
    error: "",
    alive: true,
    pickerGeneration: 0,
    lang: "en",
    groupUuid: groupId,
    selectedUuids: [...selectedIds],
    busy: false,
    current: true,
    appSettings,
    get,
    t: (_lang, key) => key,
    whenCurrent: () => context.current,
    passwordRepeatMatches: (await import("../src/lib/utils/password-repeat.ts"))
      .passwordRepeatMatches,
    open: async () => null,
    confirmed: [],
    onconfirm: async (scope, key) => {
      context.confirmed.push(structuredClone({ scope, key }));
    },
  });
  Object.defineProperty(context, "blocked", {
    get: () => context.busy || context.picking || context.submitting,
  });
  const bodies = names.map((name) => {
    const match = source.match(new RegExp(`^  (?:async )?function ${name}\\([^]*?^  \\}`, "m"));
    assert.ok(match, `complete actual dialog ${name}`);
    return match[0];
  });
  vm.runInContext(
    ts.transpileModule(`${bodies.join("\n")}\nObject.assign(globalThis,{${names.join(",")}});`, {
      compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None },
    }).outputText,
    context,
  );
  return context;
}
test("actual encrypted dialog enforces matching repeated password or keyfile and clears bound values before submit", async () => {
  const context = await dialogFixture();
  appSettings.updateDatabase("exportMasterKeySpec", true);
  await appSettings.flush(true);
  await context.confirm();
  assert.equal(context.error, "security.needKey");
  assert.equal(context.confirmed.length, 0);
  context.password = "synthetic-dialog-only";
  context.confirmPassword = "synthetic-mismatch";
  await context.confirm();
  assert.equal(context.error, "security.mismatch");
  assert.equal(context.confirmed.length, 0);
  context.confirmPassword = context.password;
  await context.confirm();
  assert.equal(context.confirmed.length, 1);
  assert.equal(context.password, "");
  assert.equal(context.confirmPassword, "");
  assert.equal(context.keyfile, null);
  assert.equal(context.submitting, false);
  assert.equal(
    JSON.stringify(calls.filter((c) => c.command === "set_config")).includes(
      "synthetic-dialog-only",
    ),
    false,
  );
});
test("actual encrypted dialog keyfile-only and session-key modes pass captured scope with no password persistence", async () => {
  for (const own of [false, true]) {
    const context = await dialogFixture();
    appSettings.updateDatabase("exportMasterKeySpec", own);
    await appSettings.flush(true);
    context.scope = "entries";
    if (own) context.keyfile = "C:/synthetic/selected-output.keyx";
    await context.confirm();
    assert.deepEqual(context.confirmed[0].scope, { kind: "entries", uuids: selectedIds });
    assert.equal(context.confirmed[0].key === null, !own);
    if (own) {
      assert.equal(context.confirmed[0].key.password, "");
      assert.equal(context.confirmed[0].key.keyfile === "C:/synthetic/selected-output.keyx", true);
    }
    assert.equal(context.keyfile, null);
  }
});
test("actual encrypted dialog rejects obsolete keyfile picker results after destroy/current/policy/generation changes", async () => {
  for (const mode of ["destroy", "current", "policy", "generation", "cancel"]) {
    const context = await dialogFixture();
    appSettings.updateDatabase("exportMasterKeySpec", true);
    await appSettings.flush(true);
    const picker = deferred();
    context.open = () => picker.promise;
    const pending = context.pickKeyfile();
    assert.equal(context.picking, true);
    if (mode === "destroy") {
      context.alive = false;
      context.clearKey();
    }
    if (mode === "current") context.current = false;
    if (mode === "policy") {
      appSettings.updateDatabase("exportMasterKeySpec", false);
      context.clearKey();
    }
    if (mode === "generation") context.clearKey();
    picker.release(mode === "cancel" ? null : "C:/synthetic/obsolete.keyx");
    await pending;
    assert.equal(context.keyfile, null);
    if (context.alive) assert.equal(context.picking, false);
  }
});
test("actual encrypted dialog blocks duplicate confirmation while submitted callback is pending", async () => {
  const context = await dialogFixture();
  const reply = deferred();
  let calls = 0;
  context.onconfirm = () => {
    calls++;
    return reply.promise;
  };
  const pending = context.confirm();
  assert.equal(context.submitting, true);
  await context.confirm();
  assert.equal(calls, 1);
  reply.release();
  await pending;
  assert.equal(context.submitting, false);
});
test("actual encrypted export toolbar menu follows desktop capability in both languages", async () => {
  const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
  for (const locale of ["en", "zh-CN"])
    for (const supported of [false, true]) {
      const menu = buildToolbarMenuItems({
        detailVisible: false,
        busy: false,
        locale,
        canExportKdbx: supported,
      });
      const item = menu
        .find((item) => item.id === "export")
        .children.find((item) => item.id === "export-kdbx");
      assert.equal(item.disabled, !supported);
      assert.equal(item.icon, "lock");
      assert.equal(typeof item.label, "string");
    }
});
