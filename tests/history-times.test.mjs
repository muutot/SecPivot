import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register, createRequire } from "node:module";
import { pathToFileURL } from "node:url";
import test from "node:test";
import ts from "typescript";
import { compileModule } from "svelte/compiler";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { historyTimeRows } = await import("../src/lib/utils/history-times.ts");
const { formatLocalDateTime } = await import("../src/lib/utils/date.ts");
const { t } = await import("../src/lib/i18n/index.ts");
const sessionState = await import("../src/lib/utils/session-state.ts");
const require = createRequire(import.meta.url);
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);
// Svelte compares object prototypes when creating reactive proxies. Execute
// compiled scripts in the runtime's realm so ordinary object literals are
// proxied exactly as they are in a mounted component.
const executeCompiled = (code, context) =>
  new Function("exports", "require", "globalThis", code)(context.exports, context.require, context);
const blank = () => ({
  created: null,
  modified: null,
  accessed: null,
  expiry: null,
  expiresEnabled: null,
  usageCount: null,
  locationChanged: null,
});
const diff = () => ({
  title: false,
  username: false,
  password: false,
  url: false,
  notes: false,
  expires: false,
  created: false,
  tags: false,
  favorite: false,
  hasTotp: false,
  icon: false,
  color: false,
  foregroundColor: false,
  autoType: false,
  overrideUrl: false,
  qualityCheck: false,
  websiteRules: false,
  linkedFields: false,
  customFields: [],
  customData: [],
  attachments: [],
});
const version = (overrides = {}) => ({
  index: 0,
  selectionToken: "synthetic:0",
  modified: null,
  title: "Synthetic",
  username: "",
  url: "",
  notes: "",
  expires: null,
  customFields: [],
  attachments: [],
  diff: diff(),
  times: blank(),
  currentTimes: blank(),
  foregroundColor: null,
  currentForegroundColor: null,
  currentColor: null,
  ...overrides,
});

test("history times preserve explicit missing, false, zero and exact large counts", () => {
  const old = Object.freeze(blank());
  const current = Object.freeze({ ...blank(), expiresEnabled: false, usageCount: "0" });
  const rows = historyTimeRows(old, current);
  assert.deepEqual(
    rows.filter((r) => r.changed).map((r) => r.key),
    ["expiresEnabled", "usageCount"],
  );
  const large = "18446744073709551615";
  assert.equal(
    historyTimeRows({ ...blank(), usageCount: large }, current).find((r) => r.key === "usageCount")
      .value,
    large,
  );
  assert.deepEqual(historyTimeRows(undefined, current), []);
  assert.deepEqual(historyTimeRows(old, undefined), []);
});

test("history dates show seconds and interpret UTC offsets without inventing dates", () => {
  const a = "2026-11-28T01:02:03Z",
    b = "2026-11-28T09:02:03+08:00";
  assert.equal(formatLocalDateTime(a, "en-US"), formatLocalDateTime(b, "en-US"));
  assert.notEqual(
    formatLocalDateTime(a, "en-US"),
    formatLocalDateTime("2026-11-28T01:02:04Z", "en-US"),
  );
  assert.equal(formatLocalDateTime(null), "—");
  assert.equal(formatLocalDateTime("invalid"), "—");
  assert.match(formatLocalDateTime("2026-11-28T00:00:00", "en-US"), /00:00:00$/);
});

// Execute the complete production script through the Svelte rune compiler.
// Only props/store/service/lifecycle boundaries are synthetic; rendering is
// independently checked in the browser fixture.
let script = readFileSync("src/lib/components/HistoryVersionDialog.svelte", "utf8").match(
  /<script lang="ts">([^]*?)<\/script>/,
)[1];
script = script
  .replace(
    "let { entry, version, sessionId, onclose }: Props = $props();",
    `
  let entry = $state(globalThis.fixtureProps.entry);
  let version = $state(globalThis.fixtureProps.version);
  let sessionId = $state("synthetic-session");
  const onclose = () => {};
`,
  )
  .replaceAll("$appSettings", "globalThis.fixtureSettings");
script += `\nexport const secrets = () => ({revealedFields: Object.assign(Object.create(null), revealedFields), fetchedValues: Object.assign(Object.create(null), fetchedValues)});
export const read = () => ({timeRows, timeDiffCount, totalDiffs, metaGroupDiff, backgroundColor, foregroundColor, attachmentRows, attachmentChangedCount, customFieldRows, ...secrets(), ...properties()});
export const reveal = toggleReveal;
export const replaceEntry = (next) => {entry = next;};
export const replaceSession = (next) => {sessionId = next;};
export const changeSelection = (next) => {version.selectionToken = next;};
export const value = timeValue;
export const toggle = toggleValue;
export const current = () => ({...showCurrent});
export const replace = (next) => {version = next;};
export const properties = () => ({propertyPair, propertiesVisible, propertiesLoading, propertiesError, viewedAutoType: alive ? viewedAutoType : undefined, viewedOverrideUrl: alive ? viewedOverrideUrl : undefined});
export const loadPropertiesFixture = loadProperties;
export const viewPropertiesFixture = viewProperties;
export const switchTabFixture = switchTab;`;
const js = ts.transpile(script, { target: ts.ScriptTarget.ESNext });
const compiled = compileModule(js, { generate: "client" }).js.code;
const commonjs = ts.transpile(compiled, {
  target: ts.ScriptTarget.ESNext,
  module: ts.ModuleKind.CommonJS,
});
function fixture(ctx, initialVersion, entryOverrides = {}) {
  const exports = {},
    settings = { general: { language: "en" } };
  const pending = [],
    tips = [],
    destroyers = [],
    activeListeners = new Set(),
    stateListeners = new Set();
  let activeId = "synthetic-session",
    epoch = Symbol("synthetic"),
    route = null;
  const subscribe = (listeners, initial) => (run) => {
    listeners.add(run);
    run(initial());
    return () => listeners.delete(run);
  };
  const vaultSeam = {
    activeId: { subscribe: subscribe(activeListeners, () => activeId) },
    subscribe: subscribe(stateListeners, () => ({ revision: 1 })),
    getActiveSessionId: () => activeId,
    getSessionEpoch: () => epoch,
    callInSession(id, run) {
      const old = route;
      route = id;
      try {
        return run();
      } finally {
        route = old;
      }
    },
    getCustomFieldValue(uuid, name) {
      return new Promise((resolve, reject) =>
        pending.push({ resolve, reject, uuid, name, sessionId: route }),
      );
    },
    getHistoryEntryProperties(uuid, selection) {
      return new Promise((resolve, reject) =>
        pending.push({ resolve, reject, uuid, selection, sessionId: route }),
      );
    },
  };
  const context = {
    exports,
    fixtureProps: {
      entry: {
        uuid: "synthetic-entry",
        created: "unrelated",
        customFields: [],
        attachments: [],
        ...entryOverrides,
      },
      version: initialVersion,
    },
    fixtureSettings: settings,
    require(name) {
      if (name === "svelte/internal/client") return client;
      if (name === "svelte")
        return { untrack: client.untrack, onDestroy: (fn) => destroyers.push(fn) };
      if (name === "$lib/services/settings")
        return {
          appSettings: {
            subscribe: (run) => {
              run(settings);
              return () => {};
            },
          },
        };
      if (name === "$lib/utils/history-times") return { historyTimeRows };
      if (name === "$lib/utils/date") return { formatLocalDateTime };
      if (name === "$lib/i18n") return { t };
      if (name === "$lib/utils/history-rule-view")
        return {
          initialHistoryRuleView: () => ({}),
          HistoryRuleView: class {
            dispose() {}
          },
        };
      if (name === "$lib/services/vault") return { vault: vaultSeam };
      if (name === "$lib/utils/session-state") return sessionState;
      if (name === "$lib/services/tips") return { showTip: (...args) => tips.push(args) };
      if (name.endsWith(".svelte")) return { default: () => {} };
      if (name === "$lib/utils/format") return { formatBytes: String };
      throw new Error("Unexpected compiled import " + name);
    },
  };
  let rendered;
  const dispose = client.effect_root(() => {
    executeCompiled(commonjs, context);
    client.render_effect(() => {
      rendered = exports.read();
    });
  });
  let destroyed = false;
  const destroy = () => {
    if (destroyed) return;
    destroyed = true;
    destroyers.forEach((fn) => fn());
    dispose();
  };
  ctx.after(destroy);
  client.flush();
  exports.fixture = {
    pending,
    tips,
    destroy,
    rendered: () => rendered,
    active(id) {
      activeId = id;
      activeListeners.forEach((fn) => fn(id));
    },
    publish() {
      stateListeners.forEach((fn) => fn({ revision: 2 }));
    },
    replaceEpoch() {
      epoch = Symbol("replacement");
    },
  };
  return exports;
}

const propertyPair = () => ({
  version: {
    autoType: {
      enabled: false,
      defaultSequence: "  literal{PASSWORD}\r\n  ",
      dataTransferObfuscation: 1,
      associations: [
        { window: "Synthetic *", sequence: "" },
        { window: "", sequence: "{TAB}" },
      ],
    },
    overrideUrl: "cmd://synthetic/{PASSWORD}",
  },
  current: { autoType: null, overrideUrl: "" },
});
function hiddenProperties(f) {
  assert.equal(f.properties().propertyPair, null);
  assert.equal(f.properties().propertiesVisible, false);
  assert.equal(f.properties().propertiesError, false);
}

test("production history properties read explicitly, retain exact pair and switch without IPC", async (ctx) => {
  const f = fixture(ctx, version({ diff: { ...diff(), autoType: true, overrideUrl: true } }));
  assert.equal(f.fixture.pending.length, 0);
  f.switchTabFixture("properties");
  assert.equal(f.fixture.pending.length, 0);
  const task = f.loadPropertiesFixture();
  const duplicate = f.loadPropertiesFixture();
  assert.equal(f.fixture.pending.length, 1);
  assert.equal(f.properties().propertiesLoading, true);
  assert.deepEqual(f.fixture.pending[0].selection, { index: 0, selectionToken: "synthetic:0" });
  assert.equal(f.fixture.pending[0].sessionId, "synthetic-session");
  const pair = propertyPair();
  f.fixture.pending[0].resolve(pair);
  await Promise.all([task, duplicate]);
  client.flush();
  assert.equal(f.fixture.rendered().totalDiffs, 2);
  assert.deepEqual(f.fixture.rendered().propertyPair, pair);
  assert.equal(
    f.properties().viewedAutoType.defaultSequence,
    pair.version.autoType.defaultSequence,
  );
  f.toggle("autoType");
  f.toggle("overrideUrl");
  client.flush();
  assert.equal(f.fixture.rendered().viewedAutoType, null);
  assert.equal(f.fixture.rendered().viewedOverrideUrl, "");
  assert.equal(f.fixture.pending.length, 1);
  f.viewPropertiesFixture();
  client.flush();
  hiddenProperties(f);
  assert.equal(f.current().autoType, false);
});

test("production property reads reject replaced owners, batched transitions and stale errors", async (ctx) => {
  const replacements = [
    (f) => {
      f.fixture.active("other");
      f.fixture.active("synthetic-session");
    },
    (f) => f.fixture.publish(),
    (f) => f.replaceEntry({ uuid: "synthetic-entry", customFields: [], attachments: [] }),
    (f) => f.replace(version()),
    (f) => f.changeSelection("replacement"),
    (f) => f.replaceSession("replacement"),
    (f) => f.fixture.replaceEpoch(),
    (f) => {
      f.switchTabFixture("meta");
      f.switchTabFixture("properties");
    },
    (f) => f.viewPropertiesFixture(),
    (f) => f.fixture.destroy(),
  ];
  for (const replace of replacements)
    for (const fail of [false, true]) {
      const f = fixture(ctx, version());
      f.switchTabFixture("properties");
      const task = f.loadPropertiesFixture();
      replace(f);
      if (fail) f.fixture.pending[0].reject(new Error("synthetic-secret-error"));
      else f.fixture.pending[0].resolve(propertyPair());
      await task;
      client.flush();
      assert.equal(f.properties().propertyPair, null);
      assert.equal(f.properties().propertiesError, false);
      assert.equal(f.fixture.tips.length, 0);
    }
});

test("production properties hide cancels ownership and permits a fresh retry", async (ctx) => {
  const f = fixture(ctx, version());
  f.switchTabFixture("properties");
  const old = f.loadPropertiesFixture();
  f.viewPropertiesFixture();
  const fresh = f.loadPropertiesFixture();
  f.fixture.pending[0].reject("synthetic-private-failure");
  await old;
  assert.equal(f.properties().propertiesLoading, true);
  f.fixture.pending[1].reject("synthetic-private-failure");
  await fresh;
  assert.equal(f.properties().propertiesError, true);
  assert.equal(f.properties().propertyPair, null);
  const retry = f.loadPropertiesFixture();
  f.fixture.pending[2].resolve(propertyPair());
  await retry;
  client.flush();
  assert.equal(f.fixture.rendered().propertiesError, false);
  assert.equal(f.fixture.rendered().viewedOverrideUrl, "cmd://synthetic/{PASSWORD}");
  f.fixture.publish();
  client.flush();
  hiddenProperties(f);
});

test("production properties discard cached values when leaving the tab or replacing selection", async (ctx) => {
  for (const replace of [
    (f) => f.switchTabFixture("fields"),
    (f) => f.replace(version()),
    (f) => f.fixture.destroy(),
  ]) {
    const f = fixture(ctx, version());
    f.switchTabFixture("properties");
    const task = f.loadPropertiesFixture();
    f.fixture.pending[0].resolve(propertyPair());
    await task;
    assert.notEqual(f.properties().propertyPair, null);
    replace(f);
    client.flush();
    hiddenProperties(f);
  }
});

test("production history summary counts raw metadata once and uses the native current pair", (ctx) => {
  const f = fixture(
    ctx,
    version({
      diff: { ...diff(), created: true, expires: true },
      times: { ...blank(), created: "2026-11-28T01:02:03Z", expiry: "2026-11-28T01:02:04Z" },
    }),
  );
  const state = f.read();
  assert.equal(state.timeDiffCount, 2);
  assert.equal(state.totalDiffs, 2);
  assert.equal(state.metaGroupDiff, true);
  assert.equal(state.timeRows[0].currentValue, null);
  assert.equal(f.value(null, false), "Not recorded");
  assert.equal(f.value(false, false), "Off");
  assert.equal(f.value("0", false), "0");
  assert.equal(f.value("18446744073709551615", false), "18446744073709551615");
});

test("production time switches reset on a different selected history token", (ctx) => {
  const f = fixture(ctx, version({ times: { ...blank(), expiresEnabled: false } }));
  f.toggle("time:expiresEnabled");
  assert.equal(f.current()["time:expiresEnabled"], true);
  f.replace(version({ index: 1, selectionToken: "synthetic:1" }));
  client.flush();
  assert.equal(f.current()["time:expiresEnabled"], undefined);
  assert.equal(f.read().totalDiffs, 0);
});

test("production history reports native attachment changes even when names and sizes match", (ctx) => {
  const attachments = [{ name: "synthetic.bin", size: 8 }];
  const f = fixture(
    ctx,
    version({
      attachments,
      diff: { ...diff(), attachments: [{ name: "synthetic.bin", change: "modified" }] },
    }),
    { attachments },
  );
  const state = f.read();
  assert.equal(state.attachmentChangedCount, 1);
  assert.equal(state.totalDiffs, 1);
  assert.equal(state.attachmentRows[0].change, "modified");
  assert.equal(state.attachmentRows[0].size, state.attachmentRows[0].currentSize);
});

test("production history counts foreground changes independently from background color", (ctx) => {
  const f = fixture(ctx, version({ diff: { ...diff(), foregroundColor: true } }));
  assert.equal(f.read().metaGroupDiff, true);
  assert.equal(f.read().totalDiffs, 1);
  f.replace(version({ diff: { ...diff(), color: true, foregroundColor: true } }));
  client.flush();
  assert.equal(f.read().totalDiffs, 2);
});

test("production history switches both colors using the retained native pair", (ctx) => {
  const selected = version({
    color: "#112233",
    currentColor: "#445566",
    foregroundColor: null,
    currentForegroundColor: "#000000",
    diff: { ...diff(), color: true, foregroundColor: true },
  });
  const f = fixture(ctx, selected, { color: "#FFFFFF", foregroundColor: "#FFFFFF" });
  assert.equal(f.read().backgroundColor, "#112233");
  assert.equal(f.read().foregroundColor, null);
  f.toggle("color");
  f.toggle("foregroundColor");
  client.flush();
  assert.equal(f.fixture.rendered().backgroundColor, "#445566");
  assert.equal(f.fixture.rendered().foregroundColor, "#000000");
  f.replaceEntry({
    uuid: "synthetic-entry",
    customFields: [],
    attachments: [],
    color: "#999999",
    foregroundColor: "#999999",
  });
  client.flush();
  f.toggle("color");
  f.toggle("foregroundColor");
  client.flush();
  assert.equal(f.read().backgroundColor, "#445566");
  assert.equal(f.read().foregroundColor, "#000000");
  assert.equal(f.fixture.pending.length, 0);
});

test("production history color switches reset on selection replacement and retain explicit unset", (ctx) => {
  const f = fixture(
    ctx,
    version({
      foregroundColor: "#123456",
      currentForegroundColor: null,
      diff: { ...diff(), foregroundColor: true },
    }),
  );
  f.toggle("foregroundColor");
  client.flush();
  assert.equal(f.read().foregroundColor, null);
  f.replace(
    version({
      selectionToken: "replacement-color",
      color: "#112233",
      currentColor: null,
      foregroundColor: "#654321",
      currentForegroundColor: "#000000",
      diff: { ...diff(), foregroundColor: true },
    }),
  );
  client.flush();
  assert.equal(f.current().foregroundColor, false);
  assert.equal(f.current().color, false);
  assert.equal(f.read().foregroundColor, "#654321");
  assert.equal(f.read().backgroundColor, "#112233");
});

test("production timeline labels foreground and background independently in both locales", (ctx) => {
  let timelineScript = readFileSync("src/lib/components/ChangeTimelineDialog.svelte", "utf8").match(
    /<script lang="ts">([^]*?)<\/script>/,
  )[1];
  timelineScript = timelineScript
    .replace(
      "let { onclose, onselect }: Props = $props();",
      "const onclose = () => {}; const onselect = () => {};",
    )
    .replaceAll("$appSettings", "globalThis.fixtureSettings");
  const timelineJs = ts.transpile(timelineScript + "\nexport const chips = diffChips;", {
    target: ts.ScriptTarget.ESNext,
  });
  const timelineCompiled = ts.transpile(compileModule(timelineJs, { generate: "client" }).js.code, {
    target: ts.ScriptTarget.ESNext,
    module: ts.ModuleKind.CommonJS,
  });
  for (const language of ["en", "zh-CN"]) {
    const exports = {},
      settings = { general: { language } };
    const context = {
      exports,
      fixtureSettings: settings,
      require(name) {
        if (name === "svelte/internal/client") return client;
        if (name === "$lib/services/vault") return { vault: { getActiveSessionId: () => null } };
        if (name === "$lib/services/settings")
          return {
            appSettings: {
              subscribe: (run) => {
                run(settings);
                return () => {};
              },
            },
          };
        if (name === "$lib/utils/date") return { formatLocalDate: String };
        if (name === "$lib/i18n") return { t };
        if (name.endsWith(".svelte")) return { default: () => {} };
        throw new Error("Unexpected timeline import " + name);
      },
    };
    const dispose = client.effect_root(() => {
      executeCompiled(timelineCompiled, context);
      client.render_effect(() => exports.chips({ diff: diff() }));
    });
    ctx.after(dispose);
    client.flush();
    assert.deepEqual(Array.from(exports.chips({ diff: { ...diff(), foregroundColor: true } })), [
      t(language, "history.foregroundColor"),
    ]);
    assert.deepEqual(
      Array.from(exports.chips({ diff: { ...diff(), color: true, foregroundColor: true } })),
      [t(language, "history.color"), t(language, "history.foregroundColor")],
    );
    assert.deepEqual(
      Array.from(exports.chips({ diff: { ...diff(), autoType: true, overrideUrl: true } })),
      [t(language, "menu.autotype"), t(language, "editor.overrideUrl")],
    );
  }
});

const secretEntry = (uuid = "synthetic-entry", names = ["Secret"]) => ({
  uuid,
  customFields: names.map((name) => ({ name, value: "", protected: true })),
  attachments: [],
});
const secretRow = (f, name = "Secret") => f.read().customFieldRows.find((row) => row.name === name);
function hidden(f, name = "Secret") {
  assert.notEqual(f.secrets().revealedFields[name], true);
  assert.equal(f.secrets().fetchedValues[name], undefined);
}

test("production history secret reads reject A-to-B-to-A and retain a newer read", async (ctx) => {
  const f = fixture(ctx, version(), secretEntry());
  const old = f.reveal(secretRow(f));
  f.fixture.active("other-session");
  f.fixture.active("synthetic-session");
  const current = f.reveal(secretRow(f));
  assert.equal(f.fixture.pending.length, 2);
  assert.equal(f.fixture.pending[0].sessionId, "synthetic-session");
  f.fixture.pending[0].resolve("synthetic-old");
  await old;
  hidden(f);
  const duplicate = f.reveal(secretRow(f));
  assert.equal(f.fixture.pending.length, 2);
  await duplicate;
  f.fixture.pending[1].resolve("synthetic-current");
  await current;
  assert.equal(f.read().fetchedValues.Secret, "synthetic-current");
});

test("production history secret reads reject entry, selection and native lifetime replacement", async (ctx) => {
  for (const replace of [
    (f) => f.replaceEntry(secretEntry("replacement-entry")),
    (f) => f.replaceEntry(secretEntry()),
    (f) => f.replace(version({ selectionToken: "replacement-selection" })),
    (f) => f.changeSelection("replacement-in-place"),
    (f) => f.replaceSession("replacement-origin"),
    (f) => f.fixture.replaceEpoch(),
  ]) {
    const f = fixture(ctx, version(), secretEntry());
    const old = f.reveal(secretRow(f));
    replace(f);
    f.fixture.pending[0].resolve("synthetic-obsolete");
    await old;
    hidden(f);
    client.flush();
    hidden(f);
  }
});

test("production history clears cached secrets on snapshot publication and destruction", async (ctx) => {
  for (const replace of [
    (f) => f.fixture.publish(),
    (f) => f.replaceEntry(secretEntry()),
    (f) => f.fixture.destroy(),
  ]) {
    const f = fixture(ctx, version(), secretEntry());
    const read = f.reveal(secretRow(f));
    f.fixture.pending[0].resolve("synthetic-cached");
    await read;
    assert.equal(f.read().fetchedValues.Secret, "synthetic-cached");
    replace(f);
    client.flush();
    hidden(f);
  }
  const f = fixture(ctx, version(), secretEntry());
  const old = f.reveal(secretRow(f));
  f.fixture.destroy();
  f.fixture.pending[0].resolve("synthetic-detached");
  await old;
  hidden(f);
});

test("production history secret reveal deduplicates per field and accepts empty values", async (ctx) => {
  const f = fixture(ctx, version(), secretEntry("synthetic-entry", ["Secret", "Other"]));
  const one = f.reveal(secretRow(f)),
    duplicate = f.reveal(secretRow(f)),
    other = f.reveal(secretRow(f, "Other"));
  assert.equal(f.fixture.pending.length, 2);
  await duplicate;
  f.fixture.pending[0].resolve("");
  f.fixture.pending[1].resolve("synthetic-other");
  await Promise.all([one, other]);
  client.flush();
  assert.equal(f.read().fetchedValues.Secret, "");
  assert.equal(f.read().revealedFields.Secret, true);
  assert.equal(f.fixture.rendered().fetchedValues.Secret, "");
  assert.equal(f.fixture.rendered().revealedFields.Secret, true);
  assert.equal(f.fixture.rendered().fetchedValues.Other, "synthetic-other");
  await f.reveal(secretRow(f));
  client.flush();
  hidden(f);
  assert.equal(f.fixture.rendered().fetchedValues.Secret, undefined);
  assert.notEqual(f.fixture.rendered().revealedFields.Secret, true);
});

test("production history secret errors and missing values remain hidden and retryable", async (ctx) => {
  const f = fixture(ctx, version(), secretEntry());
  const failed = f.reveal(secretRow(f));
  f.fixture.pending[0].reject(new Error("synthetic failure"));
  await assert.doesNotReject(failed);
  hidden(f);
  assert.equal(f.fixture.tips.length, 1);
  assert.equal(f.fixture.tips[0][0], t("en", "detail.opFailed"));
  const missing = f.reveal(secretRow(f));
  f.fixture.pending[1].resolve(null);
  await missing;
  hidden(f);
  const current = f.reveal(secretRow(f));
  f.fixture.pending[2].resolve("synthetic-current");
  await current;
  assert.equal(f.read().fetchedValues.Secret, "synthetic-current");
});

test("production history ignores stale errors, stale rows and inactive origins", async (ctx) => {
  const f = fixture(ctx, version(), secretEntry());
  const row = secretRow(f),
    old = f.reveal(row);
  f.replaceEntry(secretEntry("replacement-entry"));
  client.flush();
  f.fixture.pending[0].reject(new Error("synthetic obsolete"));
  await assert.doesNotReject(old);
  hidden(f);
  assert.equal(f.fixture.tips.length, 0);
  await f.reveal(row);
  assert.equal(f.fixture.pending.length, 1);
  f.fixture.active("other-session");
  await f.reveal(secretRow(f));
  assert.equal(f.fixture.pending.length, 1);
  const historical = fixture(
    ctx,
    version({ customFields: [{ name: "Secret", value: "", protected: true }] }),
    secretEntry(),
  );
  await historical.reveal(secretRow(historical));
  assert.equal(historical.fixture.pending.length, 0);
  hidden(historical);
});

test("production history treats prototype-like field names as literal secret cache keys", async (ctx) => {
  const f = fixture(ctx, version(), secretEntry("synthetic-entry", ["toString", "__proto__"]));
  for (const name of ["toString", "__proto__"]) {
    const read = f.reveal(secretRow(f, name));
    const pending = f.fixture.pending.at(-1);
    assert.equal(pending?.name, name);
    pending.resolve("synthetic-literal");
    await read;
    assert.equal(f.read().fetchedValues[name], "synthetic-literal");
    await f.reveal(secretRow(f, name));
    hidden(f, name);
  }
});
