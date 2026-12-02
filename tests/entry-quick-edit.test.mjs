import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const {
  ALL_ENTRY_ICON_INDICES,
  buildEntryCustomIconChoices,
  sameEntryIcon,
  QUICK_ENTRY_COLORS,
  resolveEntryColorAction,
  parseEntryColorDraft,
} = await import("../src/lib/utils/entry-quick-edit.ts");
const uuid = (i) => `00000000-0000-0000-0000-${i.toString(16).padStart(12, "0")}`;
const png = "data:image/png;base64,AA==";

test("all69 built-in indices and the four pinned entry colors retain exact choice identities", () => {
  assert.deepEqual(
    ALL_ENTRY_ICON_INDICES,
    Array.from({ length: 69 }, (_, i) => i),
  );
  assert(Object.isFrozen(ALL_ENTRY_ICON_INDICES));
  assert.deepEqual(
    QUICK_ENTRY_COLORS.map((value) => value.color),
    [null, "#FFCCCC", "#CCFFCC", "#99CCFF", "#FFFF99"],
  );
  for (const value of QUICK_ENTRY_COLORS)
    assert.equal(resolveEntryColorAction(value.id), value.color);
  assert.equal(resolveEntryColorAction("forged"), undefined);
});

test("custom color draft distinguishes Standard from invalid input and accepts strict trimmed hex", () => {
  for (const value of ["", " \t "]) assert.equal(parseEntryColorDraft(value), null);
  assert.equal(parseEntryColorDraft(" #a0b1c2 "), "#A0B1C2");
  for (const value of ["#abc", "aabbcc", "#1234567", "#gg0000", "rgb(1,2,3)", "#123456\0"])
    assert.equal(parseEntryColorDraft(value), undefined);
});

test("custom-icon rendering uses exact UUID/data-PNG/base64 admission without fetching addresses", () => {
  const ids = [uuid(2), uuid(1)],
    values = Object.fromEntries(ids.map((id) => [id, png]));
  assert.deepEqual(buildEntryCustomIconChoices(values), [
    { uuid: uuid(1), url: png },
    { uuid: uuid(2), url: png },
  ]);
  for (const value of [
    null,
    [],
    "bad",
    { bad: png },
    { [uuid(1)]: "https://synthetic.invalid/icon.png" },
    { [uuid(1)]: "data:image/jpeg;base64,AA==" },
    { [uuid(1)]: "data:image/png;base64," },
    { [uuid(1)]: "data:image/png;base64,A===" },
    { [uuid(1)]: 1 },
  ])
    assert.equal(buildEntryCustomIconChoices(value), null);
  const alias = "aaaaaaaa-0000-0000-0000-000000000001";
  assert.equal(buildEntryCustomIconChoices({ [alias]: png, [alias.toUpperCase()]: png }), null);
  assert.deepEqual(buildEntryCustomIconChoices({}), []);
});

test("custom-icon list and individual data-URL caps refuse complete choices", () => {
  assert.equal(
    buildEntryCustomIconChoices(
      Object.fromEntries(Array.from({ length: 513 }, (_, i) => [uuid(i), png])),
    ),
    null,
  );
  assert.equal(
    buildEntryCustomIconChoices({ [uuid(1)]: "data:image/png;base64," + "A".repeat(4194304) }),
    null,
  );
  const large = "data:image/png;base64," + "A".repeat(4194240);
  assert.equal(
    buildEntryCustomIconChoices(
      Object.fromEntries(Array.from({ length: 5 }, (_, i) => [uuid(i), large])),
    ),
    null,
  );
});

test("effective icon equality keeps kinds/indices exact and parsed UUID casing equivalent", () => {
  assert.equal(sameEntryIcon(null, { kind: "builtIn", index: 0 }), false);
  assert.equal(sameEntryIcon({ kind: "builtIn", index: 0 }, { kind: "builtIn", index: 0 }), true);
  assert.equal(sameEntryIcon({ kind: "builtIn", index: 0 }, { kind: "builtIn", index: 1 }), false);
  const id = "aaaaaaaa-0000-0000-0000-000000000001";
  assert.equal(
    sameEntryIcon({ kind: "custom", uuid: id }, { kind: "custom", uuid: id.toUpperCase() }),
    true,
  );
  assert.equal(sameEntryIcon({ kind: "custom", uuid: id }, { kind: "builtIn", index: 0 }), false);
});
