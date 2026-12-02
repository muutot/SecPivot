import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const { buildTagViewIndex, sortedTagViews, tagViewAction, findTagViewAction, TAG_VIEW_LIMITS } =
  await import("../src/lib/utils/tag-views.ts");
const entry = (uuid, tags = [], extra = {}) => ({ uuid, tagNames: tags, ...extra });
const group = (uuid, tags = [], entries = [], children = []) => ({
  uuid,
  name: uuid,
  tagNames: tags,
  entries,
  children,
});
const counts = (index) => Object.fromEntries(index.tags.map((tag) => [tag.name, tag.count]));

test("exact tag views include ancestor/group names, zero counts, recycle and disabled/expired entries", () => {
  const a = entry("a", ["same", "own", "own"], {
    expired: true,
    history: [{ tagNames: ["history-only"] }],
  });
  const b = entry("b", [], { tags: "ignored display" });
  const root = group(
    "root",
    ["root", "same"],
    [],
    [
      group("disabled", ["same", "child"], [a], []),
      group("recycle", [], [b], []),
      group("empty", ["zero"], [], []),
    ],
  );
  root.children[0].enableSearching = false;
  const before = JSON.stringify(root),
    index = buildTagViewIndex(root);
  assert.deepEqual(counts(index), { root: 2, same: 2, child: 1, own: 1, zero: 0 });
  assert.deepEqual([...index.entryIds.get("same")], ["a", "b"]);
  assert.equal(index.entryIds.has("history-only"), false);
  assert.equal(index.entryIds.has("ignored display"), false);
  assert.equal(JSON.stringify(root), before);
});

test("native literal names remain exact while legacy display parsing retains interior spaces", () => {
  const names = ["Case", "case", "two words", "a,b", "a; b", " x ", "a\tb", "項目😀", ""];
  const root = group(
    "root",
    [],
    [entry("native", names), { uuid: "legacy", tags: "two words;Case\told，tag" }],
  );
  const index = buildTagViewIndex(root);
  for (const name of names.filter(Boolean)) assert(index.entryIds.get(name).has("native"), name);
  assert.deepEqual([...index.entryIds.get("two words")], ["native", "legacy"]);
  assert.equal(index.entryIds.get("case").has("legacy"), false);
  assert.equal(index.entryIds.has(""), false);
  assert.equal(index.entryIds.has("two"), false);
});

test("tag view list/name/distinct/total-unit refusal never returns a partial index", () => {
  for (const tags of [
    Array.from({ length: TAG_VIEW_LIMITS.tags + 1 }, (_, i) => `tag${i}`),
    Array(TAG_VIEW_LIMITS.tagsPerList + 1).fill("same"),
    ["x".repeat(TAG_VIEW_LIMITS.tagUnits + 1)],
    Array(257).fill("x".repeat(4096)),
  ])
    assert.equal(
      buildTagViewIndex(group("root", ["retained-before-refusal"], [entry("a", tags)])),
      null,
    );
  const legacy = { uuid: "legacy", tags: "x".repeat(TAG_VIEW_LIMITS.totalTagUnits + 1) };
  assert.equal(buildTagViewIndex(group("root", [], [legacy])), null);
});

test("tag views refuse cycles, reused groups and an excessive pending frontier", () => {
  const cyclic = group("cycle");
  cyclic.children.push(cyclic);
  assert.equal(buildTagViewIndex(cyclic), null);
  const child = group("child", ["name"]);
  assert.equal(buildTagViewIndex(group("root", [], [], [child, child])), null);
  assert.equal(
    buildTagViewIndex(group("root", [], [], Array(TAG_VIEW_LIMITS.objects + 1).fill(child))),
    null,
  );
});

test("inherited association budget refuses the complete index rather than truncating counts", () => {
  const tags = Array.from({ length: 512 }, (_, i) => `name${i}`);
  const entries = Array.from({ length: 1954 }, (_, i) => entry(`entry${i}`));
  assert.equal(buildTagViewIndex(group("root", tags, entries)), null);
});

test("cache ownership is the immutable snapshot root, including remembered refusal", () => {
  const root = group("root", ["old"], [entry("a")]),
    initial = buildTagViewIndex(root);
  assert.equal(buildTagViewIndex(root), initial);
  const replacement = group("root", ["new"], [entry("a")]),
    current = buildTagViewIndex(replacement);
  assert.notEqual(current, initial);
  assert.equal(current.entryIds.has("old"), false);
  const refused = group(
    "root",
    Array(513)
      .fill(0)
      .map((_, i) => `tag${i}`),
  );
  assert.equal(buildTagViewIndex(refused), null);
  assert.equal(buildTagViewIndex(refused), null);
});

test("numeric presentation sorting and JSON action identities stay separate from query syntax", () => {
  const names = ["name10", "name2", "name1", 'quoted "tag",semi;\t😀', "a\\b", "case", "Case"];
  const index = buildTagViewIndex(group("root", names));
  const original = index.tags.slice();
  assert.deepEqual(
    sortedTagViews(index.tags, "en")
      .filter((tag) => tag.name.startsWith("name"))
      .map((tag) => tag.name),
    ["name1", "name2", "name10"],
  );
  assert.deepEqual(index.tags, original);
  for (const name of names) assert.equal(findTagViewAction(index, tagViewAction(name)).name, name);
  for (const id of [
    "other",
    "search-tag:bad",
    "search-tag:[]",
    'search-tag:""',
    tagViewAction("missing"),
  ])
    assert.equal(findTagViewAction(index, id), null);
  assert.equal(findTagViewAction(null, tagViewAction(names[0])), null);
});
