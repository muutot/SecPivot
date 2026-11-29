import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import test from "node:test";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.localStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
globalThis.window = globalThis;
const { normalizeSettings } = await import("../src/lib/services/settings.ts");
const { normalizeDatabaseSaveDirectory, databaseSaveDefaultPath } =
  await import("../src/lib/utils/database-save-path.ts");
const { normalizeDataEditorFont, dataEditorFontFamily } =
  await import("../src/lib/utils/data-editor-settings.ts");
const { normalizeListGrouping, shouldGroupEntries } =
  await import("../src/lib/utils/list-grouping.ts");
const { canSaveDatabase, showCloseDatabaseButton } =
  await import("../src/lib/utils/database-actions.ts");
const { autoEntryGrid, zebraRowIndices } = await import("../src/lib/utils/entry-list-layout.ts");
const corpus = JSON.parse(
  readFileSync(new URL("./fixtures/options-save-directory.json", import.meta.url), "utf8"),
);

test("database save hints match independent absolute-path and UTF16 corpus", () => {
  assert.equal(corpus.cases.length, 101);
  for (const item of corpus.cases) {
    assert.equal(normalizeDatabaseSaveDirectory(item.input), item.expected, item.name);
    const settings = normalizeSettings({
      database: { fileSaveAsDirectory: item.input },
      general: { showImportStatusDialog: true },
    });
    assert.equal(settings.database.fileSaveAsDirectory, item.expected, item.name);
    assert.equal(settings.general.showImportStatusDialog, true);
  }
  for (const item of corpus.joins)
    assert.equal(
      databaseSaveDefaultPath(item.directory, item.suggestedName),
      item.expected,
      item.name,
    );
});

test("invalid import-status settings safely default without erasing an independent directory", () => {
  for (const value of [undefined, null, 0, "true", [], {}]) {
    const settings = normalizeSettings({
      database: { fileSaveAsDirectory: "C:\\synthetic vaults" },
      general: { showImportStatusDialog: value },
    });
    assert.equal(settings.general.showImportStatusDialog, false);
    assert.equal(settings.database.fileSaveAsDirectory, "C:\\synthetic vaults");
  }
});

test("clean-save and close-button contracts cover every dirty/read-only/option combination", () => {
  assert.equal(canSaveDatabase(null, false), false);
  for (const [dirty, readOnly, enabled, expected] of [
    [false, false, false, true],
    [false, false, true, false],
    [false, true, false, false],
    [false, true, true, false],
    [true, false, false, true],
    [true, false, true, true],
    [true, true, false, false],
    [true, true, true, false],
  ]) {
    assert.equal(canSaveDatabase({ dirty, readOnly }, enabled), expected);
  }
  for (const [count, whenVisible, whenHidden] of [
    [-1, false, false],
    [0, false, false],
    [1, true, false],
    [2, true, true],
    [12, true, true],
    [1.5, false, false],
    [NaN, false, false],
  ]) {
    assert.equal(showCloseDatabaseButton(count, false), whenVisible);
    assert.equal(showCloseDatabaseButton(count, true), whenHidden);
  }
});

test("explicit grouping overrides legacy separators while auto follows virtual/subgroup scope", () => {
  assert.equal(normalizeListGrouping(undefined, false), "off");
  assert.equal(normalizeListGrouping(undefined, true), "auto");
  for (const [mode, expected] of [
    ["auto", [false, true, true, true]],
    ["on", [true, true, true, true]],
    ["off", [false, false, false, false]],
  ]) {
    assert.equal(normalizeListGrouping(mode, false), mode);
    for (const [index, [virtual, subgroups]] of [
      [false, false],
      [false, true],
      [true, false],
      [true, true],
    ].entries()) {
      assert.equal(shouldGroupEntries(mode, virtual, subgroups), expected[index]);
    }
  }
});

test("text preview fonts accept only owned families and pixel ranges with independent flags", () => {
  for (const [family, expectedFamily] of [
    ["default", "default"],
    ["mono", "mono"],
    ["sans", "sans"],
    ["serif", "serif"],
    ["url(synthetic.invalid)", "default"],
  ])
    for (const [size, expectedSize] of [
      [-1, 0],
      [0, 0],
      [7, 0],
      [8, 8],
      [32, 32],
      [33, 0],
      [12.5, 0],
    ]) {
      const normalized = normalizeDataEditorFont({ family, size, bold: true, italic: true });
      assert.equal(normalized.family, expectedFamily);
      assert.equal(normalized.size, expectedSize);
      assert.equal(normalized.bold, true);
      assert.equal(normalized.italic, true);
      assert.ok(!String(dataEditorFontFamily(normalized.family)).includes("url("));
    }
});

test("auto columns preserve the reserved cells and minimum grid while zebra parity follows whole rows", () => {
  assert.equal(autoEntryGrid(3, 1280), "34px 393px 391px 391px 70px");
  assert.equal(autoEntryGrid(5, 200), "34px 30px 30px 30px 30px 30px 70px");
  for (const [count, width] of [
    [0, 1280],
    [2.5, 1280],
    [3, 0],
    [3, Infinity],
  ])
    assert.equal(autoEntryGrid(count, width), null);
  const rows = [
    { kind: "entry" },
    { kind: "entry" },
    { kind: "group" },
    { kind: "entry" },
    { kind: "entry" },
    { kind: "entry" },
    { kind: "group" },
    { kind: "entry" },
    { kind: "entry" },
  ];
  assert.deepEqual([...zebraRowIndices(rows)], [1, 4, 8]);
});
