import assert from "node:assert/strict";
import { register } from "node:module";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const api = await import("../src/lib/utils/group-properties.ts");
const uuid = "12345678-1234-1234-1234-123456789abc";
const ancestor = "01234567-89ab-cdef-0123-456789abcdef";
const parent = "fedcba98-7654-3210-fedc-ba9876543210";
const source = (inheritedTags = []) => ({
  uuid,
  name: "own",
  notes: null,
  tags: [],
  inheritedTags,
  searchingSetting: null,
  expiryEnabled: null,
  expiry: null,
  autoTypeSetting: null,
  autoTypeSequence: null,
  searchingInherited: true,
  autoTypeInherited: true,
  autoTypeInheritedSequence: "",
  iconIndex: null,
  customIcon: null,
  customData: [],
});
test("UUID representations preserve all sixteen bytes in network order", () => {
  for (const value of [
    uuid,
    ancestor,
    parent,
    "00000000-0000-0000-0000-000000000000",
    "ffffffff-ffff-ffff-ffff-ffffffffffff",
  ]) {
    const hex = value.replaceAll("-", "").toUpperCase();
    assert.deepEqual(api.groupPropertyUuidRepresentations(value), {
      hex,
      base64: Buffer.from(hex, "hex").toString("base64"),
    });
    assert.deepEqual(
      api.groupPropertyUuidRepresentations(value.toUpperCase()),
      api.groupPropertyUuidRepresentations(value),
    );
  }
  for (const value of [
    "root",
    uuid + "x",
    uuid.replaceAll("-", ""),
    " " + uuid,
    uuid.replace("1", "g"),
  ])
    assert.throws(() => api.groupPropertyUuidRepresentations(value), /GROUP_PROPERTIES_INVALID/);
});
test("inherited sources keep raw root-to-parent order, duplicate tags and exact text independently", () => {
  const tags = [
    { uuid: ancestor, name: "same", tags: ["", "  ", "a;b", "a,b", "\n", "dup", "dup"] },
    { uuid: parent, name: "same", tags: ["last"] },
  ];
  const copied = api.copyGroupPropertyValues(source(tags));
  assert.deepEqual(copied.inheritedTags, tags);
  tags[0].tags[0] = "changed";
  tags[1].name = "changed";
  assert.equal(copied.inheritedTags[0].tags[0], "");
  assert.equal(copied.inheritedTags[1].name, "same");
});
test("inherited DTO refuses malformed source identity and sparse, unknown or empty source structures", () => {
  const valid = { uuid: ancestor, name: "", tags: [""] };
  const invalid = (value) =>
    assert.throws(() => api.copyGroupPropertyValues(source(value)), /GROUP_PROPERTIES_INVALID/);
  for (const tags of [
    null,
    Array(1),
    [null],
    [{ ...valid, extra: 1 }],
    [{ ...valid, uuid }],
    [{ ...valid, uuid: uuid.toUpperCase() }],
    [{ ...valid, uuid: "root" }],
    [valid, { ...valid, uuid: ancestor.toUpperCase() }],
    [{ ...valid, tags: [] }],
    [{ ...valid, tags: Array(1) }],
    [{ ...valid, tags: ["\0"] }],
    [{ ...valid, name: "\0" }],
    [{ uuid: ancestor, tags: ["a"] }],
    [{ uuid: ancestor, name: "a" }],
  ])
    invalid(tags);
});
test("inherited tag count and UTF8 aggregate limits admit exact boundaries and refuse excess", () => {
  const valid = { uuid: ancestor, name: "", tags: Array(4096).fill("") };
  assert.equal(api.copyGroupPropertyValues(source([valid])).inheritedTags[0].tags.length, 4096);
  assert.throws(
    () => api.copyGroupPropertyValues(source([{ ...valid, tags: Array(4097).fill("") }])),
    /GROUP_PROPERTIES_INVALID/,
  );
  assert.throws(
    () =>
      api.copyGroupPropertyValues(
        source([{ uuid: ancestor, name: "中".repeat(1366), tags: ["a"] }]),
      ),
    /GROUP_PROPERTIES_INVALID/,
  );
  const tags = Array(256).fill("x".repeat(4096));
  tags[0] = tags[0].slice(36);
  assert.equal(
    api.copyGroupPropertyValues(source([{ uuid: ancestor, name: "", tags }])).inheritedTags[0].tags
      .length,
    256,
  );
  tags[0] += "x";
  assert.throws(
    () => api.copyGroupPropertyValues(source([{ uuid: ancestor, name: "", tags }])),
    /GROUP_PROPERTIES_INVALID/,
  );
});
const component = readFileSync("src/lib/components/GroupInheritedTags.svelte", "utf8");
const tree = ts.createSourceFile(
  "viewer.ts",
  component.match(/<script lang="ts">([^]*?)<\/script>/)[1],
  ts.ScriptTarget.Latest,
  true,
);
const functions = tree.statements
  .filter(ts.isFunctionDeclaration)
  .map((n) => n.getText(tree))
  .join("\n");
const code = ts.transpileModule(functions, {
  compilerOptions: { target: ts.ScriptTarget.ES2022 },
}).outputText;
test("actual inherited viewer handlers select exact source and tag and reject stale callbacks", () => {
  const original = [
    { uuid: ancestor, name: "duplicate", tags: ["", "dup", "dup"] },
    { uuid: parent, name: "duplicate", tags: ["last"] },
  ];
  const c = { original, disabled: false, sourceUuid: null, tagIndex: 0 };
  Object.defineProperty(c, "activeSource", {
    get: () => original.find((s) => s.uuid === c.sourceUuid) ?? original[0],
  });
  runInNewContext(code, c);
  c.selectTag(original[0], 2);
  assert.equal(c.tagIndex, 2);
  c.selectSource(parent);
  assert.equal(c.sourceUuid, parent);
  assert.equal(c.tagIndex, 0);
  for (const [s, i] of [
    [original[0], 2],
    [{ ...original[1] }, 0],
    [original[1], -1],
    [original[1], 1],
    [original[1], 0.5],
  ]) {
    c.selectTag(s, i);
    assert.equal(c.tagIndex, 0);
  }
  c.selectSource("forged");
  assert.equal(c.sourceUuid, parent);
  c.disabled = true;
  c.selectSource(ancestor);
  assert.equal(c.sourceUuid, parent);
  assert.deepEqual(original[0].tags, ["", "dup", "dup"]);
  assert.equal(c.preview("", "Empty"), "Empty");
  assert.equal(c.preview("  ", "Empty"), "  ");
});
