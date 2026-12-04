import assert from "node:assert/strict";
import { register } from "node:module";
import { test } from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { DEFAULT_DATA_EDITOR_FONT, normalizeDataEditorFont } =
  await import("../src/lib/utils/data-editor-settings.ts");
const { DEFAULT_DISPLAY_FONT, normalizeDisplayFont } =
  await import("../src/lib/utils/display-font.ts");

test("attachment decorations have independent strict defaults and independently normalized display flags", () => {
  const legacy = {
    family: "custom",
    customFamily: "Segoe UI",
    size: 8.25,
    sizeUnit: "pt",
    bold: true,
    italic: true,
  };
  const plain = { ...legacy, underline: false, strikeout: false };
  assert.deepEqual(normalizeDataEditorFont(legacy), plain);
  assert.equal(DEFAULT_DATA_EDITOR_FONT.underline, false);
  assert.equal(DEFAULT_DATA_EDITOR_FONT.strikeout, false);
  for (const underline of [false, true]) {
    for (const strikeout of [false, true]) {
      const fallback = { ...plain, underline, strikeout };
      assert.deepEqual(normalizeDataEditorFont(fallback), fallback);
      for (const key of ["underline", "strikeout"]) {
        for (const value of [null, 0, 1, "true", "false", "underline", [], {}]) {
          assert.deepEqual(normalizeDataEditorFont({ [key]: value }, fallback), fallback);
        }
      }
      const display = normalizeDisplayFont(fallback);
      assert.deepEqual(display, { ...legacy, enabled: false, underline, strikeout });
      assert.notStrictEqual(display, fallback);
      assert.deepEqual(
        normalizeDisplayFont(
          {},
          { ...DEFAULT_DISPLAY_FONT, underline: !underline, strikeout: !strikeout },
        ),
        { ...DEFAULT_DISPLAY_FONT, underline: !underline, strikeout: !strikeout },
      );
      assert.notStrictEqual(normalizeDataEditorFont({}, fallback), fallback);
    }
  }
  assert.deepEqual(
    normalizeDataEditorFont(null, { ...DEFAULT_DATA_EDITOR_FONT, underline: "true", strikeout: 1 }),
    DEFAULT_DATA_EDITOR_FONT,
  );
  assert.deepEqual(normalizeDisplayFont({ underline: true, strikeout: true }), {
    ...DEFAULT_DISPLAY_FONT,
    underline: true,
    strikeout: true,
  });
});
