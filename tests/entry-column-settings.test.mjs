import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const {
  prepareEntryColumnChoices,
  copyEntryColumnChoiceResult,
  sameEntryColumnChoices,
  entryColumnsMenuEnabled,
} = await import("../src/lib/utils/entry-column-settings.ts");
const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
const { t } = await import("../src/lib/i18n/index.ts");
const state = (id, visible = false, width = 140) => ({ id, visible, width });
const builtins = [
  { id: "title", label: "Title" },
  { id: "username", label: "Username" },
];
const menu = (extra = {}) =>
  buildToolbarMenuItems({
    locale: "en",
    detailVisible: false,
    busy: false,
    canConfigureColumns: true,
    ...extra,
  });

test("complete names-only catalog preserves saved order, unknown IDs and defaults without reading values", () => {
  const saved = [
    state("custom:Old", true, 170),
    state("future:column", false, 220),
    state("title", true, 0),
  ];
  for (const row of saved) {
    for (const name of ["value", "password", "notes", "attachments", "totp"]) {
      Object.defineProperty(row, name, {
        enumerable: true,
        get() {
          throw new Error(`Forbidden ${name}`);
        },
      });
    }
  }
  const catalog = prepareEntryColumnChoices(saved, builtins, ["New", "New", 'A"]']);
  assert.deepEqual(catalog, [
    { ...state("custom:Old", true, 170), label: "Old" },
    { ...state("future:column", false, 220), label: "future:column" },
    { ...state("title", true, 0), label: "Title" },
    { ...state("username"), label: "Username" },
    { ...state("custom:New"), label: "New" },
    { ...state('custom:A"]'), label: 'A"]' },
  ]);
  catalog[0].width = 300;
  assert.equal(saved[0].width, 170);
  assert.deepEqual(prepareEntryColumnChoices([], [{ id: "title", label: "标题" }], []), [
    { ...state("title", false, 0), label: "标题" },
  ]);
});

test("catalog refuses malformed, duplicate, sparse, oversized and aggregate-label inputs as a whole", () => {
  for (const saved of [
    [state("title", true, 0), state("title", false, 100)],
    [state("")],
    [state("username", true, 0)],
    [state("username", true, 29)],
    [state("username", true, 401)],
    [state("username", true, 30.5)],
    [state("username", true, Infinity)],
    [state("username", 1)],
    [state("username", true, "100")],
    [undefined],
    new Array(2),
  ])
    assert.equal(prepareEntryColumnChoices(saved, builtins, []), null);
  assert.equal(prepareEntryColumnChoices([], [...builtins, builtins[0]], []), null);
  assert.equal(prepareEntryColumnChoices([], [{ id: "title", label: null }], []), null);
  assert.equal(prepareEntryColumnChoices([], builtins, [undefined]), null);
  assert.equal(prepareEntryColumnChoices([], [], []), null);
  const names = Array.from({ length: 8191 }, (_, index) => `Field${index}`);
  assert.equal(prepareEntryColumnChoices([], [builtins[0]], names).length, 8192);
  assert.equal(prepareEntryColumnChoices([], builtins, names), null);
  const label = "L".repeat(1024 * 1024);
  assert.equal(
    prepareEntryColumnChoices(
      [],
      [
        { id: "a", label },
        { id: "b", label },
      ],
      [],
    ),
    null,
  );
});

test("application requires a complete unique permutation and returns only copied settings metadata", () => {
  const catalog = prepareEntryColumnChoices([state("title", true, 0)], builtins, ["Project"]);
  const payload = [
    state("custom:Project", true, 400),
    state("username", false, 30),
    state("title", true, 0),
  ];
  for (const row of payload)
    Object.defineProperty(row, "value", {
      enumerable: true,
      get() {
        throw new Error("Forbidden value");
      },
    });
  const result = copyEntryColumnChoiceResult(catalog, payload);
  assert.deepEqual(
    result.map((row) => row.id),
    ["custom:Project", "username", "title"],
  );
  for (const row of result) assert.deepEqual(Object.keys(row).sort(), ["id", "visible", "width"]);
  payload[0].width = 200;
  assert.equal(result[0].width, 400);
  for (const invalid of [
    null,
    [],
    payload.slice(1),
    [...payload, state("extra")],
    [payload[0], payload[0], payload[2]],
    [state("unknown"), payload[1], payload[2]],
    [state("custom:Project", true, 0), payload[1], payload[2]],
    [state("custom:Project", "true"), payload[1], payload[2]],
    [state("custom:Project", true, NaN), payload[1], payload[2]],
    new Array(3),
  ])
    assert.equal(copyEntryColumnChoiceResult(catalog, invalid), null);
  assert.equal(
    copyEntryColumnChoiceResult([catalog[0], catalog[0]], [payload[2], payload[2]]),
    null,
  );
  assert.equal(
    sameEntryColumnChoices(
      catalog,
      catalog.map((row) => ({ ...row, label: "Changed locale" })),
    ),
    true,
  );
  assert.equal(sameEntryColumnChoices(catalog, [...catalog].reverse()), false);
  assert.equal(
    sameEntryColumnChoices(
      catalog,
      catalog.map((row) => ({ ...row, visible: !row.visible })),
    ),
    false,
  );
  assert.equal(
    sameEntryColumnChoices(
      catalog,
      catalog.map((row) => ({ ...row, width: row.width + 1 })),
    ),
    false,
  );
});

test("localized View configuration leaf follows capability and refuses ambiguous or cascade actions", () => {
  for (const locale of ["en", "zh-CN"]) {
    for (const busy of [false, true])
      for (const canConfigureColumns of [false, true]) {
        const tree = menu({ locale, busy, canConfigureColumns });
        const views = tree.filter((item) => item.id === "view");
        assert.equal(views.length, 1);
        const leaves = views[0].children.filter((item) => item.id === "configure-columns");
        assert.equal(leaves.length, 1);
        assert.equal(leaves[0].label, locale === "en" ? "Configure columns" : "配置列");
        assert.equal(leaves[0].disabled, busy || !canConfigureColumns);
        assert.equal(
          entryColumnsMenuEnabled(tree, "configure-columns"),
          !busy && canConfigureColumns,
        );
      }
    for (const [key, vars] of [
      ["colconfig.count", { shown: 100, matched: 101, total: 205 }],
      ["colconfig.pages", { page: 2, pages: 3 }],
      ["colconfig.pageRange", { first: 101, last: 200, matched: 205 }],
      ["colconfig.invalidWidth", { label: "Project", count: 2 }],
    ])
      assert.doesNotMatch(t(locale, key, vars), /\{\w+\}/);
  }
  assert.equal(
    entryColumnsMenuEnabled(
      buildToolbarMenuItems({ locale: "en", detailVisible: false, busy: false }),
      "configure-columns",
    ),
    false,
  );
  for (const id of ["view", "columns", "configure-columns-extra", ""])
    assert.equal(entryColumnsMenuEnabled(menu(), id), false);
  for (const level of [0, 1])
    for (const kind of ["missing", "duplicate", "disabled"]) {
      const tree = menu().filter((item) => item.id === "view");
      const list = level === 0 ? tree : tree[0].children;
      const target = list.find((item) => item.id === (level === 0 ? "view" : "configure-columns"));
      if (kind === "missing") list.splice(list.indexOf(target), 1);
      if (kind === "duplicate") list.push(structuredClone(target));
      if (kind === "disabled") target.disabled = true;
      assert.equal(entryColumnsMenuEnabled(tree, "configure-columns"), false, `${level}/${kind}`);
    }
  const tree = menu();
  tree
    .find((item) => item.id === "view")
    .children.find((item) => item.id === "configure-columns").children = [{ id: "forged" }];
  assert.equal(entryColumnsMenuEnabled(tree, "configure-columns"), false);
});
