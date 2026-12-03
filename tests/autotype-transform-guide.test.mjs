import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const api = await import("../src/lib/utils/autotype-sequence.ts");

function parameters(literal) {
  assert(literal.startsWith("{T-CONV:") && literal.endsWith("}"));
  const body = literal.slice(8, -1),
    separator = [...body][0];
  const parts = body.split(separator);
  assert.deepEqual([parts[0], parts[3], parts.length], ["", "", 4]);
  return { separator, source: parts[1], mode: parts[2] };
}

test("transform guide exposes exactly eight names-only modes and a parameterless fixed token", () => {
  assert.deepEqual(
    api.AUTO_TYPE_SEQUENCE_TEXT_TRANSFORMS.map((m) => m.id),
    ["u", "l", "base64", "base64-dec", "hex", "hex-dec", "uri", "uri-dec"],
  );
  assert.equal(api.buildAutoTypeSequenceInsertion("T-CONV"), "{T-CONV:/{USERNAME}/u/}");
  for (const [parameter, mask] of [
    [1, 0],
    [undefined, 1],
    [undefined, 7],
  ]) {
    assert.throws(() => api.buildAutoTypeSequenceInsertion("T-CONV", parameter, mask));
  }
});

test("all standard and exact custom sources independently decode to one placeholder and fixed mode", () => {
  const sources = [
    "TITLE",
    "USERNAME",
    "PASSWORD",
    "URL",
    "NOTES",
    "S: two  words ",
    "S:汉字😀",
    "S:é",
    "S:e\u0301",
    "S:Name:Part",
    "S:/|:;!#@~§¦¬",
  ];
  for (const source of sources)
    for (const { id } of api.AUTO_TYPE_SEQUENCE_TEXT_TRANSFORMS) {
      const literal = api.buildAutoTypeSequenceTransformInsertion(source, id);
      const p = parameters(literal);
      assert.equal(p.source, "{" + source + "}");
      assert.equal(p.mode, id);
      assert.equal([...p.separator].length, 1);
      assert(!p.source.includes(p.separator));
      assert(api.isAutoTypeSequenceLiteral(literal));
    }
});

test("separator fallback and exact UTF8 custom-name bounds preserve configuration without values", () => {
  const name =
    "/|:;!#@~§¦¬" +
    Array.from({ length: 200 }, (_, i) => String.fromCodePoint(0xa1 + i))
      .filter((c) => !/[{}\p{C}\s]/u.test(c))
      .join("");
  const p = parameters(api.buildAutoTypeSequenceTransformInsertion("S:" + name, "hex"));
  assert.equal(p.source, "{S:" + name + "}");
  for (const name of ["a".repeat(4096), "é".repeat(2048), "😀".repeat(1024)]) {
    assert.equal(
      parameters(api.buildAutoTypeSequenceTransformInsertion("S:" + name, "u")).source,
      "{S:" + name + "}",
    );
    assert.throws(
      () => api.buildAutoTypeSequenceTransformInsertion("S:" + name + "x", "u"),
      /AUTOTYPE_SEQUENCE_TRANSFORM_INVALID/,
    );
  }
});

test("raw commands REF OTP nested transforms malformed scalars names and runtime modes are refused statically", () => {
  const bad = [
    undefined,
    null,
    1,
    {},
    [],
    "",
    "Title",
    "username",
    "TIMEOTP",
    "HMACOTP",
    "REF:P@I:abc",
    "{USERNAME}",
    "T-CONV",
    "S:",
    "S:Title",
    "S:x{TAB}",
    "S:x}",
    "S:x\0",
    "S:x\n",
    "S:x\ud800",
    "S:x\u007f",
  ];
  for (const value of bad)
    assert.throws(() => api.buildAutoTypeSequenceTransformInsertion(value, "u"), {
      message: "AUTOTYPE_SEQUENCE_TRANSFORM_INVALID",
    });
  for (const mode of [undefined, null, {}, 1, "", "U", "upper", "Raw", "cmd", "uri/hex", "u\0"]) {
    assert.throws(() => api.buildAutoTypeSequenceTransformInsertion("USERNAME", mode), {
      message: "AUTOTYPE_SEQUENCE_TRANSFORM_INVALID",
    });
  }
});
