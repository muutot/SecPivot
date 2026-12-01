import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register, createRequire } from "node:module";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";
import { runInNewContext } from "node:vm";
import { get } from "svelte/store";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const {
  prepareAdvancedSearch,
  normalizeSearchFieldSelection,
  SEARCH_FIELD_SCOPES,
  DEFAULT_PUBLIC_SEARCH_FIELDS,
  parseAdvancedSearchTerms,
  searchTagNames,
  requiresNativeAdvancedSearch,
  advancedSearchInputError,
} = await import("../src/lib/utils/entry-search.ts");
const { saveSearchProfile } = await import("../src/lib/utils/search-profiles.ts");
const { normalizeSearchOptions, initialSearchQuery, DEFAULT_SEARCH_OPTIONS } =
  await import("../src/lib/utils/advanced-search-options.ts");
const { buildSearchGroupPathIndex, buildSearchGroupTagIndex, buildVaultTreeIndex, collectGroups } =
  await import("../src/lib/utils/tree.ts");
const { resolveDemoGroupSearching } = await import("../src/lib/utils/group-search.ts");
const query = (extra = {}) => ({ text: "", tags: "", ...DEFAULT_SEARCH_OPTIONS, ...extra });
const entry = (extra = {}) => ({
  uuid: "01234567-89ab-cdef-0123-456789abcdef",
  groupUuid: "leaf",
  title: "Alpha",
  username: "Beta",
  url: "https://public.invalid",
  notes: "Gamma",
  tags: "Work,Blue",
  customFields: [{ name: "Public", value: "Delta" }],
  ...extra,
});
const check = (extra, e = entry(), context) =>
  prepareAdvancedSearch(query(extra), 1000).test(e, context);
const bools = Object.keys(DEFAULT_SEARCH_OPTIONS).filter((k) => k !== "field");

test("last search options strictly whitelist switches, finite scopes and fresh caller fallback", () => {
  assert.deepEqual(normalizeSearchOptions({}), DEFAULT_SEARCH_OPTIONS);
  for (const field of SEARCH_FIELD_SCOPES)
    assert.equal(normalizeSearchOptions({ field }).field, field);
  const fallback = normalizeSearchOptions({
    field: "groupName",
    fields: ["title", "groupPath"],
    caseSensitive: true,
    excludeExpired: true,
  });
  for (const value of [undefined, null, [], {}, "yes", 1]) {
    const result = normalizeSearchOptions(value, fallback);
    assert.deepEqual(result, fallback);
    assert.notEqual(result, fallback);
    assert.notEqual(result.fields, fallback.fields);
  }
  for (const key of bools) {
    for (const bad of [undefined, null, "true", 1, 0, [], {}])
      assert.equal(normalizeSearchOptions({ [key]: bad }, { ...fallback, [key]: true })[key], true);
    assert.equal(
      normalizeSearchOptions({ [key]: false }, { ...fallback, [key]: true })[key],
      false,
    );
  }
  const stripped = normalizeSearchOptions({
    ...fallback,
    text: "public query marker",
    tags: "public tags marker",
    password: "nonsecret marker",
    unknown: true,
  });
  assert.deepEqual(
    Object.keys(stripped).sort(),
    [...Object.keys(DEFAULT_SEARCH_OPTIONS), "fields"].sort(),
  );
  assert.equal(JSON.stringify(stripped).includes("marker"), false);
});

test("combined field arrays preserve explicit empty and legacy null without aliasing defaults", () => {
  for (const bad of [undefined, null, "title", 1, {}])
    assert.equal(normalizeSearchFieldSelection(bad), undefined);
  const source = [
    "groupPath",
    "title",
    "groupPath",
    "all",
    "password",
    null,
    3,
    "uuid",
    "groupName",
  ];
  assert.deepEqual(normalizeSearchFieldSelection(source), [
    "groupPath",
    "title",
    "password",
    "uuid",
    "groupName",
  ]);
  const normalized = normalizeSearchFieldSelection(source);
  normalized.push("notes");
  assert.equal(source.includes("notes"), false);
  const fallback = normalizeSearchOptions({ field: "uuid", fields: ["title", "groupPath"] });
  assert.deepEqual(normalizeSearchOptions({ fields: [] }, fallback).fields, []);
  for (const bad of [null, "title", {}])
    assert.equal(Object.hasOwn(normalizeSearchOptions({ fields: bad }, fallback), "fields"), false);
  assert.equal(
    Object.hasOwn(normalizeSearchOptions({ field: "notes" }, fallback), "fields"),
    false,
  );
  const preserved = normalizeSearchOptions({ field: "invalid" }, fallback);
  assert.deepEqual(preserved.fields, ["title", "groupPath"]);
  assert.notEqual(preserved.fields, fallback.fields);
});

test("current query wins without automatic text or tags restoration and always owns its array", () => {
  const saved = normalizeSearchOptions({
    field: "groupPath",
    fields: ["uuid"],
    caseSensitive: true,
  });
  const initial = initialSearchQuery(null, saved);
  assert.equal(initial.text, "");
  assert.equal(initial.tags, "");
  assert.equal(initial.field, "groupPath");
  const current = query({
    text: "current public keyword",
    tags: "current public tag",
    field: "notes",
    fields: ["notes"],
    regex: true,
  });
  const restored = initialSearchQuery(current, saved);
  assert.deepEqual(restored, current);
  assert.notEqual(restored.fields, current.fields);
  assert.equal(restored.caseSensitive, false);
});

test("plain and regex case modes preserve JavaScript Unicode and refuse invalid patterns before inversion", () => {
  assert(check({ text: "alpha" }));
  assert.equal(check({ text: "alpha", caseSensitive: true }), false);
  assert(check({ text: "Alpha", caseSensitive: true }));
  assert(check({ text: "^alpha$", regex: true, field: "title" }));
  assert.equal(check({ text: "^alpha$", regex: true, field: "title", caseSensitive: true }), false);
  assert.equal(check({ text: "[", regex: true }), false);
  assert.equal(check({ text: "[", regex: true, exclude: true }), false);
  assert(check({ text: "", regex: true, exclude: true }));
  assert(check({ text: "alpha", caseSensitive: "true" }));
  for (const [title, text, sensitive, expected] of [
    ["Straße", "STRASSE", false, false],
    ["É", "é", false, true],
    ["é", "e\u0301", false, false],
    ["İ", "i", false, true],
    ["ΟΣ", "ος", false, true],
    ["𐐀", "𐐨", false, true],
    ["👩‍💻", "👩", true, true],
  ])
    assert.equal(
      check({ text, field: "title", caseSensitive: sensitive }, entry({ title })),
      expected,
    );
  assert.equal(
    check({ text: "\\p{L}+", field: "title", regex: true }, entry({ title: "Alpha" })),
    false,
    "existing RegExp has no Unicode flag",
  );
});

test("one captured expiry instant handles exact date, stale flags and contradictory filters", () => {
  const now = Date.parse("2026-12-02T00:00:00.000Z");
  const p = prepareAdvancedSearch(query({ excludeExpired: true }), now),
    expired = prepareAdvancedSearch(query({ onlyExpired: true }), now);
  for (const [expires, flag, want] of [
    [new Date(now - 1).toISOString(), false, true],
    [new Date(now).toISOString(), false, true],
    [new Date(now + 1).toISOString(), true, false],
    ["2026-12-02T08:00:00+08:00", false, true],
    ["invalid", true, true],
    [undefined, true, true],
    ["invalid", false, false],
  ]) {
    const e = entry({ expires, expired: flag });
    assert.equal(expired.test(e), want);
    assert.equal(p.test(e), !want);
  }
  for (const e of [
    entry({ expires: new Date(now - 1).toISOString() }),
    entry({ expires: new Date(now + 1).toISOString() }),
  ])
    assert.equal(
      prepareAdvancedSearch(query({ onlyExpired: true, excludeExpired: true }), now).test(e),
      false,
    );
  const original = Date.now;
  let clock = now;
  try {
    Date.now = () => clock;
    const captured = prepareAdvancedSearch(query({ excludeExpired: true }));
    clock = now + 10000;
    assert(captured.test(entry({ expires: new Date(now + 1).toISOString() })));
  } finally {
    Date.now = original;
  }
  assert(check({ onlyExpired: "true", excludeExpired: "true" }));
});

test("combined scopes OR candidates before one inversion and never cross anchors or phrases", () => {
  const e = entry({
    title: "one",
    notes: "two",
    username: "",
    url: "",
    tags: "",
    customFields: [],
  });
  for (const text of ["one", "two"]) {
    assert(check({ text, fields: ["title", "notes"] }, e));
    assert.equal(check({ text, fields: ["title", "notes"], exclude: true }, e), false);
  }
  assert.equal(check({ text: "one two", fields: ["title", "notes"] }, e), false);
  assert(check({ text: "one two", field: "all" }, e));
  assert(check({ text: "^two$", regex: true, fields: ["title", "notes"] }, e));
  assert.equal(check({ text: "^one two$", regex: true, fields: ["title", "notes"] }, e), false);
  assert.equal(check({ text: "one", field: "title", fields: [] }, e), false);
  assert(check({ text: "one", fields: [], exclude: true }, e));
  assert(check({ text: "", fields: [], exclude: true }, e));
  assert.equal(check({ text: "", fields: [], onlyFavorites: true }, e), false);
  assert.equal(check({ text: "", fields: [], tags: "missing" }, e), false);
  assert.equal(
    check({ text: "", fields: [], requireQualityCheck: true }, entry({ qualityCheck: false })),
    false,
  );
});

test("UUID raw and uppercase compact candidates retain independent anchored regex semantics", () => {
  const raw = entry().uuid,
    compact = raw.replaceAll("-", "").toUpperCase();
  for (const text of [raw, compact])
    assert(check({ text: "^" + text + "$", field: "uuid", regex: true, caseSensitive: true }));
  assert.equal(
    check({
      text: "^" + compact.toLowerCase() + "$",
      field: "uuid",
      regex: true,
      caseSensitive: true,
    }),
    false,
  );
  assert.equal(check({ text: compact, field: "all" }), false);
  assert(check({ text: compact, fields: ["notes", "uuid"] }));
  assert.equal(check({ text: raw + " " + compact, field: "uuid" }), false);
  assert(check({ text: "legacy-id", field: "uuid" }, entry({ uuid: "legacy-id" })));
  assert.equal(check({ text: "LEGACYID", field: "uuid" }, entry({ uuid: "legacy-id" })), false);
});

test("quoted and negative parser preserves official whitespace, grouping and UTF-16 limits", () => {
  const vectors = [
    ["", []],
    [" \t\r\n", []],
    ["one two\tthree\rfour\nfive", ["one", "two", "three", "four", "five"]],
    ["one\u00a0two\u2003three", ["one\u00a0two\u2003three"]],
    ['"" "one two"', ["one two"]],
    ['ab" cd"ef "unclosed rest', ["ab cdef", "unclosed rest"]],
    ['" leading trailing "', [" leading trailing "]],
    ['"a""b" \\path', ["ab", "\\path"]],
    ['- -- -one "-two three"', ["-", "--", "-one", "-two three"]],
    ["-😀 😀", ["-😀", "😀"]],
    ['one\\"two three', ["one\\two three"]],
  ];
  for (const [input, raw] of vectors)
    assert.deepEqual(
      parseAdvancedSearchTerms(input),
      raw.map((text) => ({
        text: text.length >= 2 && text.startsWith("-") ? text.slice(1) : text,
        negative: text.length >= 2 && text.startsWith("-"),
      })),
      JSON.stringify(input),
    );
  assert.equal(parseAdvancedSearchTerms("a".repeat(4096))[0].text.length, 4096);
  assert.equal(parseAdvancedSearchTerms("😀".repeat(2048))[0].text.length, 4096);
  assert.equal(parseAdvancedSearchTerms("a".repeat(4097)), null);
  assert.equal(parseAdvancedSearchTerms("😀".repeat(2048) + "a"), null);
  assert.equal(parseAdvancedSearchTerms(Array(128).fill("a").join(" ")).length, 128);
  assert.equal(parseAdvancedSearchTerms(Array(129).fill("a").join(" ")), null);
  assert.equal(parseAdvancedSearchTerms("a\0b"), null);
});

test("prepared term conjunction matches independent scopes and applies inversion once", () => {
  const e = entry({
    title: "one phrase here",
    notes: "two",
    stringFieldNames: ["Title", "UserName"],
  });
  const terms = { matchAllTerms: true, fields: ["title", "notes"] };
  for (const text of ["one two", '"phrase here" two', "one -absent", "-absent -missing"])
    assert(check({ ...terms, text }, e), text);
  for (const text of ["one missing", '"here two"', "one -two", "-one"])
    assert.equal(check({ ...terms, text }, e), false, text);
  assert.equal(check({ ...terms, text: "one two", exclude: true }, e), false);
  assert(check({ ...terms, text: "one missing", exclude: true }, e));
  assert(check({ text: "one two", matchAllTerms: true, field: "all" }, e));
  assert.equal(check({ text: '"here two"', matchAllTerms: true, field: "all" }, e), false);
  assert.equal(check({ ...terms, text: "One", caseSensitive: true }, e), false);
  assert(check({ ...terms, text: "One", caseSensitive: false }, e));
  assert.equal(
    check({ ...terms, text: "^one phrase here$", regex: true }, e),
    true,
    "regex keeps the entire pattern",
  );
  assert.equal(
    check({ text: "one two", field: "title", fields: ["title", "notes"], matchAllTerms: false }, e),
    false,
  );
  assert.equal(check({ text: "one", matchAllTerms: true, fields: [] }, e), false);
  assert(check({ text: "-one", matchAllTerms: true, fields: [] }, e));
  assert(check({ text: '""', matchAllTerms: true, fields: [], exclude: true }, e));
  assert(
    check({ text: "Title one -Password", matchAllTerms: true, fields: ["fieldNames", "title"] }, e),
  );
  assert(
    check(
      {
        text: '0123456789ABCDEF0123456789ABCDEF "Root\nSame"',
        matchAllTerms: true,
        caseSensitive: true,
        fields: ["uuid", "groupPath"],
      },
      e,
      { name: "Same", path: "Root\nSame" },
    ),
  );
  assert.equal(
    check(
      {
        text: "0123456789abcdef0123456789abcdef",
        matchAllTerms: true,
        caseSensitive: true,
        field: "uuid",
      },
      e,
    ),
    false,
  );
});

test("term refusals and empty terms cannot bypass independent entry conditions", () => {
  for (const text of ["a".repeat(4097), Array(129).fill("a").join(" "), "a\0b"])
    for (const exclude of [true, false])
      assert.equal(check({ text, matchAllTerms: true, exclude }), false);
  const empty = { text: '""', matchAllTerms: true, exclude: true };
  for (const extra of [
    { onlyExpired: true },
    { onlyFavorites: true },
    { tags: "missing" },
    { requireQualityCheck: true },
  ])
    assert.equal(
      check(
        { ...empty, ...extra },
        entry({ expired: false, favorite: false, qualityCheck: false }),
      ),
      false,
    );
  assert.equal(check({ ...empty, excludeExpired: true }, entry({ expired: true })), false);
  let lowered = 0;
  const original = String.prototype.toLowerCase;
  try {
    String.prototype.toLowerCase = function () {
      lowered++;
      return original.call(this);
    };
    const p = prepareAdvancedSearch(
      query({ text: "ONE TWO", matchAllTerms: true, fields: ["title", "notes"] }),
    );
    const prepared = lowered;
    for (let i = 0; i < 3; i++) assert(p.test(entry({ title: "one", notes: "two" })));
    assert.equal(lowered - prepared, 6, "two selected candidates lowercase once per entry");
  } finally {
    String.prototype.toLowerCase = original;
  }
});

test("field-name scope respects authoritative presence and never reads browser password values", () => {
  const e = entry({
    stringFieldNames: [
      "Title",
      "UserName",
      "Password",
      "Empty protected",
      "Linked alias",
      null,
      42,
    ],
  });
  for (const name of ["Title", "UserName", "Password", "Empty protected", "Linked alias"])
    assert(
      check({ text: "^" + name + "$", regex: true, field: "fieldNames", caseSensitive: true }, e),
    );
  assert.equal(
    check({ text: "^username$", regex: true, field: "fieldNames", caseSensitive: true }, e),
    false,
  );
  for (const text of ["Title UserName", "Alpha", "Delta", "otp"])
    assert.equal(check({ text, field: "fieldNames" }, e), false, text);
  assert.equal(
    check({ text: "Title", field: "fieldNames" }, entry({ stringFieldNames: [] })),
    false,
  );
  assert.equal(
    check({ text: "Password", field: "fieldNames" }, entry({ hasPassword: true })),
    false,
  );
  const legacy = entry();
  Object.defineProperty(legacy, "password", {
    get() {
      throw Error("Password value must never be read");
    },
    enumerable: true,
  });
  assert(check({ text: "^Password$", regex: true, field: "fieldNames" }, legacy));
  assert(check({ text: "^Public$", regex: true, field: "fieldNames" }, legacy));
  assert.equal(
    check(
      { text: "Title", field: "all" },
      entry({
        title: "",
        username: "",
        url: "",
        notes: "",
        tags: "",
        customFields: [],
        stringFieldNames: ["Title"],
      }),
    ),
    false,
  );
  assert(check({ text: "^Password$", regex: true, fields: ["fieldNames", "title"] }, e));
  assert.equal(
    check({ text: "^Password$", regex: true, fields: ["fieldNames", "title"], exclude: true }, e),
    false,
  );
  assert.equal(
    check({ text: '"Title UserName"', field: "fieldNames", matchAllTerms: true }, e),
    false,
  );
  assert(check({ text: "Title UserName -URL", field: "fieldNames", matchAllTerms: true }, e));
});

test("explicit custom values isolate public names, missing values and protected or linked placeholders", () => {
  const e = entry({
    customFields: [
      { name: "First", value: "one" },
      { name: "Second", value: "two" },
      { name: "Empty", value: "" },
      { name: "Protected", value: "hidden-synthetic", protected: true },
      { name: "Alias", value: "hidden-alias" },
    ],
    linkedFields: {
      version: 1,
      links: [{ name: "Alias", target: { kind: "field", name: "Password" } }],
    },
  });
  for (const text of ["one", "two"]) assert(check({ text, field: "custom" }, e));
  for (const text of ["First", "First:one", "one two", "hidden-synthetic", "hidden-alias"])
    assert.equal(check({ text, field: "custom" }, e), false, text);
  assert(check({ text: "^$", regex: true, field: "custom" }, e));
  assert.equal(
    check({ text: "^$", regex: true, field: "custom" }, entry({ customFields: [] })),
    false,
  );
  assert.equal(
    check(
      { text: "^$", regex: true, field: "custom" },
      entry({ customFields: [{ name: "Secret", value: "", protected: true }] }),
    ),
    false,
  );
  assert(check({ text: "one two -missing", matchAllTerms: true, field: "custom" }, e));
  assert.equal(check({ text: '"one two"', matchAllTerms: true, field: "custom" }, e), false);
  assert.equal(check({ text: "one -two", matchAllTerms: true, field: "custom" }, e), false);
  assert(
    check({ text: "First:one", field: "all" }, e),
    "legacy all retains joined name:value projection",
  );
  assert(check({ text: "First", field: "fieldNames" }, e));
  assert.equal(check({ text: "one", field: "fieldNames" }, e), false);
});

test("literal tag candidates preserve punctuation and inherited boundaries without mutating storage", () => {
  const source = {
    tagNames: [" Work ", "a,b;c", "two words", "Work", "work", "", "  ", 42, null],
    tags: "wrong,display",
  };
  assert.deepEqual(searchTagNames(source), ["Work", "a.b.c", "two words", "work"]);
  assert.deepEqual(source.tagNames, [
    " Work ",
    "a,b;c",
    "two words",
    "Work",
    "work",
    "",
    "  ",
    42,
    null,
  ]);
  assert.deepEqual(searchTagNames({ tagNames: [], tags: "must not fallback" }), []);
  assert.deepEqual(searchTagNames({ tags: "one,two words，three;four" }), [
    "one",
    "two words",
    "three.four",
  ]);
  const e = entry({ tags: "wrong,display", tagNames: ["Work", "Blue", "a,b;c", "two words"] });
  assert(check({ text: "^a.b.c$", regex: true, field: "tags" }, e));
  assert(check({ text: '"two words"', matchAllTerms: true, field: "tags" }, e));
  assert.equal(check({ text: "Work Blue", field: "tags" }, e), false);
  assert.equal(check({ text: "^Work,Blue$", field: "tags", regex: true }, e), false);
  assert(check({ text: "Work Blue -Missing", field: "tags", matchAllTerms: true }, e));
  assert.equal(check({ text: "Work -Blue", field: "tags", matchAllTerms: true }, e), false);
  const context = { name: "Parent", path: "Root\nParent", tags: ["RootTag", "ParentTag"] };
  assert(check({ text: "^RootTag$", field: "tags", regex: true }, e, context));
  assert(check({ text: "RootTag Work", field: "tags", matchAllTerms: true }, e, context));
  assert.equal(
    check({ text: '"RootTag Work"', field: "tags", matchAllTerms: true }, e, context),
    false,
  );
  assert.equal(check({ text: "RootTag", field: "all" }, e, context), false);
  assert.equal(check({ text: "wrong", field: "tags" }, e), false);
});

test("complete-root tag ancestry cache refreshes replacements and remains lazy outside tag selection", (t) => {
  const s = snapshot();
  s.root.tagNames = [" Root tag "];
  s.root.children[0].tagNames = ["Parent,tag"];
  s.root.children[0].children[0].tagNames = [];
  const index = buildSearchGroupTagIndex(s.root);
  assert.deepEqual(index.get("leaf"), ["Root tag", "Parent.tag"]);
  assert.equal(buildSearchGroupTagIndex(s.root), index);
  const f = filterFixture(t);
  f.replace(s);
  assert.equal(f.tagBuilds(), 0);
  f.set(query({ text: "Alpha", field: "title", ignoreGroupSearching: true }), "", "leaf");
  assert.deepEqual(f.ids(), [entry().uuid]);
  assert.equal(f.tagBuilds(), 0);
  f.set(
    query({
      text: '"Root tag" Parent.tag',
      fields: ["tags"],
      matchAllTerms: true,
      ignoreGroupSearching: true,
    }),
    "",
    "leaf",
  );
  assert.deepEqual(f.ids(), [entry().uuid]);
  assert.equal(f.tagBuilds(), 1);
  const replaced = structuredClone(s);
  replaced.root.tagNames = ["Changed"];
  f.replace(replaced);
  assert.deepEqual(f.ids(), []);
  assert.equal(f.tagBuilds(), 2);
  assert.deepEqual(index.get("leaf"), ["Root tag", "Parent.tag"]);
  f.set(
    query({ text: "Changed", matchAllTerms: true, field: "all", ignoreGroupSearching: true }),
    "",
    "leaf",
  );
  assert.deepEqual(f.ids(), [entry().uuid]);
  f.set(
    query({ text: "Changed", field: "tags", fields: [], ignoreGroupSearching: true }),
    "",
    "leaf",
  );
  assert.deepEqual(f.ids(), []);
});

const group = (uuid, name, entries = [], children = [], extra = {}) => ({
  uuid,
  name,
  enableSearching: true,
  entries,
  children,
  ...extra,
});
function snapshot() {
  const leaf = group("leaf", "", [entry()], [], {
    parentUuid: "stale-parent",
    searchingSetting: null,
  });
  const enabled = group(
    "enabled",
    "Same",
    [entry({ uuid: "enabled-entry", title: "Enabled" })],
    [],
    { searchingSetting: true },
  );
  const disabled = group("disabled", "Same", [], [leaf, enabled], { searchingSetting: false });
  const bin = group("bin", "Recycle", [entry({ uuid: "bin-entry", title: "Bin" })], [], {
    isRecycleBin: true,
  });
  const root = group(
    "root",
    "Root",
    [entry({ uuid: "root-entry", title: "Root entry" })],
    [disabled, bin],
    { searchingSetting: true },
  );
  resolveDemoGroupSearching(root);
  return { root };
}

test("root-inclusive newline group paths preserve empty names, duplicates and immutable cache identity", () => {
  const s = snapshot(),
    paths = buildSearchGroupPathIndex(s.root);
  assert.equal(paths.get("root"), "Root");
  assert.equal(paths.get("disabled"), "Root\nSame");
  assert.equal(paths.get("leaf"), "Root\nSame\n");
  assert.equal(paths.get("enabled"), "Root\nSame\nSame");
  assert.equal(buildSearchGroupPathIndex(s.root), paths);
  assert.equal(buildVaultTreeIndex(s.root).pathByGroupUuid.get("root"), "");
  assert.equal(buildVaultTreeIndex(s.root).pathByGroupUuid.get("leaf"), "Same / ");
  const replaced = structuredClone(s);
  replaced.root.name = "Renamed";
  const moved = replaced.root.children[0].children.shift();
  replaced.root.children.push(moved);
  const newPaths = buildSearchGroupPathIndex(replaced.root);
  assert.notEqual(newPaths, paths);
  assert.equal(newPaths.get("leaf"), "Renamed\n");
  assert.equal(paths.get("leaf"), "Root\nSame\n");
});

test("group scopes isolate public metadata including missing and empty contexts", () => {
  const context = { name: "Same", path: "Root\nSame\n" };
  assert(check({ text: "^Root\\nSame\\n$", regex: true, field: "groupPath" }, entry(), context));
  assert(check({ text: "^Same$", regex: true, field: "groupName" }, entry(), context));
  assert.equal(check({ text: "Same", field: "all" }, entry(), context), false);
  assert.equal(check({ text: "Same", field: "groupName" }), false);
  assert(
    check({ text: "^$", regex: true, field: "groupName" }, entry(), { name: "", path: "Root\n" }),
  );
  assert(
    check(
      { text: "^Root\\nSame\\n$", regex: true, fields: ["uuid", "groupPath"] },
      entry(),
      context,
    ),
  );
});

const require = createRequire(import.meta.url),
  ts = require("typescript"),
  { compileModule } = require("svelte/compiler");
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);
const source = readFileSync(
  new URL("../src/lib/composables/useEntryFilter.svelte.ts", import.meta.url),
  "utf8",
);
const transpile = (s) =>
  ts.transpileModule(s, {
    compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.CommonJS },
  }).outputText;
const filterCode = transpile(
  compileModule(
    ts.transpileModule(source, {
      compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.ESNext },
    }).outputText,
    { generate: "client" },
  ).js.code,
);
function filterFixture(t) {
  let pathBuilds = 0,
    tagBuilds = 0;
  const exports = {};
  runInNewContext(filterCode, {
    exports,
    require(name) {
      if (name === "svelte/internal/client") return client;
      if (name === "$lib/utils/entry-search")
        return { prepareAdvancedSearch, requiresNativeAdvancedSearch };
      if (name === "$lib/utils/tree")
        return {
          buildSearchGroupPathIndex(root) {
            pathBuilds++;
            return buildSearchGroupPathIndex(root);
          },
          buildSearchGroupTagIndex(root) {
            tagBuilds++;
            return buildSearchGroupTagIndex(root);
          },
        };
      throw Error("Unexpected import " + name);
    },
  });
  const live = client.state(snapshot()),
    scope = client.state("root"),
    search = client.state(""),
    advanced = client.state(null),
    quick = client.state(true);
  let filter;
  const dispose = client.effect_root(() => {
    filter = exports.useEntryFilter({
      currentVault: () => client.get(live),
      selectedGroup: () => client.get(scope),
      selectedSubtree: () => {
        const s = client.get(live);
        if (!s) return [];
        const g = collectGroups(s.root).find((g) => g.uuid === client.get(scope));
        return g ? collectGroups(g).filter((g) => !g.isRecycleBin) : [];
      },
      search: () => client.get(search),
      advancedQuery: () => client.get(advanced),
      quickFindExcludeExpired: () => client.get(quick),
    });
  });
  t.after(dispose);
  return {
    ids: () => [...filter.filteredEntries].map((r) => r.entry.uuid),
    pathBuilds: () => pathBuilds,
    tagBuilds: () => tagBuilds,
    set(q, text = "", selected = "root") {
      client.set(advanced, q);
      client.set(search, text);
      client.set(scope, selected);
      client.flush();
    },
    replace(s) {
      client.set(live, s);
      client.flush();
    },
    close() {
      client.set(live, null);
      client.flush();
    },
  };
}

test("actual whole filter respects inherited group admission and advanced-only explicit override", (t) => {
  const f = filterFixture(t);
  assert.deepEqual(f.ids(), ["root-entry"]);
  f.set(null, "Alpha");
  assert.deepEqual(f.ids(), []);
  f.set(query());
  assert.deepEqual(f.ids(), ["root-entry", "enabled-entry"]);
  f.set(query({ ignoreGroupSearching: "true" }));
  assert.deepEqual(f.ids(), ["root-entry", "enabled-entry"]);
  f.set(query({ ignoreGroupSearching: true }));
  assert.deepEqual(f.ids(), ["root-entry", entry().uuid, "enabled-entry"]);
  f.set(query({ ignoreGroupSearching: true }), "", "leaf");
  assert.deepEqual(f.ids(), [entry().uuid]);
  f.set(null, "", "leaf");
  assert.deepEqual(f.ids(), [entry().uuid]);
  f.set(null, "Alpha", "leaf");
  assert.deepEqual(f.ids(), []);
});

test("actual whole filter lazily builds path only for effective selection and refreshes replaced snapshots", (t) => {
  const f = filterFixture(t);
  f.ids();
  assert.equal(f.pathBuilds(), 0);
  f.set(query({ field: "groupName", text: "Same", ignoreGroupSearching: true }));
  assert.deepEqual(f.ids(), ["enabled-entry"]);
  assert.equal(f.pathBuilds(), 0);
  f.set(query({ field: "groupPath", fields: [], text: "Same", ignoreGroupSearching: true }));
  assert.deepEqual(f.ids(), []);
  assert.equal(f.pathBuilds(), 0);
  f.set(
    query({
      field: "title",
      fields: ["uuid", "groupPath"],
      text: "Root\nSame",
      ignoreGroupSearching: true,
    }),
  );
  assert.deepEqual(f.ids(), [entry().uuid, "enabled-entry"]);
  assert.equal(f.pathBuilds(), 1);
  const replacement = snapshot();
  replacement.root.name = "Changed";
  f.replace(replacement);
  assert.deepEqual(f.ids(), []);
  assert.equal(f.pathBuilds(), 2);
  f.close();
  assert.deepEqual(f.ids(), []);
});

test("actual whole filter keeps Quick Find expiry independent and searches selected scope only", (t) => {
  const f = filterFixture(t),
    s = snapshot();
  s.root.entries[0].expired = true;
  f.replace(s);
  f.set(null, "Root entry");
  assert.deepEqual(f.ids(), []);
  f.set(query({ text: "Root entry" }));
  assert.deepEqual(f.ids(), ["root-entry"]);
  f.set(query({ text: "Root entry", excludeExpired: true }));
  assert.deepEqual(f.ids(), []);
  f.set(query({ text: "Bin", ignoreGroupSearching: true }));
  assert.deepEqual(f.ids(), []);
  f.set(query({ text: "Root", ignoreGroupSearching: true }), "", "leaf");
  assert.deepEqual(f.ids(), []);
});

test("actual whole filter enforces term and field-name conditions with group and other admission", (t) => {
  const f = filterFixture(t),
    s = snapshot();
  s.root.entries[0].stringFieldNames = [];
  s.root.children[0].children[0].entries[0].stringFieldNames = ["Title", "Password"];
  f.replace(s);
  f.set(query({ text: "Password Alpha", matchAllTerms: true, fields: ["fieldNames", "title"] }));
  assert.deepEqual(f.ids(), []);
  f.set(
    query({
      text: "Password Alpha",
      matchAllTerms: true,
      fields: ["fieldNames", "title"],
      ignoreGroupSearching: true,
    }),
  );
  assert.deepEqual(f.ids(), [entry().uuid]);
  assert.equal(f.pathBuilds(), 0);
  for (const extra of [{ tags: "missing" }, { onlyFavorites: true }, { onlyExpired: true }]) {
    f.set(
      query({
        text: "Password Alpha",
        matchAllTerms: true,
        fields: ["fieldNames", "title"],
        ignoreGroupSearching: true,
        ...extra,
      }),
    );
    assert.deepEqual(f.ids(), []);
  }
  f.set(query({ text: "Root", field: "fieldNames", ignoreGroupSearching: true }));
  assert.deepEqual(f.ids(), []);
});

globalThis.window = globalThis;
const events = new Map(),
  storage = new Map(),
  commands = [],
  stores = [];
let saved,
  loaded,
  next = 0,
  storageKey;
window.addEventListener = (name, fn) => {
  if (!events.has(name)) events.set(name, new Set());
  events.get(name).add(fn);
};
window.removeEventListener = (name, fn) => events.get(name)?.delete(fn);
globalThis.localStorage = {
  getItem: (key) => {
    storageKey = key;
    return storage.get(key) ?? null;
  },
  setItem: (key, v) => storage.set(key, v),
};
Object.defineProperty(globalThis, "navigator", {
  configurable: true,
  value: { userAgent: "Synthetic desktop" },
});
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args = {}) => {
    commands.push(command);
    if (command === "set_config") {
      saved = structuredClone(args.config);
      return structuredClone(saved);
    }
    if (command === "get_config") return structuredClone(loaded ?? saved);
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    throw Error("Unexpected synthetic command " + command);
  },
};
const { appSettings, normalizeSettings, DEFAULT_APP_SETTINGS } =
  await import("../src/lib/services/settings.ts");
stores.push(appSettings);
after(() => stores.forEach((store) => store.destroy()));
async function fresh(config) {
  loaded = structuredClone(config);
  const { appSettings: store } = await import(
    "../src/lib/services/settings.ts?advanced-options=" + ++next
  );
  stores.push(store);
  await store.initialize();
  loaded = undefined;
  return store;
}

test("actual store strips automatic query text before publication and fresh native reply reload", async () => {
  const input = query({
    text: "public automatic keyword marker",
    tags: "public automatic tag marker",
    field: "groupPath",
    fields: ["uuid", "groupPath", "uuid", "all", "password"],
    caseSensitive: true,
    excludeExpired: true,
    ignoreGroupSearching: true,
  });
  appSettings.updateGeneral("lastUsedSearchOptions", input);
  const immediate = get(appSettings).general.lastUsedSearchOptions;
  assert.equal(Object.hasOwn(immediate, "text"), false);
  assert.equal(Object.hasOwn(immediate, "tags"), false);
  assert.deepEqual(immediate.fields, ["uuid", "groupPath", "password"]);
  assert.notEqual(immediate.fields, input.fields);
  await appSettings.flush();
  assert.equal(JSON.stringify(saved.general.lastUsedSearchOptions).includes("marker"), false);
  const reloaded = await fresh(saved);
  assert.deepEqual(get(reloaded).general.lastUsedSearchOptions, immediate);
  const old = await fresh({});
  assert.deepEqual(get(old).general.lastUsedSearchOptions, DEFAULT_SEARCH_OPTIONS);
});

test("actual named and remembered selections independently survive saved reload and explicit legacy replacement", async () => {
  appSettings.updateGeneral("savedSearches", [
    {
      name: "Public named",
      query: query({
        text: "deliberate public named text",
        tags: "deliberate public tag",
        field: "uuid",
        fields: ["groupName", "uuid", "groupName"],
        caseSensitive: "true",
        excludeExpired: "true",
        ignoreGroupSearching: "true",
      }),
    },
  ]);
  const named = get(appSettings).general.savedSearches[0].query;
  assert.equal(named.caseSensitive, false);
  assert.equal(named.excludeExpired, false);
  assert.equal(named.ignoreGroupSearching, false);
  assert.deepEqual(named.fields, ["groupName", "uuid"]);
  appSettings.updateGeneral("lastUsedSearchOptions", { fields: [] });
  await appSettings.flush();
  const loadedStore = await fresh(saved);
  assert.deepEqual(get(loadedStore).general.savedSearches[0].query, named);
  assert.deepEqual(get(loadedStore).general.lastUsedSearchOptions.fields, []);
  loadedStore.updateGeneral("lastUsedSearchOptions", { field: "notes" });
  assert.equal(Object.hasOwn(get(loadedStore).general.lastUsedSearchOptions, "fields"), false);
  const normalized = normalizeSettings(
    { general: { lastUsedSearchOptions: { field: "invalid", fields: null } } },
    DEFAULT_APP_SETTINGS,
  );
  assert.deepEqual(normalized.general.lastUsedSearchOptions, DEFAULT_SEARCH_OPTIONS);
});

test("actual browser storage replacement normalizes selections and discards unknown automatic text", async () => {
  const internal = globalThis.__TAURI_INTERNALS__;
  delete globalThis.__TAURI_INTERNALS__;
  try {
    const browser = await fresh({});
    const replacement = {
      ...get(browser),
      general: {
        ...get(browser).general,
        lastUsedSearchOptions: {
          field: "groupPath",
          fields: ["groupPath", "uuid", "all", "unknown", "uuid"],
          regex: true,
          text: "public storage marker",
          tags: "public tag marker",
        },
      },
    };
    for (const listener of events.get("storage") ?? [])
      listener({ key: storageKey, newValue: JSON.stringify(replacement) });
    const current = get(browser).general.lastUsedSearchOptions;
    assert.deepEqual(current.fields, ["groupPath", "uuid"]);
    assert.equal(current.regex, true);
    assert.equal(Object.hasOwn(current, "text"), false);
    assert.equal(Object.hasOwn(current, "tags"), false);
  } finally {
    globalThis.__TAURI_INTERNALS__ = internal;
  }
});

test("actual store and complete dialog carry term mode and field names through explicit lifecycle", async () => {
  const input = query({
    text: "Title -missing",
    tags: "public tag",
    field: "fieldNames",
    fields: ["fieldNames", "title", "fieldNames"],
    matchAllTerms: true,
  });
  appSettings.updateGeneral("lastUsedSearchOptions", input);
  appSettings.updateGeneral("savedSearches", [{ name: "Public terms", query: input }]);
  await appSettings.flush();
  const store = await fresh(saved);
  assert.equal(get(store).general.lastUsedSearchOptions.matchAllTerms, true);
  assert.deepEqual(get(store).general.lastUsedSearchOptions.fields, ["fieldNames", "title"]);
  assert.equal(Object.hasOwn(get(store).general.lastUsedSearchOptions, "text"), false);
  const named = get(store).general.savedSearches[0];
  assert.equal(named.query.text, "Title -missing");
  assert.equal(named.query.matchAllTerms, true);
  const applied = [],
    c = {
      exports: {},
      appSettings: store,
      normalizeSearchFieldSelection,
      normalizeSearchOptions,
      DEFAULT_SEARCH_OPTIONS,
      DEFAULT_PUBLIC_SEARCH_FIELDS,
      ...query(),
      multipleFields: false,
      fields: [],
      saveName: "Public terms saved",
      savedSearches: [named],
      onapply: (q) => applied.push(q),
      onclose: () => {},
      onclear: () => {},
    };
  runInNewContext(handlerCode, withDialogGuards(c));
  const h = c.exports.handlers;
  h.loadSearch(named);
  assert.equal(c.matchAllTerms, true);
  assert.equal(c.field, "fieldNames");
  assert.deepEqual(c.fields, ["fieldNames", "title"]);
  h.resetOptions();
  assert.equal(c.matchAllTerms, false);
  assert.equal(c.text, "Title -missing");
  h.loadSearch(named);
  h.saveSearch();
  assert.equal(get(store).general.savedSearches.at(-1).query.matchAllTerms, true);
  await h.apply();
  assert.equal(applied[0].matchAllTerms, true);
  assert.equal(get(store).general.lastUsedSearchOptions.field, "fieldNames");
  const nextDialog = { ...c, exports: {}, disposed: false };
  runInNewContext(handlerCode, withDialogGuards(nextDialog));
  nextDialog.exports.handlers.clear();
  assert.deepEqual(get(store).general.lastUsedSearchOptions, DEFAULT_SEARCH_OPTIONS);
  const bad = normalizeSettings({
    general: { savedSearches: [{ name: "Bad type", query: { ...input, matchAllTerms: "true" } }] },
  });
  assert.equal(bad.general.savedSearches[0].query.matchAllTerms, false);
  await store.flush();
});

test("complete original KeePassLib SearchEntries vectors retain seven explicit projection and collation differences", () => {
  const fixture = JSON.parse(
    readFileSync(new URL("./fixtures/advanced-search-official.json", import.meta.url)),
  );
  const provenance = JSON.parse(
    readFileSync(new URL("./fixtures/advanced-search-provenance.json", import.meta.url)),
  );
  assert.equal(fixture.cases.length, 18);
  assert.equal(provenance.compatible, 11);
  assert.deepEqual(provenance.differences, [
    "canonical-composition",
    "sharp-s-collation",
    "dotted-i",
    "cross-field-phrase",
    "uuid-dashed",
    "custom-name-projection",
    "individual-tag-projection",
  ]);
  const revisedPublicValues = {
    "custom-name-projection": false,
    "individual-tag-projection": false,
  };
  for (const vector of fixture.cases) {
    const expected = prepareAdvancedSearch(query(vector.query), 1000).test(
      entry(vector.entry),
      vector.group,
    );
    assert.equal(
      expected,
      Object.hasOwn(revisedPublicValues, vector.name)
        ? revisedPublicValues[vector.name]
        : vector.nativeExpected,
      vector.name,
    );
    assert.equal(vector.compatible, vector.nativeExpected === vector.officialExpected, vector.name);
  }
});

test("original KeePassLib term and eligible name oracles preserve bounded-domain differences", () => {
  const fixture = JSON.parse(
    readFileSync(new URL("./fixtures/advanced-search-extra-official.json", import.meta.url)),
  );
  const provenance = JSON.parse(
    readFileSync(new URL("./fixtures/advanced-search-extra-provenance.json", import.meta.url)),
  );
  assert.equal(fixture.cases.length, 30);
  assert.equal(provenance.compatible, 26);
  assert.equal(fixture.parsers.length, 15);
  assert.deepEqual(provenance.differences, [
    "terms-budget-4097",
    "terms-budget-129",
    "names-internal-difference",
    "names-empty-key-difference",
  ]);
  for (const vector of fixture.cases) {
    assert.equal(
      prepareAdvancedSearch(query(vector.query), 1000).test(entry(vector.entry)),
      vector.nativeExpected,
      vector.name,
    );
    assert.equal(vector.compatible, vector.nativeExpected === vector.officialExpected, vector.name);
  }
  for (const { text, tokens } of fixture.parsers)
    assert.deepEqual(
      parseAdvancedSearchTerms(text),
      tokens.map((text) => ({
        text: text.length >= 2 && text.startsWith("-") ? text.slice(1) : text,
        negative: text.length >= 2 && text.startsWith("-"),
      })),
    );
});

test("original KeePassLib independent custom values and inherited tag searches retain protected exclusions", () => {
  const fixture = JSON.parse(
    readFileSync(new URL("./fixtures/advanced-search-values-official.json", import.meta.url)),
  );
  const provenance = JSON.parse(
    readFileSync(new URL("./fixtures/advanced-search-values-provenance.json", import.meta.url)),
  );
  assert.equal(fixture.cases.length, 20);
  assert.equal(provenance.compatible, 18);
  assert.deepEqual(provenance.differences, [
    "custom-protected-difference",
    "custom-linked-difference",
  ]);
  for (const vector of fixture.cases) {
    assert.equal(
      prepareAdvancedSearch(query(vector.query), 1000).test(entry(vector.entry), vector.group),
      vector.nativeExpected,
      vector.name,
    );
    assert.equal(vector.compatible, vector.nativeExpected === vector.officialExpected, vector.name);
  }
});

const dialog = readFileSync(
  new URL("../src/lib/components/AdvancedSearchDialog.svelte", import.meta.url),
  "utf8",
);
const ast = ts.createSourceFile(
  "AdvancedSearchDialog.ts",
  dialog.match(/<script lang="ts">([^]*?)<\/script>/)[1],
  ts.ScriptTarget.Latest,
  true,
);
const names = [
  "loadSearch",
  "saveSearch",
  "deleteSearch",
  "toggleMultipleFields",
  "selectFieldScopes",
  "apply",
  "resetOptions",
  "clear",
  "closeDialog",
  "draftIdentity",
];
const bodies = names.map((name) => {
  const node = ast.statements.find((n) => ts.isFunctionDeclaration(n) && n.name?.text === name);
  assert(node, name);
  return node.getText(ast);
});
const handlerCode = transpile(bodies.join("\n") + "\nexports.handlers={" + names.join(",") + "};");
function withDialogGuards(context) {
  context.saveSearchProfile = saveSearchProfile;
  context.disposed ??= false;
  context.nativeValidating ??= false;
  context.validationGeneration ??= 0;
  context.validationIdentity ??= "";
  context.nativeValidationError ??= null;
  context.range ??= "current";
  context.validateNativeAdvancedSearch ??= async () => null;
  context.nativeAvailable ??= false;
  Object.defineProperties(context, {
    nativeSelected: {
      get() {
        return requiresNativeAdvancedSearch({
          ...context,
          fields: context.multipleFields ? context.fields : undefined,
        });
      },
    },
    inputError: { get: () => advancedSearchInputError(context) },
  });
  return context;
}

function nativeDialogFixture(available) {
  const writes = [],
    applied = [];
  let closes = 0;
  const c = {
    exports: {},
    ...query(),
    multipleFields: false,
    fields: [],
    saveName: "",
    savedSearches: [],
    nativeAvailable: available,
    normalizeSearchFieldSelection,
    normalizeSearchOptions,
    DEFAULT_SEARCH_OPTIONS,
    DEFAULT_PUBLIC_SEARCH_FIELDS,
    SEARCH_FIELD_SCOPES,
    appSettings: {
      updateGeneral(key, value) {
        writes.push({ key, value });
        if (key === "savedSearches") c.savedSearches = value;
      },
    },
    onapply: (value) => applied.push(value),
    onclose: () => closes++,
    onclear: () => {},
  };
  runInNewContext(handlerCode, withDialogGuards(c));
  return { c, h: c.exports.handlers, writes, applied, closes: () => closes };
}

test("complete native dialog load/save/apply carries all supported flags and exact copied profile identity", async () => {
  const f = nativeDialogFixture(true),
    c = f.c;
  const profile = {
    name: "Exact 10",
    query: query({
      text: "deliberate native marker",
      tags: "deliberate-tag",
      field: "password",
      fields: ["password", "title"],
      regex: true,
      matchAllTerms: true,
      caseSensitive: true,
      exclude: true,
      onlyExpired: true,
      excludeExpired: true,
      ignoreGroupSearching: true,
      searchInHistory: true,
      derefData: true,
      onlyFavorites: true,
      requireQualityCheck: true,
    }),
  };
  c.savedSearches = [profile];
  f.h.loadSearch(profile);
  assert.equal(c.saveName, profile.name);
  assert.deepEqual(c.fields, profile.query.fields);
  assert.notEqual(c.fields, profile.query.fields);
  for (const key of Object.keys(DEFAULT_SEARCH_OPTIONS).filter((key) => key !== "field"))
    assert.equal(c[key], profile.query[key], key);
  assert.deepEqual(f.writes, []);
  assert.deepEqual(f.applied, []);
  c.text = "updated deliberate marker";
  f.h.saveSearch();
  assert.equal(c.savedSearches.length, 1);
  assert.equal(c.savedSearches[0].name, profile.name);
  assert.equal(c.savedSearches[0].query.text, c.text);
  assert.equal(profile.query.text, "deliberate native marker");
  assert.notEqual(c.savedSearches[0].query.fields, c.fields);
  await f.h.apply();
  assert.equal(f.applied.length, 1);
  assert.equal(f.closes(), 1);
  const automatic = f.writes.find((item) => item.key === "lastUsedSearchOptions").value;
  assert.equal(automatic.searchInHistory, true);
  assert.equal(automatic.derefData, true);
  assert.deepEqual(automatic.fields, ["password", "title"]);
  assert(!Object.hasOwn(automatic, "text") && !Object.hasOwn(automatic, "tags"));
  assert.notEqual(automatic.fields, f.applied[0].fields);
});

test("complete dialog refuses invalid or browser-unsupported Apply/Save without writes or closing draft", async () => {
  for (const [available, overrides] of [
    [false, { field: "password" }],
    [false, { fields: ["title", "password"], multipleFields: true }],
    [false, { searchInHistory: true }],
    [false, { derefData: true }],
    [true, { text: "[", regex: true, exclude: true }],
    [true, { text: "a".repeat(4097) }],
    [true, { tags: "a".repeat(4097) }],
    [true, { text: "a ".repeat(129), matchAllTerms: true }],
  ]) {
    const f = nativeDialogFixture(available);
    Object.assign(f.c, overrides, { saveName: "Exact" });
    f.h.saveSearch();
    await f.h.apply();
    assert.deepEqual(f.writes, []);
    assert.deepEqual(f.applied, []);
    assert.equal(f.closes(), 0);
    assert.equal(f.c.saveName, "Exact");
    assert.equal(f.c.text, overrides.text ?? "");
  }
  for (const available of [false, true]) {
    const f = nativeDialogFixture(available);
    f.h.selectFieldScopes("all");
    assert.equal(f.c.fields.includes("password"), available);
    f.c.searchInHistory = true;
    f.c.derefData = true;
    f.h.resetOptions();
    assert.equal(f.c.searchInHistory, false);
    assert.equal(f.c.derefData, false);
    assert.deepEqual(f.writes, []);
  }
});

test("actual native settings reload keeps password/history/reference query scopes and omits automatic text", async () => {
  for (let mask = 0; mask < 4; mask++) {
    const input = query({
      text: "deliberate public marker",
      tags: "deliberate-tag",
      field: "password",
      fields: ["password", "title"],
      searchInHistory: Boolean(mask & 1),
      derefData: Boolean(mask & 2),
    });
    appSettings.updateGeneral("lastUsedSearchOptions", input);
    appSettings.updateGeneral("savedSearches", [{ name: "Exact", query: input }]);
    await appSettings.flush();
    const loaded = get(await fresh(saved)).general;
    assert.deepEqual(loaded.lastUsedSearchOptions, normalizeSearchOptions(input));
    assert.equal(loaded.savedSearches[0].query.text, input.text);
    assert.deepEqual(loaded.savedSearches[0].query.fields, input.fields);
    assert.equal(loaded.savedSearches[0].query.searchInHistory, input.searchInHistory);
    assert.equal(loaded.savedSearches[0].query.derefData, input.derefData);
    assert.equal(Object.hasOwn(loaded.lastUsedSearchOptions, "text"), false);
  }
});
test("complete dialog load/reset/save/apply/clear handlers keep draft boundaries and independent arrays", async () => {
  appSettings.updateGeneral("lastUsedSearchOptions", { ...DEFAULT_SEARCH_OPTIONS });
  appSettings.updateGeneral("savedSearches", [
    {
      name: "Public draft",
      query: query({
        text: "named public text",
        tags: "named public tag",
        field: "groupPath",
        fields: ["uuid", "groupPath"],
        caseSensitive: true,
        excludeExpired: true,
        ignoreGroupSearching: true,
      }),
    },
  ]);
  await appSettings.flush();
  const before = structuredClone(get(appSettings).general.lastUsedSearchOptions),
    applied = [],
    closed = [],
    cleared = [];
  const c = {
    exports: {},
    appSettings,
    normalizeSearchFieldSelection,
    normalizeSearchOptions,
    DEFAULT_SEARCH_OPTIONS,
    DEFAULT_PUBLIC_SEARCH_FIELDS,
    ...query(),
    multipleFields: false,
    fields: [],
    saveName: "Public save",
    savedSearches: get(appSettings).general.savedSearches,
    onapply: (q) => applied.push(q),
    onclose: () => closed.push(true),
    onclear: () => cleared.push(true),
  };
  runInNewContext(handlerCode, withDialogGuards(c));
  const h = c.exports.handlers;
  h.loadSearch(c.savedSearches[0]);
  assert.equal(c.text, "named public text");
  assert.equal(c.tags, "named public tag");
  assert.equal(c.multipleFields, true);
  assert.deepEqual(c.fields, ["uuid", "groupPath"]);
  assert.notEqual(c.fields, c.savedSearches[0].query.fields);
  assert.deepEqual(get(appSettings).general.lastUsedSearchOptions, before);
  assert.deepEqual(applied, []);
  h.resetOptions();
  assert.equal(c.text, "named public text");
  assert.equal(c.tags, "named public tag");
  assert.equal(c.field, "all");
  assert.equal(c.multipleFields, false);
  assert.equal(c.caseSensitive, false);
  assert.equal(c.excludeExpired, false);
  assert.equal(c.ignoreGroupSearching, false);
  h.toggleMultipleFields();
  assert.deepEqual(Array.from(c.fields), ["title", "username", "url", "notes", "tags", "custom"]);
  c.fields = ["uuid", "groupPath"];
  c.field = "uuid";
  c.caseSensitive = true;
  h.saveSearch();
  assert.equal(applied.length, 0);
  const savedQuery = get(appSettings).general.savedSearches.at(-1).query;
  assert.deepEqual(savedQuery.fields, ["uuid", "groupPath"]);
  assert.notEqual(savedQuery.fields, c.fields);
  await h.apply();
  assert.equal(applied.length, 1);
  assert.equal(closed.length, 1);
  const automatic = get(appSettings).general.lastUsedSearchOptions;
  assert.deepEqual(automatic.fields, ["uuid", "groupPath"]);
  assert.notEqual(automatic.fields, applied[0].fields);
  assert.equal(Object.hasOwn(automatic, "text"), false);
  assert.equal(Object.hasOwn(automatic, "tags"), false);
  const clearDialog = { ...c, exports: {}, disposed: false };
  runInNewContext(handlerCode, withDialogGuards(clearDialog));
  clearDialog.exports.handlers.clear();
  assert.deepEqual(get(appSettings).general.lastUsedSearchOptions, DEFAULT_SEARCH_OPTIONS);
  assert.equal(cleared.length, 1);
  assert.equal(closed.length, 2);
  await appSettings.flush();
});

test("complete multi-field draft actions create fresh all/default/empty selections without applying", () => {
  const writes = [],
    c = {
      exports: {},
      appSettings: { updateGeneral: (...args) => writes.push(args) },
      normalizeSearchFieldSelection,
      normalizeSearchOptions,
      DEFAULT_SEARCH_OPTIONS,
      DEFAULT_PUBLIC_SEARCH_FIELDS,
      SEARCH_FIELD_SCOPES,
      ...query({
        text: "Public draft",
        tags: "Public tag",
        field: "uuid",
        matchAllTerms: true,
        caseSensitive: true,
      }),
      multipleFields: true,
      fields: ["uuid"],
      savedSearches: [],
      onapply: () => {
        throw Error("No apply");
      },
      onclose: () => {
        throw Error("No close");
      },
    };
  runInNewContext(handlerCode, withDialogGuards(c));
  const h = c.exports.handlers;
  for (const [action, expected] of [
    ["all", SEARCH_FIELD_SCOPES.filter((s) => s !== "all" && s !== "password")],
    ["default", DEFAULT_PUBLIC_SEARCH_FIELDS],
    ["none", []],
  ]) {
    const before = c.fields;
    h.selectFieldScopes(action);
    assert.deepEqual(Array.from(c.fields), Array.from(expected));
    assert.notEqual(c.fields, before);
    assert.equal(c.text, "Public draft");
    assert.equal(c.tags, "Public tag");
    assert.equal(c.field, "uuid");
    assert.equal(c.matchAllTerms, true);
    assert.equal(c.caseSensitive, true);
    assert.deepEqual(writes, []);
  }
  h.selectFieldScopes("all");
  h.toggleMultipleFields();
  assert.equal(c.field, "uuid");
  assert.equal(c.multipleFields, false);
  h.toggleMultipleFields();
  assert.deepEqual(Array.from(c.fields), ["uuid"]);
});
