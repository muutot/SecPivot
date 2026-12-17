import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { compile, parse } from "svelte/compiler";
import { render } from "svelte/server";
import { writable } from "svelte/store";
import * as svelte from "svelte";
import * as server from "svelte/internal/server";
import ts from "typescript";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
const { t } = await import("../src/lib/i18n/index.ts");
const databaseActions = await import("../src/lib/utils/database-actions.ts");
const toolbar = readFileSync(
  new URL("../src/lib/components/AppToolbar.svelte", import.meta.url),
  "utf8",
).replace(/\r\n/g, "\n");
const tree = parse(toolbar, { modern: true });
const fixtureState = { native: true, mobile: false };
const appSettings = writable({ general: {} });
const imports = {
  svelte,
  "svelte/internal/server": server,
  "$lib/i18n": { t },
  "$lib/utils/database-actions": databaseActions,
  "$lib/services/settings": {
    appSettings,
    isTauriRuntime: () => fixtureState.native,
    isMobile: () => fixtureState.mobile,
  },
  "@tauri-apps/api/window": { getCurrentWindow: () => ({}) },
};

// Compile every complete production component. Only settings and the native
// window boundary are synthetic; the toolbar and its child markup are real.
function component(file, dependencies) {
  const source = readFileSync(new URL(`../src/lib/components/${file}`, import.meta.url), "utf8");
  const compiled = compile(source, { filename: file, generate: "server" }).js.code;
  const commonjs = ts.transpileModule(compiled, {
    compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.CommonJS },
  }).outputText;
  const exports = {};
  runInNewContext(commonjs, {
    exports,
    require(name) {
      assert.ok(Object.hasOwn(dependencies, name), `Unexpected complete component import: ${name}`);
      return dependencies[name];
    },
  });
  assert.equal(typeof exports.default, "function", `Complete compiled ${file}`);
  assert.equal(exports.__esModule, true, `Complete compiled module namespace ${file}`);
  return exports;
}

const AppIcon = component("AppIcon.svelte", imports);
imports["$lib/components/AppIcon.svelte"] = AppIcon;
const WindowControls = component("WindowControls.svelte", imports);
imports["$lib/components/WindowControls.svelte"] = WindowControls;
const AppToolbar = component("AppToolbar.svelte", imports).default;
const businessIds = [
  "newEntry",
  "save",
  "saveAs",
  "lock",
  "toggleDetail",
  "securityReport",
  "similarPasswords",
  "hibpCheck",
  "expiredEntries",
  "clearHistory",
  "importMenu",
  "exportMenu",
  "dbSettings",
  "appSettings",
];
const windowIds = ["windowMinimize", "windowMaximize", "windowClose"];
const fullOrder = [...businessIds, "moreMenu", ...windowIds];
const rightOrder = businessIds.slice(4);
const pins = (value = true, extra = {}) => ({
  ...Object.fromEntries([...businessIds, ...windowIds].map((id) => [id, value])),
  ...extra,
});
const callback = () => {
  throw new Error("Server rendering must not execute toolbar operations");
};
const callbacks = Object.fromEntries(
  [
    "ontogglenav",
    "onsave",
    "onsaveas",
    "onclosedatabase",
    "onlock",
    "onnewentry",
    "onclearsearch",
    "onsearchsubmit",
    "onsearchinput",
    "onadvancedsearch",
    "ontoggledetail",
    "onreport",
    "onexportcsv",
    "onsettings",
    "ontogglemenu",
    "onsimilar",
    "onhibp",
    "onexpired",
    "onclearhistory",
    "ondbsettings",
    "onimportcsv",
  ].map((name) => [name, callback]),
);

function markup(extra = {}, state = {}) {
  Object.assign(fixtureState, { native: true, mobile: false, ...state });
  appSettings.set({
    general: {
      language: state.locale ?? "en",
      disableSaveIfNotModified: true,
      hideCloseDatabaseButton: state.hideCloseDatabaseButton ?? true,
    },
  });
  return render(AppToolbar, {
    props: {
      ...callbacks,
      search: "synthetic query",
      iconOnlyButtons: false,
      toolbarItems: pins(),
      toolbarOrder: rightOrder,
      toolbarSeparators: rightOrder,
      showWindowControls: !fixtureState.mobile,
      busy: false,
      dirty: true,
      readOnly: false,
      sessionCount: 2,
      mobileNavOpen: false,
      detailVisible: false,
      toolbarMenuOpen: false,
      advancedFilterActive: false,
      ...extra,
    },
  }).body;
}

function buttons(html) {
  return [...html.matchAll(/<button\b([^>]*?)>/g)].map((match) => ({
    ...Object.fromEntries(
      [...match[1].matchAll(/([\w:-]+)="([^"]*)"/g)].map((row) => [row[1], row[2]]),
    ),
    disabled: /(?:^|\s)disabled(?:\s|$)/.test(match[1]),
  }));
}

function classCount(html, name) {
  return [...html.matchAll(/class="([^"]*)"/g)].filter((row) => row[1].split(/\s+/).includes(name))
    .length;
}

function essential(html, locale, windowControls = windowIds) {
  const rows = buttons(html);
  const more = rows.filter((row) => row.title === t(locale, "toolbar.more"));
  assert.equal(more.length, 1, "One recovery More button remains");
  assert.equal(more[0]["aria-haspopup"], "menu");
  assert.equal(more[0]["aria-expanded"], "false");
  assert.equal(
    rows.filter((row) => row["aria-label"] === t(locale, "toolbar.toggleGroups")).length,
    1,
  );
  assert.equal(classCount(html, "search-input"), 1);
  assert.match(html, /<input\b[^>]*type="search"/);
  assert.match(html, /data-tauri-drag-region="deep"/);
  for (const [id, key] of [
    ["windowMinimize", "window.minimize"],
    ["windowMaximize", "window.maximize"],
    ["windowClose", "common.close"],
  ]) {
    assert.equal(
      rows.filter((row) => row["aria-label"] === t(locale, key)).length,
      windowControls.includes(id) ? 1 : 0,
    );
  }
  const titles = [
    "newEntry",
    "save",
    "saveAs",
    "lock",
    "detailOn",
    "detailOff",
    "report",
    "similar",
    "hibp",
    "expired",
    "clearHistory",
    "import",
    "exportCsv",
    "dbSettings",
    "settings",
    "closeDatabase",
  ].map((name) => t(locale, `toolbar.${name}`));
  assert.equal(rows.filter((row) => titles.includes(row.title)).length, 0);
}

test("folded legacy toolbar retains recovery, search, drawer and configured window chrome", () => {
  const choices = [pins(), pins(false), pins(false, { saveAs: true, appSettings: true })];
  for (const locale of ["en", "zh-CN"]) {
    for (const toolbarItems of choices) {
      for (const mobile of [false, true]) {
        const html = markup(
          { showToolbar: false, toolbarItems, readOnly: true },
          { locale, mobile },
        );
        const windows = windowIds.filter((id) => !mobile && toolbarItems[id]);
        essential(html, locale, windows);
        assert.equal(classCount(html, "readonly-badge"), 1);
        assert.equal(classCount(html, "toolbar-divider"), mobile ? 0 : 1);
      }
    }
  }
});

test("folded full ordering retains chrome on either side and restores missing More", () => {
  for (const locale of ["en", "zh-CN"]) {
    for (const side of ["left", "right"]) {
      for (const order of [fullOrder, [...fullOrder].reverse(), [...businessIds, ...windowIds]]) {
        const toolbarSides = Object.fromEntries(fullOrder.map((id) => [id, side]));
        for (const mobile of [false, true]) {
          for (const toolbarItems of [pins(), pins(true, { windowMinimize: false })]) {
            const html = markup(
              {
                showToolbar: false,
                toolbarFullOrder: order,
                toolbarSides,
                toolbarItems,
                toolbarFullSeparators: businessIds,
              },
              { locale, mobile },
            );
            essential(
              html,
              locale,
              windowIds.filter((id) => !mobile && toolbarItems[id]),
            );
            assert.equal(classCount(html, "toolbar-divider"), 0);
          }
        }
      }
    }
  }
});

test("full toolbar dividers never trail a hidden or trailing button", () => {
  const base = {
    toolbarFullOrder: fullOrder,
    toolbarSides: {},
    toolbarFullSeparators: ["saveAs", "toggleDetail", "exportMenu", "appSettings", "moreMenu"],
  };
  assert.equal(classCount(markup(base), "toolbar-divider"), 5);
  assert.equal(classCount(markup({ ...base, showWindowControls: false }), "toolbar-divider"), 4);
  // Two databases keep Close Database visible after Save As even when Lock is
  // hidden, so the Save As divider stays.
  assert.equal(
    classCount(
      markup(
        { ...base, toolbarItems: pins(true, { lock: false }) },
        { hideCloseDatabaseButton: true },
      ),
      "toolbar-divider",
    ),
    5,
  );
  assert.equal(
    classCount(
      markup(
        { ...base, toolbarItems: pins(true, { lock: false }) },
        { hideCloseDatabaseButton: false },
      ),
      "toolbar-divider",
    ),
    5,
  );
  // A single database with Close Database hidden leaves Save As trailing.
  assert.equal(
    classCount(
      markup(
        { ...base, sessionCount: 1, toolbarItems: pins(true, { lock: false }) },
        { hideCloseDatabaseButton: true },
      ),
      "toolbar-divider",
    ),
    4,
  );
  assert.equal(
    classCount(
      markup(
        { ...base, sessionCount: 1, toolbarItems: pins(true, { lock: false, exportMenu: false }) },
        { hideCloseDatabaseButton: true },
      ),
      "toolbar-divider",
    ),
    3,
  );
  assert.equal(
    classCount(
      markup({
        ...base,
        toolbarItems: pins(true, {
          windowMinimize: false,
          windowMaximize: false,
          windowClose: false,
        }),
      }),
      "toolbar-divider",
    ),
    4,
  );
});

test("omitted Show toolbar matches true across default, legacy, full and custom controls", () => {
  const cases = [
    {},
    { toolbarItems: pins(false) },
    { iconOnlyButtons: true, busy: true, readOnly: true },
    { showWindowControls: false },
    { toolbarFullOrder: fullOrder, toolbarSides: {} },
    {
      toolbarFullOrder: [...fullOrder].reverse(),
      toolbarSides: Object.fromEntries(
        fullOrder.map((id, index) => [id, index % 2 ? "left" : "right"]),
      ),
      toolbarItems: pins(false, { newEntry: true, lock: true, windowClose: true }),
    },
  ];
  for (const extra of cases) {
    assert.deepEqual(buttons(markup(extra)), buttons(markup({ ...extra, showToolbar: true })));
  }
  const shown = buttons(markup());
  assert.ok(shown.some((row) => row.title === t("en", "toolbar.newEntry")));
  assert.ok(shown.some((row) => row.title === t("en", "toolbar.save")));
  assert.ok(shown.some((row) => row.title === t("en", "toolbar.closeDatabase")));
});

function findNodes(root, predicate) {
  const result = [];
  function visit(node) {
    if (!node || typeof node !== "object") return;
    if (predicate(node)) result.push(node);
    for (const [key, value] of Object.entries(node)) {
      if (key === "parent") continue;
      if (Array.isArray(value)) value.forEach(visit);
      else if (value && typeof value === "object") visit(value);
    }
  }
  visit(root);
  return result;
}

function attribute(node, name) {
  const values = node.attributes.filter((attr) => attr.type === "Attribute" && attr.name === name);
  assert.equal(values.length, 1, `Unique complete ${node.name}/${name}`);
  return values[0];
}

function staticValue(attr) {
  assert.ok(Array.isArray(attr.value) && attr.value.every((value) => value.type === "Text"));
  return attr.value.map((value) => value.data).join("");
}

test("complete toolbar source preserves the drag root, callbacks and original compact CSS", () => {
  const roots = tree.fragment.nodes.filter((node) => node.type === "RegularElement");
  assert.equal(roots.length, 1);
  const root = roots[0];
  assert.equal(staticValue(attribute(root, "class")), "toolbar");
  assert.equal(staticValue(attribute(root, "data-tauri-drag-region")), "deep");
  const marked = findNodes(tree.fragment, (node) =>
    node.attributes?.some((attr) => attr.name === "data-tauri-drag-region"),
  );
  assert.deepEqual(marked, [root]);
  const nav = findNodes(
    tree.fragment,
    (node) =>
      node.type === "RegularElement" &&
      node.attributes?.some(
        (attr) =>
          attr.name === "class" &&
          Array.isArray(attr.value) &&
          attr.value.some((value) => value.data === "mobile-nav-toggle"),
      ),
  );
  assert.equal(nav.length, 1);
  const onclick = attribute(nav[0], "onclick");
  const expression =
    onclick.expression ?? onclick.value?.expression ?? onclick.value?.[0]?.expression;
  assert.equal(toolbar.slice(expression.start, expression.end), "ontogglenav");
  const style = toolbar.match(/<style>([^]*?)<\/style>/);
  assert.ok(style, "Complete actual style block");
  assert.equal(
    createHash("sha256").update(style[1]).digest("hex"),
    "bbd9db16173547fe111b60624c9c6208f7db401e5d7b4477f23a76e833060a21",
  );
});

const menu = (extra = {}) =>
  buildToolbarMenuItems({ locale: "en", detailVisible: false, busy: false, ...extra });
function paths(items, id, ancestors = []) {
  return items.flatMap((item) => {
    const path = [...ancestors, item.id];
    return [...(item.id === id ? [{ item, path }] : []), ...paths(item.children ?? [], id, path)];
  });
}

test("Show toolbar leaf reflects saved/default state and capability in its View path", () => {
  for (const locale of ["en", "zh-CN"]) {
    for (const showToolbar of [undefined, false, true]) {
      for (const busy of [false, true]) {
        for (const canSetToolbarVisibility of [undefined, false, true]) {
          for (const toolbarItems of [undefined, pins(), pins(false)]) {
            const items = menu({
              locale,
              showToolbar,
              busy,
              canSetToolbarVisibility,
              toolbarItems,
            });
            const matches = paths(items, "toggle-toolbar");
            assert.equal(matches.length, 1);
            assert.deepEqual(matches[0].path, ["view", "toggle-toolbar"]);
            assert.equal(paths(items, "view").length, 1);
            const leaf = matches[0].item;
            assert.equal(leaf.label, locale === "en" ? "Show toolbar" : "显示工具栏");
            assert.equal(leaf.checked, showToolbar ?? true);
            assert.equal(leaf.icon, (showToolbar ?? true) ? "check" : "grid");
            assert.equal(leaf.disabled, busy || !canSetToolbarVisibility);
            assert.equal(leaf.children, undefined);
            const children = items.find((item) => item.id === "view").children;
            const detailIndex = children.findIndex((item) => item.id === "toggle-detail");
            assert.equal(children[detailIndex - 1], leaf);
            for (const id of ["toolbar-new-entry", "toolbar-save"]) {
              assert.equal(paths(items, id).length, showToolbar === false ? 1 : 0);
            }
          }
        }
      }
    }
  }
});

test("folded new and save recovery leaves use independent guards before Save As", () => {
  for (const locale of ["en", "zh-CN"]) {
    for (const busy of [false, true]) {
      for (const canCreateEntry of [undefined, false, true]) {
        for (const canSaveEntryChanges of [undefined, false, true]) {
          const items = menu({
            locale,
            showToolbar: false,
            busy,
            canCreateEntry,
            canSaveEntryChanges,
          });
          for (const [id, key, icon, capability] of [
            ["toolbar-new-entry", "menu.newEntry", "plus", canCreateEntry],
            ["toolbar-save", "menu.save", "save", canSaveEntryChanges],
          ]) {
            const matches = paths(items, id);
            assert.equal(matches.length, 1);
            assert.deepEqual(matches[0].path, [id]);
            assert.equal(matches[0].item.disabled, busy || !capability);
            assert.equal(matches[0].item.icon, icon);
            assert.equal(matches[0].item.label, t(locale, key));
            assert.equal(matches[0].item.children, undefined);
          }
          const index = items.findIndex((item) => item.id === "save-as");
          assert.deepEqual(
            items.slice(index - 2, index).map((item) => item.id),
            ["toolbar-new-entry", "toolbar-save"],
          );
        }
      }
    }
  }
});
