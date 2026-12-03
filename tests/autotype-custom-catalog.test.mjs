import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const api = await import("../src/lib/utils/autotype-sequence.ts");

test("custom catalog preserves exact Unicode colon and internal-space names without values", () => {
  const names = ["PIN", "账户", "A:B", " internal space ", "é", "e\u0301", "😀"];
  const items = api.buildAutoTypeCustomFieldInsertions(names);
  assert.deepEqual(
    items,
    names.map((name) => ({
      id: "S:" + name,
      category: "customFields",
      parameterKind: "none",
      sequence: "{S:" + name + "}",
    })),
  );
  names[0] = "changed";
  assert.equal(items[0].sequence, "{S:PIN}");
  for (const item of items)
    assert.deepEqual(Object.keys(item).sort(), ["category", "id", "parameterKind", "sequence"]);
});

test("custom catalog exact duplicates survive while ASCII ambiguous and standard names are omitted", () => {
  assert.deepEqual(
    api
      .buildAutoTypeCustomFieldInsertions([
        "PIN",
        "PIN",
        "Login",
        "login",
        "TITLE",
        "Title",
        "username",
        "PassWord",
        "URL",
        "notes",
        "Ä",
        "ä",
        "safe",
      ])
      .map((item) => item.id),
    ["S:PIN", "S:Ä", "S:ä", "S:safe"],
  );
});

test("custom catalog refuses brace control and malformed scalar names and malformed runtime inputs", () => {
  const rejected = [
    "",
    "{TAB}",
    "x}",
    "{x",
    "x\0",
    "x\n",
    "x\t",
    "x\u001f",
    "x\u007f",
    "\ud800",
    "\udc00",
    "\ud800x",
    null,
    1,
    {},
    [],
  ];
  assert.deepEqual(
    api.buildAutoTypeCustomFieldInsertions([...rejected, "safe"]).map((item) => item.id),
    ["S:safe"],
  );
  for (const names of [undefined, null, 1, "name", {}, { length: 1, 0: "name" }]) {
    assert.deepEqual(api.buildAutoTypeCustomFieldInsertions(names), []);
  }
  const sparse = Array(3);
  sparse[2] = "safe";
  assert.deepEqual(
    api.buildAutoTypeCustomFieldInsertions(sparse).map((item) => item.id),
    ["S:safe"],
  );
});

test("custom catalog admits exact per-name UTF8 and item count boundaries", () => {
  for (const name of ["a".repeat(4096), "é".repeat(2048), "😀".repeat(1024)]) {
    assert.equal(api.buildAutoTypeCustomFieldInsertions([name])[0].sequence, "{S:" + name + "}");
    assert.deepEqual(api.buildAutoTypeCustomFieldInsertions([name + "x"]), []);
  }
  const names = Array.from({ length: 4096 }, (_, index) => "field" + index);
  assert.equal(api.buildAutoTypeCustomFieldInsertions(names).length, 4096);
  assert.deepEqual(api.buildAutoTypeCustomFieldInsertions([...names, "overflow"]), []);
});

test("custom catalog admits one MiB of unique names and suppresses the entire catalog above it", () => {
  const names = Array.from(
    { length: 256 },
    (_, index) => String(index).padStart(4, "0") + "é".repeat(2046),
  );
  assert.equal(
    names.reduce((sum, name) => sum + Buffer.byteLength(name), 0),
    1048576,
  );
  assert.equal(api.buildAutoTypeCustomFieldInsertions(names).length, 256);
  assert.deepEqual(api.buildAutoTypeCustomFieldInsertions([...names, "x"]), []);
  assert.equal(api.buildAutoTypeCustomFieldInsertions([...names, names[0]]).length, 256);
});

test("final catalog fixes sixteen categories and all eight literal symbols with exact native escapes", () => {
  assert.deepEqual(api.AUTO_TYPE_SEQUENCE_CATEGORIES, [
    "fields",
    "identity",
    "group",
    "localDate",
    "utcDate",
    "urlParts",
    "paths",
    "otp",
    "selection",
    "transforms",
    "keys",
    "function",
    "numpad",
    "characters",
    "literals",
    "timing",
  ]);
  const symbols = ["{", "}", "^", "+", "%", "~", "(", ")"];
  const escapes = ["{{}", "{}}", "{^}", "{+}", "{%}", "{~}", "{(}", "{)}"];
  assert.deepEqual(
    api.AUTO_TYPE_SEQUENCE_INSERTIONS.filter((item) => item.category === "literals").map((item) => [
      item.id,
      item.sequence,
      item.parameterKind,
    ]),
    symbols.map((symbol, index) => [symbol, escapes[index], "none"]),
  );
  const fixed = api.AUTO_TYPE_SEQUENCE_INSERTIONS;
  assert.equal(fixed.length, 157);
  assert.equal(new Set(fixed.map((item) => item.id)).size, fixed.length);
  assert.equal(fixed.filter((item) => item.parameterKind === "repeat").length, 100);
  assert.equal(fixed.filter((item) => item.parameterKind === "none").length, 55);
  assert.deepEqual(
    fixed.filter((item) => item.category === "transforms"),
    [
      {
        id: "T-CONV",
        category: "transforms",
        parameterKind: "none",
        sequence: "{T-CONV:/{USERNAME}/u/}",
      },
    ],
  );
});

test("CLEARFIELD and both modern PICKCHARS examples are exact parameterless fixed tokens", () => {
  assert.deepEqual(
    api.AUTO_TYPE_SEQUENCE_INSERTIONS.filter((item) => item.category === "selection").map(
      (item) => item.id,
    ),
    ["PICKCHARS", "PICKCHARS:Password:C=3"],
  );
  for (const id of [
    "CLEARFIELD",
    "PICKCHARS",
    "PICKCHARS:Password:C=3",
    "{",
    "}",
    "^",
    "+",
    "%",
    "~",
    "(",
    ")",
  ]) {
    const item = api.AUTO_TYPE_SEQUENCE_INSERTIONS.find((candidate) => candidate.id === id);
    assert.equal(item.parameterKind, "none");
    assert.equal(api.buildAutoTypeSequenceInsertion(id), item.sequence);
    for (const parameter of [null, 0, 1, -1, 4096, 0.5, "1", NaN, Infinity]) {
      assert.throws(
        () => api.buildAutoTypeSequenceInsertion(id, parameter),
        /AUTOTYPE_SEQUENCE_PARAMETER_INVALID/,
      );
    }
    for (let mask = 1; mask < 8; mask++)
      assert.throws(
        () => api.buildAutoTypeSequenceInsertion(id, undefined, mask),
        /AUTOTYPE_SEQUENCE_PARAMETER_INVALID/,
      );
  }
  for (const id of ["clearfield", "CLEARFIELD 1", "PICKCHARS:Password:C=2", "S:PIN"]) {
    assert.throws(
      () => api.buildAutoTypeSequenceInsertion(id),
      /AUTOTYPE_SEQUENCE_PARAMETER_INVALID/,
    );
  }
});

test("all new fixed and approved custom literals preserve actual scalar selection and byte bounds", () => {
  const tokens = [
    ...api.AUTO_TYPE_SEQUENCE_INSERTIONS.filter(
      (item) =>
        item.category === "literals" || item.category === "selection" || item.id === "CLEARFIELD",
    ),
    ...api.buildAutoTypeCustomFieldInsertions(["PIN", "账户😀:value"]),
  ];
  for (const token of tokens) {
    assert.deepEqual(api.insertAutoTypeSequence("A😀中B", token.sequence, 1, 3), {
      value: "A" + token.sequence + "中B",
      caret: 1 + token.sequence.length,
    });
    assert.throws(
      () => api.insertAutoTypeSequence("A😀B", token.sequence, 2, 2),
      /AUTOTYPE_SEQUENCE_EDIT_INVALID/,
    );
    const bytes = Buffer.byteLength(token.sequence);
    const sequence = "x".repeat(65536 - bytes);
    assert.equal(
      Buffer.byteLength(api.insertAutoTypeSequence(sequence, token.sequence, 0, 0).value),
      65536,
    );
    assert.throws(
      () => api.insertAutoTypeSequence(sequence + "x", token.sequence, 0, 0),
      /AUTOTYPE_SEQUENCE_EDIT_INVALID/,
    );
  }
});
