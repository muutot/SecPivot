import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const expansion = await import("../src/lib/utils/group-expansion.ts");
const previous = await import("../src/lib/utils/group-previous-parent.ts");
const reorder = await import("../src/lib/utils/group-reorder.ts");
const search = await import("../src/lib/utils/group-search-menu.ts");
const profiles = await import("../src/lib/utils/search-profiles.ts");
const g = (uuid, parentUuid, children = [], extra = {}) => ({
  uuid,
  parentUuid,
  name: uuid,
  children,
  entries: [],
  ...extra,
});
function tree() {
  return g("root", null, [
    g("a", "root", [g("x", "a"), g("y", "a")], { previousParentUuid: "b" }),
    g("b", "root"),
    g("bin", "root", [g("deleted", "bin")], { isRecycleBin: true }),
  ]);
}
const profile = (name, query = { text: "synthetic" }) => ({ name, query });

test("recursive expansion uses exact preorder scopes and preserves the root anchor", () => {
  const root = tree(),
    before = structuredClone(root),
    context = expansion.buildGroupExpansionContext(root);
  assert.equal(context.root, root);
  assert.deepEqual(expansion.planGroupExpansion(root, "a", context), ["a", "x", "y"]);
  assert.deepEqual(expansion.planGroupExpansion(root, "root", context), [
    "a",
    "x",
    "y",
    "b",
    "bin",
    "deleted",
  ]);
  assert.deepEqual(expansion.planGroupExpansion(root, "bin", context), ["bin", "deleted"]);
  for (const id of ["x", "b", "missing"])
    assert.equal(expansion.planGroupExpansion(root, id, context), null);
  assert.equal(expansion.planGroupExpansion(structuredClone(root), "a", context), null);
  assert.deepEqual(root, before);
  assert.equal(expansion.resolveGroupExpansionAction("expand-recursive"), true);
  assert.equal(expansion.resolveGroupExpansionAction("collapse-recursive"), false);
  for (const id of ["expand", "collapse", "delete", "collapse-recursive/child"])
    assert.equal(expansion.resolveGroupExpansionAction(id), null);
});
test("metadata walks refuse duplicate sparse missing-parent and oversized trees", () => {
  for (const change of ["duplicate", "sparse", "parent", "missing", "oversize"]) {
    const root = tree();
    if (change === "duplicate") root.children[1].uuid = "a";
    if (change === "sparse") delete root.children[0];
    if (change === "parent") root.children[0].parentUuid = "b";
    if (change === "missing") root.children[0].children = null;
    if (change === "oversize") root.children = new Array(100001);
    assert.equal(expansion.buildGroupExpansionContext(root), null, change);
    assert.equal(previous.buildGroupPreviousParentContext(root), null, change);
    const context = reorder.buildGroupReorderContext(root);
    assert.equal(context.duplicateEligible.size, 0, change);
    assert.equal(context.sortAvailable.size, 0, change);
    assert.equal(context.previousParents.size, 0, change);
  }
});
test("a deep metadata tree uses bounded iterative ranges without reading entry values", () => {
  const root = g("root", null),
    depth = 4096;
  let parent = root;
  for (let i = 0; i < depth; i++) {
    const child = g(`g${i}`, parent.uuid);
    Object.defineProperty(child, "entries", {
      get() {
        assert.fail("metadata walk read entries");
      },
    });
    parent.children = [child];
    parent = child;
  }
  const context = expansion.buildGroupExpansionContext(root);
  assert.equal(context.groups.length, depth + 1);
  assert.equal(expansion.planGroupExpansion(root, "root", context).length, depth);
  assert.equal(previous.buildGroupPreviousParentContext(root).groups.length, depth + 1);
});
test("previous-parent actions reject self descendants bins current parent and stale contexts", () => {
  const root = tree();
  assert.deepEqual(previous.planGroupPreviousParent(root, "a"), {
    uuid: "a",
    parentUuid: "b",
    beforeUuid: null,
  });
  for (const target of ["a", "x", "root", "bin", "deleted", "missing", "", "x".repeat(37)]) {
    root.children[0].previousParentUuid = target;
    assert.equal(previous.planGroupPreviousParent(root, "a"), null, target);
  }
  root.children[0].previousParentUuid = "b";
  const context = previous.buildGroupPreviousParentContext(root);
  assert.equal(previous.planGroupPreviousParent(structuredClone(root), "a", context), null);
  root.children[2].children[0].previousParentUuid = "b";
  assert.equal(previous.planGroupPreviousParent(root, "deleted"), null);
});
test("duplication sorting and previous-parent menu availability derives from one complete tree", () => {
  const root = tree(),
    context = reorder.buildGroupReorderContext(root);
  assert.deepEqual([...context.duplicateEligible].sort(), ["a", "b", "x", "y"]);
  assert.deepEqual([...context.sortAvailable.get("a")], ["children", "recursive"]);
  assert.deepEqual([...context.sortAvailable.get("root")], ["children", "recursive"]);
  assert.equal(context.sortAvailable.has("bin"), false);
  assert.equal(context.previousParents.get("a"), "b");
  root.children[0].children.push(g("nested-bin", "a", [], { isRecycleBin: true }));
  assert.equal(reorder.buildGroupReorderContext(root).duplicateEligible.has("a"), false);
  for (const mode of ["children", "recursive"])
    assert.equal(reorder.resolveGroupSortAction(`sort-${mode}`), mode);
  for (const id of ["sort", "children", "sort-delete", "sort-recursive/child"])
    assert.equal(reorder.resolveGroupSortAction(id), null);
});
test("saved search catalogs keep exact names four fixed actions and independent query copies", () => {
  const root = tree(),
    names = ["Z10", "Z2", "Case", "case", 'quotes"/|:;', "lone\ud800", "😀"],
    saved = names.map((n) => profile(n)),
    before = structuredClone(saved);
  const context = search.buildGroupSearchContext(root, saved, "en", true);
  assert.equal(context.root, root);
  assert.equal(context.sourceProfiles, saved);
  assert.equal(context.actions.size, names.length * 4 + 1);
  assert.deepEqual(saved, before);
  assert(
    context.profiles.findIndex((p) => p.name === "Z2") <
      context.profiles.findIndex((p) => p.name === "Z10"),
  );
  for (const name of names)
    for (const command of ["findDatabase", "findGroup", "openDatabase", "openGroup"]) {
      const id = profiles.searchProfileAction(name, command),
        first = search.resolveGroupSearchAction(context, id),
        second = search.resolveGroupSearchAction(context, id);
      assert.equal(first.id, id);
      assert.equal(first.profile.name, name);
      assert.equal(first.range, command.endsWith("Group") ? "selectedGroup" : "database");
      assert.equal(first.open, command.startsWith("open"));
      assert.notEqual(first.profile.query, second.profile.query);
      first.profile.query.text = "changed editor draft";
      assert.equal(second.profile.query.text, "synthetic");
    }
  for (const id of [
    "saved-searches",
    "delete",
    "find-in-group/child",
    profiles.searchProfileAction("missing", "findGroup"),
  ])
    assert.equal(search.resolveGroupSearchAction(context, id), null);
});
test("malformed catalogs reject all dynamic actions while retaining independent Find", () => {
  for (const catalog of [
    null,
    {},
    [profile("a"), profile("a")],
    [profile("")],
    [profile("nul\0")],
    [profile("n".repeat(4097))],
    [profile("bad", { text: 1 })],
    [profile("bad", { text: "x", tags: [] })],
    [profile("first"), undefined],
    new Array(1),
    new Array(1001),
  ]) {
    const context = search.buildGroupSearchContext(tree(), catalog, "en", true);
    assert.equal(context.profilesUnavailable, true);
    assert.equal(context.profiles.length, 0);
    assert.equal(context.actions.size, 1);
    assert.equal(search.resolveGroupSearchAction(context, "find-in-group").open, true);
  }
});
test("catalog byte and profile-count boundaries admit exact supported data or refuse atomically", () => {
  const saved = Array.from({ length: 1000 }, (_, i) => profile(`profile${i}`));
  assert.equal(search.buildGroupSearchContext(tree(), saved, "en", true).actions.size, 4001);
  const large = Array.from({ length: 300 }, (_, i) =>
    profile(`profile${i}`, { text: "界".repeat(1600) }),
  );
  const context = search.buildGroupSearchContext(tree(), large, "zh-CN", true);
  assert.equal(context.profilesUnavailable, true);
  assert.equal(context.actions.size, 1);
});
test("invalid and native-only direct finds refuse while admitted Open actions remain editable", () => {
  const saved = [
    profile("invalid", { text: "[", regex: true }),
    profile("native", { text: "synthetic", field: "password" }),
  ];
  const context = search.buildGroupSearchContext(tree(), saved, "en", false);
  for (const name of ["invalid", "native"]) {
    assert.equal(
      search.resolveGroupSearchAction(context, profiles.searchProfileAction(name, "findGroup")),
      null,
    );
    assert.equal(
      search.resolveGroupSearchAction(context, profiles.searchProfileAction(name, "openGroup"))
        .open,
      true,
    );
  }
});
