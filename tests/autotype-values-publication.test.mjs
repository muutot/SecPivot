import assert from "node:assert/strict";
import { register } from "node:module";
import { after, test } from "node:test";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
const sessions = new Map();
let active = null;
let serial = 0;
const pending = [];
const snapshot = (id, revision = 1) => ({
  path: `C:/synthetic/${id}.kdbx`,
  fileName: `${id}.kdbx`,
  revision,
  dirty: revision > 1,
  readOnly: false,
  root: { uuid: "root", name: "", children: [], entries: [] },
  customIcons: {},
});
globalThis.__TAURI_INTERNALS__ = {
  invoke(command, args = {}) {
    switch (command) {
      case "open_vault":
        active = `synthetic-${++serial}`;
        sessions.set(active, snapshot(active));
        return Promise.resolve({ sessionId: active, state: sessions.get(active) });
      case "list_sessions":
        return Promise.resolve(
          [...sessions.keys()]
            .sort((a, b) => Number(b === active) - Number(a === active))
            .map((id) => ({
              sessionId: id,
              path: sessions.get(id).path,
              fileName: sessions.get(id).fileName,
              dirty: sessions.get(id).dirty,
            })),
        );
      case "get_vault_state":
        return Promise.resolve(sessions.get(args.sessionId) ?? null);
      case "set_active_session":
        active = args.sessionId;
        return Promise.resolve(sessions.get(active));
      case "close_all_vaults":
        sessions.clear();
        active = null;
        return Promise.resolve();
      case "close_vault":
        sessions.delete(args.sessionId);
        if (active === args.sessionId) active = [...sessions.keys()].at(-1) ?? null;
        return Promise.resolve();
      case "refresh_remote_vault": {
        const state = snapshot(args.sessionId);
        state.databaseName = "Synthetic replacement";
        sessions.set(args.sessionId, state);
        return Promise.resolve(state);
      }
      case "totp_code":
      case "auto_type_otp":
      case "auto_type":
      case "autotype_pick":
        return new Promise((resolve, reject) => pending.push({ command, args, resolve, reject }));
      case "set_config":
        return Promise.resolve(args.config);
      default:
        return Promise.reject(Error("Unexpected synthetic command " + command));
    }
  },
};
const { vault } = await import("../src/lib/services/vault.ts");
const { appSettings } = await import("../src/lib/services/settings.ts");
after(() => appSettings.destroy());
async function fixture() {
  await vault.closeAll();
  pending.length = 0;
  await vault.open("C:/synthetic/open.kdbx", "synthetic-master");
  return vault.getActiveSessionId();
}

const methods = {
  manual: (owner) => vault.callInSession(owner, () => vault.autoType("entry")),
  selected: (owner) =>
    vault.callInSession(owner, () => vault.autoType("entry", undefined, "selected-request")),
  picker: (owner) => vault.autoTypePick(owner, "entry", "picker-request"),
};

for (const [name, invoke] of Object.entries(methods)) {
  test(`${name} publishes consumed state before each replay status and exposes no code`, async () => {
    for (const status of ["completed", "cancelled", "failed"]) {
      const owner = await fixture();
      const operation = invoke(owner);
      const result = Promise.allSettled([operation]);
      assert.equal(pending[0].args.sessionId, owner);
      assert.equal(pending[0].args.uuid, "entry");
      assert.equal(pending[0].args.requestId, name === "manual" ? undefined : `${name}-request`);
      assert(!Object.hasOwn(pending[0].args, "password"));
      assert(!Object.hasOwn(pending[0].args, "code"));
      pending[0].resolve({ state: snapshot(owner, 2), status });
      assert.equal((await result)[0].status, status === "failed" ? "rejected" : "fulfilled");
      assert.equal(vault.get().revision, 2);
      assert(vault.get().dirty);
    }
  });

  test(`${name} rejects closed and replaced epochs before publishing stale consumed state`, async () => {
    for (const replace of ["close", "reload"]) {
      const owner = await fixture();
      const result = Promise.allSettled([invoke(owner)]);
      if (replace === "close") {
        await vault.closeAll();
        await vault.open("C:/synthetic/replaced.kdbx", "synthetic-master");
      } else await vault.refreshRemote();
      const before = structuredClone(vault.get());
      pending[0].resolve({ state: snapshot(owner, 99), status: "completed" });
      assert.equal((await result)[0].status, "rejected");
      assert.deepEqual(vault.get(), before);
    }
  });

  test(`${name} preserves parked owner, out-of-order revision and nonconsuming/error states`, async () => {
    const owner = await fixture();
    await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
    const other = vault.getActiveSessionId();
    const before = structuredClone(vault.get());
    const result = Promise.allSettled([invoke(owner)]);
    pending[0].resolve({ state: snapshot(owner, 2), status: "failed" });
    assert.equal((await result)[0].status, "rejected");
    assert.equal(vault.getActiveSessionId(), other);
    assert.deepEqual(vault.get(), before);
    sessions.set(owner, snapshot(owner, 2));
    await vault.setActiveSession(owner);
    const first = invoke(owner);
    const second = invoke(owner);
    pending[2].resolve({ state: snapshot(owner, 4), status: "completed" });
    await second;
    pending[1].resolve({ state: snapshot(owner, 3), status: "completed" });
    await first;
    assert.equal(vault.get().revision, 4);
    const stable = structuredClone(vault.get());
    const nonconsuming = invoke(owner);
    pending[3].resolve({ state: null, status: "cancelled" });
    assert.equal(await nonconsuming, undefined);
    assert.deepEqual(vault.get(), stable);
    const failure = Promise.allSettled([invoke(owner)]);
    pending[4].reject(Error("synthetic preparation refusal"));
    assert.equal((await failure)[0].status, "rejected");
    assert.deepEqual(vault.get(), stable);
  });
}

test("actual picker closes immediately and sends completion through the guarded service", async () => {
  const { createRequire } = await import("node:module");
  const { readFileSync } = await import("node:fs");
  const { runInNewContext } = await import("node:vm");
  const ts = createRequire(import.meta.url)("typescript");
  const source = readFileSync("src/lib/components/AutotypePickDialog.svelte", "utf8");
  const script = source.match(/<script lang="ts">([\s\S]*?)<\/script>/)[1];
  const ast = ts.createSourceFile("component.ts", script, ts.ScriptTarget.Latest, true);
  const declaration = ast.statements.find(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === "pick",
  );
  assert(declaration);
  for (const status of ["completed", "cancelled", "failed"]) {
    const owner = await fixture();
    const events = [];
    const context = {
      vault,
      requestId: "picker-request",
      lang: "en",
      t: (_lang, key) => key,
      onclose: () => events.push("closed"),
      onerror: () => {
        assert.equal(vault.get().revision, 2);
        events.push("error");
      },
    };
    runInNewContext(
      ts.transpileModule(declaration.getText(ast), {
        compilerOptions: { target: ts.ScriptTarget.ES2022 },
      }).outputText,
      context,
    );
    context.pick({ sessionId: owner, uuid: "entry" });
    assert.deepEqual(events, ["closed"]);
    pending[0].resolve({ state: snapshot(owner, 2), status });
    await new Promise((resolve) => setImmediate(resolve));
    assert.equal(vault.get().revision, 2);
    assert.deepEqual(events, status === "failed" ? ["closed", "error"] : ["closed"]);
  }
});
