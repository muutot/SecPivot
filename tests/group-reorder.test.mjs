import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const api = await import("../src/lib/utils/group-reorder.ts");
const g = (uuid, parentUuid, children = [], isRecycleBin = false) => ({
  uuid,
  parentUuid,
  name: "Same",
  children,
  entries: [],
  isRecycleBin,
});
function fixture() {
  return g("root", null, [
    g("a", "root"),
    g("bin", "root", [g("deleted", "bin")], true),
    g("b", "root", [g("x", "b"), g("y", "b"), g("z", "b")]),
    g("c", "root"),
    g("d", "root"),
  ]);
}
function apply(root, move) {
  const parents = [root, ...root.children];
  const parent = parents.find((p) => p.uuid === move.parentUuid);
  const at = parent.children.findIndex((g) => g.uuid === move.uuid),
    [source] = parent.children.splice(at, 1);
  const destination =
    move.beforeUuid === null
      ? parent.children.length
      : parent.children.findIndex((g) => g.uuid === move.beforeUuid);
  assert(destination >= 0);
  parent.children.splice(destination, 0, source);
  return parent.children.filter((g) => !g.isRecycleBin).map((g) => g.uuid);
}

test("four fixed group movements resolve only their exact leaf IDs", () => {
  assert.deepEqual(
    api.GROUP_REORDER_ACTIONS.map((a) => a.id),
    ["top", "up", "down", "bottom"],
  );
  for (const id of ["top", "up", "down", "bottom"])
    assert.equal(api.resolveGroupReorderAction("reorder-" + id), id);
  for (const id of [
    "rearrange",
    "top",
    "reorder-delete",
    "delete",
    "reorder-Up",
    "reorder-top/child",
  ])
    assert.equal(api.resolveGroupReorderAction(id), null);
});
test("complete root and nested sibling candidates produce all four official ordinary positions", () => {
  for (const [uuid, direction, expected] of [
    ["c", "top", ["c", "a", "b", "d"]],
    ["c", "up", ["a", "c", "b", "d"]],
    ["b", "down", ["a", "c", "b", "d"]],
    ["b", "bottom", ["a", "c", "d", "b"]],
    ["y", "top", ["y", "x", "z"]],
    ["y", "up", ["y", "x", "z"]],
    ["y", "down", ["x", "z", "y"]],
    ["y", "bottom", ["x", "z", "y"]],
  ]) {
    const root = fixture(),
      before = structuredClone(root),
      move = api.planGroupReorder(root, uuid, direction);
    assert(move);
    assert.deepEqual(root, before);
    assert.deepEqual(apply(root, move), expected);
  }
});
test("snapshot context excludes boundaries root bin ancestry and inconsistent parents", () => {
  const root = fixture(),
    context = api.buildGroupReorderContext(root);
  assert.equal(context.root, root);
  assert.deepEqual([...context.available.get("a")], ["down", "bottom"]);
  assert.deepEqual([...context.available.get("b")], ["top", "up", "down", "bottom"]);
  assert.deepEqual([...context.available.get("d")], ["top", "up"]);
  for (const id of ["root", "bin", "deleted", "missing"]) assert(!context.available.has(id));
  root.children[0].parentUuid = "missing";
  assert(!api.buildGroupReorderContext(root).available.has("a"));
});
test("first last only and invalid source actions are pure no-ops", () => {
  const root = fixture(),
    single = g("singleRoot", null, [g("only", "singleRoot")]);
  for (const [uuid, direction] of [
    ["a", "top"],
    ["a", "up"],
    ["d", "down"],
    ["d", "bottom"],
    ["root", "up"],
    ["bin", "top"],
    ["deleted", "bottom"],
    ["missing", "up"],
    ["b", "delete"],
  ])
    assert.equal(api.planGroupReorder(root, uuid, direction), null);
  for (const { id } of api.GROUP_REORDER_ACTIONS)
    assert.equal(api.planGroupReorder(single, "only", id), null);
});
