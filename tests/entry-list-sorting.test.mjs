import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const { DEFAULT_ENTRY_LIST_SORTING, normalizeEntryListSorting, sameEntryListSorting } =
  await import("../src/lib/utils/entry-list-sorting.ts");
const { DEFAULT_APP_SETTINGS, normalizeSettings } = await import("../src/lib/services/settings.ts");

const builtins = [
  "title",
  "username",
  "url",
  "notes",
  "tags",
  "created",
  "modified",
  "lastAccessTime",
  "lastPasswordModTime",
  "expires",
  "size",
  "overrideUrl",
  "uuid",
];
const fallback = { column: "username", direction: "desc", databaseOrder: true };

test("sorting normalizes old and malformed configurations per field without coercion", () => {
  assert.deepEqual(DEFAULT_ENTRY_LIST_SORTING, {
    column: "title",
    direction: "asc",
    databaseOrder: false,
  });
  assert.ok(Object.isFrozen(DEFAULT_ENTRY_LIST_SORTING));
  for (const raw of [undefined, null, false, 7, "title", [], [fallback]]) {
    assert.deepEqual(normalizeEntryListSorting(raw), DEFAULT_ENTRY_LIST_SORTING);
    assert.deepEqual(normalizeEntryListSorting(raw, fallback), fallback);
  }
  for (const column of [
    null,
    1,
    false,
    {},
    [],
    "",
    "Title",
    "password",
    "totp",
    "unknown",
    "Custom:X",
  ]) {
    assert.deepEqual(
      normalizeEntryListSorting({ column, direction: "asc", databaseOrder: false }, fallback),
      { column: "username", direction: "asc", databaseOrder: false },
    );
  }
  for (const direction of [null, 1, false, {}, [], "", "ASC", "ascending"]) {
    assert.deepEqual(
      normalizeEntryListSorting({ column: "url", direction, databaseOrder: false }, fallback),
      { column: "url", direction: "desc", databaseOrder: false },
    );
  }
  for (const databaseOrder of [null, 0, 1, "true", "false", {}, []]) {
    assert.deepEqual(
      normalizeEntryListSorting({ column: "url", direction: "asc", databaseOrder }, fallback),
      { column: "url", direction: "asc", databaseOrder: true },
    );
  }
  assert.deepEqual(
    normalizeEntryListSorting({}, { column: "password", direction: "bad", databaseOrder: 1 }),
    DEFAULT_ENTRY_LIST_SORTING,
  );
});

test("every sortable builtin and exact custom ID survives both directions and database order", () => {
  for (const column of [...builtins, "custom:", 'custom:A"/中', "custom: Project \n\u0000😀 "]) {
    for (const direction of ["asc", "desc"])
      for (const databaseOrder of [false, true]) {
        const value = { column, direction, databaseOrder };
        const normalized = normalizeEntryListSorting(value);
        assert.deepEqual(normalized, value);
        assert.notEqual(normalized, value);
        assert.deepEqual(normalizeEntryListSorting(JSON.parse(JSON.stringify(normalized))), value);
      }
  }
  const maximum = `custom:${"😀".repeat((2 * 1024 * 1024 - 7) / 2)}x`;
  assert.equal(maximum.length, 2 * 1024 * 1024);
  assert.equal(normalizeEntryListSorting({ ...fallback, column: maximum }).column, maximum);
  assert.equal(normalizeEntryListSorting({ ...fallback, column: `${maximum}x` }).column, "title");
});

test("sorting copies metadata only and equality includes the unsorted mode", () => {
  const value = { ...fallback };
  Object.defineProperty(value, "password", {
    enumerable: true,
    get() {
      throw new Error("Forbidden value read");
    },
  });
  Object.defineProperty(value, "entries", {
    enumerable: true,
    get() {
      throw new Error("Forbidden entry read");
    },
  });
  const copy = normalizeEntryListSorting(value);
  assert.deepEqual(copy, fallback);
  assert.deepEqual(Object.keys(copy), ["column", "direction", "databaseOrder"]);
  value.column = "url";
  assert.equal(copy.column, "username");
  assert.equal(sameEntryListSorting(copy, { ...copy }), true);
  for (const other of [
    { ...copy, column: "url" },
    { ...copy, direction: "asc" },
    { ...copy, databaseOrder: false },
  ]) {
    assert.equal(sameEntryListSorting(copy, other), false);
  }
});

test("complete settings normalization retains caller fallback and isolates unrelated settings", () => {
  const original = structuredClone(DEFAULT_APP_SETTINGS);
  const baseline = structuredClone(original);
  baseline.general.entryListSorting = { ...fallback };
  const control = normalizeSettings({}, baseline);
  // A supplied general object follows the existing partial-config toolbar migration.
  const nestedControl = normalizeSettings({ general: {} }, baseline);
  assert.deepEqual(control.general.toolbarFullSeparators, [
    "saveAs",
    "toggleDetail",
    "expiredEntries",
    "exportMenu",
    "dbSettings",
    "appSettings",
    "moreMenu",
  ]);
  assert.deepEqual(nestedControl.general.toolbarFullSeparators, []);
  for (const input of [{}, { general: {} }, { general: { entryListSorting: null } }]) {
    const normalized = normalizeSettings(input, baseline);
    assert.deepEqual(normalized.general.entryListSorting, fallback);
    assert.deepEqual(normalized.security, control.security);
    assert.deepEqual(normalized.integration, control.integration);
  }
  const normalized = normalizeSettings(
    { general: { entryListSorting: { column: "uuid", direction: "asc", databaseOrder: "true" } } },
    baseline,
  );
  const expected = structuredClone(nestedControl);
  expected.general.entryListSorting = { column: "uuid", direction: "asc", databaseOrder: true };
  assert.deepEqual(normalized, expected);
  assert.deepEqual(DEFAULT_APP_SETTINGS, original);
});

test("toolbar divider migration is one-shot and explicit saveAs-only lists persist", () => {
  const defaults = DEFAULT_APP_SETTINGS.general;
  const legacyOrder = [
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
    "moreMenu",
    "windowMinimize",
    "windowMaximize",
    "windowClose",
  ];
  const normalize = (general) => normalizeSettings({ general }, DEFAULT_APP_SETTINGS).general;
  const explicit = normalize({
    toolbarFullOrder: [...defaults.toolbarFullOrder],
    toolbarFullSeparators: ["saveAs"],
  });
  assert.deepEqual(explicit.toolbarFullSeparators, ["saveAs"]);
  assert.deepEqual(normalize(structuredClone(explicit)).toolbarFullSeparators, ["saveAs"]);
  const custom = normalize({
    toolbarFullOrder: [...defaults.toolbarFullOrder].reverse(),
    toolbarFullSeparators: ["saveAs"],
  });
  assert.deepEqual(custom.toolbarFullSeparators, ["saveAs"]);
  assert.deepEqual(normalize(structuredClone(custom)).toolbarFullSeparators, ["saveAs"]);
  for (const toolbarFullSeparators of [
    ["saveAs", "unknown"],
    ["saveAs", "saveAs"],
    ["saveAs", null],
  ]) {
    const sanitized = normalize({
      toolbarFullOrder: [...defaults.toolbarFullOrder],
      toolbarFullSeparators,
    });
    assert.deepEqual(sanitized.toolbarFullSeparators, ["saveAs"]);
    assert.deepEqual(normalize(structuredClone(sanitized)).toolbarFullSeparators, ["saveAs"]);
  }
  for (const toolbarFullSeparators of [
    ["saveAs", "unknown"],
    ["saveAs", "saveAs"],
  ]) {
    const explicitLegacy = normalize({
      toolbarFullOrder: legacyOrder,
      toolbarFullSeparators,
    });
    assert.deepEqual(explicitLegacy.toolbarFullOrder, legacyOrder);
    assert.deepEqual(explicitLegacy.toolbarFullSeparators, ["saveAs"]);
    assert.deepEqual(normalize(structuredClone(explicitLegacy)), explicitLegacy);
  }
  const explicitMissingOrder = normalize({ toolbarFullSeparators: ["saveAs", "unknown"] });
  assert.deepEqual(explicitMissingOrder.toolbarFullOrder, defaults.toolbarFullOrder);
  assert.deepEqual(explicitMissingOrder.toolbarFullSeparators, ["saveAs"]);
  assert.deepEqual(normalize(structuredClone(explicitMissingOrder)), explicitMissingOrder);
  const missingOrder = normalize({ toolbarFullSeparators: ["saveAs"] });
  assert.deepEqual(missingOrder.toolbarFullOrder, defaults.toolbarFullOrder);
  assert.deepEqual(missingOrder.toolbarFullSeparators, defaults.toolbarFullSeparators);
  const legacy = normalize({
    toolbarFullOrder: legacyOrder,
    toolbarFullSeparators: ["saveAs"],
  });
  assert.deepEqual(legacy.toolbarFullOrder, defaults.toolbarFullOrder);
  assert.deepEqual(legacy.toolbarFullSeparators, defaults.toolbarFullSeparators);
  assert.deepEqual(normalize(structuredClone(legacy)), legacy);
});
