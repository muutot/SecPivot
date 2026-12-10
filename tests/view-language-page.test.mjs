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
const helpers = await import("../src/lib/utils/view-language-menu.ts");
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
  "captureViewLanguageTarget",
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
  (node) => ts.isPropertyAssignment(node) && node.name.getText(ast) === "canChangeLanguage",
);
assert.equal(admissions.length, 1, "One complete actual preference admission expression");
const admissionCode = ts.transpileModule(`(${admissions[0].initializer.getText(ast)})`, {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;

const ownerDeclarations = ["languagePreferenceOwner", "observedLanguagePreference"].map((name) => {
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
    node.getText(ast).includes("observedLanguagePreference"),
);
assert.equal(observers.length, 1, "One complete actual preference subscription effect");
const observerSource = observers[0].getText(ast);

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

const toolbarMarkup = page.slice(page.indexOf("{#if toolbarMenu}"));
const callbackMatch = toolbarMarkup.match(/onaction=\{(\(id\) => \{[^]*?)\n    \}\}/);
assert.ok(callbackMatch, "Complete actual toolbar ContextMenu callback");
const callbackAst = ts.createSourceFile(
  "callback.ts",
  `const callback = ${callbackMatch[1]}\n};`,
  ts.ScriptTarget.Latest,
  true,
);
assert.deepEqual(callbackAst.parseDiagnostics, []);
const callbackNode = callbackAst.statements[0].declarationList.declarations[0].initializer;
assert.ok(ts.isArrowFunction(callbackNode));
const callbackCode = ts.transpileModule(`(${callbackNode.getText(callbackAst)})`, {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;

async function fixture(t, initial = "zh-CN") {
  appSettings.merge({ general: { ...store.get(appSettings).general, language: initial } });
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
  const observer = compile(
    `
    import { get } from "svelte/store";
    import { untrack } from "svelte";
    import { appSettings } from "$lib/services/settings";
    export function observe() {
      const settings = get(appSettings);
      ${ownerDeclarations.join("\n")}
      ${observerSource}
      return { owner: () => languagePreferenceOwner };
    }`,
    {
      "svelte/internal/client": client,
      "svelte/store": store,
      svelte: { untrack: client.untrack },
      "$lib/services/settings": { appSettings: observedService },
    },
  );
  let observed;
  const destroy = client.effect_root(() => {
    observed = observer.observe();
  });
  client.flush();
  const sourceRoot = {};
  const source = { root: sourceRoot, readOnly: false, dirty: false };
  const view = { sessionId: "synthetic-language-menu", generation: 1 };
  const context = {
    ...helpers,
    ...commandSurfaceDefaults,
    editor: { editorOpen: false },
    buildToolbarMenuItems,
    appSettings,
    layout: { detailVisible: false },
    captureEntryDetailVisibilityTarget: () => null,
    captureToolbarVisibilityTarget: () => null,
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
  Object.defineProperty(context, "languagePreferenceOwner", { get: () => observed.owner() });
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
  Object.assign(context, { handleToolbarMenuAction: api.handleToolbarMenuAction });
  const callback = runInNewContext(callbackCode, context);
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
    observed,
    dispose,
    callback,
    subscriptions: () => subscriptions,
    subscriptionCalls: () => subscriptionCalls,
    late: (language) => {
      for (const callback of retained) callback({ general: { language } });
    },
    target: () => api.captureViewLanguageTarget(),
    run(target, language) {
      api.handleToolbarMenuAction(
        `view-language-${language}`,
        null,
        null,
        null,
        null,
        null,
        null,
        target,
      );
      client.flush();
    },
    open() {
      api.toggleToolbarMenu({
        stopPropagation() {},
        currentTarget: { getBoundingClientRect: () => ({ left: 10, bottom: 30 }) },
      });
    },
  };
}

const model = (locale = "zh-CN") => [
  {
    id: "view",
    children: [
      {
        id: "change-language",
        children: [
          { id: "view-language-zh-CN", checked: locale === "zh-CN" },
          { id: "view-language-en", checked: locale === "en" },
        ],
      },
    ],
  },
];

test("fixed complete language ancestry rejects forged, malformed and same-value actions", () => {
  for (const locale of ["zh-CN", "en"]) {
    const next = locale === "en" ? "zh-CN" : "en";
    const id = `view-language-${next}`;
    assert.equal(helpers.viewLanguageMenuAction(model(locale), id, locale), next);
    assert.equal(
      helpers.viewLanguageMenuAction(model(locale), `view-language-${locale}`, locale),
      null,
    );
    for (const level of [0, 1, 2])
      for (const mutation of ["missing", "duplicate", "disabled", "nonterminal"]) {
        const items = model(locale);
        const list =
          level === 0 ? items : level === 1 ? items[0].children : items[0].children[0].children;
        if (mutation === "missing") list.length = 0;
        if (mutation === "duplicate") list.push(structuredClone(list[0]));
        if (mutation === "disabled") list[0].disabled = true;
        if (mutation === "nonterminal" && level === 2) list[0].children = [{ id: "forged" }];
        if (mutation === "nonterminal" && level !== 2) continue;
        assert.equal(helpers.viewLanguageMenuAction(items, id, locale), null);
      }
    for (const checked of [undefined, null, 0, 1, "true", !(locale === "zh-CN")]) {
      const items = model(locale);
      items[0].children[0].children[0].checked = checked;
      assert.equal(helpers.viewLanguageMenuAction(items, id, locale), null);
    }
    const reversed = model(locale);
    reversed[0].children[0].children.reverse();
    assert.equal(helpers.viewLanguageMenuAction(reversed, id, locale), null);
    const extra = model(locale);
    extra[0].children[0].children.push({ id: "view-language-fr", checked: false });
    assert.equal(helpers.viewLanguageMenuAction(extra, id, locale), null);
    const misplaced = [{ id: "change-language", children: model(locale)[0].children[0].children }];
    assert.equal(helpers.viewLanguageMenuAction(misplaced, id, locale), null);
    for (const unknown of [
      "view-language-fr",
      "view-language-EN",
      "en",
      "change-language",
      "toggle-detail",
    ]) {
      assert.equal(helpers.viewLanguageMenuAction(model(locale), unknown, locale), null);
    }
    assert.equal(helpers.viewLanguageMenuAction(model(locale), id, "fr"), null);
  }
});

test("existing language normalization accepts exact supported strings and preserves full surrounding configuration", () => {
  const defaults = structuredClone(settingsService.DEFAULT_APP_SETTINGS);
  assert.equal(defaults.general.language, "zh-CN");
  for (const fallbackLanguage of ["zh-CN", "en"]) {
    const fallback = structuredClone(defaults);
    fallback.general.language = fallbackLanguage;
    const control = settingsService.normalizeSettings({ general: {} }, fallback);
    for (const value of [
      undefined,
      null,
      false,
      0,
      [],
      {},
      "",
      "fr",
      "EN",
      " en",
      "zh-CN ",
      "en",
      "zh-CN",
    ]) {
      const expected = structuredClone(control);
      expected.general.language = value === "en" || value === "zh-CN" ? value : "zh-CN";
      assert.deepEqual(
        settingsService.normalizeSettings({ general: { language: value } }, fallback),
        expected,
      );
    }
  }
  assert.deepEqual(settingsService.DEFAULT_APP_SETTINGS, defaults);
});

test("complete Page and actual menu callback persist immediate language changes once and restore without writes", async (t) => {
  for (const initial of ["zh-CN", "en"]) {
    const f = await fixture(t, initial);
    const next = initial === "en" ? "zh-CN" : "en";
    f.source.readOnly = true;
    const baseline = structuredClone(store.get(appSettings));
    f.open();
    const captured = f.context.toolbarMenu;
    assert.ok(captured.languageTarget?.current());
    f.callback(`view-language-${initial}`);
    await appSettings.flush(true);
    assert.equal(writes.length, 0, "Selecting the current language is a no-op");
    f.open();
    f.callback(`view-language-${next}`);
    assert.equal(f.context.toolbarMenu, null, "Actual callback closes before dispatch");
    assert.equal(store.get(appSettings).general.language, next, "Immediate store publication");
    await appSettings.flush(true);
    client.flush();
    const expected = structuredClone(baseline);
    expected.general.language = next;
    assert.deepEqual(writes, [expected]);
    assert.deepEqual(store.get(appSettings), expected);
    assert.equal(f.source.dirty, false);
    assert.equal(f.source.readOnly, true);
    f.run(captured.languageTarget, next);
    await appSettings.flush(true);
    assert.equal(writes.length, 1);
    f.dispose();
    const remounted = await fixture(t, next);
    remounted.open();
    const branch = buildToolbarMenuItems({
      locale: store.get(appSettings).general.language,
      detailVisible: false,
      canChangeLanguage: true,
    }).find((item) => item.id === "view").children[0];
    assert.equal(branch.children.find((item) => item.checked).id, `view-language-${next}`);
    assert.equal(writes.length, 0);
    remounted.dispose();
  }
});

test("complete capture and client subscription retire every source boundary and synchronous language ABA", async (t) => {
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
    assert.equal(target.current(), false);
    if (
      f.context.busy ||
      f.context.$fileReloadApplying ||
      f.context.blocked ||
      f.context.closing ||
      f.context.modal ||
      f.context.entryColumnsDisposed
    )
      assert.equal(f.target(), null);
    f.run(target, "en");
    await appSettings.flush(true);
    assert.equal(writes.length, 0);
    f.dispose();
  }
  const f = await fixture(t);
  const target = f.target();
  const owner = f.observed.owner();
  appSettings.updateGeneral("language", "en");
  appSettings.updateGeneral("language", "zh-CN");
  client.flush();
  await appSettings.flush(true);
  writes.length = 0;
  assert.notEqual(f.observed.owner(), owner);
  assert.equal(target.current(), false);
  f.run(target, "en");
  await appSettings.flush(true);
  assert.equal(writes.length, 0);
  const current = f.target();
  const currentOwner = f.observed.owner();
  appSettings.updateGeneral("showToolbar", false);
  client.flush();
  await appSettings.flush(true);
  writes.length = 0;
  assert.equal(f.observed.owner(), currentOwner);
  assert.equal(current.current(), true);
  assert.equal(f.subscriptions(), 1);
  f.dispose();
  f.late("en");
  client.flush();
  assert.equal(f.observed.owner(), currentOwner);
  f.run(current, "en");
  await appSettings.flush(true);
  assert.equal(writes.length, 0);
});

test("complete dispatcher repeats current menu admission and refuses absent captures and construction retirement", async (t) => {
  for (const mutate of [
    (items, f) => {
      f.context.epoch += 1;
    },
    (items) => {
      items.find((item) => item.id === "view").children[0].disabled = true;
    },
    (items) => {
      items.find((item) => item.id === "view").children[0].children[1].checked = true;
    },
  ]) {
    const f = await fixture(t);
    const target = f.target();
    f.context.buildToolbarMenuItems = (input) => {
      const items = buildToolbarMenuItems(input);
      mutate(items, f);
      return items;
    };
    f.run(target, "en");
    await appSettings.flush(true);
    assert.equal(writes.length, 0);
    f.dispose();
  }
  const f = await fixture(t);
  f.run(null, "en");
  await appSettings.flush(true);
  assert.equal(writes.length, 0);
  f.open();
  f.context.modal = true;
  f.callback("view-language-en");
  await appSettings.flush(true);
  assert.equal(writes.length, 0);
  assert.equal(f.context.toolbarMenu, null);
});

test("complete predicate admits only the owning preference menu and the actual leaf input", async (t) => {
  const f = await fixture(t, "zh-CN");
  assert.equal(f.api.isCommandSurfaceOpen(), false);
  f.api.toggleToolbarMenu({
    stopPropagation() {},
    currentTarget: { getBoundingClientRect: () => ({ left: 10, bottom: 30 }) },
  });
  const target = f.context.toolbarMenu.languageTarget;
  assert.ok(target?.current());
  const plainMenu = {
    ...f.context.toolbarMenu,
    languageTarget: { ...target },
  };
  f.context.toolbarMenu = client.proxy(plainMenu);
  assert.notEqual(f.context.toolbarMenu, plainMenu, "Actual Svelte state proxies the menu");
  assert.notEqual(f.context.toolbarMenu.languageTarget, plainMenu.languageTarget);
  assert.equal(f.context.toolbarMenu.languageTarget.current, target.current);
  assert.equal(target.current(), true, "Own-menu identity survives the nested state proxy");
  assert.equal(f.api.isCommandSurfaceOpen(), true, "Default callers still reject the open menu");
  assert.equal(f.api.isCommandSurfaceOpen({ allowToolbarMenu: true }), false);
  assert.equal(f.target(), null, "Fresh capture retains strict command-surface admission");
  assert.equal(f.admitted(), true, "Complete actual derived menu admission remains enabled");
  f.run(target, "en");
  await appSettings.flush(true);
  client.flush();
  assert.equal(writes.length, 1);
  assert.equal(writes[0].general.language, "en");
  assert.equal(target.current(), false, "The changed saved preference retires the used owner");
});

test("complete production predicate refuses every other blocker with and without its own menu", async (t) => {
  const f = await fixture(t, "zh-CN");
  const blockers = ["modal", "editor.editorOpen", ...Object.keys(commandSurfaceDefaults)];
  for (const menuOpen of [false, true]) {
    let target = f.target();
    if (menuOpen) {
      f.api.toggleToolbarMenu({
        stopPropagation() {},
        currentTarget: { getBoundingClientRect: () => ({ left: 10, bottom: 30 }) },
      });
      target = f.context.toolbarMenu.languageTarget;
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
      f.run(target, "en");
      object[key] = baseline;
      assert.equal(target.current(), true, "Removing only " + blocker + " restores its owner");
    }
  }
  await appSettings.flush(true);
  assert.equal(writes.length, 0, "No rejected blocker reaches settings persistence");
});

test("an older preference target refuses a replacement or foreign toolbar menu", async (t) => {
  const f = await fixture(t, "zh-CN");
  const event = {
    stopPropagation() {},
    currentTarget: { getBoundingClientRect: () => ({ left: 10, bottom: 30 }) },
  };
  f.api.toggleToolbarMenu(event);
  const target = f.context.toolbarMenu.languageTarget;
  assert.ok(target?.current());
  f.api.toggleToolbarMenu(event);
  assert.equal(f.context.toolbarMenu, null);
  assert.equal(target.current(), true, "The existing close-before-dispatch timing remains valid");
  f.api.toggleToolbarMenu(event);
  const replacement = f.context.toolbarMenu;
  assert.notEqual(replacement.languageTarget, target);
  assert.equal(target.current(), false);
  assert.equal(replacement.languageTarget.current(), true);
  f.run(target, "en");
  for (const foreign of [null, { current: () => true }]) {
    f.context.toolbarMenu = { ...replacement, languageTarget: foreign };
    assert.equal(target.current(), false);
    assert.equal(replacement.languageTarget.current(), false);
    f.run(target, "en");
  }
  f.context.toolbarMenu = replacement;
  assert.equal(f.admitted(), true);
  f.context.epoch += 1;
  assert.equal(
    replacement.languageTarget.current(),
    false,
    "Own-menu exemption preserves epoch admission",
  );
  assert.equal(f.admitted(), false);
  f.run(target, "en");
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
  appSettings.updateGeneral("showToolbar", !store.get(appSettings).general.showToolbar);
  client.flush();
  await appSettings.flush(true);
  assert.equal(f.observed.owner(), owner);
  assert.equal(f.subscriptions(), 1);
  assert.equal(f.subscriptionCalls(), 2, "An unrelated update cannot restart the actual observer");
  f.dispose();
  f.dispose();
  assert.equal(f.subscriptions(), 0, "Actual disposal releases its subscription exactly once");
  f.late("en");
  client.flush();
  assert.equal(f.observed.owner(), owner);
  assert.equal(f.subscriptions(), 0);
  assert.equal(f.subscriptionCalls(), 2, "Late delivery cannot install another subscription");
});
