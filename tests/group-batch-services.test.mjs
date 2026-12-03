import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const storage = new Map();
globalThis.localStorage = {
  getItem: (k) => storage.get(k) ?? null,
  setItem: (k, v) => storage.set(k, String(v)),
  removeItem: (k) => storage.delete(k),
};
globalThis.window = globalThis;
const sessions = new Map(),
  calls = [],
  pending = [];
let active = null,
  sequence = 0,
  delayConfig = false;
const a = "12345678-1234-4234-8234-123456789abc",
  b = "12345678-1234-4234-8234-123456789abd",
  x = "12345678-1234-4234-8234-123456789abe",
  copy = "12345678-1234-4234-8234-123456789abf",
  token = "12345678-1234-4234-8234-123456789ab0";
const g = (uuid, parentUuid, children = [], extra = {}) => ({
  uuid,
  parentUuid,
  name: uuid,
  children,
  entries: [],
  isExpanded: true,
  ...extra,
});
function snapshot(id, revision = 1, readOnly = false) {
  return {
    path: `C:/synthetic/${id}.kdbx`,
    fileName: `${id}.kdbx`,
    revision,
    dirty: false,
    readOnly,
    customIcons: {},
    root: g("root", null, [g(a, "root", [g(x, a)], { previousParentUuid: b }), g(b, "root")]),
  };
}
globalThis.__TAURI_INTERNALS__ = {
  invoke(command, args = {}) {
    calls.push({ command, args });
    if (command === "open_vault") {
      active = `synthetic-groups-${++sequence}`;
      const state = snapshot(active);
      sessions.set(active, state);
      return Promise.resolve({ sessionId: active, state });
    }
    if (command === "close_all_vaults") {
      sessions.clear();
      active = null;
      return Promise.resolve();
    }
    if (command === "list_sessions")
      return Promise.resolve(
        [...sessions.keys()]
          .sort((l, r) => Number(r === active) - Number(l === active))
          .map((id) => ({
            sessionId: id,
            path: sessions.get(id).path,
            fileName: sessions.get(id).fileName,
            dirty: false,
          })),
      );
    if (command === "set_active_session") {
      active = args.sessionId;
      return Promise.resolve(sessions.get(active));
    }
    if (command === "get_vault_state") return Promise.resolve(sessions.get(args.sessionId) ?? null);
    if (command === "refresh_remote_vault") {
      const state = snapshot(args.sessionId);
      state.databaseName = "Synthetic replacement";
      sessions.set(args.sessionId, state);
      return Promise.resolve(state);
    }
    if (command === "set_config" && !delayConfig) return Promise.resolve(args.config);
    if (command === "clear_saved_credential") return Promise.resolve();
    if (
      ![
        "set_config",
        "entry_quick_edit_offer",
        "group_expansion_offer",
        "duplicate_group",
        "sort_groups",
        "move_group_previous_parent",
        "set_group_subtree_expanded",
      ].includes(command)
    )
      return Promise.reject(Error(`Unexpected synthetic command ${command}`));
    return new Promise((resolve, reject) => pending.push({ command, args, resolve, reject }));
  },
};
const { vault } = await import("../src/lib/services/vault.ts");
const commands = [
  "duplicate_group",
  "sort_groups",
  "move_group_previous_parent",
  "set_group_subtree_expanded",
];
async function fixture() {
  delayConfig = false;
  await vault.closeAll();
  await vault.open("C:/synthetic/open.kdbx", "synthetic-master");
  calls.length = 0;
  pending.length = 0;
  return vault.getActiveSessionId();
}
async function waiting(command) {
  for (let turn = 0; turn < 100; turn++) {
    const p = pending.find((p) => p.command === command && !p.used);
    if (p) {
      p.used = true;
      return p;
    }
    await new Promise((resolve) => setImmediate(resolve));
  }
  assert.fail(`No pending synthetic ${command}`);
}
function begin(command, guard = () => true) {
  if (command === "duplicate_group") return vault.duplicateGroup(a, 1, guard);
  if (command === "sort_groups") return vault.sortGroups("root", "recursive", 1, guard);
  if (command === "move_group_previous_parent") return vault.moveGroupPreviousParent(a, 1, guard);
  return vault.setGroupSubtreeExpanded(a, false, 1, guard);
}
function reply(command, id, changed = 1) {
  const state = snapshot(id, 1 + Number(changed > 0));
  if (command === "duplicate_group") {
    state.root.children.splice(1, 0, g(copy, "root"));
    return { uuid: copy, entryCount: 0, state };
  }
  if (command === "set_group_subtree_expanded")
    return {
      changed,
      delta: {
        kind: "groupsExpanded",
        groups: { [a]: false, [x]: false },
        revision: state.revision,
        statusRevision: 0,
        dirty: false,
        readOnly: false,
        modifiedAt: "",
      },
    };
  if (command === "move_group_previous_parent") {
    const moved = state.root.children.shift();
    moved.parentUuid = b;
    moved.previousParentUuid = "root";
    state.root.children[0].children = [moved];
  }
  return { changed, state };
}
async function settledStrict(settled, label) {
  let outcome,
    unexpected = false;
  settled.then((value) => {
    outcome = value;
  });
  for (let turn = 0; turn < 100; turn++) {
    for (const p of pending.filter((p) => commands.includes(p.command) && !p.used)) {
      unexpected = true;
      p.used = true;
      p.reject(Error(`Unexpected stale-source mutation ${label}`));
    }
    if (outcome) {
      assert.equal(unexpected, false, `Unexpected stale-source mutation ${label}`);
      return outcome;
    }
    await new Promise((resolve) => setImmediate(resolve));
  }
  for (const p of pending.filter((p) => !p.used)) {
    p.used = true;
    p.reject(Error(`Synthetic settlement timeout ${label}`));
  }
  assert.fail(`Synthetic settlement timeout ${label}`);
}
test("complete duplicate sort previous-parent and expansion services admit exact IPC and raw publications", async () => {
  for (const command of commands) {
    const id = await fixture(),
      operation = begin(command);
    const offer = await waiting(
      command === "set_group_subtree_expanded" ? "group_expansion_offer" : "entry_quick_edit_offer",
    );
    offer.resolve({ revision: 1, token });
    const p = await waiting(command);
    assert.equal(p.args.sessionId, id);
    assert.equal(p.args.expectedRevision, 1);
    assert.equal(p.args.token, token);
    if (command === "set_group_subtree_expanded") {
      assert.equal(p.args.expanded, false);
      assert.equal(
        calls.some((c) => c.command === "set_config"),
        false,
      );
    } else {
      assert(
        calls.findIndex((c) => c.command === "set_config") <
          calls.findIndex((c) => c.command === command),
      );
    }
    p.resolve(reply(command, id));
    const result = await operation;
    assert.equal(result.state, vault.get());
    assert.equal(vault.get().revision, 2);
    if (command === "set_group_subtree_expanded") {
      assert.equal(vault.get().dirty, false);
      assert.equal(vault.get().root.children[0].isExpanded, false);
      assert.equal(vault.get().root.children[0].children[0].isExpanded, false);
    }
  }
});
test("sort and expansion no-op replies keep revision and preserve the admitted raw result", async () => {
  for (const command of ["sort_groups", "set_group_subtree_expanded"]) {
    const id = await fixture(),
      operation = begin(command);
    (
      await waiting(
        command === "set_group_subtree_expanded"
          ? "group_expansion_offer"
          : "entry_quick_edit_offer",
      )
    ).resolve({ revision: 1, token });
    (await waiting(command)).resolve(reply(command, id, 0));
    const result = await operation;
    assert.equal(result.changed, 0);
    assert.equal(result.state, vault.get());
    assert.equal(vault.get().revision, 1);
  }
});
test("all service yields reject caller loss active replacement ABA reload and close without late publication", async () => {
  for (const command of commands)
    for (const boundary of ["offer", "mutation"])
      for (const change of ["guard", "active", "aba", "epoch", "close"]) {
        const id = await fixture();
        let current = true;
        const settled = Promise.allSettled([begin(command, () => current)]);
        let p = await waiting(
          command === "set_group_subtree_expanded"
            ? "group_expansion_offer"
            : "entry_quick_edit_offer",
        );
        if (boundary === "mutation") {
          p.resolve({ revision: 1, token });
          p = await waiting(command);
        }
        if (change === "guard") current = false;
        if (change === "active" || change === "aba") {
          await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
          if (change === "aba") await vault.setActiveSession(id);
        }
        if (change === "epoch") await vault.refreshRemote();
        if (change === "close") await vault.closeAll();
        p.resolve(boundary === "offer" ? { revision: 1, token } : reply(command, id));
        assert.equal(
          (await settledStrict(settled, `${command}/${boundary}/${change}`))[0].status,
          "rejected",
        );
        assert.notEqual(vault.get()?.revision, 2);
      }
});
test("strict settings refusal prevents preference-consuming native group mutations", async () => {
  for (const command of commands.filter((c) => c !== "set_group_subtree_expanded")) {
    await fixture();
    delayConfig = true;
    const settled = Promise.allSettled([begin(command)]);
    (await waiting("entry_quick_edit_offer")).resolve({ revision: 1, token });
    (await waiting("set_config")).reject(Error("synthetic persistence refusal"));
    assert.equal((await settledStrict(settled, command))[0].status, "rejected");
    assert.equal(
      calls.some((c) => c.command === command),
      false,
    );
    assert.equal(vault.get().revision, 1);
  }
});
test("malformed result UUID counts revisions provenance and exact expansion maps never publish", async () => {
  for (const command of commands)
    for (const change of ["null", "revision", "count", "readonly", "shape"]) {
      const id = await fixture(),
        settled = Promise.allSettled([begin(command)]);
      (
        await waiting(
          command === "set_group_subtree_expanded"
            ? "group_expansion_offer"
            : "entry_quick_edit_offer",
        )
      ).resolve({ revision: 1, token });
      let result = reply(command, id);
      if (change === "null") result = null;
      else if (command === "set_group_subtree_expanded") {
        if (change === "revision") result.delta.revision = 9;
        if (change === "count") result.changed = 3;
        if (change === "readonly") result.delta.readOnly = "bad";
        if (change === "shape") delete result.delta.groups[x];
      } else {
        if (change === "revision") result.state.revision = 9;
        if (change === "readonly") result.state.readOnly = true;
        if (change === "count") {
          if (command === "duplicate_group") result.entryCount = -1;
          else result.changed = -1;
        }
        if (change === "shape") {
          if (command === "duplicate_group") result.uuid = a;
          else if (command === "move_group_previous_parent")
            result.state.root.children[0].children[0].previousParentUuid = b;
          else result.changed = 1.5;
        }
      }
      (await waiting(command)).resolve(result);
      assert.equal((await settledStrict(settled, `${command}/${change}`))[0].status, "rejected");
      assert.equal(vault.get().revision, 1);
    }
});
