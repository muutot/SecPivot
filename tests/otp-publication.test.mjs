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
const code = { code: "755224", kind: "hotp", validFor: 0, period: 0, counter: 0 };

test("ordinary HOTP envelope publishes dirty state before delivering its code", async () => {
  const owner = await fixture();
  const operation = vault.totpCode("entry");
  assert.deepEqual(pending[0].args, { uuid: "entry", sessionId: owner });
  pending[0].resolve({ code, state: snapshot(owner, 2) });
  assert.deepEqual(await operation, code);
  assert.equal(vault.get().revision, 2);
  assert(vault.get().dirty);
});

test("advanced OTP returns every replay status after consumed state publication without renderer code", async () => {
  for (const status of ["completed", "cancelled", "failed"]) {
    const owner = await fixture();
    const operation = vault.autoTypeOtp("entry", "hotp");
    assert.deepEqual(pending[0].args, { uuid: "entry", kind: "hotp", sessionId: owner });
    pending[0].resolve({ state: snapshot(owner, 2), status });
    assert.equal(await operation, status);
    assert.equal(vault.get().revision, 2);
    assert(vault.get().dirty);
  }
});

test("nonconsuming TOTP envelopes keep the current snapshot unchanged", async () => {
  await fixture();
  const before = structuredClone(vault.get());
  const operation = vault.totpCode("entry");
  pending[0].resolve({ code: { ...code, kind: "totp", counter: null }, state: null });
  assert.equal((await operation).kind, "totp");
  assert.deepEqual(vault.get(), before);
  const replay = vault.autoTypeOtp("entry", "totp");
  pending[1].resolve({ state: null, status: "failed" });
  assert.equal(await replay, "failed");
  assert.deepEqual(vault.get(), before);
});

for (const method of ["totpCode", "autoTypeOtp"]) {
  test(`${method} rejects closed or replaced epochs without publishing stale state`, async () => {
    for (const replace of ["close", "reload"]) {
      const owner = await fixture();
      const operation =
        method === "totpCode" ? vault.totpCode("entry") : vault.autoTypeOtp("entry", "hotp");
      const settled = Promise.allSettled([operation]);
      if (replace === "close") {
        await vault.closeAll();
        await vault.open("C:/synthetic/new.kdbx", "synthetic-master");
      } else await vault.refreshRemote();
      const before = structuredClone(vault.get());
      pending[0].resolve(
        method === "totpCode"
          ? { code, state: snapshot(owner, 99) }
          : { status: "completed", state: snapshot(owner, 99) },
      );
      assert.equal((await settled)[0].status, "rejected");
      assert.deepEqual(vault.get(), before);
    }
  });

  test(`${method} publishes parked-owner state without overwriting the active tab`, async () => {
    const owner = await fixture();
    await vault.open("C:/synthetic/other.kdbx", "synthetic-master");
    const other = vault.getActiveSessionId();
    const operation = vault.callInSession(owner, () =>
      method === "totpCode" ? vault.totpCode("entry") : vault.autoTypeOtp("entry", "hotp"),
    );
    assert.equal(pending[0].args.sessionId, owner);
    pending[0].resolve(
      method === "totpCode"
        ? { code, state: snapshot(owner, 2) }
        : { status: "failed", state: snapshot(owner, 2) },
    );
    await operation;
    assert.equal(vault.getActiveSessionId(), other);
    assert.equal(vault.get().revision, 1);
    sessions.set(owner, snapshot(owner, 2));
    await vault.setActiveSession(owner);
    assert.equal(vault.get().revision, 2);
  });
}

test("out-of-order HOTP responses do not replace a newer state and errors do not publish", async () => {
  const owner = await fixture();
  const first = vault.totpCode("entry");
  const second = vault.totpCode("entry");
  pending[1].resolve({ code: { ...code, code: "287082", counter: 1 }, state: snapshot(owner, 3) });
  await second;
  pending[0].resolve({ code, state: snapshot(owner, 2) });
  await first;
  assert.equal(vault.get().revision, 3);
  const before = structuredClone(vault.get());
  const failed = vault.autoTypeOtp("entry", "hotp");
  const settled = Promise.allSettled([failed]);
  pending[2].reject(Error("synthetic failure"));
  assert.equal((await settled)[0].status, "rejected");
  assert.deepEqual(vault.get(), before);
  const count = pending.length;
  await assert.rejects(vault.autoTypeOtp("entry", "wrong-kind"));
  assert.equal(pending.length, count);
});
