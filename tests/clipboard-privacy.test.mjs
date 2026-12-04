import assert from "node:assert/strict";
import { register } from "node:module";
import { after, test } from "node:test";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
globalThis.localStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
const calls = [];
const browserWrites = [];
let clipboardText = "";
let nativeResponse = { clearSeconds: 20, windowToken: null };
let nativeError;
let persistGate;
let writeGate;
const browserClipboard = {
  writeText: async (text) => {
    browserWrites.push(text);
    clipboardText = text;
  },
  readText: async () => clipboardText,
};
Object.defineProperty(globalThis, "navigator", {
  configurable: true,
  value: { userAgent: "Synthetic Windows desktop", platform: "Win32", clipboard: browserClipboard },
});
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args) => {
    calls.push({ command, args });
    if (command === "set_config") {
      if (persistGate) {
        persistGate.started.resolve();
        await persistGate.done.promise;
      }
      return args.config;
    }
    if (command === "clipboard_write_text") {
      if (writeGate) {
        writeGate.started.resolve();
        await writeGate.done.promise;
      }
      if (nativeError) throw nativeError;
      if (nativeResponse !== null) clipboardText = args.text;
      return nativeResponse;
    }
    if (command === "clipboard_cancel_scheduled_wipe") return;
    if (command === "clipboard_clear") {
      clipboardText = "";
      return true;
    }
    if (command === "clipboard_schedule_wipe") return null;
    if (command === "clipboard_clear_if_matches") return false;
    throw new Error(`Unexpected synthetic IPC: ${command}`);
  },
};
const { copyText, clearClipboard, clearClipboardIfUnchanged, publishEntryExchange } =
  await import("../src/lib/utils/clipboard.ts");
const { appSettings, DEFAULT_SECURITY_SETTINGS, normalizeSettings } =
  await import("../src/lib/services/settings.ts");
after(() => appSettings.destroy());

function deferred() {
  let resolve;
  const promise = new Promise((done) => {
    resolve = done;
  });
  return { promise, resolve };
}
function gate() {
  return { started: deferred(), done: deferred() };
}
async function reset() {
  persistGate = undefined;
  writeGate = undefined;
  nativeError = undefined;
  nativeResponse = { clearSeconds: 20, windowToken: null };
  navigator.userAgent = "Synthetic Windows desktop";
  navigator.platform = "Win32";
  await clearClipboard();
  calls.length = 0;
  browserWrites.length = 0;
}

test("clipboard privacy defaults on and admits only explicit boolean settings", () => {
  for (const key of ["clipboardNoPersist", "useClipboardViewerIgnoreFormat"]) {
    assert.equal(DEFAULT_SECURITY_SETTINGS[key], true);
    for (const value of [true, false])
      assert.equal(normalizeSettings({ security: { [key]: value } }).security[key], value);
    for (const value of [undefined, null, 0, 1, "false", [], {}]) {
      assert.equal(
        normalizeSettings({ security: { [key]: value, clipboardClearSeconds: 0 } }).security[key],
        true,
      );
      assert.equal(
        normalizeSettings({ security: { [key]: value, clipboardClearSeconds: 0 } }).security
          .clipboardClearSeconds,
        0,
      );
    }
  }
});

test("Windows copy persists all policy combinations before native publication with no browser write", async () => {
  for (const noPersist of [false, true]) {
    for (const viewerIgnore of [false, true]) {
      await reset();
      appSettings.updateSecurity("clipboardNoPersist", noPersist);
      appSettings.updateSecurity("useClipboardViewerIgnoreFormat", viewerIgnore);
      await copyText("synthetic-private-text");
      const saved = calls.find((call) => call.command === "set_config");
      assert.ok(saved);
      assert.equal(saved.args.config.security.clipboardNoPersist, noPersist);
      assert.equal(saved.args.config.security.useClipboardViewerIgnoreFormat, viewerIgnore);
      assert.ok(
        calls.indexOf(saved) < calls.findIndex((call) => call.command === "clipboard_write_text"),
      );
      const write = calls.find((call) => call.command === "clipboard_write_text");
      assert.deepEqual(write.args, { text: "synthetic-private-text" });
      assert.equal(clipboardText, "synthetic-private-text");
      assert.deepEqual(browserWrites, []);
      assert.equal(
        calls.some((call) => call.command === "clipboard_schedule_wipe"),
        false,
      );
      calls.length = 0;
      await clearClipboardIfUnchanged();
      assert.deepEqual(
        calls,
        [],
        "native worker owns the sequence; no renderer fingerprint or timer is installed",
      );
    }
  }
});

test("native receipt passes the original window ticket once without legacy rescheduling", async () => {
  await reset();
  nativeResponse = { clearSeconds: 0, windowToken: "synthetic-window-ticket" };
  const tokens = [];
  await copyText("synthetic-window-copy", (token) => tokens.push(token), {
    token: "synthetic-window-ticket",
    sessionId: "synthetic-session",
    whenCurrent: () => true,
  });
  assert.deepEqual(tokens, ["synthetic-window-ticket"]);
  assert.deepEqual(calls.find((call) => call.command === "clipboard_write_text").args, {
    text: "synthetic-window-copy",
    windowOrigin: { token: "synthetic-window-ticket", sessionId: "synthetic-session" },
  });
  assert.equal(
    calls.some((call) => call.command === "clipboard_schedule_wipe"),
    false,
  );
  assert.deepEqual(browserWrites, []);
});

test("native errors and malformed responses never publish through an unprotected browser fallback", async () => {
  for (const response of [
    undefined,
    false,
    {},
    { clearSeconds: -1, windowToken: null },
    { clearSeconds: 0, windowToken: "" },
    { clearSeconds: 0, windowToken: "x".repeat(129) },
    { clearSeconds: 0.5, windowToken: null },
    { clearSeconds: 0, windowToken: false },
  ]) {
    await reset();
    nativeResponse = response;
    let followed = false;
    await assert.rejects(
      copyText("synthetic-invalid-response", () => {
        followed = true;
      }),
      /Invalid native clipboard receipt/,
    );
    assert.equal(followed, false);
    assert.deepEqual(browserWrites, []);
    assert.equal(
      calls.some((call) => call.command === "clipboard_schedule_wipe"),
      false,
    );
  }
  await reset();
  nativeError = new Error("synthetic-metadata-refused");
  let followed = false;
  await assert.rejects(
    copyText("synthetic-failed-copy", () => {
      followed = true;
    }),
    /synthetic-metadata-refused/,
  );
  assert.equal(followed, false);
  assert.equal(clipboardText, "");
  assert.deepEqual(browserWrites, []);
});

test("only an explicit unsupported response permits the existing browser copy path", async () => {
  await reset();
  nativeResponse = null;
  appSettings.updateSecurity("clipboardClearSeconds", 0);
  await copyText("synthetic-unsupported-platform");
  assert.deepEqual(browserWrites, ["synthetic-unsupported-platform"]);
  assert.equal(calls.filter((call) => call.command === "clipboard_write_text").length, 1);
  assert.equal(calls.filter((call) => call.command === "clipboard_schedule_wipe").length, 1);
});

test("browser and mobile platform hints retain the immediate browser write without native publication", async () => {
  for (const userAgent of ["Synthetic Linux", "Synthetic Android Windows Mobile"]) {
    await reset();
    navigator.userAgent = userAgent;
    navigator.platform = "Synthetic";
    const copying = copyText("synthetic-other-platform");
    assert.deepEqual(browserWrites, ["synthetic-other-platform"]);
    await copying;
    assert.equal(
      calls.some((call) => call.command === "clipboard_write_text"),
      false,
    );
  }
});

test("source retirement while settings flush is pending prevents native publication and follow-up", async () => {
  await reset();
  appSettings.updateSecurity("clipboardNoPersist", true);
  persistGate = gate();
  const pending = persistGate;
  let current = true;
  let followed = false;
  const copying = copyText(
    "synthetic-retired-source",
    () => {
      followed = true;
    },
    undefined,
    () => current,
  );
  await pending.started.promise;
  current = false;
  pending.done.resolve();
  await copying;
  persistGate = undefined;
  assert.equal(
    calls.some((call) => call.command === "clipboard_write_text"),
    false,
  );
  assert.equal(followed, false);
  assert.deepEqual(browserWrites, []);
  await copyText("synthetic-next-source");
  assert.equal(clipboardText, "synthetic-next-source");
});

test("explicit clearing drains a pending native copy and retires its late ticket callback", async () => {
  await reset();
  writeGate = gate();
  const pending = writeGate;
  nativeResponse = { clearSeconds: 20, windowToken: "synthetic-late-ticket" };
  let followed = false;
  const copying = copyText("synthetic-pending-native", () => {
    followed = true;
  });
  await pending.started.promise;
  const clearing = clearClipboard();
  pending.done.resolve();
  await Promise.all([copying, clearing]);
  writeGate = undefined;
  assert.equal(clipboardText, "");
  assert.equal(followed, false);
  assert.ok(
    calls.findIndex((call) => call.command === "clipboard_write_text") <
      calls.findIndex((call) => call.command === "clipboard_clear"),
  );
  assert.equal(
    calls.some((call) => call.command === "clipboard_schedule_wipe"),
    false,
  );
  assert.deepEqual(browserWrites, []);
});

test("binary publication drains a pending native text write and retires its old follow-up", async () => {
  await reset();
  writeGate = gate();
  const pending = writeGate;
  let followed = false;
  const copying = copyText("synthetic-old-text", () => {
    followed = true;
  });
  await pending.started.promise;
  let binaryStarted = false;
  const binary = publishEntryExchange(async (whenCurrent) => {
    binaryStarted = true;
    assert.equal(whenCurrent(), true);
    clipboardText = "synthetic-binary-publication";
    return 2;
  });
  assert.equal(binaryStarted, false);
  pending.done.resolve();
  assert.equal(await binary, 2);
  await copying;
  writeGate = undefined;
  assert.equal(followed, false);
  assert.equal(clipboardText, "synthetic-binary-publication");
  assert.deepEqual(browserWrites, []);
});

test("queued binary publication cancelled by explicit clear never calls its native publisher", async () => {
  await reset();
  writeGate = gate();
  const pending = writeGate;
  const copying = copyText("synthetic-in-flight-text");
  await pending.started.promise;
  let binaryCalled = false;
  const binary = publishEntryExchange(async () => {
    binaryCalled = true;
    return 1;
  });
  const refused = assert.rejects(binary, /CLIPBOARD_COPY_REPLACED/);
  const clearing = clearClipboard();
  pending.done.resolve();
  await Promise.all([copying, refused, clearing]);
  writeGate = undefined;
  assert.equal(binaryCalled, false);
  assert.equal(clipboardText, "");
});

test("binary publication awaiting settings can revalidate retirement before sending native IPC", async () => {
  await reset();
  const pending = gate();
  let binaryPublished = false;
  const binary = publishEntryExchange(async (whenCurrent) => {
    pending.started.resolve();
    await pending.done.promise;
    if (!whenCurrent()) throw new Error("CLIPBOARD_COPY_REPLACED");
    binaryPublished = true;
    return 1;
  });
  const refused = assert.rejects(binary, /CLIPBOARD_COPY_REPLACED/);
  await pending.started.promise;
  const copying = copyText("synthetic-new-text");
  pending.done.resolve();
  await Promise.all([refused, copying]);
  assert.equal(binaryPublished, false);
  assert.equal(clipboardText, "synthetic-new-text");
});

test("failed binary publication releases the shared queue for the next native text copy", async () => {
  await reset();
  const binary = publishEntryExchange(async () => {
    throw new Error("synthetic-entry-write-refused");
  });
  const refused = assert.rejects(binary, /synthetic-entry-write-refused/);
  const copying = copyText("synthetic-next-text");
  await Promise.all([refused, copying]);
  assert.equal(clipboardText, "synthetic-next-text");
  assert.equal(calls.filter((call) => call.command === "clipboard_write_text").length, 1);
  assert.deepEqual(browserWrites, []);
});
