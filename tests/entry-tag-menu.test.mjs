import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const {
  buildEntryTagMenuModel,
  entryTagAction,
  resolveEntryTagAction,
  parseNewEntryTags,
  canAddLiteralTag,
} = await import("../src/lib/utils/entry-tag-menu.ts");
const entry = (uuid, tags = [], extra = {}) => ({ uuid, tagNames: tags, ...extra });
const views = (names) => names.map((name) => ({ name, count: 0 }));

test("selected own-tag union/intersection ignores inheritance/history and duplicate IDs/names", () => {
  const all = views(["common", "one", "two", "ancestor", "history"]);
  const a = entry("a", ["common", "one", "one"], {
    inheritedTagNames: ["ancestor"],
    history: [{ tagNames: ["history"] }],
  });
  const b = entry("b", ["common", "two"]),
    model = buildEntryTagMenuModel(all, [a, a, b]);
  assert.deepEqual([...model.ownedByAll], ["common"]);
  assert.deepEqual([...model.ownedBySome], ["common", "one", "two"]);
  assert.equal(resolveEntryTagAction(model, entryTagAction("add", "common")), null);
  assert.equal(resolveEntryTagAction(model, entryTagAction("add", "ancestor")).name, "ancestor");
  assert.equal(resolveEntryTagAction(model, entryTagAction("remove", "ancestor")), null);
});

test("literal removals retain malformed names while unsafe additions are refused", () => {
  for (const name of ["a,b", "a;b", "a\tb", " edge ", "contains\0nul"]) {
    const model = buildEntryTagMenuModel(views([name]), [entry("a", [name])]);
    assert.equal(resolveEntryTagAction(model, entryTagAction("remove", name)).name, name);
    assert.equal(resolveEntryTagAction(model, entryTagAction("add", name)), null);
    assert.equal(canAddLiteralTag(name), false);
  }
  for (const name of ["two words", 'quote"tag', "項目😀", "a\\b", "Case", "case"]) {
    const model = buildEntryTagMenuModel(views([name]), [entry("a")]);
    assert.equal(resolveEntryTagAction(model, entryTagAction("add", name)).name, name);
  }
});

test("native empty hints suppress legacy display and exact actions reject stale or forged labels", () => {
  const model = buildEntryTagMenuModel(views(["a", "b"]), [
    entry("a", [], { tags: "a" }),
    { uuid: "b", tags: "b" },
  ]);
  assert.equal(model.ownedBySome.has("a"), false);
  assert.equal(model.ownedBySome.has("b"), true);
  for (const id of [
    "bad",
    "entry-tag-add:bad",
    "entry-tag-add:[]",
    entryTagAction("remove", "a"),
    entryTagAction("add", "missing"),
  ])
    assert.equal(resolveEntryTagAction(model, id), null);
  assert.equal(resolveEntryTagAction(null, entryTagAction("add", "a")), null);
});

test("selection/list/name/total-unit budgets reject whole menu ownership models", () => {
  const tags = views(["same"]);
  for (const entries of [
    [],
    Array(10001).fill(entry("a")),
    [entry("a", Array(4097).fill("same"))],
    [entry("a", ["x".repeat(4097)])],
    [entry("a", Array(257).fill("x".repeat(4096)))],
    [{ uuid: "a", tags: "x".repeat(1048577) }],
  ])
    assert.equal(buildEntryTagMenuModel(tags, entries), null);
  assert.equal(
    buildEntryTagMenuModel(views(Array.from({ length: 513 }, (_, i) => `tag${i}`)), [entry("a")]),
    null,
  );
  assert.equal(buildEntryTagMenuModel(null, [entry("a")]), null);
});

test("New Tag splits explicit separators and preserves exact duplicate/case/order semantics", () => {
  assert.deepEqual(parseNewEntryTags("  two words ;Case,case\t項目😀，Case  "), [
    "two words",
    "Case",
    "case",
    "項目😀",
  ]);
  assert.deepEqual(parseNewEntryTags('quote"tag\\literal'), ['quote"tag\\literal']);
  assert.equal(parseNewEntryTags("x".repeat(4097)), null);
  assert.equal(parseNewEntryTags("x".repeat(4096))[0].length, 4096);
  for (const value of ["", " ,;\t， ", "a\0b", "a\rb", "a\nb"])
    assert.equal(parseNewEntryTags(value), null);
  assert.equal(parseNewEntryTags(Array.from({ length: 129 }, (_, i) => `t${i}`).join(",")), null);
  assert.equal(
    parseNewEntryTags(Array.from({ length: 128 }, (_, i) => `t${i}`).join(",")).length,
    128,
  );
});
