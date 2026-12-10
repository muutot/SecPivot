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
const helpers = await import("../src/lib/utils/toolbar-visibility-menu.ts");
const { canSaveDatabase } = await import("../src/lib/utils/database-actions.ts");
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
  "captureToolbarVisibilityTarget",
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
  (node) => ts.isPropertyAssignment(node) && node.name.getText(ast) === "canSetToolbarVisibility",
);
assert.equal(admissions.length, 1, "One complete actual preference admission expression");
const admissionCode = ts.transpileModule(`(${admissions[0].initializer.getText(ast)})`, {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;

const ownerDeclarations = ["toolbarPreferenceOwner", "observedToolbarPreference"].map((name) => {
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
    node.getText(ast).includes("observedToolbarPreference"),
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
    general: {
      ...store.get(appSettings).general,
      showToolbar: initial,
      disableSaveIfNotModified: false,
    },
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
      return { owner: () => toolbarPreferenceOwner };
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
  const source = { root, readOnly: false, dirty: false };
  const view = { sessionId: "synthetic-detail-menu", generation: 1 };
  const context = {
    ...helpers,
    ...commandSurfaceDefaults,
    editor: { editorOpen: false },
    buildToolbarMenuItems,
    appSettings,
    layout,
    canSaveDatabase,
    detailPreferenceOwner: {},
    captureEntryDetailVisibilityTarget: () => null,
    captureViewLanguageTarget: () => null,
    created: 0,
    saved: 0,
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
    openContextMenu: () => {},
    closeContextMenu: () => {},
  };
  Object.defineProperty(context, "settings", { get: () => store.get(appSettings) });
  Object.defineProperty(context, "toolbarPreferenceOwner", { get: () => observed.owner() });
  Object.assign(context, {
    sessionView: {
      capture: () => context.activeView,
      isCurrent: (target) => target === context.activeView,
    },
    vault: { get: () => context.activeSource, getSessionEpoch: () => context.epoch },
    isFileReloadBlocked: () => context.blocked,
    isVaultClosePending: () => context.closing,
    isAnyModalOpen: () => context.modal,
    editor: {
      editorOpen: false,
      openCreate: () => {
        context.created += 1;
        context.modal = true;
      },
    },
    handleSave: async () => {
      context.saved += 1;
    },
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
      for (const callback of retained) callback({ general: { showToolbar: value } });
    },
    target: () => api.captureToolbarVisibilityTarget(),
    run(target) {
      api.handleToolbarMenuAction("toggle-toolbar", null, null, null, null, null, target);
      client.flush();
    },
  };
}

test("exact toolbar View and collapsed leaves reject forged or unavailable menu actions", () => {
  const tree = () => [{ id: "view", children: [{ id: "toggle-toolbar", checked: true }] }];
  assert.equal(helpers.toolbarVisibilityMenuAction(tree(), "toggle-toolbar"), false);
  for (const level of [0, 1])
    for (const mutation of ["missing", "duplicate", "disabled"]) {
      const items = tree();
      const list = level === 0 ? items : items[0].children;
      if (mutation === "missing") list.length = 0;
      if (mutation === "duplicate") list.push(structuredClone(list[0]));
      if (mutation === "disabled") list[0].disabled = true;
      assert.equal(helpers.toolbarVisibilityMenuAction(items, "toggle-toolbar"), null);
    }
  for (const checked of [undefined, null, 0, 1, "true"]) {
    const items = tree();
    items[0].children[0].checked = checked;
    assert.equal(helpers.toolbarVisibilityMenuAction(items, "toggle-toolbar"), null);
  }
  const items = tree();
  items[0].children[0].children = [{ id: "forged" }];
  assert.equal(helpers.toolbarVisibilityMenuAction(items, "toggle-toolbar"), null);
  assert.equal(helpers.toolbarVisibilityMenuAction(tree(), "toggle-detail"), null);
  for (const [id, action] of [
    ["toolbar-new-entry", "create"],
    ["toolbar-save", "save"],
  ]) {
    assert.equal(helpers.collapsedToolbarMenuAction([{ id }], id), action);
    for (const leaves of [
      [],
      [{ id, disabled: true }],
      [{ id }, { id }],
      [{ id, children: [{ id: "forged" }] }],
    ]) {
      assert.equal(helpers.collapsedToolbarMenuAction(leaves, id), null);
    }
    assert.equal(
      helpers.collapsedToolbarMenuAction([{ id: "view", children: [{ id }] }], id),
      null,
    );
  }
  assert.equal(helpers.collapsedToolbarMenuAction([{ id: "save" }], "save"), null);
});

test("complete settings normalization uses strict toolbar booleans and preserves surrounding configuration", () => {
  const original = structuredClone(settingsService.DEFAULT_APP_SETTINGS);
  assert.equal(original.general.showToolbar, true);
  for (const fallback of [false, true]) {
    const baseline = structuredClone(original);
    baseline.general.showToolbar = fallback;
    const control = settingsService.normalizeSettings({ general: {} }, baseline);
    for (const value of [undefined, null, 0, 1, "false", "true", [], {}, false, true]) {
      const expected = structuredClone(control);
      expected.general.showToolbar = typeof value === "boolean" ? value : fallback;
      assert.deepEqual(
        settingsService.normalizeSettings({ general: { showToolbar: value } }, baseline),
        expected,
      );
    }
  }
  assert.deepEqual(settingsService.DEFAULT_APP_SETTINGS, original);
});

test("actual Page saves the toolbar preference once and restores it without a startup write", async (t) => {
  for (const initial of [false, true]) {
    const f = await fixture(t, initial);
    const target = f.target();
    assert.ok(target?.current());
    f.run(target);
    await appSettings.flush(true);
    client.flush();
    assert.equal(writes.length, 1);
    assert.equal(writes[0].general.showToolbar, !initial);
    assert.equal(store.get(appSettings).general.showToolbar, !initial);
    assert.equal(f.source.dirty, false);
    f.run(target);
    await appSettings.flush(true);
    assert.equal(writes.length, 1);
    f.dispose();
    const reloaded = await fixture(t, !initial);
    assert.equal(store.get(appSettings).general.showToolbar, !initial);
    assert.equal(writes.length, 0);
    reloaded.dispose();
  }
});

test("complete capture dispatch refuses every source retirement and saved toolbar ABA", async (t) => {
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
  const target = f.target();
  const owner = f.observed.owner();
  appSettings.updateGeneral("showToolbar", false);
  appSettings.updateGeneral("showToolbar", true);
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
  appSettings.updateGeneral("showDetailOnSelect", false);
  client.flush();
  await appSettings.flush(true);
  writes.length = 0;
  assert.equal(f.observed.owner(), currentOwner);
  assert.equal(current.current(), true);
  assert.equal(f.subscriptions(), 1);
  f.dispose();
  f.late(false);
  client.flush();
  assert.equal(f.observed.owner(), currentOwner);
  f.run(current);
  await appSettings.flush(true);
  assert.equal(writes.length, 0);
});

test("complete folded Page actions preserve create and save availability with current read-only and save policy", async (t) => {
  for (const shown of [false, true])
    for (const readOnly of [false, true])
      for (const dirty of [false, true]) {
        const f = await fixture(t, shown);
        f.source.readOnly = readOnly;
        f.source.dirty = dirty;
        appSettings.updateGeneral("disableSaveIfNotModified", true);
        client.flush();
        await appSettings.flush(true);
        writes.length = 0;
        const target = f.target();
        f.api.handleToolbarMenuAction("toolbar-save", null, null, null, null, null, target);
        assert.equal(f.context.saved, !shown && !readOnly && dirty ? 1 : 0);
        f.api.handleToolbarMenuAction("toolbar-new-entry", null, null, null, null, null, target);
        assert.equal(f.context.created, !shown && !readOnly ? 1 : 0);
        await appSettings.flush(true);
        assert.equal(writes.length, 0);
        f.dispose();
      }
  const f = await fixture(t, false);
  f.api.handleToolbarMenuAction("toolbar-save", null, null, null, null, null, f.target());
  assert.equal(f.context.saved, 1, "Default manual clean save remains available");
});

test("actual toolbar menu captures a target that survives close and rechecks construction retirement", async (t) => {
  const f = await fixture(t);
  f.api.toggleToolbarMenu({
    stopPropagation() {},
    currentTarget: { getBoundingClientRect: () => ({ left: 10, bottom: 30 }) },
  });
  const captured = f.context.toolbarMenu;
  assert.ok(captured.toolbarTarget?.current());
  f.context.toolbarMenu = null;
  f.run(captured.toolbarTarget);
  await appSettings.flush(true);
  assert.equal(writes.length, 1);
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
});

test("complete predicate admits only the owning preference menu and the actual leaf input", async (t) => {
  const f = await fixture(t, true);
  assert.equal(f.api.isCommandSurfaceOpen(), false);
  f.api.toggleToolbarMenu({
    stopPropagation() {},
    currentTarget: { getBoundingClientRect: () => ({ left: 10, bottom: 30 }) },
  });
  const target = f.context.toolbarMenu.toolbarTarget;
  assert.ok(target?.current());
  const plainMenu = {
    ...f.context.toolbarMenu,
    toolbarTarget: { ...target },
  };
  f.context.toolbarMenu = client.proxy(plainMenu);
  assert.notEqual(f.context.toolbarMenu, plainMenu, "Actual Svelte state proxies the menu");
  assert.notEqual(f.context.toolbarMenu.toolbarTarget, plainMenu.toolbarTarget);
  assert.equal(f.context.toolbarMenu.toolbarTarget.current, target.current);
  assert.equal(target.current(), true, "Own-menu identity survives the nested state proxy");
  assert.equal(f.api.isCommandSurfaceOpen(), true, "Default callers still reject the open menu");
  assert.equal(f.api.isCommandSurfaceOpen({ allowToolbarMenu: true }), false);
  assert.equal(f.target(), null, "Fresh capture retains strict command-surface admission");
  assert.equal(f.admitted(), true, "Complete actual derived menu admission remains enabled");
  f.run(target);
  await appSettings.flush(true);
  client.flush();
  assert.equal(writes.length, 1);
  assert.equal(writes[0].general.showToolbar, false);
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
      target = f.context.toolbarMenu.toolbarTarget;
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
  const target = f.context.toolbarMenu.toolbarTarget;
  assert.ok(target?.current());
  f.api.toggleToolbarMenu(event);
  assert.equal(f.context.toolbarMenu, null);
  assert.equal(target.current(), true, "The existing close-before-dispatch timing remains valid");
  f.api.toggleToolbarMenu(event);
  const replacement = f.context.toolbarMenu;
  assert.notEqual(replacement.toolbarTarget, target);
  assert.equal(target.current(), false);
  assert.equal(replacement.toolbarTarget.current(), true);
  f.run(target);
  for (const foreign of [null, { current: () => true }]) {
    f.context.toolbarMenu = { ...replacement, toolbarTarget: foreign };
    assert.equal(target.current(), false);
    assert.equal(replacement.toolbarTarget.current(), false);
    f.run(target);
  }
  f.context.toolbarMenu = replacement;
  assert.equal(f.admitted(), true);
  f.context.epoch += 1;
  assert.equal(
    replacement.toolbarTarget.current(),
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
    "showDetailOnSelect",
    !store.get(appSettings).general.showDetailOnSelect,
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
