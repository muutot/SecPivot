import assert from "node:assert/strict";
import { register } from "node:module";
import { test } from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);

const { normalizeLocalFontFamily, isLocalFontFamilyName, localFontFamilyCss } =
  await import("../src/lib/utils/local-font-family.ts");
const { normalizeDataEditorFont, dataEditorFontFamily } =
  await import("../src/lib/utils/data-editor-settings.ts");
const { DEFAULT_DISPLAY_FONT, normalizeDisplayFont, applyDisplayFonts } =
  await import("../src/lib/utils/display-font.ts");

test("local names preserve Unicode and the UTF-16 boundary with matching blank semantics", () => {
  for (const [input, expected] of [
    ["  Segoe UI  ", "Segoe UI"],
    ["\u00a0\u1680\u2000\u202f\u205f\u3000\ufeff思源宋体\ufeff", "思源宋体"],
    ["A😀B", "A😀B"],
    ["x".repeat(128), "x".repeat(128)],
    ["😀".repeat(64), "😀".repeat(64)],
    ["", ""],
    ["   ", ""],
  ]) {
    assert.equal(normalizeLocalFontFamily(input), expected);
    assert.equal(isLocalFontFamilyName(input), expected !== "");
  }
  for (const input of [
    undefined,
    null,
    true,
    12,
    [],
    {},
    "x".repeat(129),
    "😀".repeat(65),
    "Font\nName",
    "Font\tName",
    "Font\u0000Name",
    "Font\u0085Name",
    "Font\u2028Name",
    "Font\u2029Name",
    "Font\ud800Name",
    "Font\udfffName",
  ]) {
    assert.equal(normalizeLocalFontFamily(input), undefined);
    assert.equal(isLocalFontFamilyName(input), false);
    assert.equal(localFontFamilyCss(input), undefined);
  }
});

test("CSS receives one quoted local name even when the name resembles CSS syntax", () => {
  for (const [name, expected] of [
    ["Segoe UI", '"Segoe UI", system-ui, sans-serif'],
    ['A"B', '"A\\"B", system-ui, sans-serif'],
    ["A\\B", '"A\\\\B", system-ui, sans-serif'],
    ["A, serif", '"A, serif", system-ui, sans-serif'],
    ["serif; color:red", '"serif; color:red", system-ui, sans-serif'],
    [
      "url(https://invalid.example/font)",
      '"url(https://invalid.example/font)", system-ui, sans-serif',
    ],
    ["思源宋体", '"思源宋体", system-ui, sans-serif'],
  ]) {
    assert.equal(localFontFamilyCss(name), expected);
    assert.equal(dataEditorFontFamily("custom", name), expected);
  }
  assert.equal(dataEditorFontFamily("custom", ""), undefined);
  assert.equal(dataEditorFontFamily("serif", "A, serif"), 'Georgia, "Times New Roman", serif');
  assert.equal(dataEditorFontFamily("default", "Segoe UI"), undefined);
});

test("independent font normalizers retain valid names and clear or reject malformed updates", () => {
  const fallback = {
    ...DEFAULT_DISPLAY_FONT,
    enabled: true,
    family: "custom",
    customFamily: "Consolas",
    size: 18,
  };
  const value = normalizeDisplayFont({ customFamily: "  思源宋体  " }, fallback);
  assert.deepEqual(value, { ...fallback, customFamily: "思源宋体" });
  assert.notStrictEqual(value, fallback);
  for (const invalid of [null, 12, [], {}, "x".repeat(129), "bad\nname"])
    assert.equal(
      normalizeDisplayFont({ customFamily: invalid }, fallback).customFamily,
      "Consolas",
    );
  assert.equal(normalizeDisplayFont({ customFamily: "" }, fallback).customFamily, "");
  assert.equal(normalizeDisplayFont({ family: "mono" }, fallback).customFamily, "Consolas");
  assert.deepEqual(normalizeDisplayFont(null, { ...fallback, customFamily: "bad\nname" }), {
    ...fallback,
    customFamily: "",
  });
  const attachment = normalizeDataEditorFont({
    family: "custom",
    customFamily: "Arial",
    size: 32,
    bold: true,
    italic: false,
  });
  assert.deepEqual(attachment, {
    family: "custom",
    customFamily: "Arial",
    size: 32,
    sizeUnit: "px",
    bold: true,
    italic: false,
    underline: false,
    strikeout: false,
  });
  assert.equal(normalizeDisplayFont(attachment).size, 0);
  assert.equal(normalizeDataEditorFont({}, { ...attachment, family: "unknown" }).family, "default");
});

test("actual display application switches local names and removes disabled or blank overrides", () => {
  const properties = new Map();
  const root = {
    dataset: {},
    style: {
      setProperty: (key, value) => properties.set(key, value),
      removeProperty: (key) => properties.delete(key),
    },
  };
  const standard = {
    ...DEFAULT_DISPLAY_FONT,
    enabled: true,
    family: "custom",
    customFamily: "Segoe UI",
    size: 18,
  };
  const password = { ...standard, customFamily: "Consolas", size: 0, bold: true };
  assert.equal(applyDisplayFonts(root, standard, password, 14), 18);
  assert.equal(properties.get("--font-standard"), '"Segoe UI", system-ui, sans-serif');
  assert.equal(properties.get("--font-password"), '"Consolas", system-ui, sans-serif');
  assert.equal(properties.get("--font-password-size"), "18px");
  applyDisplayFonts(root, { ...standard, customFamily: "" }, { ...password, family: "mono" }, 14);
  assert(!properties.has("--font-standard"));
  assert.equal(properties.get("--font-password"), "var(--font-mono)");
  applyDisplayFonts(root, { ...standard, enabled: false }, { ...password, enabled: false }, 16);
  for (const key of [
    "--font-standard",
    "--font-password",
    "--font-password-size",
    "--font-password-weight",
    "--font-password-style",
  ])
    assert(!properties.has(key));
  assert.equal(root.dataset.passwordFont, "false");
  assert.equal(root.style.fontWeight, "");
});
