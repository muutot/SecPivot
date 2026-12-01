import assert from "node:assert/strict";
import { register } from "node:module";
import { after, test } from "node:test";
import { get } from "svelte/store";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.window = globalThis;
const events = new Map(),
  storage = new Map(),
  commands = [],
  stores = [];
let saved,
  loaded,
  failWrite = false,
  failOpen = false,
  current,
  next = 0,
  storageKey;
window.addEventListener = (name, callback) => {
  if (!events.has(name)) events.set(name, new Set());
  events.get(name).add(callback);
};
window.removeEventListener = (name, callback) => events.get(name)?.delete(callback);
globalThis.localStorage = {
  getItem: (key) => {
    storageKey = key;
    return storage.get(key) ?? null;
  },
  setItem: (key, value) => storage.set(key, value),
};
Object.defineProperty(globalThis, "navigator", {
  configurable: true,
  value: { userAgent: "Synthetic desktop" },
});
const state = (path) => ({
  path,
  fileName: path.split("/").at(-1),
  revision: 1,
  statusRevision: 0,
  dirty: false,
  readOnly: false,
  customIcons: {},
  root: { uuid: "recent-root", name: "Synthetic", children: [], entries: [] },
});
globalThis.__TAURI_INTERNALS__ = {
  invoke: async (command, args = {}) => {
    commands.push(command);
    if (command === "set_config") {
      if (failWrite) throw Error("Synthetic configuration refusal");
      saved = structuredClone(args.config);
      return structuredClone(saved);
    }
    if (command === "get_config") return structuredClone(loaded ?? saved);
    if (command === "remote_secret_present") return { accessKey: false, secretKey: false };
    if (command === "set_window_opacity" || command === "set_always_on_top") return;
    if (command === "open_vault" || command === "create_vault") {
      if (failOpen) throw Error("Synthetic open refusal");
      current = { sessionId: "recent-fixture-" + ++next, state: state(args.path) };
      return structuredClone(current);
    }
    if (command === "save_vault_as") {
      current.state = state(args.path);
      return structuredClone(current.state);
    }
    if (command === "list_sessions")
      return current
        ? [
            {
              sessionId: current.sessionId,
              path: current.state.path,
              fileName: current.state.fileName,
              dirty: false,
              readOnly: false,
              locked: false,
            },
          ]
        : [];
    if (command === "close_all_vaults") {
      current = null;
      return;
    }
    throw Error("Unexpected synthetic command " + command);
  },
};
const {
  appSettings,
  DEFAULT_APP_SETTINGS,
  normalizeSettings,
  normalizeRecentFilesMax,
  normalizeRecentFiles,
} = await import("../src/lib/services/settings.ts");
const { vault } = await import("../src/lib/services/vault.ts");
stores.push(appSettings);
after(async () => {
  failWrite = false;
  await vault.closeAll();
  stores.forEach((s) => s.destroy());
});
const paths = Array.from({ length: 110 }, (_, i) => "C:/synthetic/database-" + i + ".kdbx"),
  names = Object.fromEntries(paths.map((p, i) => [p, "Public label " + i]));
const recent = () => get(appSettings).general;
const invariant = (general) => {
  assert(general.recentFiles.length <= general.recentFilesMax);
  assert(Object.keys(general.recentFileNames).every((path) => general.recentFiles.includes(path)));
};
async function fresh(config) {
  loaded = structuredClone(config);
  const { appSettings: store } = await import(
    "../src/lib/services/settings.ts?recent-options=" + ++next
  );
  stores.push(store);
  await store.initialize();
  loaded = undefined;
  return store;
}

test("recent capacity preserves legacy12 and strict integer0–100 caller fallback", () => {
  assert.equal(DEFAULT_APP_SETTINGS.general.recentFilesMax, 12);
  assert.equal(normalizeSettings({}).general.recentFilesMax, 12);
  for (const value of [0, 1, 12, 99, 100]) assert.equal(normalizeRecentFilesMax(value, 37), value);
  for (const value of [-1, 101, 1.5, NaN, Infinity, "12", true, false, null, {}, []]) {
    assert.equal(normalizeRecentFilesMax(value, 37), 37);
    assert.equal(normalizeRecentFilesMax(value, -1), 12);
    assert.equal(
      normalizeSettings(
        { general: { recentFilesMax: value } },
        normalizeSettings({ general: { recentFilesMax: 37 } }),
      ).general.recentFilesMax,
      37,
    );
  }
});
test("full normalization keeps first exact trimmed path, drops nonstrings and stale names", () => {
  const input = [
    "  C:/synthetic/a.kdbx ",
    "C:/synthetic/a.kdbx",
    "C:/synthetic/A.kdbx",
    null,
    42,
    {},
    "",
    ...paths,
  ];
  assert.deepEqual(normalizeRecentFiles(input, 2), ["C:/synthetic/a.kdbx", "C:/synthetic/A.kdbx"]);
  const normalized = normalizeSettings({
    general: {
      recentFilesMax: 100,
      recentFiles: input,
      recentFileNames: {
        ...names,
        "C:/synthetic/a.kdbx": " " + "😀".repeat(130) + " ",
        stale: "stale",
        " C:/synthetic/a.kdbx ": "invalid identity",
      },
    },
  }).general;
  invariant(normalized);
  assert.equal(normalized.recentFiles.length, 100);
  assert.equal(Array.from(normalized.recentFileNames["C:/synthetic/a.kdbx"]).length, 120);
  assert(!("stale" in normalized.recentFileNames));
  assert(!(" C:/synthetic/a.kdbx " in normalized.recentFileNames));
  assert.deepEqual(
    normalizeSettings({
      general: { recentFilesMax: 0, recentFiles: paths, recentFileNames: names },
    }).general.recentFiles,
    [],
  );
  assert.deepEqual(
    normalizeSettings({
      general: { recentFilesMax: 0, recentFiles: paths, recentFileNames: names },
    }).general.recentFileNames,
    {},
  );
});
test("all three actual store keys publish atomic pruning, clearing and no resurrection", () => {
  appSettings.updateGeneral("recentFilesMax", 100);
  appSettings.updateGeneral("recentFiles", paths);
  appSettings.updateGeneral("recentFileNames", names);
  const seen = [],
    stop = appSettings.subscribe((value) => {
      invariant(value.general);
      seen.push(structuredClone(value.general));
    });
  let before = seen.length;
  appSettings.updateGeneral("recentFilesMax", 1);
  assert.equal(seen.length, before + 1);
  assert.deepEqual(recent().recentFiles, [paths[0]]);
  assert.deepEqual(recent().recentFileNames, { [paths[0]]: names[paths[0]] });
  appSettings.updateGeneral("recentFilesMax", 100);
  assert.deepEqual(recent().recentFiles, [paths[0]]);
  appSettings.updateGeneral("recentFileNames", { [paths[0]]: "Updated", stale: "Rejected" });
  assert.deepEqual(recent().recentFileNames, { [paths[0]]: "Updated" });
  appSettings.updateGeneral("recentFiles", []);
  assert.deepEqual(recent().recentFileNames, {});
  appSettings.updateGeneral("recentFilesMax", 0);
  appSettings.updateGeneral("recentFiles", paths);
  appSettings.updateGeneral("recentFileNames", names);
  assert.deepEqual(recent().recentFiles, []);
  assert.deepEqual(recent().recentFileNames, {});
  stop();
});
test("actual saved settings fresh reload and clear refusal retain disk acknowledgement boundary", async () => {
  appSettings.updateGeneral("rememberLastDatabase", false);
  appSettings.updateGeneral("recentFilesMax", 100);
  appSettings.updateGeneral("recentFiles", paths);
  appSettings.updateGeneral("recentFileNames", names);
  await appSettings.flush(true);
  let store = await fresh(saved);
  assert.equal(get(store).general.recentFilesMax, 100);
  assert.equal(get(store).general.recentFiles.length, 100);
  assert.equal(get(store).general.rememberLastDatabase, false);
  const acknowledged = structuredClone(saved);
  failWrite = true;
  appSettings.updateGeneral("recentFiles", []);
  assert.deepEqual(recent().recentFileNames, {});
  await assert.rejects(appSettings.flush(true));
  assert.deepEqual(saved, acknowledged);
  failWrite = false;
  await appSettings.flush(true);
  store = await fresh(saved);
  assert.deepEqual(get(store).general.recentFiles, []);
  assert.deepEqual(get(store).general.recentFileNames, {});
  assert.equal(get(store).general.recentFilesMax, 100);
  assert.equal(get(store).general.rememberLastDatabase, false);
  store = await fresh({ general: { recentFiles: paths, recentFileNames: names } });
  assert.equal(get(store).general.recentFilesMax, 12);
  assert.equal(get(store).general.recentFiles.length, 12);
});
test("successful actual open create saveAs respect saved capacity and unchanged desktop exclusions", async () => {
  for (const capacity of [0, 1, 100]) {
    appSettings.updateGeneral("recentFilesMax", capacity);
    appSettings.updateGeneral("recentFiles", []);
    await vault.open("C:/synthetic/open.kdbx", "");
    await vault.create({ path: "C:/synthetic/create.kdbx", password: "" });
    await vault.saveAs("C:/synthetic/save-as.kdbx");
    assert.deepEqual(
      recent().recentFiles,
      capacity === 0
        ? []
        : capacity === 1
          ? ["C:/synthetic/save-as.kdbx"]
          : ["C:/synthetic/save-as.kdbx", "C:/synthetic/create.kdbx", "C:/synthetic/open.kdbx"],
    );
    invariant(recent());
  }
  const retained = structuredClone(recent().recentFiles);
  for (const path of [
    "s3://synthetic/remote.kdbx",
    "content://synthetic/transient",
    "file://synthetic/transient",
  ])
    await vault.open(path, "");
  assert.deepEqual(recent().recentFiles, retained);
  failOpen = true;
  await assert.rejects(vault.open("C:/synthetic/refused.kdbx", ""));
  failOpen = false;
  assert.deepEqual(recent().recentFiles, retained);
  assert(!commands.some((c) => /credential|clipboard|grant|forget/.test(c)));
});
test("actual Android selector keeps persistable readable names and excludes refused grants without provider access", async () => {
  navigator.userAgent = "Synthetic Android";
  appSettings.updateGeneral("recentFilesMax", 1);
  appSettings.updateGeneral("recentFiles", []);
  await vault.open("content://synthetic/persistent", "", null, {
    name: " Public Android label ",
    persistable: true,
  });
  assert.deepEqual(recent().recentFileNames, {
    "content://synthetic/persistent": "Public Android label",
  });
  await vault.create(
    { path: "content://synthetic/refused-grant", password: "" },
    { name: "Refused", persistable: false },
  );
  assert.deepEqual(recent().recentFiles, ["content://synthetic/persistent"]);
  await vault.open("content://synthetic/refused-grant", "", null, {
    name: "Later",
    persistable: true,
  });
  assert.deepEqual(recent().recentFiles, ["content://synthetic/persistent"]);
  await vault.saveAs("content://synthetic/next", { name: "😀".repeat(130), persistable: true });
  assert.deepEqual(recent().recentFiles, ["content://synthetic/next"]);
  assert.equal(Array.from(recent().recentFileNames["content://synthetic/next"]).length, 120);
  invariant(recent());
  navigator.userAgent = "Synthetic desktop";
});
test("actual browser initialize and cross-window storage normalize capacity paths and names together", async () => {
  const native = globalThis.__TAURI_INTERNALS__;
  delete globalThis.__TAURI_INTERNALS__;
  try {
    const { appSettings: browser } = await import(
      "../src/lib/services/settings.ts?recent-browser=" + ++next
    );
    stores.push(browser);
    storage.clear();
    await browser.initialize();
    for (const capacity of [0, 2, 100]) {
      const update = JSON.stringify({
        general: { recentFilesMax: capacity, recentFiles: paths, recentFileNames: names },
      });
      for (const callback of events.get("storage") ?? [])
        callback({ key: storageKey, newValue: update });
      const general = get(browser).general;
      invariant(general);
      assert.equal(general.recentFilesMax, capacity);
      assert.equal(general.recentFiles.length, capacity);
    }
    for (const callback of events.get("storage") ?? [])
      callback({
        key: storageKey,
        newValue: JSON.stringify({
          general: { recentFilesMax: "bad", recentFiles: paths, recentFileNames: names },
        }),
      });
    assert.equal(get(browser).general.recentFilesMax, 100);
    invariant(get(browser).general);
    const before = structuredClone(get(browser));
    for (const callback of events.get("storage") ?? [])
      callback({ key: storageKey, newValue: "{broken" });
    assert.deepEqual(get(browser), before);
  } finally {
    globalThis.__TAURI_INTERNALS__ = native;
  }
});
