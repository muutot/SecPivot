import assert from "node:assert/strict";
import { register } from "node:module";
import { test } from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const {
  normalizeFontSizeUnit,
  isValidFontSize,
  fontSizeInPixels,
  fontSizeCss,
  convertFontSizeUnit,
  parsePointFontSize,
} = await import("../src/lib/utils/font-size.ts");
const { normalizeDataEditorFont, DEFAULT_DATA_EDITOR_FONT } =
  await import("../src/lib/utils/data-editor-settings.ts");
const { normalizeDisplayFont, DEFAULT_DISPLAY_FONT } =
  await import("../src/lib/utils/display-font.ts");

test("font units preserve integer pixels and admit finite fractional points at compact boundaries", () => {
  for (const max of [20, 32]) {
    for (const size of [0, 8, 9, max]) assert.equal(isValidFontSize(size, "px", max), true);
    for (const size of [0, 6, 8.25, 8.123456789, max * 0.75])
      assert.equal(isValidFontSize(size, "pt", max), true);
    for (const size of [-1, 7, 8.25, max + 1, NaN, Infinity, -Infinity, "12", null, true])
      assert.equal(isValidFontSize(size, "px", max), false);
    for (const size of [-1, 5.999, max * 0.75 + 0.001, NaN, Infinity, "8.25", [], {}])
      assert.equal(isValidFontSize(size, "pt", max), false);
  }
  for (const max of [0, 7, 20.5, 33, NaN, Infinity, "20"])
    assert.equal(isValidFontSize(0, "pt", max), false);
  assert.equal(isValidFontSize(12, "rem", 20), false);
  for (const unit of [undefined, null, "PT", "em", "px; color:red", [], {}]) {
    assert.equal(normalizeFontSizeUnit(unit), "px");
    assert.equal(normalizeFontSizeUnit(unit, "pt"), "pt");
  }
  assert.equal(normalizeFontSizeUnit("px", "pt"), "px");
  assert.equal(normalizeFontSizeUnit("pt"), "pt");
});

test("unit conversion retains CSS size, bounds pixel rounding and emits only owned CSS units", () => {
  for (const max of [20, 32]) {
    for (let px = 8; px <= max; px++) {
      const pt = convertFontSizeUnit(px, "px", "pt", max);
      assert.equal(pt, px * 0.75);
      assert.equal(fontSizeInPixels(pt, "pt"), px);
      assert.equal(convertFontSizeUnit(pt, "pt", "px", max), px);
    }
    assert.equal(convertFontSizeUnit(0, "px", "pt", max), 0);
    assert.equal(convertFontSizeUnit(0, "pt", "px", max), 0);
    assert.equal(convertFontSizeUnit(8.123, "pt", "pt", max), 8.123);
    assert.equal(convertFontSizeUnit(8.25, "pt", "px", max), 11);
    assert.equal(convertFontSizeUnit(8.625, "pt", "px", max), 12);
    assert.equal(convertFontSizeUnit(6.001, "pt", "px", max), 8);
    assert.equal(convertFontSizeUnit(max * 0.75, "pt", "px", max), max);
    assert.equal(convertFontSizeUnit(max * 0.75 + 0.1, "pt", "px", max), 0);
  }
  assert.equal(fontSizeCss(8.25, "pt"), "8.25pt");
  assert.equal(fontSizeCss(32, "px"), "32px");
  for (const [size, unit] of [
    [0, "pt"],
    [8.5, "px"],
    [25, "pt"],
    [NaN, "pt"],
    [12, "em"],
    ["12; color:red", "px"],
  ]) {
    assert.equal(fontSizeCss(size, unit), undefined);
    assert.equal(fontSizeInPixels(size, unit), 0);
  }
  assert.equal(convertFontSizeUnit(12, "px", "rem", 20), 0);
});

test("point Apply parsing accepts arbitrary plain decimals and refuses alternative or malformed syntax", () => {
  for (const [source, expected] of [
    ["0", 0],
    ["00.00", 0],
    [" 8.25 ", 8.25],
    ["8.123456789", 8.123456789],
    ["8.", 8],
    ["6", 6],
    ["15", 15],
  ])
    assert.equal(parsePointFontSize(source, 20), expected);
  assert.equal(parsePointFontSize("24", 32), 24);
  for (const source of [
    "",
    " ",
    ".",
    ".5",
    "5.99",
    "15.001",
    "-0",
    "-8",
    "+8",
    "0x10",
    "8e0",
    "1e1",
    "8,25",
    "8pt",
    "NaN",
    "Infinity",
    "8\n",
    "8\t",
    "8\u0085",
    "8\u2028",
    "8\u2029",
    "8; color:red",
    " ".repeat(33),
    8.25,
    null,
    [],
    {},
  ])
    assert.equal(parsePointFontSize(source, 20), undefined);
  assert.equal(parsePointFontSize("8.25", 20.5), undefined);
});

test("font normalizers keep valid size and unit pairs together through malformed updates and fallbacks", () => {
  const pixel = {
    ...DEFAULT_DISPLAY_FONT,
    enabled: true,
    family: "custom",
    customFamily: "Segoe UI",
    size: 18,
  };
  const point = { ...pixel, size: 8.123456789, sizeUnit: "pt" };
  assert.deepEqual(normalizeDisplayFont(point), point);
  for (const update of [
    { size: NaN, sizeUnit: "pt" },
    { size: 18, sizeUnit: "pt" },
    { size: "8.25", sizeUnit: "pt" },
    { sizeUnit: "pt" },
  ])
    assert.deepEqual(normalizeDisplayFont(update, pixel), pixel);
  for (const update of [
    { size: 8.5, sizeUnit: "px" },
    { size: Infinity, sizeUnit: "px" },
    { size: 33 },
    { size: 15.001, sizeUnit: "pt" },
  ])
    assert.deepEqual(normalizeDisplayFont(update, point), point);
  assert.deepEqual(normalizeDisplayFont({ size: 11, sizeUnit: "px" }, point), {
    ...point,
    size: 11,
    sizeUnit: "px",
  });
  assert.deepEqual(normalizeDisplayFont({ size: 0, sizeUnit: "pt" }, pixel), {
    ...pixel,
    size: 0,
    sizeUnit: "pt",
  });
  const attachment = { ...DEFAULT_DATA_EDITOR_FONT, size: 24, sizeUnit: "pt", italic: true };
  assert.deepEqual(normalizeDataEditorFont(attachment), attachment);
  const compact = normalizeDisplayFont(attachment);
  assert.equal(compact.size, 0);
  assert.equal(compact.sizeUnit, "px");
  assert.equal(compact.italic, true);
  assert.deepEqual(
    normalizeDataEditorFont({ size: 24.001, sizeUnit: "pt" }, attachment),
    attachment,
  );
  assert.deepEqual(
    normalizeDataEditorFont(null, { ...DEFAULT_DATA_EDITOR_FONT, size: NaN, sizeUnit: "rem" }),
    DEFAULT_DATA_EDITOR_FONT,
  );
  assert.notStrictEqual(normalizeDataEditorFont({}, attachment), attachment);
});
