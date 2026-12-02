import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { buildToolbarMenuItems, buildEntryMenuItems } =
  await import("../src/lib/utils/menu-items.ts");
const { tagViewAction } = await import("../src/lib/utils/tag-views.ts");
const { entryTagAction, buildEntryTagMenuModel } =
  await import("../src/lib/utils/entry-tag-menu.ts");
const flat = (rows) => rows.flatMap((row) => [row, ...flat(row.children ?? [])]);
test("shared toolbar tag rows preserve literal current IDs/counts/selection and disabled unavailable controls", () => {
  for (const locale of ["en", "zh-CN"])
    for (const busy of [false, true])
      for (const canSearch of [false, true]) {
        const tags = [
          { name: "item10", count: 10 },
          { name: "item2", count: 0 },
          { name: "Case", count: 1 },
        ];
        const rows = flat(
          buildToolbarMenuItems({
            detailVisible: false,
            busy,
            canSearch,
            locale,
            tagViews: tags,
            selectedTag: "Case",
          }),
        );
        for (const tag of tags) {
          const row = rows.find((row) => row.id === tagViewAction(tag.name));
          assert(row);
          assert.equal(row.checked, tag.name === "Case");
          assert.equal(row.disabled, busy || !canSearch);
          assert(row.label.includes(tag.name));
          assert(row.label.includes(String(tag.count)));
        }
        const sorted = rows.find((row) => row.id === "search-tags").children;
        assert(
          sorted.findIndex((row) => row.id === tagViewAction("item2")) <
            sorted.findIndex((row) => row.id === tagViewAction("item10")),
        );
        const missing = flat(
          buildToolbarMenuItems({
            detailVisible: false,
            busy,
            canSearch,
            locale,
            tagViews: tags,
            tagViewsUnavailable: true,
          }),
        );
        assert.equal(missing.find((row) => row.id === "search-tags-empty").disabled, true);
        assert(!missing.some((row) => row.id === tagViewAction("Case")));
      }
});
test("shared entry menu uses own-tag intersection/union and exposes safe quick-edit choices in both locales", () => {
  const tags = [
    { name: "Case", count: 2 },
    { name: "some", count: 1 },
    { name: "bad;tag", count: 1 },
    { name: "groupOnly", count: 0 },
  ];
  const model = buildEntryTagMenuModel(tags, [
    { uuid: "a", tagNames: ["Case", "some", "bad;tag"], tags: "" },
    { uuid: "b", tagNames: ["Case"], tags: "" },
  ]);
  for (const locale of ["en", "zh-CN"])
    for (const canEditTags of [false, true])
      for (const canQuickEdit of [false, true]) {
        const rows = flat(
          buildEntryMenuItems({
            entry: { username: "", password: "", url: "", favorite: false },
            selectedCount: 2,
            isDesktop: true,
            canEditTags,
            canQuickEdit,
            tagMenu: model,
            locale,
          }),
        );
        assert.equal(rows.find((row) => row.id === entryTagAction("add", "Case")).disabled, true);
        assert.equal(
          rows.find((row) => row.id === entryTagAction("add", "some")).disabled,
          !canEditTags,
        );
        assert.equal(
          rows.find((row) => row.id === entryTagAction("remove", "some")).disabled,
          !canEditTags,
        );
        assert.equal(
          rows.find((row) => row.id === entryTagAction("remove", "groupOnly")).disabled,
          true,
        );
        assert.equal(
          rows.find((row) => row.id === entryTagAction("add", "bad;tag")).disabled,
          true,
        );
        assert.equal(rows.find((row) => row.id === "entry-tag-new").disabled, !canEditTags);
        for (const id of [
          "entry-icon",
          "entry-color-standard",
          "entry-color-red",
          "entry-color-green",
          "entry-color-blue",
          "entry-color-yellow",
          "entry-color-custom",
          "entry-expire-now",
          "entry-expire-never",
        ])
          assert.equal(rows.find((row) => row.id === id).disabled, !canQuickEdit);
        assert(
          rows
            .filter((row) => row.id.startsWith("entry-tag") || row.id.startsWith("entry-color"))
            .every((row) => row.icon),
        );
      }
});
test("shared old-history maintenance command follows writable/busy permission and remains distinct from full history clearing", () => {
  for (const locale of ["en", "zh-CN"])
    for (const busy of [false, true])
      for (const canMaintain of [false, true]) {
        const rows = flat(
          buildToolbarMenuItems({ detailVisible: false, busy, canMaintain, locale }),
        );
        const row = rows.find((row) => row.id === "maintenance-old-history");
        assert(row);
        assert.equal(row.disabled, busy || !canMaintain);
        assert.notEqual(row.label, rows.find((row) => row.id === "clear-history")?.label);
      }
});
