import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const api = await import("../src/lib/utils/group-properties.ts");
const uuid = "12345678-1234-1234-1234-123456789abc";
const other = "12345678-1234-1234-1234-123456789abd";
const raw = (change = {}) => ({
  uuid,
  name: "  stored 名称  ",
  notes: null,
  tags: ["one", "one", " legacy;value "],
  inheritedTags: [],
  searchingSetting: null,
  expiryEnabled: null,
  expiry: "2026-02-03T04:05:06.123456789Z",
  autoTypeSetting: null,
  autoTypeSequence: "",
  searchingInherited: false,
  autoTypeInherited: true,
  autoTypeInheritedSequence: "  {TITLE}  ",
  iconIndex: null,
  customIcon: null,
  customData: [
    { key: "", value: "" },
    { key: " ", binary: "" },
    { key: "A;\0|B", modified: "2026-02-03T04:05:06.123456789Z" },
    { key: "binary", binary: "AAH/" },
    { key: "text", value: "  exact\0内容  " },
  ],
  ...change,
});
const local = (source) => ({
  name: source.name,
  notes: source.notes ?? "",
  tags: source.tags.join(", "),
  searching: api.groupSearchingChoice(source.searchingSetting),
  expiryEnabled: source.expiryEnabled === true,
  expiryLocal: api.localGroupExpiry(source.expiry),
  autoType: api.groupSearchingChoice(source.autoTypeSetting),
  autoTypeSequenceMode: source.autoTypeSequence ? "override" : "inherit",
  autoTypeSequence: source.autoTypeSequence || source.autoTypeInheritedSequence,
  icon: api.groupPropertyIcon(source),
  customDataRemove: [],
});
const invalid = (run) => assert.throws(run, /GROUP_PROPERTIES_INVALID/);

test("group property handles require exact root or UUID", () => {
  for (const value of ["root", uuid, uuid.toUpperCase()]) assert(api.isGroupPropertyHandle(value));
  for (const value of [null, "Root", " root", uuid + "x", "0000", 1])
    assert(!api.isGroupPropertyHandle(value));
});
test("raw DTO copies complete independent metadata including absent, empty binary and nanoseconds", () => {
  const source = raw(),
    copied = api.copyGroupPropertyValues(source);
  assert.deepEqual(copied, source);
  source.tags[0] = "changed";
  source.customData[0].value = "changed";
  assert.equal(copied.tags[0], "one");
  assert.equal(copied.customData[0].value, "");
  assert.equal(copied.customData[1].binary, "");
  assert(!("value" in copied.customData[2]));
  assert.equal(copied.customData[2].modified, "2026-02-03T04:05:06.123456789Z");
});
test("raw DTO refuses missing required fields, wrong nullable kinds and unsupported metadata shapes", () => {
  const base = raw();
  for (const key of Object.keys(base)) {
    const source = { ...base };
    delete source[key];
    invalid(() => api.copyGroupPropertyValues(source));
  }
  for (const change of [
    { uuid: "root" },
    { name: "x\0y" },
    { notes: 7 },
    { tags: null },
    { tags: ["x\0y"] },
    { searchingSetting: 0 },
    { expiryEnabled: "true" },
    { autoTypeSetting: undefined },
    { autoTypeSequence: 4 },
    { searchingInherited: null },
    { autoTypeInherited: 0 },
    { autoTypeInheritedSequence: null },
    { iconIndex: -1 },
    { iconIndex: 4_294_967_296 },
    { iconIndex: 0.5 },
    { customIcon: "invalid" },
    { customData: null },
  ])
    invalid(() => api.copyGroupPropertyValues(raw(change)));
});
test("custom metadata canonical base64 and exclusive kinds are validated linearly", () => {
  for (const binary of ["", "AA==", "AQ==", "AAA=", "AAE=", "AAH/", "aGVsbG8="]) {
    const source = raw({ customData: [{ key: "data", binary }] });
    assert.equal(api.copyGroupPropertyValues(source).customData[0].binary, binary);
  }
  for (const binary of [
    "A",
    "AA",
    "AA=",
    "AA===",
    "AB==",
    "AAB=",
    "=AAA",
    "AA A",
    "AA-_",
    "éAAA",
    "====",
  ]) {
    invalid(() => api.copyGroupPropertyValues(raw({ customData: [{ key: "data", binary }] })));
  }
  for (const customData of [
    [{ key: "a", value: "", binary: "" }],
    [{ key: "a", value: null }],
    [{ key: "a", binary: null }],
    [{ key: "a", extra: 1 }],
    [{ key: 1 }],
    [{ key: "a" }, { key: "a" }],
    Array(2),
  ])
    invalid(() => api.copyGroupPropertyValues(raw({ customData })));
});
test("group metadata count, raw bytes and aggregate admission limits are enforced", () => {
  const entries = Array.from({ length: 4096 }, (_, i) => ({ key: String(i) }));
  assert.equal(api.copyGroupPropertyValues(raw({ customData: entries })).customData.length, 4096);
  invalid(() => api.copyGroupPropertyValues(raw({ customData: [...entries, { key: "extra" }] })));
  invalid(() => api.copyGroupPropertyValues(raw({ customData: [{ key: "中".repeat(1366) }] })));
  invalid(() =>
    api.copyGroupPropertyValues(
      raw({ customData: [{ key: "big", value: "x".repeat(1_048_577) }] }),
    ),
  );
  invalid(() =>
    api.copyGroupPropertyValues(
      raw({
        customData: Array.from({ length: 4 }, (_, i) => ({
          key: String(i),
          value: "x".repeat(1_048_576),
        })),
      }),
    ),
  );
  invalid(() =>
    api.copyGroupPropertyValues(
      raw({ customData: [{ key: "binary", binary: Buffer.alloc(1_048_577).toString("base64") }] }),
    ),
  );
});
test("whole patches copy every nested value and preserve exact removal identity", () => {
  const source = {
    name: " literal ",
    notes: "",
    tags: ["one", "one"],
    searching: "disabled",
    expiry: { kind: "at", value: "2028-02-29T12:34:56.123456789Z" },
    autoType: { enabled: "inherit", sequence: { kind: "override", value: "  {TITLE}  " } },
    icon: { kind: "custom", uuid: other },
    customDataRemove: ["", " ", "A;\0|B"],
  };
  const copied = api.copyGroupPropertiesPatch(source);
  assert.deepEqual(copied, source);
  source.tags[0] = "changed";
  source.autoType.sequence.value = "changed";
  source.icon.uuid = uuid;
  source.customDataRemove[0] = "changed";
  assert.equal(copied.tags[0], "one");
  assert.equal(copied.autoType.sequence.value, "  {TITLE}  ");
  assert.equal(copied.icon.uuid, other);
  assert.equal(copied.customDataRemove[0], "");
});
test("patches reject unknown fields, malformed selections and overlong UTF8 values", () => {
  for (const value of [
    null,
    [],
    { unknown: 1 },
    { name: null },
    { notes: "x\0y" },
    { name: "中".repeat(1366) },
    { tags: ["x\0y"] },
    { tags: Array(4097).fill("a") },
    { searching: "false" },
    { autoType: [] },
    { autoType: { other: 1 } },
    { autoType: { enabled: "default" } },
    { autoType: { sequence: { kind: "inherit", value: "" } } },
    { autoType: { sequence: { kind: "override", value: "x\0y" } } },
    { autoType: { sequence: { kind: "override", value: "x".repeat(65537) } } },
    { customDataRemove: ["a", "a"] },
    { customDataRemove: [null] },
    { customDataRemove: Array(2) },
    { customDataRemove: ["x".repeat(4097)] },
    { customDataRemove: Array(4097).fill("a") },
  ])
    invalid(() => api.copyGroupPropertiesPatch(value));
});
test("UTC expiry requires a real calendar, no leap second and years 1 through 9999", () => {
  for (const value of [
    "0001-01-01T00:00:00Z",
    "2028-02-29T23:59:59.123456789Z",
    "9999-12-31T23:59:59Z",
  ])
    assert.equal(
      api.copyGroupPropertiesPatch({ expiry: { kind: "at", value } }).expiry.value,
      value,
    );
  for (const value of [
    "0000-01-01T00:00:00Z",
    "10000-01-01T00:00:00Z",
    "2027-02-29T00:00:00Z",
    "1900-02-29T00:00:00Z",
    "2028-02-30T00:00:00Z",
    "2028-04-31T00:00:00Z",
    "2028-01-01T24:00:00Z",
    "2028-01-01T00:00:60Z",
    "2028-01-01T00:00:00+08:00",
    "2028-01-01",
    "2028-01-01T00:00:00.1234567890Z",
  ])
    invalid(() => api.copyGroupPropertiesPatch({ expiry: { kind: "at", value } }));
});
test("untouched raw legacy tags, dormant expiry, inherited sequence and unknown icon stay omitted", () => {
  for (const change of [
    {},
    { expiryEnabled: false },
    { expiryEnabled: true },
    { autoTypeSequence: null },
    { autoTypeSequence: "" },
    { autoTypeSequence: " \t " },
    { iconIndex: 4_294_967_295 },
    { iconIndex: 7, customIcon: uuid },
    { notes: "" },
  ]) {
    const source = raw(change);
    assert.deepEqual(api.buildGroupPropertiesPatch(source, local(source)), {});
  }
  const source = raw({ customData: [] }),
    draft = local(source);
  draft.name = "new";
  assert.deepEqual(api.buildGroupPropertiesPatch(source, draft), { name: "new" });
});
test("one local draft combines general, AutoType, icon, expiry and exact custom-data removal", () => {
  const source = raw(),
    draft = local(source);
  Object.assign(draft, {
    name: " new ",
    notes: "literal",
    tags: "one, two; two",
    searching: "enabled",
    expiryEnabled: true,
    expiryLocal: "2028-02-29T12:34:56",
    autoType: "disabled",
    autoTypeSequenceMode: "override",
    autoTypeSequence: " \t{TITLE}\n ",
    icon: { kind: "builtIn", index: 68 },
    customDataRemove: ["", " "],
  });
  const patch = api.buildGroupPropertiesPatch(source, draft);
  assert.equal(patch.name, " new ");
  assert.deepEqual(patch.tags, ["one", "two", "two"]);
  assert.deepEqual(patch.autoType, {
    enabled: "disabled",
    sequence: { kind: "override", value: " \t{TITLE}\n " },
  });
  assert.deepEqual(patch.icon, { kind: "builtIn", index: 68 });
  assert.deepEqual(patch.customDataRemove, ["", " "]);
  assert.match(patch.expiry.value, /Z$/);
  draft.customDataRemove[0] = "changed";
  assert.equal(patch.customDataRemove[0], "");
});
test("local expiry refuses normalized calendars and DST gaps while preserving untouched subsecond dates", () => {
  const previous = process.env.TZ;
  try {
    process.env.TZ = "America/New_York";
    const source = raw();
    for (const expiryLocal of [
      "2027-02-29T01:00:00",
      "2028-04-31T01:00:00",
      "2027-03-14T02:30:00",
      "0000-01-01T00:00:00",
    ]) {
      const draft = local(source);
      Object.assign(draft, { expiryEnabled: true, expiryLocal });
      invalid(() => api.buildGroupPropertiesPatch(source, draft));
    }
    const draft = local(source);
    draft.expiryEnabled = true;
    assert.deepEqual(api.buildGroupPropertiesPatch(source, draft).expiry, {
      kind: "at",
      value: source.expiry,
    });
  } finally {
    if (previous === undefined) delete process.env.TZ;
    else process.env.TZ = previous;
  }
});
test("local removals must refer to exact originating keys and icons cover all 69 values", () => {
  const source = raw();
  for (const keys of [["missing"], ["", ""], ["TEXT"]]) {
    const draft = local(source);
    draft.customDataRemove = keys;
    invalid(() => api.buildGroupPropertiesPatch(source, draft));
  }
  for (let index = 0; index < 69; index++)
    assert.deepEqual(api.copyGroupPropertyIcon({ kind: "builtIn", index }), {
      kind: "builtIn",
      index,
    });
  for (const icon of [
    { kind: "builtIn", index: 69 },
    { kind: "builtIn", index: -1 },
    { kind: "custom", uuid: "bad" },
    { kind: "default", extra: 1 },
  ])
    invalid(() => api.copyGroupPropertyIcon(icon));
  assert(
    api.sameGroupPropertyIcon(
      { kind: "custom", uuid },
      { kind: "custom", uuid: uuid.toUpperCase() },
    ),
  );
});
