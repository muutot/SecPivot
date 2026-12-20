import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const panel = (name) => readFileSync(`src/lib/components/settings/${name}.svelte`, "utf8");
const dialog = readFileSync("src/lib/components/SettingsDialog.svelte", "utf8");
const en = readFileSync("src/lib/i18n/en.ts", "utf8");
const zh = readFileSync("src/lib/i18n/zh-CN.ts", "utf8");
// Ordering assertions describe rendered markup; identifiers declared in the
// script block would otherwise satisfy indexOf before the group heading.
const markup = (source) =>
  source.replace(/<script[\s\S]*?<\/script>/, "").replace(/<style[\s\S]*?<\/style>/, "");

function assertOrder(source, markers, label) {
  let previous = -1;
  for (const marker of markers) {
    const index = source.indexOf(marker);
    assert.ok(index !== -1, `${label}: missing ${marker}`);
    assert.ok(index > previous, `${label}: ${marker} is out of order`);
    previous = index;
  }
}

function sectionTabIds(source, sectionId) {
  const start = source.indexOf(`id: "${sectionId}"`);
  assert.ok(start !== -1, `missing ${sectionId} section`);
  const tail = source.slice(start);
  const nextSection = tail.slice(1).search(/\n    \{\n      id: "/);
  const block = nextSection === -1 ? tail : tail.slice(0, nextSection + 1);
  return [...block.matchAll(/\{ id: "([^"]+)", label:/g)].map((match) => match[1]);
}

test("settings shell uses one General page and the merged secondary tabs", () => {
  assert.deepEqual(sectionTabIds(dialog, "general"), []);
  assert.deepEqual(sectionTabIds(dialog, "appearance"), [
    "theme",
    "display",
    "window",
    "layout",
    "toolbar",
  ]);
  assert.deepEqual(sectionTabIds(dialog, "security"), ["lock", "clipboard", "masterKey", "saving"]);
  assert.deepEqual(sectionTabIds(dialog, "remote"), ["s3", "webdav"]);
  assert.deepEqual(sectionTabIds(dialog, "integrations"), [
    "http",
    "rpc",
    "url",
    "autoType",
    "proxy",
  ]);
  assert.doesNotMatch(dialog, /generalTab|GeneralTab/);
  assert.match(dialog, /<GeneralSettingsPanel \{onclose\} showHeader=\{false\} \/>/);
  const general = dialog.match(/id: "general",([\s\S]*?)\n    \},/);
  assert.ok(general, "general section metadata must exist");
  assert.doesNotMatch(general[1], /\btabs:/);
});

test("General becomes one bottom-up page with its moved confirmations and website icons", () => {
  const source = panel("GeneralSettingsPanel");
  assert.doesNotMatch(source, /section: Section|section ===/);
  assertOrder(
    markup(source),
    [
      "settings.group.generalBasics",
      "rememberLastDatabase",
      "settings.group.generalFiles",
      "RecentFilesSettings",
      "LoggingSettingsCard",
      "showDbMaintenanceResultsDialog",
      "autoReloadChangedFiles",
      "settings.group.generalConfirmations",
      "showRefPPlhConfirmDialog",
      "showCmdUriConfirmDialog",
      "showDbOpenUnkVerDialog",
      "settings.group.generalNetwork",
      "favicon.autoSave",
      "favicon.concurrency",
    ],
    "General",
  );
  assert.match(
    source,
    /disabled=\{!isTauriRuntime\(\) \|\| isMobile\(\) \|\| !autoTypeWindowSupported\}/,
  );
  assert.match(source, /disabled=\{!isTauriRuntime\(\) \|\| isMobile\(\)\}/);
  assert.match(source, /"autotype_window_supported"/);
});

test("Appearance Display regroups by entry, navigation, search, and accessibility concerns", () => {
  const source = panel("AppearanceSettingsPanel");
  assertOrder(
    markup(source),
    [
      "settings.group.displayEntryList",
      "entryListDerefKeys",
      "showDescriptions",
      "alternatingRowColors",
      "entryListAutoResizeColumns",
      "mobileColumns",
      "copyUrlsInsteadOfOpening",
      "settings.group.displayInterface",
      "showGroupIcon",
      "showGroupChevron",
      "groupTreeLines",
      "entrySelGroupSel",
      "showEntriesOfSubGroups",
      "settings.group.displaySearch",
      "focusSearchOnType",
      "searchFocusKeys",
      "quickFindExcludeExpired",
      "quickFindSearchInPasswords",
      "quickFindDerefData",
      "settings.group.displayAccessibility",
      "optimizeForScreenReader",
    ],
    "Display",
  );
  const displayBlock = source.slice(
    source.indexOf('section === "display"'),
    source.indexOf('section === "window"'),
  );
  for (const moved of [
    "showRefPPlhConfirmDialog",
    "showCmdUriConfirmDialog",
    "showDbOpenUnkVerDialog",
    "disableSaveIfNotModified",
    "hideCloseDatabaseButton",
    "iconOnlyButtons",
    "showFullPathInTitle",
    "detailToggle",
    "DataEditorSettings",
  ]) {
    assert.equal(displayBlock.includes(moved), false, `${moved} must leave Display`);
  }
  assert.equal(
    source.match(/<DataEditorSettings \/>/g)?.length,
    1,
    "DataEditorSettings renders once in Layout",
  );
});

test("Appearance Window, Layout, and Toolbar own their moved controls", () => {
  const source = markup(panel("AppearanceSettingsPanel"));
  const windowBlock = source.slice(
    source.indexOf('section === "window"'),
    source.indexOf('section === "layout"'),
  );
  const layoutBlock = source.slice(
    source.indexOf('section === "layout"'),
    source.indexOf('section === "toolbar"'),
  );
  const toolbarBlock = source.slice(source.indexOf('section === "toolbar"'));

  assertOrder(
    windowBlock,
    [
      "settings.group.windowStartup",
      "openWindowKeys",
      "security.minimizeTray",
      "traySingleClickDefault",
      "settings.group.windowBehavior",
      "settings.group.windowAppearance",
      "showFullPathInTitle",
    ],
    "Window",
  );
  assert.match(windowBlock, /updateSecurity\("minimizeToTray", checked\)/);
  assertOrder(
    layoutBlock,
    [
      "settings.group.layoutDetail",
      "DetailLayoutSettings",
      "detailToggle",
      "settings.group.layoutFonts",
      "DisplayFontSettings",
      "fontSliders",
      "DataEditorSettings",
      "settings.group.layoutDensity",
    ],
    "Layout",
  );
  assertOrder(
    toolbarBlock,
    [
      "settings.group.toolbarVisibility",
      "menu.showToolbar",
      "iconOnlyButtons",
      "hideCloseDatabaseButton",
      "settings.group.toolbarButtons",
      "settings.toolbarHelp",
      "settings.toolbarOrder",
    ],
    "Toolbar",
  );
  assert.doesNotMatch(windowBlock, /hideCloseDatabaseButton|iconOnlyButtons/);
  assert.doesNotMatch(layoutBlock, /disableSaveIfNotModified/);
  assert.doesNotMatch(toolbarBlock, /detailToggle|showDetailOnSelect/);
});

test("Toolbar order rows and footer wrap within narrow settings panes", () => {
  const source = panel("AppearanceSettingsPanel");
  const itemRule = source.match(/\.toolbar-order-item\s*\{([^}]*)\}/)?.[1] ?? "";
  const actionsRule = source.match(/\.order-actions\s*\{([^}]*)\}/)?.[1] ?? "";
  const footerRule = source.match(/\.toolbar-order-footer\s*\{([^}]*)\}/)?.[1] ?? "";

  assert.match(itemRule, /display:\s*flex;/);
  assert.match(itemRule, /flex-wrap:\s*wrap;/);
  assert.match(actionsRule, /flex-wrap:\s*wrap;/);
  assert.match(actionsRule, /justify-content:\s*flex-end;/);
  assert.match(actionsRule, /flex:\s*0\s+1\s+auto;/);
  assert.match(actionsRule, /min-width:\s*0;/);
  assert.match(actionsRule, /max-width:\s*100%;/);
  assert.match(actionsRule, /margin-left:\s*auto;/);
  assert.match(footerRule, /display:\s*flex;/);
  assert.match(footerRule, /flex-wrap:\s*wrap;/);
});

test("Security merges clipboard/passwords and saving/expiry, and absorbs misplaced controls", () => {
  const source = markup(panel("SecuritySettingsPanel"));
  assertOrder(
    source,
    [
      'section === "lock"',
      "settings.group.lockSystem",
      "systemLockKeys",
      "lockOnMinimizeToTray",
      "lockOnFocusLoss",
      "settings.group.lockAuto",
      "autoLockMinutes",
      "minimizeAfterLocking",
      'section === "clipboard"',
      "settings.group.clipboard",
      "clipboardClearSeconds",
      "clearOnLock",
      "clipboardNoPersist",
      "useClipboardViewerIgnoreFormat",
      "clipboardClearOnExit",
      "lockAfterAction",
      "settings.group.passwordVisibility",
      "rememberHidingPasswordsMain",
      "separateHidingSettings",
      "hideInEntryWindow",
      "unhideEmptyData",
      "unhideButtonAlsoUnhidesSource",
      'section === "masterKey"',
      "settings.group.masterKeyExpiry",
      "settings.group.masterKeyFiles",
      "settings.group.masterKeyVerify",
      "rememberPassword",
      "settings.group.masterKeyChange",
      "MasterKeyChangeForm",
      'section === "saving"',
      "settings.group.savingAuto",
      "autoSaveAfterEdit",
      "autoSaveOnClose",
      "disableSaveIfNotModified",
      "settings.group.expiryPolicy",
      "defaultExpireDays",
      "showExpiredOnOpen",
      "expirySoonDays",
    ],
    "Security",
  );
  assert.match(source, /disabled=\{!security\.minimizeToTray\}/);
  assert.match(source, /checked=\{security\.lockOnMinimizeToTray\}/);
  assert.doesNotMatch(source, /checked=\{security\.lockOnMinimizeTray\}/);
  assert.doesNotMatch(source, /checked=\{security\.minimizeToTray\}/);
  assert.doesNotMatch(source, /section === "passwords"|section === "expiry"/);
  assert.match(source, /updateGeneral\("disableSaveIfNotModified", checked\)/);
});

test("Database, Auto-Type, and URL Overrides headings match their controls", () => {
  const database = markup(panel("DatabaseSettingsPanel"));
  assertOrder(
    database,
    [
      "settings.group.databaseStorage",
      "settings.group.databaseExchange",
      "settings.group.databaseBackup",
      "LocalBackupSettingsCard",
      "settings.group.databaseEntries",
      "EntryDuplicationOptions",
      "recycleBinCollapse",
      "settings.group.databaseFormat",
      "settings.group.databaseGenerator",
    ],
    "Database",
  );

  const autoType = markup(panel("AutoTypeSettingsPanel"));
  assertOrder(
    autoType,
    [
      "settings.group.autoTypeBehavior",
      "AutoTypeTimingCard",
      "showAdvAutoTypeCommands",
      "settings.group.autoTypeMatching",
      "{#each keys as key}",
      "settings.group.autoTypeSafety",
      "settings.group.autoTypeExclude",
    ],
    "Auto-Type",
  );

  const url = markup(panel("UrlOverridesSettingsPanel"));
  assert.equal(url.match(/class="settings-group-heading"/g)?.length, 1);
  assertOrder(
    url,
    [
      "settings.group.urlOverridesRules",
      'change("urlOverrideEnabled"',
      'change("urlOverride"',
      "customOverrides",
    ],
    "URL Overrides",
  );
});

test("obsolete grouping keys are removed and replacement headings exist in both locales", () => {
  const removed = [
    "nav.general.general",
    "nav.general.network",
    "nav.security.passwords",
    "nav.security.expiry",
    "settings.group.autoTypeTyping",
    "settings.group.clipboardClear",
    "settings.group.clipboardPrivacy",
    "settings.group.displayDialogs",
    "settings.group.displayEditing",
    "settings.group.displayListDetails",
    "settings.group.lockTray",
    "settings.group.passwordsHidden",
    "settings.group.passwordsReveal",
    "settings.group.urlOverridesToggle",
  ];
  const added = [
    "settings.group.generalBasics",
    "settings.group.generalFiles",
    "settings.group.generalConfirmations",
    "settings.group.generalNetwork",
    "settings.group.displayEntryList",
    "settings.group.displayInterface",
    "settings.group.displaySearch",
    "settings.group.displayAccessibility",
    "settings.group.windowStartup",
    "settings.group.layoutFonts",
    "settings.group.toolbarVisibility",
    "settings.group.lockSystem",
    "settings.group.lockAuto",
    "settings.group.clipboard",
    "settings.group.passwordVisibility",
    "settings.group.savingAuto",
    "settings.group.expiryPolicy",
    "settings.group.databaseEntries",
    "settings.group.urlOverridesRules",
    "settings.group.autoTypeBehavior",
    "settings.group.autoTypeMatching",
  ];
  for (const [locale, source] of [
    ["en", en],
    ["zh-CN", zh],
  ]) {
    for (const key of removed) {
      assert.equal(source.includes(`"${key}"`), false, `${locale} keeps obsolete ${key}`);
    }
    for (const key of added) {
      const match = source.match(new RegExp(`"${key.replaceAll(".", "\\.")}":\\s*"([^"]+)"`));
      assert.ok(match, `${locale} missing ${key}`);
      assert.ok(match[1].trim().length > 0, `${locale} ${key} must be non-empty`);
    }
  }
});
