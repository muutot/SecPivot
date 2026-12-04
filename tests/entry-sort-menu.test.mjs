import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";

register("./lib-alias-loader.mjs", new URL("./helpers/", import.meta.url));
const { prepareEntrySortMenu, entrySortColumnAction, resolveEntrySortMenuAction } =
  await import("../src/lib/utils/entry-sort-menu.ts");
const { buildToolbarMenuItems } = await import("../src/lib/utils/menu-items.ts");
const columns = [
  { id: "title", label: "Title" },
  { id: "password", label: "Password", sortable: false },
  { id: 'custom:A"/中', label: "Project" },
];
const menu = (extra = {}) =>
  buildToolbarMenuItems({
    locale: "en",
    detailVisible: false,
    busy: false,
    entrySortMenu: prepareEntrySortMenu(columns, "title", "asc", true),
    ...extra,
  });

test("sort catalog copies only displayed sortable metadata and preserves unusual IDs and order", () => {
  const source = columns.map((row) => ({ ...row }));
  for (const row of source)
    Object.defineProperty(row, "value", {
      enumerable: true,
      get() {
        throw new Error("Forbidden field value");
      },
    });
  const model = prepareEntrySortMenu(source, "title", "desc", true);
  assert.deepEqual(model, {
    columns: [
      { id: "title", label: "Title" },
      { id: 'custom:A"/中', label: "Project" },
    ],
    column: "title",
    direction: "desc",
    enabled: true,
  });
  source[0].label = "Changed";
  assert.equal(model.columns[0].label, "Title");
  assert.deepEqual(prepareEntrySortMenu([], "title", "asc", false).columns, []);
  for (const source of [
    null,
    [columns[0], columns[0]],
    [undefined],
    new Array(2),
    [{ id: "", label: "Empty" }],
    [{ id: "x", label: 1 }],
    [{ id: "x", label: "X", sortable: "true" }],
  ]) {
    assert.equal(prepareEntrySortMenu(source, "title", "asc", true), null);
  }
  const many = Array.from({ length: 256 }, (_, index) => ({
    id: `custom:${index}`,
    label: `Column${index}`,
  }));
  assert.equal(prepareEntrySortMenu(many, "title", "asc", true).columns.length, 256);
  assert.equal(prepareEntrySortMenu([...many, columns[0]], "title", "asc", true), null);
  assert.equal(
    prepareEntrySortMenu([{ id: "x", label: "L".repeat(65536) }], "x", "asc", true),
    null,
  );
  assert.equal(prepareEntrySortMenu(columns, "title", "invalid", true), null);
});

test("localized complete Sorting menu reflects column/direction and disables unavailable states", () => {
  for (const locale of ["en", "zh-CN"])
    for (const direction of ["asc", "desc"]) {
      for (const databaseOrder of [false, true])
        for (const busy of [false, true])
          for (const enabled of [false, true]) {
            const model = prepareEntrySortMenu(columns, "title", direction, enabled);
            const tree = menu({ locale, databaseOrder, busy, entrySortMenu: model });
            const branch = tree
              .find((item) => item.id === "view")
              .children.filter((item) => item.id === "entry-sorting");
            assert.equal(branch.length, 1);
            assert.equal(branch[0].label, locale === "en" ? "Sorting" : "排序");
            assert.equal(branch[0].disabled, busy || !enabled);
            assert.deepEqual(
              branch[0].children.map((item) => item.id),
              [
                entrySortColumnAction("title"),
                entrySortColumnAction('custom:A"/中'),
                "entry-sort-ascending",
                "entry-sort-descending",
              ],
            );
            for (const leaf of branch[0].children) {
              assert.equal(leaf.disabled, busy || !enabled);
              const expected =
                !databaseOrder &&
                (leaf.id === entrySortColumnAction("title") ||
                  leaf.id ===
                    (direction === "asc" ? "entry-sort-ascending" : "entry-sort-descending"));
              assert.equal(leaf.checked, expected);
              assert.equal(resolveEntrySortMenuAction(tree, leaf.id) !== null, !busy && enabled);
            }
          }
    }
  for (const entrySortMenu of [null, prepareEntrySortMenu([], "title", "asc", true)]) {
    const tree = menu({ entrySortMenu });
    assert.equal(resolveEntrySortMenuAction(tree, "entry-sort-ascending"), null);
  }
  const hidden = menu({ entrySortMenu: prepareEntrySortMenu(columns, "hidden", "asc", true) });
  assert.equal(resolveEntrySortMenuAction(hidden, "entry-sort-ascending"), null);
  assert.deepEqual(resolveEntrySortMenuAction(hidden, entrySortColumnAction("title")), {
    column: "title",
  });
});

test("canonical column actions reject malformed, alternate-encoded, absent and unrelated IDs", () => {
  const tree = menu();
  assert.deepEqual(resolveEntrySortMenuAction(tree, entrySortColumnAction('custom:A"/中')), {
    column: 'custom:A"/中',
  });
  for (const id of [
    "view",
    "entry-sorting",
    "entry-sort-ascending-extra",
    "entry-sort-column:null",
    "entry-sort-column:[]",
    'entry-sort-column:""',
    'entry-sort-column: "title"',
    'entry-sort-column:"ti\\u0074le"',
    "entry-sort-column:title",
    entrySortColumnAction("password"),
    entrySortColumnAction("missing"),
  ]) {
    assert.equal(resolveEntrySortMenuAction(tree, id), null, id);
  }
});

test("exact View/Sorting/leaf ancestry rejects missing, duplicate, disabled and cascade-only actions", () => {
  for (const level of [0, 1, 2])
    for (const kind of ["missing", "duplicate", "disabled"]) {
      const tree = menu().filter((item) => item.id === "view");
      const branch = tree[0].children.find((item) => item.id === "entry-sorting");
      const lists = [tree, tree[0].children, branch.children];
      const ids = ["view", "entry-sorting", "entry-sort-descending"];
      const target = lists[level].find((item) => item.id === ids[level]);
      if (kind === "missing") lists[level].splice(lists[level].indexOf(target), 1);
      if (kind === "duplicate") lists[level].push(structuredClone(target));
      if (kind === "disabled") target.disabled = true;
      assert.equal(
        resolveEntrySortMenuAction(tree, "entry-sort-descending"),
        null,
        `${level}/${kind}`,
      );
    }
  const tree = menu();
  tree
    .find((item) => item.id === "view")
    .children.find((item) => item.id === "entry-sorting")
    .children.find((item) => item.id === "entry-sort-descending").children = [{ id: "forged" }];
  assert.equal(resolveEntrySortMenuAction(tree, "entry-sort-descending"), null);
});
