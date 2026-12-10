import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import test from "node:test";
import { pathToFileURL } from "node:url";
import { runInNewContext } from "node:vm";
import * as store from "svelte/store";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
globalThis.window = globalThis;
const writes = [];
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    assert.equal(command, "set_config");
    writes.push(structuredClone(args.config));
    return structuredClone(args.config);
  },
};
const settingsService = await import("../src/lib/services/settings.ts");
const helpers = await import("../src/lib/utils/detail-visibility-menu.ts");
const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
const { appSettings } = settingsService;
const require = createRequire(import.meta.url);
const ts = require("typescript");
const { compileModule } = require("svelte/compiler");
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);
const page = readFileSync(new URL("../src/routes/+page.svelte", import.meta.url), "utf8");
const ast = ts.createSourceFile(
  "page.ts",
  page.match(/<script lang="ts">([^]*?)<\/script>/)[1],
  ts.ScriptTarget.Latest,
  true,
  ts.ScriptKind.TS,
);
const commandSurfaceDefaults = {
  groupModalOpen: false,
  groupIconDialogUuid: null,
  groupAutoTypeUuid: null,
  groupMetaUuid: null,
  groupPropertiesDraft: null,
  reportOpen: false,
  confirmState: null,
  duplicationDraft: null,
  groupDuplicationDraft: null,
  entryTagDraft: null,
  pendingEntryTagTarget: null,
  pendingEntryQuickEditTarget: null,
  pendingEntryPreviousParentTarget: null,
  entryMoveGroupDraft: null,
  entryColorDraft: null,
  entryIconDraft: null,
  customIconDraft: null,
  entryMenu: null,
  blankMenu: null,
  columnMenu: null,
  advancedSearchOpen: false,
  autotypePick: null,
  remoteConflict: null,
  emergencyExportOpen: false,
  remoteUploadDraft: null,
  xmlExportDraft: null,
  kdbxExportDraft: null,
  dbMetaOpen: false,
  dbSettingsOpen: false,
  similarOpen: false,
  expiredOpen: false,
  largeOpen: false,
  timelineOpen: false,
  historyEventsDraft: null,
  lastPassCsvPrompt: null,
  databaseChangesDraft: null,
  hibpOpen: false,
  faviconDialog: null,
  maintenancePrompt: null,
  importStatus: null,
};

const names = [
  "isCommandSurfaceOpen",
  "captureEntryColumnsTarget",
  "captureEntryDetailVisibilityTarget",
  "toggleToolbarMenu",
  "handleToolbarMenuAction",
];
const functions = names.map((name) => {
  const declarations = ast.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert.equal(declarations.length, 1, `Unique complete actual Page function ${name}`);
  return declarations[0].getText(ast);
});
const code = ts.transpileModule([...functions, `({${names.join(",")}})`].join("\n"), {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;

const toolbarMenuDeclarations = ast.statements.filter(
  (node) =>
    ts.isVariableStatement(node) &&
    node.declarationList.declarations.some(
      (decl) => ts.isIdentifier(decl.name) && decl.name.text === "toolbarMenuItems",
    ),
);
assert.equal(toolbarMenuDeclarations.length, 1, "One complete actual toolbar menu declaration");
const toolbarMenuDeclaration = toolbarMenuDeclarations[0].declarationList.declarations.find(
  (decl) => ts.isIdentifier(decl.name) && decl.name.text === "toolbarMenuItems",
);
const toolbarMenuInput = toolbarMenuDeclaration.initializer.arguments[0].arguments[0];
assert.ok(ts.isObjectLiteralExpression(toolbarMenuInput));
const admissions = toolbarMenuInput.properties.filter(
  (node) => ts.isPropertyAssignment(node) && node.name.getText(ast) === "canSetDetailVisibility",
);
assert.equal(admissions.length, 1, "One complete actual preference admission expression");
const admissionCode = ts.transpileModule(`(${admissions[0].initializer.getText(ast)})`, {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;

const ownerDeclarations = ["detailPreferenceOwner", "observedDetailPreference"].map((name) => {
  const matches = ast.statements.filter(
    (node) =>
      ts.isVariableStatement(node) &&
      node.declarationList.declarations.some(
        (decl) => ts.isIdentifier(decl.name) && decl.name.text === name,
      ),
  );
  assert.equal(matches.length, 1, `Complete preference ownership declaration ${name}`);
  return matches[0].getText(ast);
});
const observers = ast.statements.filter(
  (node) =>
    ts.isExpressionStatement(node) &&
    ts.isCallExpression(node.expression) &&
    node.expression.expression.getText(ast) === "$effect" &&
    node.getText(ast).includes("observedDetailPreference"),
);
assert.equal(observers.length, 1, "One complete actual preference subscription effect");
const observerSource = observers[0].getText(ast);
const layoutSource = readFileSync(
  new URL("../src/lib/composables/usePanelLayout.svelte.ts", import.meta.url),
  "utf8",
);

function compile(source, imports) {
  const js = ts.transpileModule(source, {
    compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext },
  }).outputText;
  const compiled = compileModule(js, { generate: "client" }).js.code;
  const commonjs = ts.transpileModule(compiled, {
    compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.CommonJS },
  }).outputText;
  const exports = {};
  runInNewContext(commonjs, {
    exports,
    require(name) {
      assert.ok(Object.hasOwn(imports, name), `Unexpected compiled import ${name}`);
      return imports[name];
    },
  });
  return exports;
}

async function fixture(t, initial = true, selected = true) {
  appSettings.merge({
    general: { ...store.get(appSettings).general, showDetailOnSelect: initial },
  });
  await appSettings.flush(true);
  writes.length = 0;
  const retained = [];
  let subscriptions = 0;
  let subscriptionCalls = 0;
  const observedService = {
    ...appSettings,
    subscribe(callback) {
      subscriptions += 1;
      subscriptionCalls += 1;
      retained.push(callback);
      const unsubscribe = appSettings.subscribe(callback);
      let active = true;
      return () => {
        if (!active) return;
        active = false;
        subscriptions -= 1;
        unsubscribe();
      };
    },
  };
  const imports = {
    "svelte/internal/client": client,
    "svelte/store": store,
    svelte: { untrack: client.untrack },
    "$lib/services/settings": { appSettings: observedService },
  };
  const observer = compile(
    `
    import { get } from "svelte/store";
    import { untrack } from "svelte";
    import { appSettings } from "$lib/services/settings";
    export function observe() {
      const settings = get(appSettings);
      ${ownerDeclarations.join("\n")}
      ${observerSource}
      return { owner: () => detailPreferenceOwner };
    }`,
    imports,
  );
  const { usePanelLayout } = compile(layoutSource, {
    "svelte/internal/client": client,
    "svelte/store": store,
    "$lib/services/settings": settingsService,
  });
  const selection = compile(
    `export function selection(initial) {
    let selected = $state.raw(initial); let version = $state(0);
    return { read: () => selected, version: () => version,
      select: (value) => { selected = value; version += 1; } };
  }`,
    { "svelte/internal/client": client },
  );
  let observed;
  let selectedState;
  let layout;
  const destroy = client.effect_root(() => {
    observed = observer.observe();
    selectedState = selection.selection(selected ? { uuid: "synthetic-entry" } : null);
    layout = usePanelLayout({
      entryColumns: () => store.get(appSettings).general.entryColumns,
      urlColWidth: () => 97,
      selectedEntry: () => selectedState.read(),
      selectionVersion: () => selectedState.version(),
    });
  });
  client.flush();
  const root = {};
  const source = { root, readOnly: true };
  const view = { sessionId: "synthetic-detail-menu", generation: 1 };
  const context = {
    ...helpers,
    ...commandSurfaceDefaults,
    editor: { editorOpen: false },
    buildToolbarMenuItems,
    appSettings,
    layout,
    currentVault: source,
    currentVaultSessionId: view.sessionId,
    activeSource: source,
    activeView: view,
    epoch: 1,
    entryColumnsDisposed: false,
    busy: false,
    $fileReloadApplying: false,
    blocked: false,
    closing: false,
    modal: false,
    entryMenuOccurrenceGeneration: 0,
    toolbarMenu: null,
    entryMenu: null,
    blankMenu: null,
    entryReportView: null,
    databaseOrder: false,
    captureEntryParentNavigation: () => null,
    captureExpiryFindTarget: () => null,
    captureToolbarVisibilityTarget: () => null,
    captureViewLanguageTarget: () => null,
    openContextMenu: () => {},
    closeContextMenu: () => {},
  };
  Object.defineProperty(context, "settings", { get: () => store.get(appSettings) });
  Object.defineProperty(context, "detailPreferenceOwner", { get: () => observed.owner() });
  Object.assign(context, {
    sessionView: {
      capture: () => context.activeView,
      isCurrent: (target) => target === context.activeView,
    },
    vault: { get: () => context.activeSource, getSessionEpoch: () => context.epoch },
    isFileReloadBlocked: () => context.blocked,
    isVaultClosePending: () => context.closing,
    isAnyModalOpen: () => context.modal,
  });
  const api = runInNewContext(code, context);
  let disposed = false;
  const dispose = () => {
    if (!disposed) {
      disposed = true;
      context.entryColumnsDisposed = true;
      destroy();
    }
  };
  t.after(() => {
    dispose();
    appSettings.destroy();
  });
  return {
    context,
    api,
    admitted: () => runInNewContext(admissionCode, context),
    source,
    view,
    layout,
    observed,
    selectedState,
    dispose,
    subscriptions: () => subscriptions,
    subscriptionCalls: () => subscriptionCalls,
    late: (value) => {
      for (const callback of retained) callback({ general: { showDetailOnSelect: value } });
    },
    target: () => api.captureEntryDetailVisibilityTarget(),
    run(target) {
      api.handleToolbarMenuAction("toggle-detail", null, null, null, null, target);
      client.flush();
    },
  };
}

test("exact checked View leaf rejects missing, duplicated, disabled and nonterminal ancestry", () => {
  const tree = () => [{ id: "view", children: [{ id: "toggle-detail", checked: true }] }];
  assert.equal(helpers.detailVisibilityMenuAction(tree(), "toggle-detail"), false);
  assert.equal(
    helpers.detailVisibilityMenuAction([{ id: "toggle-detail", checked: true }], "toggle-detail"),
    null,
  );
  for (const level of [0, 1])
    for (const mutation of ["missing", "duplicate", "disabled"]) {
      const items = tree();
      const list = level === 0 ? items : items[0].children;
      if (mutation === "missing") list.length = 0;
      if (mutation === "duplicate") list.push(structuredClone(list[0]));
      if (mutation === "disabled") list[0].disabled = true;
      assert.equal(helpers.detailVisibilityMenuAction(items, "toggle-detail"), null);
    }
  for (const checked of [undefined, null, 0, 1, "true"]) {
    const items = tree();
    items[0].children[0].checked = checked;
    assert.equal(helpers.detailVisibilityMenuAction(items, "toggle-detail"), null);
  }
  const items = tree();
  items[0].children[0].children = [{ id: "forged" }];
  assert.equal(helpers.detailVisibilityMenuAction(items, "toggle-detail"), null);
  assert.equal(helpers.detailVisibilityMenuAction(tree(), "toggle-detail-extra"), null);
});

test("complete Page dispatch persists the preference and real layout follows selection on reload", async (t) => {
  for (const initial of [true, false]) {
    const f = await fixture(t, initial);
    assert.equal(f.layout.detailVisible, initial);
    const target = f.target();
    assert.ok(target?.current());
    f.run(target);
    await appSettings.flush(true);
    client.flush();
    assert.equal(writes.length, 1);
    assert.equal(writes[0].general.showDetailOnSelect, !initial);
    assert.equal(f.layout.detailVisible, !initial);
    assert.equal(f.source.readOnly, true);
    assert.equal("dirty" in f.source, false);
    f.run(target);
    await appSettings.flush(true);
    assert.equal(writes.length, 1, "Already used preference target refuses a second write");
    f.dispose();
    const reloaded = await fixture(t, !initial);
    assert.equal(reloaded.layout.detailVisible, !initial);
    assert.equal(
      writes.length,
      0,
      "Restoring the saved display preference does not write defaults",
    );
    reloaded.dispose();
  }
});

test("saved Show Details is independent of transient collapse and an empty selection", async (t) => {
  const f = await fixture(t, true);
  f.layout.detailVisible = false;
  client.flush();
  assert.equal(store.get(appSettings).general.showDetailOnSelect, true);
  f.run(f.target());
  await appSettings.flush(true);
  client.flush();
  assert.equal(store.get(appSettings).general.showDetailOnSelect, false);
  assert.equal(f.layout.detailVisible, false);
  f.selectedState.select(null);
  client.flush();
  f.run(f.target());
  await appSettings.flush(true);
  client.flush();
  assert.equal(store.get(appSettings).general.showDetailOnSelect, true);
  assert.equal(f.layout.detailVisible, false, "No entry keeps the actual detail surface closed");
  f.selectedState.select({ uuid: "another-synthetic-entry" });
  client.flush();
  assert.equal(f.layout.detailVisible, true);
});

test("complete capture and dispatch reject stale source, preference, modal, busy, reload, close and disposal", async (t) => {
  const retirements = [
    (f) => {
      f.context.activeView = { ...f.view, generation: 2 };
    },
    (f) => {
      f.context.epoch += 1;
    },
    (f) => {
      f.context.activeSource = { ...f.source };
    },
    (f) => {
      f.context.currentVault = { root: {} };
    },
    (f) => {
      f.context.busy = true;
    },
    (f) => {
      f.context.$fileReloadApplying = true;
    },
    (f) => {
      f.context.blocked = true;
    },
    (f) => {
      f.context.closing = true;
    },
    (f) => {
      f.context.modal = true;
    },
    (f) => {
      f.dispose();
    },
  ];
  for (const retire of retirements) {
    const f = await fixture(t);
    const target = f.target();
    retire(f);
    f.run(target);
    await appSettings.flush(true);
    assert.equal(writes.length, 0);
    f.dispose();
  }
  const f = await fixture(t);
  f.api.handleToolbarMenuAction("toggle-detail");
  await appSettings.flush(true);
  assert.equal(writes.length, 0);
  const target = f.target();
  appSettings.updateGeneral("showDetailOnSelect", false);
  client.flush();
  await appSettings.flush(true);
  writes.length = 0;
  f.run(target);
  await appSettings.flush(true);
  assert.equal(writes.length, 0);
});

test("actual subscription rejects saved preference ABA but retains unrelated changes and late disposal callbacks", async (t) => {
  const f = await fixture(t);
  const target = f.target();
  const owner = f.observed.owner();
  appSettings.updateGeneral("showDetailOnSelect", false);
  appSettings.updateGeneral("showDetailOnSelect", true);
  client.flush();
  await appSettings.flush(true);
  writes.length = 0;
  assert.notEqual(f.observed.owner(), owner);
  assert.equal(target.current(), false);
  f.run(target);
  await appSettings.flush(true);
  assert.equal(writes.length, 0);
  const current = f.target();
  const currentOwner = f.observed.owner();
  appSettings.updateGeneral(
    "showEntriesOfSubGroups",
    !store.get(appSettings).general.showEntriesOfSubGroups,
  );
  client.flush();
  await appSettings.flush(true);
  writes.length = 0;
  assert.equal(f.observed.owner(), currentOwner);
  assert.equal(current.current(), true);
  assert.equal(f.subscriptions(), 1, "Client untrack keeps a single subscription");
  f.dispose();
  f.late(false);
  client.flush();
  assert.equal(f.observed.owner(), currentOwner);
  f.run(current);
  await appSettings.flush(true);
  assert.equal(writes.length, 0);
});

test("complete toolbar opening captures the details target and refuses source retirement during menu construction", async (t) => {
  const f = await fixture(t);
  f.api.toggleToolbarMenu({
    stopPropagation() {},
    currentTarget: { getBoundingClientRect: () => ({ left: 10, bottom: 30 }) },
  });
  const captured = f.context.toolbarMenu;
  assert.ok(captured.detailTarget?.current());
  f.context.toolbarMenu = null;
  f.run(captured.detailTarget);
  await appSettings.flush(true);
  assert.equal(writes.length, 1, "Captured target survives the actual menu close timing");
  f.dispose();
  const changed = await fixture(t);
  const target = changed.target();
  changed.context.buildToolbarMenuItems = (input) => {
    const items = buildToolbarMenuItems(input);
    changed.context.epoch += 1;
    return items;
  };
  changed.run(target);
  await appSettings.flush(true);
  assert.equal(writes.length, 0);
  assert.equal(store.get(appSettings).general.showDetailOnSelect, true);
});

test("complete predicate admits only the owning preference menu and the actual leaf input", async (t) => {
  const f = await fixture(t, true);
  assert.equal(f.api.isCommandSurfaceOpen(), false);
  f.api.toggleToolbarMenu({
    stopPropagation() {},
    currentTarget: { getBoundingClientRect: () => ({ left: 10, bottom: 30 }) },
  });
  const target = f.context.toolbarMenu.detailTarget;
  assert.ok(target?.current());
  const plainMenu = {
    ...f.context.toolbarMenu,
    detailTarget: { ...target },
  };
  f.context.toolbarMenu = client.proxy(plainMenu);
  assert.notEqual(f.context.toolbarMenu, plainMenu, "Actual Svelte state proxies the menu");
  assert.notEqual(f.context.toolbarMenu.detailTarget, plainMenu.detailTarget);
  assert.equal(f.context.toolbarMenu.detailTarget.current, target.current);
  assert.equal(target.current(), true, "Own-menu identity survives the nested state proxy");
  assert.equal(f.api.isCommandSurfaceOpen(), true, "Default callers still reject the open menu");
  assert.equal(f.api.isCommandSurfaceOpen({ allowToolbarMenu: true }), false);
  assert.equal(f.target(), null, "Fresh capture retains strict command-surface admission");
  assert.equal(f.admitted(), true, "Complete actual derived menu admission remains enabled");
  f.run(target);
  await appSettings.flush(true);
  client.flush();
  assert.equal(writes.length, 1);
  assert.equal(writes[0].general.showDetailOnSelect, false);
  assert.equal(target.current(), false, "The changed saved preference retires the used owner");
});

test("complete production predicate refuses every other blocker with and without its own menu", async (t) => {
  const f = await fixture(t, true);
  const blockers = ["modal", "editor.editorOpen", ...Object.keys(commandSurfaceDefaults)];
  for (const menuOpen of [false, true]) {
    let target = f.target();
    if (menuOpen) {
      f.api.toggleToolbarMenu({
        stopPropagation() {},
        currentTarget: { getBoundingClientRect: () => ({ left: 10, bottom: 30 }) },
      });
      target = f.context.toolbarMenu.detailTarget;
    }
    assert.ok(target?.current());
    for (const blocker of blockers) {
      const object = blocker === "editor.editorOpen" ? f.context.editor : f.context;
      const key = blocker === "editor.editorOpen" ? "editorOpen" : blocker;
      const baseline = object[key];
      object[key] = baseline === false ? true : {};
      assert.equal(f.api.isCommandSurfaceOpen(), true, blocker);
      assert.equal(f.api.isCommandSurfaceOpen({ allowToolbarMenu: true }), true, blocker);
      assert.equal(target.current(), false, blocker);
      assert.equal(f.target(), null, blocker);
      if (menuOpen) assert.equal(f.admitted(), false, blocker);
      f.run(target);
      object[key] = baseline;
      assert.equal(target.current(), true, "Removing only " + blocker + " restores its owner");
    }
  }
  await appSettings.flush(true);
  assert.equal(writes.length, 0, "No rejected blocker reaches settings persistence");
});

test("an older preference target refuses a replacement or foreign toolbar menu", async (t) => {
  const f = await fixture(t, true);
  const event = {
    stopPropagation() {},
    currentTarget: { getBoundingClientRect: () => ({ left: 10, bottom: 30 }) },
  };
  f.api.toggleToolbarMenu(event);
  const target = f.context.toolbarMenu.detailTarget;
  assert.ok(target?.current());
  f.api.toggleToolbarMenu(event);
  assert.equal(f.context.toolbarMenu, null);
  assert.equal(target.current(), true, "The existing close-before-dispatch timing remains valid");
  f.api.toggleToolbarMenu(event);
  const replacement = f.context.toolbarMenu;
  assert.notEqual(replacement.detailTarget, target);
  assert.equal(target.current(), false);
  assert.equal(replacement.detailTarget.current(), true);
  f.run(target);
  for (const foreign of [null, { current: () => true }]) {
    f.context.toolbarMenu = { ...replacement, detailTarget: foreign };
    assert.equal(target.current(), false);
    assert.equal(replacement.detailTarget.current(), false);
    f.run(target);
  }
  f.context.toolbarMenu = replacement;
  assert.equal(f.admitted(), true);
  f.context.epoch += 1;
  assert.equal(
    replacement.detailTarget.current(),
    false,
    "Own-menu exemption preserves epoch admission",
  );
  assert.equal(f.admitted(), false);
  f.run(target);
  await appSettings.flush(true);
  assert.equal(writes.length, 0);
});

test("actual observer lifetime counts one persistent subscription without hiding new subscriptions", async (t) => {
  const f = await fixture(t);
  assert.equal(f.subscriptions(), 1, "The snapshot read has already unsubscribed");
  assert.equal(
    f.subscriptionCalls(),
    2,
    "One transient get and one complete observer subscription",
  );
  const owner = f.observed.owner();
  appSettings.updateGeneral(
    "showEntriesOfSubGroups",
    !store.get(appSettings).general.showEntriesOfSubGroups,
  );
  client.flush();
  await appSettings.flush(true);
  assert.equal(f.observed.owner(), owner);
  assert.equal(f.subscriptions(), 1);
  assert.equal(f.subscriptionCalls(), 2, "An unrelated update cannot restart the actual observer");
  f.dispose();
  f.dispose();
  assert.equal(f.subscriptions(), 0, "Actual disposal releases its subscription exactly once");
  f.late(false);
  client.flush();
  assert.equal(f.observed.owner(), owner);
  assert.equal(f.subscriptions(), 0);
  assert.equal(f.subscriptionCalls(), 2, "Late delivery cannot install another subscription");
});
