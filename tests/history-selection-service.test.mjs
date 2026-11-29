import assert from "node:assert/strict";
import { register } from "node:module";
import test from "node:test";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const storage = new Map();
globalThis.localStorage = {
  getItem: (key) => storage.get(key) ?? null,
  setItem: (key, value) => storage.set(key, String(value)),
  removeItem: (key) => storage.delete(key),
};
globalThis.window = globalThis;
const sessions = new Map();
const pending = [];
const calls = [];
let sequence = 0;
let active = null;
let failConfigWrite = false;
const selection = { index: 1, selectionToken: "synthetic-lifetime:4:synthetic-entry:1" };
function snapshot(id, revision = 1) {
  return {
    path: `C:/synthetic/${id}.kdbx`,
    fileName: `${id}.kdbx`,
    revision,
    dirty: revision > 1,
    readOnly: false,
    root: { uuid: "root", name: "", children: [], entries: [] },
    customIcons: {},
  };
}
const backend = {
  invoke(command, args = {}) {
    calls.push({ command, args });
    switch (command) {
      case "open_vault": {
        active = `synthetic-${++sequence}`;
        const state = snapshot(active);
        sessions.set(active, state);
        return Promise.resolve({ sessionId: active, state });
      }
      case "list_sessions":
        return Promise.resolve(
          [...sessions]
            .sort(([a], [b]) => Number(b === active) - Number(a === active))
            .map(([sessionId, s]) => ({
              sessionId,
              path: s.path,
              fileName: s.fileName,
              dirty: s.dirty,
            })),
        );
      case "close_all_vaults":
        sessions.clear();
        active = null;
        return Promise.resolve();
      case "set_active_session":
        active = args.sessionId;
        return Promise.resolve(sessions.get(active));
      case "get_vault_state":
        return Promise.resolve(sessions.get(args.sessionId) ?? null);
      case "refresh_remote_vault": {
        const state = { ...snapshot(args.sessionId), databaseName: "Synthetic replacement" };
        sessions.set(args.sessionId, state);
        return Promise.resolve(state);
      }
      case "get_entry_history":
      case "get_history_website_rules":
      case "get_history_entry_properties":
      case "update_entry_flags":
      case "update_entry_autotype":
      case "update_custom_field":
      case "update_entries":
      case "add_attachments":
      case "update_entry":
      case "save_entry":
      case "move_entry":
      case "clear_all_history":
      case "delete_entry":
      case "delete_entries":
      case "restore_entry":
      case "restore_group":
      case "empty_recycle_bin":
      case "delete_group":
      case "restore_entry_version":
      case "delete_entry_history":
        return new Promise((resolve, reject) => pending.push({ command, args, resolve, reject }));
      case "set_config":
        if (failConfigWrite) return Promise.reject(new Error("Synthetic config write refusal"));
        return Promise.resolve(args.config);
      case "clear_saved_credential":
        return Promise.resolve();
      default:
        return Promise.reject(new Error(`Unexpected fixture command: ${command}`));
    }
  },
};
globalThis.__TAURI_INTERNALS__ = backend;
const { vault } = await import("../src/lib/services/vault.ts");
const { appSettings } = await import("../src/lib/services/settings.ts");
const { restoreGroupFlow, confirmEmptyRecycleBinFlow, confirmDeleteGroupFlow } =
  await import("../src/lib/services/group-flows.ts");
async function fixture() {
  await vault.closeAll();
  await vault.open("C:/synthetic/open.kdbx", "synthetic-master");
  pending.length = 0;
  calls.length = 0;
  return vault.getActiveSessionId();
}

test("permanent deletion captures origin before settings flush and rejects a disposed lifetime", async () => {
  const original = appSettings.flush;
  try {
    for (const kind of ["entry", "entries", "group"]) {
      for (const mode of ["success", "closed", "replaced", "flush-failure"]) {
        const owner = await fixture();
        let release, refuse;
        let firstFlush = true;
        appSettings.flush = () => {
          if (!firstFlush) return original();
          firstFlush = false;
          return new Promise((a, b) => {
            release = a;
            refuse = b;
          });
        };
        const outcome = Promise.allSettled([
          vault.callInSession(owner, () =>
            kind === "entry"
              ? vault.deleteEntry("synthetic-target", true)
              : kind === "entries"
                ? vault.deleteEntries(["synthetic-target"], true)
                : vault.deleteGroup("synthetic-target", true),
          ),
        ]);
        assert.equal(pending.length, 0);
        if (mode === "closed") await vault.closeAll();
        else if (mode === "replaced") await vault.refreshRemote();
        else await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
        const activeBefore = vault.getActiveSessionId();
        if (mode === "flush-failure") refuse(new Error("Synthetic config refusal"));
        else release();
        await new Promise(setImmediate);
        if (mode === "success") {
          assert.equal(pending[0].args.permanent, true);
          assert.equal(pending[0].args.sessionId, owner);
          pending[0].resolve(snapshot(owner, 2));
        } else assert.equal(pending.length, 0);
        assert.equal((await outcome)[0].status, mode === "success" ? "fulfilled" : "rejected");
        assert.equal(vault.getActiveSessionId(), activeBefore);
        appSettings.flush = original;
      }
    }
  } finally {
    appSettings.flush = original;
  }
});

test("actual failed config write refuses deletion, retains the latest preference and allows retry", async () => {
  const owner = await fixture();
  const before = vault.get();
  appSettings.updateDatabase("recycleBinCollapse", true);
  failConfigWrite = true;
  try {
    await assert.rejects(
      vault.deleteEntry("synthetic-target", true),
      /设置未能保存|Settings could not be saved/,
    );
    assert.equal(pending.length, 0);
    assert.equal(vault.get(), before);
  } finally {
    failConfigWrite = false;
    appSettings.destroy();
  }
  await appSettings.flush(true);
  assert.equal(
    calls.filter((c) => c.command === "set_config").at(-1).args.config.database.recycleBinCollapse,
    true,
  );
  const retry = vault.callInSession(owner, () => vault.deleteEntry("synthetic-target", true));
  await new Promise(setImmediate);
  assert.equal(pending[0].args.permanent, true);
  assert.equal(pending[0].args.sessionId, owner);
  pending[0].resolve(snapshot(owner, 2));
  assert.equal((await retry).revision, 2);
});

test("history read retains the exact token and originating session", async () => {
  const id = await fixture();
  const request = vault.getEntryHistory("synthetic-entry");
  assert.deepEqual(pending[0].args, { uuid: "synthetic-entry", sessionId: id });
  const history = [{ ...selection, title: "Synthetic selected" }];
  pending[0].resolve(history);
  assert.equal(await request, history);
});

test("history properties bind exact selection and origin without state publication", async () => {
  const owner = await fixture();
  await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
  const task = vault.callInSession(owner, () =>
    vault.getHistoryEntryProperties("synthetic-entry", selection),
  );
  assert.deepEqual(pending[0].args, {
    sessionId: owner,
    request: { uuid: "synthetic-entry", ...selection },
  });
  const pair = {
    version: { autoType: null, overrideUrl: null },
    current: {
      autoType: {
        enabled: false,
        defaultSequence: "",
        dataTransferObfuscation: 1,
        associations: [],
      },
      overrideUrl: "cmd://synthetic/{PASSWORD}",
    },
  };
  pending[0].resolve(pair);
  assert.equal(await task, pair);
  assert.equal(vault.get().revision, 1);
});

test("history properties reject closed/replaced responses and browser reads", async () => {
  for (const replace of [false, true]) {
    await fixture();
    const task = Promise.allSettled([
      vault.getHistoryEntryProperties("synthetic-entry", selection),
    ]);
    if (replace) await vault.refreshRemote();
    else await vault.closeAll();
    pending[0].resolve({
      version: { autoType: null, overrideUrl: null },
      current: { autoType: null, overrideUrl: null },
    });
    assert.equal((await task)[0].status, "rejected");
  }
  delete globalThis.__TAURI_INTERNALS__;
  try {
    await assert.rejects(vault.getHistoryEntryProperties("synthetic-entry", selection));
  } finally {
    globalThis.__TAURI_INTERNALS__ = backend;
  }
});

test("metadata history mutations keep exact requests and originating sessions", async () => {
  for (const autoType of [false, true]) {
    const owner = await fixture();
    await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
    const other = vault.getActiveSessionId();
    const input = {
      enabled: false,
      defaultSequence: " {USERNAME} ",
      associations: [{ window: " Synthetic * ", sequence: "{PASSWORD}" }],
    };
    const flags = {
      overrideUrl: " cmd://synthetic/{PASSWORD} ",
      qualityCheck: false,
      foregroundColor: " #112233 ",
    };
    const task = vault.callInSession(owner, () =>
      autoType
        ? vault.updateEntryAutoType("synthetic-entry", input)
        : vault.updateEntryFlags("synthetic-entry", flags),
    );
    assert.equal(pending[0].command, autoType ? "update_entry_autotype" : "update_entry_flags");
    assert.deepEqual(pending[0].args, {
      sessionId: owner,
      uuid: "synthetic-entry",
      ...(autoType ? { input } : flags),
    });
    pending[0].resolve(snapshot(owner, 2));
    assert.equal((await task).revision, 2);
    assert.equal(vault.getActiveSessionId(), other);
    assert.equal(vault.get().revision, 1);
  }
});

test("metadata history no-op replies stay clean and closed-origin replies are refused", async () => {
  for (const autoType of [false, true]) {
    const owner = await fixture();
    const run = () =>
      autoType
        ? vault.updateEntryAutoType("synthetic-entry", { enabled: true, associations: [] })
        : vault.updateEntryFlags("synthetic-entry", {});
    const task = run();
    pending[0].resolve(snapshot(owner, 1));
    assert.equal((await task).revision, 1);
    assert.equal(vault.get().dirty, false);
    const late = Promise.allSettled([run()]);
    await vault.closeAll();
    pending[1].resolve(snapshot(owner, 2));
    assert.equal((await late)[0].status, "rejected");
    assert.equal(vault.get(), null);
  }
});

test("custom field requests retain exact text, protection and originating sessions", async () => {
  for (const protectedField of [false, true]) {
    const owner = await fixture();
    await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
    const other = vault.getActiveSessionId();
    const task = vault.callInSession(owner, () =>
      vault.updateCustomFieldValue(
        "synthetic-entry",
        " Source ",
        " synthetic value ",
        protectedField,
      ),
    );
    assert.equal(pending[0].command, "update_custom_field");
    assert.deepEqual(pending[0].args, {
      sessionId: owner,
      uuid: "synthetic-entry",
      name: " Source ",
      value: " synthetic value ",
      protected: protectedField,
    });
    pending[0].resolve(snapshot(owner, 2));
    assert.equal((await task).revision, 2);
    assert.equal(vault.getActiveSessionId(), other);
    assert.equal(vault.get().revision, 1);
  }
});

test("custom field no-op, refusal and closed-origin replies preserve renderer state", async () => {
  const owner = await fixture();
  const run = () => vault.updateCustomFieldValue("synthetic-entry", "Source", "", true);
  const noop = run();
  pending[0].resolve(snapshot(owner, 1));
  assert.equal((await noop).revision, 1);
  assert.equal(vault.get().dirty, false);
  const before = vault.get();
  const refused = Promise.allSettled([run()]);
  pending[1].reject(new Error("Synthetic field refusal"));
  assert.equal((await refused)[0].status, "rejected");
  assert.equal(vault.get(), before);
  const late = Promise.allSettled([run()]);
  await vault.closeAll();
  pending[2].resolve(snapshot(owner, 2));
  assert.equal((await late)[0].status, "rejected");
  assert.equal(vault.get(), null);
});

test("batch edit requests retain exact patches, duplicate targets and the originating session", async () => {
  const owner = await fixture();
  await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
  const other = vault.getActiveSessionId();
  const uuids = ["synthetic-entry", "synthetic-entry", "synthetic-other"];
  const patch = { password: " synthetic-new ", totp: "", clearExpires: true, tags: " one , two " };
  const task = vault.callInSession(owner, () => vault.updateEntries(uuids, patch));
  assert.equal(pending[0].command, "update_entries");
  assert.deepEqual(pending[0].args, { sessionId: owner, uuids, patch });
  pending[0].resolve(snapshot(owner, 2));
  assert.equal((await task).revision, 2);
  assert.equal(vault.getActiveSessionId(), other);
  assert.equal(vault.get().revision, 1);
});

test("batch edit no-op, refusal and closed-origin replies preserve renderer state", async () => {
  const owner = await fixture();
  const run = () => vault.updateEntries(["synthetic-entry"], {});
  const noop = run();
  pending[0].resolve(snapshot(owner, 1));
  assert.equal((await noop).revision, 1);
  assert.equal(vault.get().dirty, false);
  const before = vault.get();
  const refused = Promise.allSettled([run()]);
  pending[1].reject(new Error("Synthetic batch refusal"));
  assert.equal((await refused)[0].status, "rejected");
  assert.equal(vault.get(), before);
  const late = Promise.allSettled([run()]);
  await vault.closeAll();
  pending[2].resolve(snapshot(owner, 2));
  assert.equal((await late)[0].status, "rejected");
  assert.equal(vault.get(), null);
});

test("attachment edits retain exact names, empty bytes, duplicates and the originating session", async () => {
  const owner = await fixture();
  await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
  const other = vault.getActiveSessionId();
  const attachments = [
    { name: " padded.bin ", data: "AQID" },
    { name: "empty.bin", data: "" },
    { name: " padded.bin ", data: "CQgH" },
  ];
  const task = vault.callInSession(owner, () =>
    vault.addAttachments("synthetic-entry", attachments),
  );
  assert.equal(pending[0].command, "add_attachments");
  assert.deepEqual(pending[0].args, { sessionId: owner, uuid: "synthetic-entry", attachments });
  pending[0].resolve(snapshot(owner, 2));
  assert.equal((await task).revision, 2);
  assert.equal(vault.getActiveSessionId(), other);
  assert.equal(vault.get().revision, 1);
});

test("attachment edit no-op, refusal and closed-origin replies preserve renderer state", async () => {
  const owner = await fixture();
  const run = () => vault.addAttachments("synthetic-entry", [{ name: "empty.bin", data: "" }]);
  const noop = run();
  pending[0].resolve(snapshot(owner, 1));
  assert.equal((await noop).revision, 1);
  assert.equal(vault.get().dirty, false);
  const before = vault.get();
  const refused = Promise.allSettled([run()]);
  pending[1].reject(new Error("Synthetic attachment refusal"));
  assert.equal((await refused)[0].status, "rejected");
  assert.equal(vault.get(), before);
  const late = Promise.allSettled([run()]);
  await vault.closeAll();
  pending[2].resolve(snapshot(owner, 2));
  assert.equal((await late)[0].status, "rejected");
  assert.equal(vault.get(), null);
});

test("full editor updates retain exact requests, UUIDs and the originating session", async () => {
  for (const modern of [false, true]) {
    const owner = await fixture();
    await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
    const other = vault.getActiveSessionId();
    const input = {
      groupUuid: "synthetic-destination",
      title: " Synthetic ",
      username: "",
      password: " synthetic-new ",
      url: "https://synthetic.example",
      notes: " synthetic note ",
      customFields: [{ name: "Source", value: "", protected: true }],
      attachments: [{ name: "empty.bin", data: "" }],
    };
    const request = {
      target: { mode: "edit", uuid: "synthetic-entry" },
      input,
      autoType: { enabled: false, associations: [] },
      flags: { qualityCheck: false },
    };
    const task = vault.callInSession(owner, () =>
      modern ? vault.saveEntry(request) : vault.updateEntry("synthetic-entry", input),
    );
    assert.equal(pending[0].command, modern ? "save_entry" : "update_entry");
    assert.deepEqual(
      pending[0].args,
      modern ? { sessionId: owner, request } : { sessionId: owner, uuid: "synthetic-entry", input },
    );
    pending[0].resolve(
      modern ? { uuid: "synthetic-entry", state: snapshot(owner, 2) } : snapshot(owner, 2),
    );
    const result = await task;
    assert.equal((modern ? result.state : result).revision, 2);
    if (modern) assert.equal(result.uuid, "synthetic-entry");
    assert.equal(vault.getActiveSessionId(), other);
    assert.equal(vault.get().revision, 1);
  }
});

test("full editor no-op, refusal and closed-origin replies preserve renderer state", async () => {
  for (const modern of [false, true]) {
    const owner = await fixture();
    const input = {
      groupUuid: "root",
      title: "Synthetic",
      username: "",
      password: "",
      url: "",
      notes: "",
    };
    const request = { target: { mode: "edit", uuid: "synthetic-entry" }, input };
    const run = () =>
      modern ? vault.saveEntry(request) : vault.updateEntry("synthetic-entry", input);
    const reply = (revision) =>
      modern
        ? { uuid: "synthetic-entry", state: snapshot(owner, revision) }
        : snapshot(owner, revision);
    const noop = run();
    pending[0].resolve(reply(1));
    const result = await noop;
    assert.equal((modern ? result.state : result).revision, 1);
    assert.equal(vault.get().dirty, false);
    const before = vault.get();
    const refused = Promise.allSettled([run()]);
    pending[1].reject(new Error("Synthetic full editor refusal"));
    assert.equal((await refused)[0].status, "rejected");
    assert.equal(vault.get(), before);
    const late = Promise.allSettled([run()]);
    await vault.closeAll();
    pending[2].resolve(reply(2));
    assert.equal((await late)[0].status, "rejected");
    assert.equal(vault.get(), null);
  }
});

test("entry movement retains exact destination and the originating session", async () => {
  const owner = await fixture();
  await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
  const other = vault.getActiveSessionId();
  const task = vault.callInSession(owner, () =>
    vault.moveEntry("synthetic-entry", "synthetic-destination"),
  );
  assert.equal(pending[0].command, "move_entry");
  assert.deepEqual(pending[0].args, {
    sessionId: owner,
    uuid: "synthetic-entry",
    groupUuid: "synthetic-destination",
  });
  pending[0].resolve(snapshot(owner, 2));
  assert.equal((await task).revision, 2);
  assert.equal(vault.getActiveSessionId(), other);
  assert.equal(vault.get().revision, 1);
});

test("entry movement no-op, refusal and closed-origin completion preserve renderer state", async () => {
  const owner = await fixture();
  const noop = vault.moveEntry("synthetic-entry", "root");
  pending[0].resolve(snapshot(owner));
  assert.equal((await noop).dirty, false);
  const before = vault.get();
  const refused = Promise.allSettled([vault.moveEntry("synthetic-entry", "synthetic-destination")]);
  pending[1].reject(new Error("Synthetic movement refusal"));
  assert.equal((await refused)[0].status, "rejected");
  assert.equal(vault.get(), before);
  const late = Promise.allSettled([vault.moveEntry("synthetic-entry", "synthetic-destination")]);
  await vault.closeAll();
  pending[2].resolve(snapshot(owner, 2));
  assert.equal((await late)[0].status, "rejected");
  assert.equal(vault.get(), null);
});

test("history restore and deletion refusal retain the selected request for retry", async () => {
  for (const restore of [false, true]) {
    const owner = await fixture();
    const mutate = () =>
      restore
        ? vault.restoreEntryVersion("synthetic-entry", selection)
        : vault.deleteEntryHistory("synthetic-entry", selection);
    const before = vault.get();
    const refused = Promise.allSettled([mutate()]);
    assert.equal(pending[0].command, restore ? "restore_entry_version" : "delete_entry_history");
    assert.deepEqual(pending[0].args, { sessionId: owner, uuid: "synthetic-entry", ...selection });
    pending[0].reject(new Error("Synthetic history publication refusal"));
    assert.equal((await refused)[0].status, "rejected");
    assert.equal(vault.get(), before);
    const retry = mutate();
    assert.deepEqual(pending[1].args, pending[0].args);
    pending[1].resolve(snapshot(owner, 2));
    assert.equal((await retry).revision, 2);
    assert.equal(vault.get().revision, 2);
  }
});

test("history purge retains its originating session and returns the native count", async () => {
  const owner = await fixture();
  await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
  const other = vault.getActiveSessionId();
  const task = vault.callInSession(owner, () => vault.clearAllHistory());
  assert.equal(pending[0].command, "clear_all_history");
  assert.deepEqual(pending[0].args, { sessionId: owner });
  pending[0].resolve({ cleared: 2, state: snapshot(owner, 2) });
  assert.equal(await task, 2);
  assert.equal(vault.getActiveSessionId(), other);
  assert.equal(vault.get().revision, 1);
});

test("history purge zero count, refusal and closed-origin replies preserve renderer state", async () => {
  const owner = await fixture();
  const noop = vault.clearAllHistory();
  pending[0].resolve({ cleared: 0, state: snapshot(owner) });
  assert.equal(await noop, 0);
  assert.equal(vault.get().dirty, false);
  const before = vault.get();
  const refused = Promise.allSettled([vault.clearAllHistory()]);
  pending[1].reject(new Error("Synthetic purge refusal"));
  assert.equal((await refused)[0].status, "rejected");
  assert.equal(vault.get(), before);
  const late = Promise.allSettled([vault.clearAllHistory()]);
  await vault.closeAll();
  pending[2].resolve({ cleared: 2, state: snapshot(owner, 2) });
  assert.equal((await late)[0].status, "rejected");
  assert.equal(vault.get(), null);
});

test("entry deletion retains exact identities, duplicates and the originating session", async () => {
  for (const batch of [false, true]) {
    const owner = await fixture();
    await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
    const other = vault.getActiveSessionId();
    const uuids = ["synthetic-entry", "synthetic-entry"];
    const task = vault.callInSession(owner, () =>
      batch ? vault.deleteEntries(uuids) : vault.deleteEntry(uuids[0]),
    );
    await new Promise(setImmediate);
    assert.equal(pending[0].command, batch ? "delete_entries" : "delete_entry");
    assert.deepEqual(
      pending[0].args,
      batch
        ? { sessionId: owner, uuids, permanent: false }
        : { sessionId: owner, uuid: uuids[0], permanent: false },
    );
    pending[0].resolve(snapshot(owner, 2));
    assert.equal((await task).revision, 2);
    assert.equal(vault.getActiveSessionId(), other);
    assert.equal(vault.get().revision, 1);
  }
});

test("entry deletion empty, refused and closed-origin replies preserve renderer state", async () => {
  for (const batch of [false, true]) {
    const owner = await fixture();
    if (batch) {
      const empty = vault.deleteEntries([]);
      await new Promise(setImmediate);
      assert.deepEqual(pending[0].args, { sessionId: owner, uuids: [], permanent: false });
      pending[0].resolve(snapshot(owner));
      assert.equal((await empty).dirty, false);
      pending.length = 0;
    }
    const run = () =>
      batch ? vault.deleteEntries(["synthetic-entry"]) : vault.deleteEntry("synthetic-entry");
    const before = vault.get();
    const refused = Promise.allSettled([run()]);
    await new Promise(setImmediate);
    pending[0].reject(new Error("Synthetic deletion refusal"));
    assert.equal((await refused)[0].status, "rejected");
    assert.equal(vault.get(), before);
    const late = Promise.allSettled([run()]);
    await new Promise(setImmediate);
    await vault.closeAll();
    pending[1].resolve(snapshot(owner, 2));
    assert.equal((await late)[0].status, "rejected");
    assert.equal(vault.get(), null);
  }
});

test("recycle restoration sends the exact UUID to its parked origin", async () => {
  const owner = await fixture();
  await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
  const other = vault.getActiveSessionId();
  const task = vault.callInSession(owner, () => vault.restoreEntry("synthetic-recycled-entry"));
  assert.equal(pending[0].command, "restore_entry");
  assert.deepEqual(pending[0].args, { uuid: "synthetic-recycled-entry", sessionId: owner });
  pending[0].resolve(snapshot(owner, 2));
  assert.equal((await task).revision, 2);
  assert.equal(vault.getActiveSessionId(), other);
  assert.equal(vault.get().revision, 1);
  await vault.setActiveSession(owner);
  assert.equal(vault.get().revision, 2);
});

test("recycle restoration refusal preserves state; obsolete replies cannot replace current state", async () => {
  for (const replace of [false, true]) {
    const owner = await fixture();
    const before = vault.get();
    const refused = Promise.allSettled([vault.restoreEntry("synthetic-recycled-entry")]);
    pending[0].reject(new Error("Synthetic restore refusal"));
    assert.equal((await refused)[0].status, "rejected");
    assert.equal(vault.get(), before);
    const late = Promise.allSettled([vault.restoreEntry("synthetic-recycled-entry")]);
    if (replace) await vault.refreshRemote();
    else await vault.closeAll();
    pending[1].resolve(snapshot(owner, 99));
    const [outcome] = await late;
    if (replace) {
      assert.equal(outcome.status, "fulfilled");
      assert.equal(outcome.value, vault.get());
      assert.equal(vault.get().databaseName, "Synthetic replacement");
      assert.equal(vault.get().revision, 1);
    } else {
      assert.equal(outcome.status, "rejected");
      assert.equal(vault.get(), null);
    }
  }
  await vault.closeAll();
  calls.length = 0;
  await assert.rejects(vault.restoreEntry("synthetic-recycled-entry"));
  assert.equal(calls.length, 0);
});

test("group restoration forwards the exact group and publishes only its parked origin", async () => {
  const owner = await fixture();
  await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
  const other = vault.getActiveSessionId();
  const task = vault.callInSession(owner, () => vault.restoreGroup("synthetic-recycled-group"));
  assert.equal(pending[0].command, "restore_group");
  assert.deepEqual(pending[0].args, { uuid: "synthetic-recycled-group", sessionId: owner });
  pending[0].resolve(snapshot(owner, 2));
  assert.equal((await task).revision, 2);
  assert.equal(vault.getActiveSessionId(), other);
  assert.equal(vault.get().revision, 1);
  await vault.setActiveSession(owner);
  assert.equal(vault.get().revision, 2);
});

test("group restoration preserves refused state and cannot refill closed or replaced origins", async () => {
  for (const replace of [false, true]) {
    const owner = await fixture();
    const before = vault.get();
    const refused = Promise.allSettled([vault.restoreGroup("synthetic-recycled-group")]);
    pending[0].reject(new Error("Synthetic group refusal"));
    assert.equal((await refused)[0].status, "rejected");
    assert.equal(vault.get(), before);
    const late = Promise.allSettled([vault.restoreGroup("synthetic-recycled-group")]);
    if (replace) await vault.refreshRemote();
    else await vault.closeAll();
    pending[1].resolve(snapshot(owner, 99));
    const [outcome] = await late;
    if (replace) {
      assert.equal(outcome.status, "fulfilled");
      assert.equal(outcome.value, vault.get());
      assert.equal(vault.get().databaseName, "Synthetic replacement");
    } else {
      assert.equal(outcome.status, "rejected");
      assert.equal(vault.get(), null);
    }
  }
  await vault.closeAll();
  calls.length = 0;
  await assert.rejects(vault.restoreGroup("synthetic-recycled-group"));
  assert.equal(calls.length, 0);
});

test("actual group restore flow retains origin and suppresses stale success or failure feedback", async () => {
  for (const mode of ["success", "stale", "failure", "late-failure", "closed"]) {
    const owner = await fixture();
    await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
    const other = vault.getActiveSessionId();
    const view = { sessionId: owner, revision: 1 };
    let current = true;
    const notifications = [];
    const host = {
      sessionView: { isCurrent: (token) => current && token === view },
      notify: (message, kind) => notifications.push({ message, kind }),
    };
    const task = restoreGroupFlow(host, { view, sessionId: owner, uuid: "synthetic-group" });
    assert.equal(pending[0].args.sessionId, owner);
    assert.equal(pending[0].args.uuid, "synthetic-group");
    if (mode === "stale" || mode === "late-failure" || mode === "closed") current = false;
    if (mode === "closed") await vault.closeAll();
    if (mode === "failure" || mode === "late-failure")
      pending[0].reject(new Error("Synthetic flow refusal"));
    else pending[0].resolve(snapshot(owner, 2));
    await task;
    assert.equal(notifications.length, mode === "success" || mode === "failure" ? 1 : 0);
    if (mode === "failure") assert.equal(notifications[0].kind, "error");
    if (mode === "closed") assert.equal(vault.get(), null);
    else {
      assert.equal(vault.getActiveSessionId(), other);
      assert.equal(vault.get().revision, 1);
    }
  }
});

test("empty recycle bin sends no targets and publishes only its parked origin", async () => {
  const owner = await fixture();
  await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
  const other = vault.getActiveSessionId();
  const task = vault.callInSession(owner, () => vault.emptyRecycleBin());
  assert.equal(pending[0].command, "empty_recycle_bin");
  assert.deepEqual(pending[0].args, { sessionId: owner });
  pending[0].resolve(snapshot(owner, 2));
  assert.equal((await task).revision, 2);
  assert.equal(vault.getActiveSessionId(), other);
  assert.equal(vault.get().revision, 1);
  await vault.setActiveSession(owner);
  assert.equal(vault.get().revision, 2);
});

test("empty recycle bin no-op, refusal and obsolete replies preserve renderer state", async () => {
  for (const replace of [false, true]) {
    const owner = await fixture();
    const noop = vault.emptyRecycleBin();
    pending[0].resolve(snapshot(owner));
    assert.equal((await noop).dirty, false);
    const before = vault.get();
    const refused = Promise.allSettled([vault.emptyRecycleBin()]);
    pending[1].reject(new Error("Synthetic empty-bin refusal"));
    assert.equal((await refused)[0].status, "rejected");
    assert.equal(vault.get(), before);
    const late = Promise.allSettled([vault.emptyRecycleBin()]);
    if (replace) await vault.refreshRemote();
    else await vault.closeAll();
    pending[2].resolve(snapshot(owner, 99));
    const [outcome] = await late;
    if (replace) {
      assert.equal(outcome.status, "fulfilled");
      assert.equal(outcome.value, vault.get());
      assert.equal(vault.get().databaseName, "Synthetic replacement");
    } else {
      assert.equal(outcome.status, "rejected");
      assert.equal(vault.get(), null);
    }
  }
  await vault.closeAll();
  calls.length = 0;
  await assert.rejects(vault.emptyRecycleBin());
  assert.equal(calls.length, 0);
});

test("actual empty-bin confirmation flow retains approval, origin and current-view feedback", async () => {
  for (const mode of [
    "cancel",
    "stale-before",
    "success",
    "stale-after",
    "failure",
    "late-failure",
  ]) {
    const owner = await fixture();
    await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
    const other = vault.getActiveSessionId();
    const view = { sessionId: owner };
    let current = true,
      confirm;
    const notifications = [];
    const host = {
      sessionView: { isCurrent: (token) => current && token === view },
      ask: (_message, action) => (confirm = action),
      notify: (_message, kind) => notifications.push(kind),
    };
    confirmEmptyRecycleBinFlow(host, { view, sessionId: owner });
    assert.equal(pending.length, 0);
    if (mode === "cancel") continue;
    if (mode === "stale-before") current = false;
    const task = confirm();
    if (mode === "stale-before") {
      await task;
      assert.equal(pending.length, 0);
      assert.equal(notifications.length, 0);
      continue;
    }
    assert.equal(pending[0].command, "empty_recycle_bin");
    assert.deepEqual(pending[0].args, { sessionId: owner });
    if (mode === "stale-after" || mode === "late-failure") current = false;
    if (mode === "failure" || mode === "late-failure")
      pending[0].reject(new Error("Synthetic confirmation refusal"));
    else pending[0].resolve(snapshot(owner, 2));
    await task;
    assert.equal(notifications.length, mode === "success" || mode === "failure" ? 1 : 0);
    if (mode === "failure") assert.equal(notifications[0], "error");
    assert.equal(vault.getActiveSessionId(), other);
    assert.equal(vault.get().revision, 1);
  }
});

test("group deletion forwards its exact identity and publishes only the parked origin", async () => {
  const owner = await fixture();
  await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
  const other = vault.getActiveSessionId();
  const task = vault.callInSession(owner, () => vault.deleteGroup("synthetic-delete-group"));
  await new Promise(setImmediate);
  assert.equal(pending[0].command, "delete_group");
  assert.deepEqual(pending[0].args, {
    uuid: "synthetic-delete-group",
    sessionId: owner,
    permanent: false,
  });
  pending[0].resolve(snapshot(owner, 2));
  assert.equal((await task).revision, 2);
  assert.equal(vault.getActiveSessionId(), other);
  assert.equal(vault.get().revision, 1);
  await vault.setActiveSession(owner);
  assert.equal(vault.get().revision, 2);
});

test("group deletion refusal and obsolete completions preserve renderer state", async () => {
  for (const replace of [false, true]) {
    const owner = await fixture();
    const before = vault.get();
    const refused = Promise.allSettled([vault.deleteGroup("synthetic-delete-group")]);
    await new Promise(setImmediate);
    pending[0].reject(new Error("Synthetic group deletion refusal"));
    assert.equal((await refused)[0].status, "rejected");
    assert.equal(vault.get(), before);
    const late = Promise.allSettled([vault.deleteGroup("synthetic-delete-group")]);
    await new Promise(setImmediate);
    if (replace) await vault.refreshRemote();
    else await vault.closeAll();
    pending[1].resolve(snapshot(owner, 99));
    const [outcome] = await late;
    if (replace) {
      assert.equal(outcome.status, "fulfilled");
      assert.equal(outcome.value, vault.get());
      assert.equal(vault.get().databaseName, "Synthetic replacement");
    } else {
      assert.equal(outcome.status, "rejected");
      assert.equal(vault.get(), null);
    }
  }
  await vault.closeAll();
  calls.length = 0;
  await assert.rejects(vault.deleteGroup("synthetic-delete-group"));
  assert.equal(calls.length, 0);
});

test("actual group deletion confirmation preserves approval, exact origin and current selection feedback", async () => {
  for (const [inBin, permanent] of [
    [false, false],
    [true, false],
    [false, true],
  ]) {
    for (const mode of [
      "cancel",
      "stale-before",
      "success",
      "stale-after",
      "failure",
      "late-failure",
    ]) {
      const owner = await fixture();
      await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
      const other = vault.getActiveSessionId();
      const view = { sessionId: owner };
      let current = true,
        confirm,
        resets = 0;
      const notifications = [];
      const host = {
        sessionView: { isCurrent: (token) => current && token === view },
        ask: (_message, action) => (confirm = action),
        notify: (_message, kind) => notifications.push(kind),
      };
      confirmDeleteGroupFlow(host, {
        view,
        sessionId: owner,
        uuid: "synthetic-delete-group",
        inBin,
        permanent,
        resetSelectedGroup: () => resets++,
      });
      assert.equal(pending.length, 0);
      if (mode === "cancel") continue;
      if (mode === "stale-before") current = false;
      const task = confirm();
      if (mode === "stale-before") {
        await task;
        assert.equal(pending.length, 0);
        assert.equal(resets, 0);
        continue;
      }
      await new Promise(setImmediate);
      assert.equal(pending[0].command, "delete_group");
      assert.deepEqual(pending[0].args, {
        uuid: "synthetic-delete-group",
        sessionId: owner,
        permanent: inBin || permanent,
      });
      if (mode === "stale-after" || mode === "late-failure") current = false;
      if (mode === "failure" || mode === "late-failure")
        pending[0].reject(new Error("Synthetic confirmation refusal"));
      else pending[0].resolve(snapshot(owner, 2));
      await task;
      assert.equal(resets, mode === "success" ? 1 : 0);
      assert.equal(notifications.length, mode === "success" || mode === "failure" ? 1 : 0);
      if (mode === "failure") assert.equal(notifications[0], "error");
      assert.equal(vault.getActiveSessionId(), other);
      assert.equal(vault.get().revision, 1);
    }
  }
});

test("historical rule read binds both sources to the exact selected token", async () => {
  for (const source of ["version", "current"]) {
    const id = await fixture();
    const task = vault.getHistoryWebsiteRules("synthetic-entry", selection, source);
    assert.deepEqual(pending[0].args, {
      sessionId: id,
      request: { uuid: "synthetic-entry", ...selection, source },
    });
    const policy = {
      version: 1,
      rules: [{ url: "https://synthetic.example/exact?x=1", mode: "exact" }],
    };
    pending[0].resolve(policy);
    assert.equal(await task, policy);
    assert.equal(vault.get().revision, 1);
  }
});

test("history rule null and empty policies are returned distinctly; failures reject", async () => {
  await fixture();
  for (const value of [null, { version: 1, rules: [] }]) {
    const task = vault.getHistoryWebsiteRules("synthetic-entry", selection, "version");
    pending.at(-1).resolve(value);
    assert.equal(await task, value);
  }
  const task = Promise.allSettled([
    vault.getHistoryWebsiteRules("synthetic-entry", selection, "version"),
  ]);
  pending.at(-1).reject("synthetic-invalid-policy");
  assert.equal((await task)[0].status, "rejected");
});

test("invalid history rule selection or source never reaches IPC", async () => {
  await fixture();
  await assert.rejects(vault.getHistoryWebsiteRules("synthetic-entry", 1, "version"));
  await assert.rejects(vault.getHistoryWebsiteRules("synthetic-entry", selection));
  await assert.rejects(vault.getHistoryWebsiteRules("synthetic-entry", selection, "unknown"));
  assert.equal(calls.length, 0);
});

test("closed or replaced history rule reads reject late protected values", async () => {
  for (const replace of [false, true]) {
    await fixture();
    const task = Promise.allSettled([
      vault.getHistoryWebsiteRules("synthetic-entry", selection, "version"),
    ]);
    if (replace) await vault.refreshRemote();
    else await vault.closeAll();
    pending[0].resolve({ version: 1, rules: [] });
    assert.equal((await task)[0].status, "rejected");
  }
});

test("parked history rule reads use their explicit origin and browser rejects them", async () => {
  const owner = await fixture();
  await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
  const task = vault.callInSession(owner, () =>
    vault.getHistoryWebsiteRules("synthetic-entry", selection, "version"),
  );
  assert.equal(pending[0].args.sessionId, owner);
  pending[0].resolve(null);
  assert.equal(await task, null);
  delete globalThis.__TAURI_INTERNALS__;
  try {
    await assert.rejects(vault.getHistoryWebsiteRules("synthetic-entry", selection, "version"));
  } finally {
    globalThis.__TAURI_INTERNALS__ = backend;
  }
});

test("both history mutations require the selected token and publish the result", async () => {
  for (const [method, command] of [
    ["restoreEntryVersion", "restore_entry_version"],
    ["deleteEntryHistory", "delete_entry_history"],
  ]) {
    const id = await fixture();
    const request = vault[method]("synthetic-entry", selection);
    assert.deepEqual(pending[0].args, { uuid: "synthetic-entry", ...selection, sessionId: id });
    assert.equal(pending[0].command, command);
    pending[0].resolve(snapshot(id, 2));
    assert.equal((await request).revision, 2);
    assert.equal(vault.get().revision, 2);
  }
});

test("bare indexes, omitted tokens and invalid selections never reach IPC", async () => {
  await fixture();
  for (const method of ["restoreEntryVersion", "deleteEntryHistory", "getHistoryEntryProperties"]) {
    for (const bad of [
      undefined,
      1,
      { index: 1 },
      { index: 1, selectionToken: "" },
      { ...selection, index: -1 },
      { ...selection, index: 1.5 },
    ]) {
      await assert.rejects(vault[method]("synthetic-entry", bad));
    }
  }
  assert.equal(calls.length, 0);
});

test("native stale selection errors are localized and do not publish state", async () => {
  const id = await fixture();
  for (const method of ["restoreEntryVersion", "deleteEntryHistory"]) {
    const result = Promise.allSettled([vault[method]("synthetic-entry", selection)]);
    pending.at(-1).reject("HISTORY_SELECTION_STALE: fixture refusal");
    const [outcome] = await result;
    assert.equal(outcome.status, "rejected");
    assert.match(outcome.reason.message, /刷新历史|Refresh history/);
    assert.equal(vault.get().revision, 1);
    assert.equal(vault.getActiveSessionId(), id);
  }
});

test("closed or replaced history reads reject their late responses", async () => {
  for (const replace of [false, true]) {
    await fixture();
    const result = Promise.allSettled([vault.getEntryHistory("synthetic-entry")]);
    if (replace) await vault.refreshRemote();
    else await vault.closeAll();
    pending[0].resolve([{ ...selection }]);
    assert.equal((await result)[0].status, "rejected");
    if (replace) assert.equal(vault.get().databaseName, "Synthetic replacement");
    else assert.equal(vault.get(), null);
  }
});

test("history mutation completions cannot refill a closed or replaced session", async () => {
  for (const method of ["restoreEntryVersion", "deleteEntryHistory"]) {
    for (const replace of [false, true]) {
      const id = await fixture();
      const result = Promise.allSettled([vault[method]("synthetic-entry", selection)]);
      if (replace) await vault.refreshRemote();
      else await vault.closeAll();
      pending[0].resolve(snapshot(id, 99));
      assert.equal((await result)[0].status, "rejected");
      if (replace) assert.equal(vault.get().databaseName, "Synthetic replacement");
      else assert.equal(vault.get(), null);
    }
  }
});

test("parked history reads and mutations keep the explicit owner", async () => {
  const owner = await fixture();
  await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
  const other = vault.getActiveSessionId();
  const read = vault.callInSession(owner, () => vault.getEntryHistory("synthetic-entry"));
  pending[0].resolve([{ ...selection }]);
  assert.equal((await read)[0].selectionToken, selection.selectionToken);
  const write = vault.callInSession(owner, () =>
    vault.deleteEntryHistory("synthetic-entry", selection),
  );
  assert.equal(pending[1].args.sessionId, owner);
  pending[1].resolve(snapshot(owner, 2));
  assert.equal((await write).revision, 2);
  assert.equal(vault.getActiveSessionId(), other);
  assert.equal(vault.get().revision, 1);
});

test("closed sessions and browser mutations reject before native invocation", async () => {
  await fixture();
  await vault.closeAll();
  calls.length = 0;
  await assert.rejects(vault.getEntryHistory("synthetic-entry"));
  await assert.rejects(vault.restoreEntryVersion("synthetic-entry", selection));
  await assert.rejects(vault.deleteEntryHistory("synthetic-entry", selection));
  delete globalThis.__TAURI_INTERNALS__;
  try {
    assert.deepEqual(await vault.getEntryHistory("synthetic-entry"), []);
    await assert.rejects(vault.restoreEntryVersion("synthetic-entry", selection));
    await assert.rejects(vault.deleteEntryHistory("synthetic-entry", selection));
  } finally {
    globalThis.__TAURI_INTERNALS__ = backend;
  }
  assert.equal(calls.length, 0);
});
