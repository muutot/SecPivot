import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const previous = await import("../src/lib/utils/entry-previous-parent.ts");
const reorder = await import("../src/lib/utils/entry-reorder.ts");
const move = await import("../src/lib/utils/entry-move-group.ts");
const navigation = await import("../src/lib/utils/entry-parent-navigation.ts");
const id = (n) => "12345678-1234-4234-8234-" + n.toString(16).padStart(12, "0");
const A = id(1),
  B = id(2),
  BIN = id(3),
  NEST = id(4),
  E = [0, 1, 2, 3, 4, 5, 6, 7].map((n) => id(100 + n));
const entry = (uuid, groupUuid, previousParentUuid = null) => ({
  uuid,
  groupUuid,
  previousParentUuid,
});
const group = (uuid, parentUuid, entries = [], children = [], extra = {}) => ({
  uuid,
  parentUuid,
  name: uuid,
  entries,
  children,
  ...extra,
});
function fixture() {
  return group(
    "root",
    null,
    [entry(E[0], "root", A)],
    [
      group(A, "root", [
        entry(E[1], A, B),
        entry(E[2], A, "root"),
        entry(E[3], A, A),
        entry(E[4], A, id(999)),
        entry(E[5], A),
      ]),
      group(B, "root", [entry(E[6], B, A)]),
      group(BIN, "root", [entry(E[7], BIN, A)], [group(NEST, BIN)], { isRecycleBin: true }),
    ],
  );
}
const vectors = [
  {
    selected: [2],
    up: [2, 1, 3, 4, 5],
    down: [1, 3, 2, 4, 5],
    top: [2, 1, 3, 4, 5],
    bottom: [1, 3, 4, 5, 2],
  },
  {
    selected: [2, 3],
    up: [2, 3, 1, 4, 5],
    down: [1, 4, 2, 3, 5],
    top: [2, 3, 1, 4, 5],
    bottom: [1, 4, 5, 2, 3],
  },
  {
    selected: [2, 4],
    up: [2, 1, 4, 3, 5],
    down: [1, 3, 2, 5, 4],
    top: [2, 4, 1, 3, 5],
    bottom: [1, 3, 5, 2, 4],
  },
  {
    selected: [1, 3],
    up: [1, 2, 3, 4, 5],
    down: [2, 1, 4, 3, 5],
    top: [1, 3, 2, 4, 5],
    bottom: [2, 4, 5, 1, 3],
  },
  {
    selected: [3, 5],
    up: [1, 3, 2, 5, 4],
    down: [1, 2, 3, 4, 5],
    top: [3, 5, 1, 2, 4],
    bottom: [1, 2, 4, 3, 5],
  },
  {
    selected: [1, 2, 3, 4, 5],
    up: [1, 2, 3, 4, 5],
    down: [1, 2, 3, 4, 5],
    top: [1, 2, 3, 4, 5],
    bottom: [1, 2, 3, 4, 5],
  },
];
for (const v of vectors)
  for (const movement of ["top", "up", "down", "bottom"]) {
    test("saved entry order " + movement + " selection " + v.selected.join(","), () => {
      const root = fixture(),
        before = structuredClone(root),
        plan = reorder.planEntriesReorder(
          root,
          [...v.selected].reverse().map((n) => E[n]),
          movement,
        );
      assert.deepEqual(
        plan.order,
        v[movement].map((n) => E[n]),
      );
      assert.deepEqual(
        plan.selected,
        v.selected.map((n) => E[n]),
      );
      assert.equal(plan.changed, v[movement].some((n, i) => n !== i + 1) ? v.selected.length : 0);
      assert.deepEqual(root, before);
    });
  }
test("reorder deduplicates in native source order and resolves only four fixed leaves", () => {
  const root = fixture(),
    plan = reorder.planEntriesReorder(root, [E[4], E[2], E[4]], "top");
  assert.deepEqual(plan.selected, [E[2], E[4]]);
  assert.equal(plan.changed, 2);
  for (const m of ["top", "up", "down", "bottom"])
    assert.equal(reorder.resolveEntryReorderAction("entry-reorder-" + m), m);
  for (const m of ["up", "entry-reorder", "entry-reorder-up/child", "entry-reorder-delete"])
    assert.equal(reorder.resolveEntryReorderAction(m), null);
  assert.deepEqual(
    [...reorder.availableEntryReorders(root, [E[1], E[3]])],
    ["top", "down", "bottom"],
  );
});
test("previous-parent mixed destinations root and duplicates are one complete immutable plan", () => {
  const root = fixture(),
    before = structuredClone(root);
  assert.deepEqual(previous.planEntriesPreviousParent(root, [E[6], E[2], E[1], E[6]]), [
    { uuid: E[6], sourceGroupUuid: B, parentUuid: A },
    { uuid: E[2], sourceGroupUuid: A, parentUuid: "root" },
    { uuid: E[1], sourceGroupUuid: A, parentUuid: B },
  ]);
  assert.deepEqual(root, before);
  for (const bad of [
    E[3],
    E[4],
    E[5],
    E[7],
    id(999),
    "",
    null,
    "00000000-0000-0000-0000-000000000000",
  ])
    assert.equal(previous.planEntriesPreviousParent(root, [E[1], bad]), null);
});
test("all metadata planners refuse stale ownership sparse duplicates nil IDs and malformed parents", () => {
  for (const kind of [
    "parent",
    "duplicateGroup",
    "duplicateEntry",
    "caseDuplicate",
    "sparseEntry",
    "sparseGroup",
    "nilEntry",
    "nilGroup",
    "missingChildren",
    "missingEntries",
    "entryParent",
  ]) {
    const root = fixture();
    if (kind === "parent") root.children[1].parentUuid = A;
    if (kind === "duplicateGroup") root.children[1].uuid = A;
    if (kind === "duplicateEntry") root.children[1].entries[0].uuid = E[1];
    if (kind === "caseDuplicate") {
      root.children[0].entries[0].uuid = id(0xabcdef);
      root.children[1].entries[0].uuid = id(0xabcdef).toUpperCase();
    }
    if (kind === "sparseEntry") delete root.children[0].entries[0];
    if (kind === "sparseGroup") delete root.children[0];
    if (kind === "nilEntry") root.entries[0].uuid = "00000000-0000-0000-0000-000000000000";
    if (kind === "nilGroup") root.children[0].uuid = "00000000-0000-0000-0000-000000000000";
    if (kind === "missingChildren") root.children[1].children = null;
    if (kind === "missingEntries") root.children[1].entries = null;
    if (kind === "entryParent") root.children[0].entries[0].groupUuid = B;
    assert.equal(previous.buildEntryPreviousParentContext(root), null, kind);
    assert.equal(reorder.buildEntryReorderContext(root), null, kind);
    assert.equal(move.planEntriesMoveToGroup(root, [E[1]], B), null, kind);
    assert.equal(navigation.planEntryParentNavigation(root, E[1]), null, kind);
  }
  const root = fixture(),
    context = reorder.buildEntryReorderContext(root),
    replacement = structuredClone(root);
  assert.equal(reorder.planEntriesReorder(replacement, [E[1]], "bottom", context), null);
  assert.equal(move.planEntriesMoveToGroup(replacement, [E[1]], B, context), null);
  assert.equal(navigation.planEntryParentNavigation(replacement, E[1], context), null);
});
test("selection and bin boundaries refuse atomically while root rearrangement remains valid", () => {
  const root = fixture();
  root.entries.push(entry(id(200), "root"));
  assert.deepEqual(reorder.planEntriesReorder(root, [E[0]], "bottom").order, [id(200), E[0]]);
  for (const selected of [
    [],
    new Array(10001),
    [E[1], E[6]],
    [E[7]],
    [E[1], "bad"],
    [null],
    new Array(1),
  ])
    assert.equal(reorder.planEntriesReorder(root, selected, "up"), null);
  for (const selected of [[], new Array(10001), [E[7]], [E[1], "bad"], [null], new Array(1)]) {
    assert.equal(move.planEntriesMoveToGroup(root, selected, B), null);
    assert.equal(move.availableEntryMoveGroupTargets(root, selected), null);
  }
  for (const target of [BIN, NEST, id(999), null, ""])
    assert.equal(move.planEntriesMoveToGroup(root, [E[1]], target), null);
});
test("mixed move skips same parent and appends deduplicated captured row order with exact source orders", () => {
  const root = fixture(),
    before = structuredClone(root),
    plan = move.planEntriesMoveToGroup(root, [E[6], E[4], E[1], E[4], E[0]], B);
  assert.deepEqual(plan.selected, [E[6], E[4], E[1], E[0]]);
  assert.equal(plan.changed, 3);
  assert.deepEqual(plan.moves, [
    { uuid: E[4], sourceGroupUuid: A, parentUuid: B },
    { uuid: E[1], sourceGroupUuid: A, parentUuid: B },
    { uuid: E[0], sourceGroupUuid: "root", parentUuid: B },
  ]);
  assert.deepEqual(
    [...plan.orders],
    [
      [A, [E[2], E[3], E[5]]],
      ["root", []],
      [B, [E[6], E[4], E[1], E[0]]],
    ],
  );
  assert.equal(move.planEntriesMoveToGroup(root, [E[6], E[6]], B).changed, 0);
  assert.equal(move.planEntriesMoveToGroup(root, [E[1]], "root").changed, 1);
  assert.deepEqual(root, before);
});
test("choices preserve preorder full paths root mapping current source and actual-bin exclusion", () => {
  const root = fixture();
  root.name = "";
  root.children[0].name = "A / quoted";
  root.children[1].name = "";
  const choices = move.buildEntryMoveGroupChoices(root, [E[1]], "Database", "Unnamed");
  assert.deepEqual(choices, [
    { uuid: "root", name: "Database", path: "Database" },
    { uuid: B, name: "Unnamed", path: "Database / Unnamed" },
  ]);
  assert.deepEqual([...move.availableEntryMoveGroupTargets(root, [E[1], E[6]])], ["root", A, B]);
  const context = reorder.buildEntryReorderContext(root);
  assert.equal(
    move.buildEntryMoveGroupChoices(structuredClone(root), [E[1]], "Root", "Unnamed", context),
    null,
  );
});
test("chooser handles 130 destinations and long complete paths without truncation", () => {
  const root = fixture();
  for (let n = 0; n < 130; n++)
    root.children.push(group(id(1000 + n), "root", [], [], { name: "Destination " + n }));
  let parent = root.children[1];
  for (let n = 0; n < 20; n++) {
    const child = group(id(2000 + n), parent.uuid, [], [], { name: "long " + "界".repeat(100) });
    parent.children.push(child);
    parent = child;
  }
  const choices = move.buildEntryMoveGroupChoices(root, [E[1]], "Root", "Unnamed");
  assert.equal(choices.length, 152);
  assert.equal(choices.find((c) => c.uuid === parent.uuid).path.split(" / ").length, 22);
  assert(choices.find((c) => c.uuid === parent.uuid).path.endsWith(parent.name));
});
test("chooser refuses invalid Unicode NUL names byte limits and aggregate paths", () => {
  for (const name of ["bad\0name", "lone\ud800", "\udc00", "界".repeat(1366), "x".repeat(4097)]) {
    const root = fixture();
    root.children[1].name = name;
    assert.equal(move.buildEntryMoveGroupChoices(root, [E[1]], "Root", "Unnamed"), null);
  }
  const root = fixture();
  let parent = root.children[1];
  for (let n = 0; n < 5; n++) {
    const child = group(id(5000 + n), parent.uuid, [], [], { name: "x".repeat(4096) });
    parent.children.push(child);
    parent = child;
  }
  assert.equal(move.buildEntryMoveGroupChoices(root, [E[1]], "Root", "Unnamed"), null);
  assert.equal(
    move.buildEntryMoveGroupChoices(fixture(), [E[1]], "x".repeat(4097), "Unnamed"),
    null,
  );
});
test("identity planners never access credential values attachments or history", () => {
  const root = fixture();
  for (const g of [root, ...root.children])
    for (const e of g.entries)
      for (const field of [
        "password",
        "username",
        "title",
        "url",
        "history",
        "attachments",
        "fields",
      ])
        Object.defineProperty(e, field, {
          get() {
            assert.fail("identity planner read " + field);
          },
        });
  assert(previous.buildEntryPreviousParentContext(root));
  assert(reorder.buildEntryReorderContext(root));
  assert(move.buildEntryMoveGroupChoices(root, [E[1]], "Root", "Unnamed"));
  assert(navigation.planEntryParentNavigation(root, E[7]));
});
test("parent navigation uses current parent root-null and actual bin identity", () => {
  const root = fixture();
  for (const [entryUuid, groupUuid, selectedGroupUuid] of [
    [E[0], "root", null],
    [E[1], A, A],
    [E[7], BIN, BIN],
  ])
    assert.deepEqual(navigation.planEntryParentNavigation(root, entryUuid), {
      entryUuid,
      groupUuid,
      selectedGroupUuid,
    });
  for (const bad of [E[4] + "/child", id(999), null, ""])
    assert.equal(navigation.planEntryParentNavigation(root, bad), null);
});
