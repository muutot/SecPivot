import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const api = await import("../src/lib/utils/autotype-sequence.ts");
const { copyAutoTypeSequenceSuggestions } =
  await import("../src/lib/utils/autotype-sequence-suggestions.ts");
const uuid = "12345678-1234-1234-1234-123456789abc";
const defaults = ["{USERNAME}{TAB}{PASSWORD}{ENTER}", "{PASSWORD}"];
const response = (change = {}) => ({
  revision: 7,
  groupUuid: uuid,
  groupSequence: defaults[0],
  sequences: [...defaults],
  ...change,
});

test("literal admission counts UTF8 and refuses NUL and split scalar encodings", () => {
  for (const value of [
    "",
    " \t\n ",
    "{HMACOTP}",
    "a".repeat(65536),
    "é".repeat(32768),
    "🙂".repeat(16384),
  ])
    assert(api.isAutoTypeSequenceLiteral(value));
  for (const value of [
    null,
    1,
    "\0",
    "\ud800",
    "\udc00",
    "\ud800a",
    "a".repeat(65537),
    "é".repeat(32769),
    "🙂".repeat(16385),
  ])
    assert(!api.isAutoTypeSequenceLiteral(value));
});
test("selection insertion preserves raw text and UTF16 caret after scalar replacement", () => {
  assert.deepEqual(api.insertAutoTypeSequence("A🙂中B", "{TAB 3}", 1, 3), {
    value: "A{TAB 3}中B",
    caret: 8,
  });
  assert.deepEqual(api.insertAutoTypeSequence(" A\n", "🙂", 3, 3), { value: " A\n🙂", caret: 5 });
  assert.deepEqual(api.insertAutoTypeSequence("abc", "", 0, 3), { value: "", caret: 0 });
  for (const [start, end] of [
    [2, 2],
    [1, 2],
    [2, 3],
    [-1, 1],
    [3, 1],
    [0, 6],
    [NaN, 1],
    [0, 1.5],
    [Infinity, Infinity],
  ])
    assert.throws(
      () => api.insertAutoTypeSequence("A🙂中B", "x", start, end),
      /AUTOTYPE_SEQUENCE_EDIT_INVALID/,
    );
  assert.throws(
    () => api.insertAutoTypeSequence("x".repeat(65536), "y", 0, 0),
    /AUTOTYPE_SEQUENCE_EDIT_INVALID/,
  );
  assert.equal(api.insertAutoTypeSequence("x".repeat(65536), "y", 0, 1).value.length, 65536);
});
const values = {
  fields: ["TITLE", "USERNAME", "PASSWORD", "URL", "NOTES"],
  identity: ["UUID"],
  group: ["GROUP", "GROUP_PATH", "GROUP_NOTES"],
  localDate: ["DT_YEAR", "DT_MONTH", "DT_DAY", "DT_HOUR", "DT_MINUTE", "DT_SECOND", "DT_SIMPLE"],
  utcDate: [
    "DT_UTC_YEAR",
    "DT_UTC_MONTH",
    "DT_UTC_DAY",
    "DT_UTC_HOUR",
    "DT_UTC_MINUTE",
    "DT_UTC_SECOND",
    "DT_UTC_SIMPLE",
  ],
  urlParts: [
    "URL:RMVSCM",
    "URL:SCM",
    "URL:HOST",
    "URL:PORT",
    "URL:PATH",
    "URL:QUERY",
    "URL:USERINFO",
    "URL:USERNAME",
    "URL:PASSWORD",
  ],
  paths: [
    "DB_PATH",
    "DB_DIR",
    "DB_NAME",
    "DB_BASENAME",
    "DB_EXT",
    "DOCDIR",
    "APPDIR",
    "ENV_DIRSEP",
    "ENV_PROGRAMFILES_X86",
  ],
  otp: ["TIMEOTP", "HMACOTP"],
};
test("all eight value groups retain exactly 43 fixed values in the final sixteen-category order", () => {
  assert.deepEqual(api.AUTO_TYPE_SEQUENCE_CATEGORIES, [
    ...Object.keys(values),
    "selection",
    "transforms",
    "keys",
    "function",
    "numpad",
    "characters",
    "literals",
    "timing",
  ]);
  const tokens = api.AUTO_TYPE_SEQUENCE_INSERTIONS;
  assert.equal(new Set(tokens.map((t) => t.id)).size, tokens.length);
  const valueTokens = tokens.filter((t) => Object.hasOwn(values, t.category));
  assert.equal(valueTokens.filter((t) => t.parameterKind === "none").length, 43);
  assert.equal(tokens.filter((t) => t.parameterKind === "none").length, 55);
  assert.deepEqual(
    tokens
      .filter((t) => t.parameterKind === "none" && !Object.hasOwn(values, t.category))
      .map((t) => t.id),
    [
      "PICKCHARS",
      "PICKCHARS:Password:C=3",
      "T-CONV",
      "CLEARFIELD",
      "{",
      "}",
      "^",
      "+",
      "%",
      "~",
      "(",
      ")",
    ],
  );
  for (const [category, names] of Object.entries(values)) {
    assert.deepEqual(
      tokens.filter((t) => t.category === category).map((t) => t.id),
      names,
    );
    for (const name of names) {
      const token = tokens.find((t) => t.id === name);
      assert.equal(token.sequence, `{${name}}`);
      assert.equal(token.parameterKind, "none");
      assert.equal(api.buildAutoTypeSequenceInsertion(name), `{${name}}`);
      assert.throws(
        () => api.buildAutoTypeSequenceInsertion(name, 0),
        /AUTOTYPE_SEQUENCE_PARAMETER_INVALID/,
      );
    }
  }
});
test("all fixed keys build exact default, zero and bounded repetition tokens", () => {
  const tokens = api.AUTO_TYPE_SEQUENCE_INSERTIONS.filter((t) => t.parameterKind === "repeat");
  assert.equal(tokens.length, 100);
  for (const token of tokens) {
    for (const count of [undefined, 1])
      assert.equal(api.buildAutoTypeSequenceInsertion(token.id, count), `{${token.id}}`);
    for (const count of [0, 2, 4096])
      assert.equal(api.buildAutoTypeSequenceInsertion(token.id, count), `{${token.id} ${count}}`);
    for (const count of [-1, 4097, 1.1, NaN, Infinity, "2", null, 9007199254740992])
      assert.throws(
        () => api.buildAutoTypeSequenceInsertion(token.id, count),
        /AUTOTYPE_SEQUENCE_PARAMETER_INVALID/,
      );
  }
});

test("every repeat token builds all eight exact modifier masks while value and timing commands refuse them", () => {
  assert.deepEqual(
    api.AUTO_TYPE_SEQUENCE_MODIFIERS.map((m) => [m.id, m.flag]),
    [
      ["control", 2],
      ["alt", 4],
      ["shift", 1],
    ],
  );
  const characters = api.AUTO_TYPE_SEQUENCE_INSERTIONS.filter((t) => t.category === "characters");
  assert.deepEqual(
    characters.map((t) => t.id),
    [..."abcdefghijklmnopqrstuvwxyz0123456789"],
  );
  for (const token of api.AUTO_TYPE_SEQUENCE_INSERTIONS)
    for (let mask = 0; mask < 8; mask++) {
      if (token.parameterKind !== "repeat" && mask) {
        assert.throws(
          () => api.buildAutoTypeSequenceInsertion(token.id, undefined, mask),
          /AUTOTYPE_SEQUENCE_PARAMETER_INVALID/,
        );
      } else {
        const prefix = `${mask & 2 ? "^" : ""}${mask & 4 ? "%" : ""}${mask & 1 ? "+" : ""}`;
        const expected =
          token.parameterKind === "repeat" ? prefix + `{${token.id} 2}` : token.sequence;
        assert.equal(
          api.buildAutoTypeSequenceInsertion(
            token.id,
            token.parameterKind === "repeat" ? 2 : undefined,
            mask,
          ),
          expected,
        );
      }
    }
  for (const mask of [-1, 8, 1.5, null, "2", NaN, Infinity])
    assert.throws(
      () => api.buildAutoTypeSequenceInsertion("TAB", 1, mask),
      /AUTOTYPE_SEQUENCE_PARAMETER_INVALID/,
    );
});
test("delay builder retains both command spellings and exact signed-i32 maximum", () => {
  for (const [id, value, prefix] of [
    ["DELAY 1000", 1000, "DELAY "],
    ["DELAY=200", 200, "DELAY="],
  ]) {
    assert.equal(api.buildAutoTypeSequenceInsertion(id), `{${prefix}${value}}`);
    for (const parameter of [0, 1, 2147483647])
      assert.equal(api.buildAutoTypeSequenceInsertion(id, parameter), `{${prefix}${parameter}}`);
    for (const parameter of [-1, 2147483648, 0.5, "1000", null, NaN])
      assert.throws(
        () => api.buildAutoTypeSequenceInsertion(id, parameter),
        /AUTOTYPE_SEQUENCE_PARAMETER_INVALID/,
      );
  }
  for (const id of [
    "tab",
    " TAB",
    "TAB ",
    "TAB 2",
    "DELAY",
    "DELAY=1",
    "VKEY 9",
    "HMACOTP 1",
    "S:Password",
  ])
    assert.throws(
      () => api.buildAutoTypeSequenceInsertion(id),
      /AUTOTYPE_SEQUENCE_PARAMETER_INVALID/,
    );
});
test("suggestion DTO copies exact case, spaces, order and independent array", () => {
  const source = response({
    groupSequence: " \t ",
    sequences: [...defaults, " \t ", "A", "a", "{HMACOTP}"],
  });
  const copied = copyAutoTypeSequenceSuggestions(source);
  assert.deepEqual(copied, source);
  source.sequences[2] = "changed";
  assert.equal(copied.sequences[2], " \t ");
  assert.equal(
    copyAutoTypeSequenceSuggestions(response({ groupUuid: uuid.toUpperCase() })).groupUuid,
    uuid.toUpperCase(),
  );
});
test("suggestion DTO rejects missing, unknown, sparse, duplicate and nonliteral values as a whole", () => {
  const invalid = (value) =>
    assert.throws(
      () => copyAutoTypeSequenceSuggestions(value),
      /AUTOTYPE_SEQUENCE_SUGGESTIONS_INVALID/,
    );
  for (const key of Object.keys(response())) {
    const value = response();
    delete value[key];
    invalid(value);
  }
  for (const value of [
    null,
    [],
    response({ extra: 1 }),
    response({ revision: -1 }),
    response({ revision: 0.5 }),
    response({ groupUuid: "root" }),
    response({ groupSequence: "not-in-list" }),
    response({ sequences: [...defaults, defaults[0]] }),
    response({ sequences: [...defaults, ""] }),
    response({ sequences: [...defaults, "\0"] }),
    response({ sequences: [...defaults, "\ud800"] }),
    response({ sequences: Array(3) }),
    response({ sequences: [defaults[0]] }),
  ])
    invalid(value);
});
test("suggestion DTO accepts exact unique count and byte budgets and refuses excess", () => {
  const sequences = [...defaults, ...Array.from({ length: 4094 }, (_, i) => String(i))];
  assert.equal(copyAutoTypeSequenceSuggestions(response({ sequences })).sequences.length, 4096);
  assert.throws(
    () => copyAutoTypeSequenceSuggestions(response({ sequences: [...sequences, "extra"] })),
    /AUTOTYPE_SEQUENCE_SUGGESTIONS_INVALID/,
  );
  const big = [
    ...defaults,
    ...Array.from({ length: 16 }, (_, i) => `${String(i).padStart(2, "0")}${"x".repeat(65534)}`),
  ];
  const defaultBytes = defaults.reduce((n, v) => n + Buffer.byteLength(v), 0);
  big[2] = big[2].slice(0, 65536 - defaultBytes);
  assert.equal(
    big.reduce((n, v) => n + Buffer.byteLength(v), 0),
    1048576,
  );
  assert.equal(copyAutoTypeSequenceSuggestions(response({ sequences: big })).sequences.length, 18);
  big[2] += "x";
  assert.throws(
    () => copyAutoTypeSequenceSuggestions(response({ sequences: big })),
    /AUTOTYPE_SEQUENCE_SUGGESTIONS_INVALID/,
  );
});
