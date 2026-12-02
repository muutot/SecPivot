import test from "node:test";
import assert from "node:assert/strict";
import { register } from "node:module";
register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const { parseTagConditions, tagConditionNames } =
  await import("../src/lib/utils/tag-conditions.ts");
const { parseEditableTags, editableTagDisplay } = await import("../src/lib/utils/editable-tags.ts");
const { advancedSearchInputError, matchesAdvancedSearch } =
  await import("../src/lib/utils/entry-search.ts");

test("exact tag parser preserves literal quotes, separators, hyphens and nonASCII spaces", () => {
  const cases = [
    ["", []],
    [" \t\r\n,;，", []],
    ['"two words" alpha,β;中，last', ["two words", "alpha", "β", "中", "last"]],
    ['ab" c"d "open end', ["ab cd", "open end"]],
    ['"a,b;c\t，d" -tag back\\slash', ["a,b;c\t，d", "-tag", "back\\slash"]],
    ['"" "" alpha alpha', ["alpha", "alpha"]],
    ["a\u00a0b a\u0085b", ["a\u00a0b", "a\u0085b"]],
    ['"😀,space tag"', ["😀,space tag"]],
  ];
  for (const [input, expected] of cases)
    assert.deepEqual(parseTagConditions(input), expected, input);
});

test("tag condition admission owns exact 128 and 4096 UTF16 boundaries", () => {
  assert.equal(parseTagConditions(Array(128).fill("a").join(" ")).length, 128);
  assert.equal(parseTagConditions(Array(129).fill("a").join(" ")), null);
  assert.deepEqual(parseTagConditions("a".repeat(4096)), ["a".repeat(4096)]);
  assert.equal(parseTagConditions("a".repeat(4097)), null);
  assert.deepEqual(parseTagConditions("😀".repeat(2048)), ["😀".repeat(2048)]);
  assert.equal(parseTagConditions("😀".repeat(2048) + "a"), null);
  assert.equal(parseTagConditions("a\0b"), null);
});

test("native own-tag arrays are authoritative including empty hints and literal boundaries", () => {
  assert.deepEqual(tagConditionNames({ tagNames: [], tags: "stale,display" }), []);
  assert.deepEqual(
    tagConditionNames({ tagNames: ["two words", "a,b", "", "Case", "Case", 1], tags: "stale" }),
    ["two words", "a,b", "", "Case", "Case"],
  );
  assert.deepEqual(tagConditionNames({ tags: "two words; duplicate，duplicate\t last" }), [
    "two words",
    "duplicate",
    "duplicate",
    "last",
  ]);
});

const entry = (extra = {}) => ({
  uuid: "tag-entry",
  title: "keyword",
  tags: "stale",
  tagNames: ["two words", "a,b", "Case", "-tag", "back\\slash", "a\u00a0b"],
  ...extra,
});
const query = (tags, extra = {}) => ({
  text: "",
  field: "all",
  regex: false,
  exclude: false,
  tags,
  ...extra,
});

test("required tags use AND ordinal own-tag equality independently of keyword search modes", () => {
  for (const extra of [
    {},
    { caseSensitive: false },
    { caseSensitive: true },
    { matchAllTerms: true },
    { regex: true },
  ]) {
    assert.equal(
      matchesAdvancedSearch(
        entry(),
        query('"two words" "a,b" Case -tag back\\slash "a\u00a0b"', extra),
      ),
      true,
    );
    for (const missing of ["two", "words", "case", "stale", "ancestor", "historical"]) {
      assert.equal(
        matchesAdvancedSearch(entry(), query(missing, extra), {
          groupTags: ["ancestor", "historical"],
        }),
        false,
        missing,
      );
    }
  }
  assert.equal(matchesAdvancedSearch(entry({ tagNames: [] }), query("stale")), false);
  assert.equal(matchesAdvancedSearch(entry(), query("Case Case")), true);
  assert.equal(matchesAdvancedSearch(entry(), query("Case missing", { exclude: true })), false);
  assert.equal(
    matchesAdvancedSearch(entry(), query("Case", { text: "missing", exclude: true })),
    true,
  );
});

test("invalid required tags fail closed under inversion and are classified before Apply", () => {
  for (const tags of ["a\0b", "a".repeat(4097), Array(129).fill("a").join(" ")]) {
    for (const exclude of [false, true]) {
      const q = query(tags, { exclude, regex: true });
      assert.equal(
        advancedSearchInputError(q),
        tags.includes("\0") || tags.length > 4096 ? "limit" : "tags",
      );
      assert.equal(matchesAdvancedSearch(entry(), q), false);
    }
  }
});

test("editable tags preserve duplicate order and interior spaces with four delimiter conveniences", () => {
  assert.deepEqual(parseEditableTags(" two words ;Case,Case\t中， last "), [
    "two words",
    "Case",
    "Case",
    "中",
    "last",
  ]);
  assert.deepEqual(parseEditableTags("a\u00a0b, \t;，"), ["a\u00a0b"]);
  assert.equal(editableTagDisplay(undefined), undefined);
  assert.equal(editableTagDisplay(""), undefined);
  assert.equal(editableTagDisplay(" ;,\t， "), undefined);
  assert.equal(editableTagDisplay("first;first\t second"), "first, first, second");
});
