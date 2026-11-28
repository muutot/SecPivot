import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register, createRequire } from "node:module";
import { pathToFileURL } from "node:url";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
import { compileModule } from "svelte/compiler";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { historyTimeRows } = await import("../src/lib/utils/history-times.ts");
const { formatLocalDateTime } = await import("../src/lib/utils/date.ts");
const { t } = await import("../src/lib/i18n/index.ts");
const require = createRequire(import.meta.url);
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);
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
script += `\nexport const read = () => ({timeRows, timeDiffCount, totalDiffs, metaGroupDiff, attachmentRows, attachmentChangedCount});
export const value = timeValue;
export const toggle = toggleValue;
export const current = () => ({...showCurrent});
export const replace = (next) => {version = next;};`;
const js = ts.transpile(script, { target: ts.ScriptTarget.ESNext });
const compiled = compileModule(js, { generate: "client" }).js.code;
const commonjs = ts.transpile(compiled, {
  target: ts.ScriptTarget.ESNext,
  module: ts.ModuleKind.CommonJS,
});
function fixture(ctx, initialVersion, entryOverrides = {}) {
  const exports = {},
    settings = { general: { language: "en" } };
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
      if (name === "svelte") return { untrack: client.untrack, onDestroy: () => {} };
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
      if (name === "$lib/services/vault") return { vault: {} };
      if (name.endsWith(".svelte")) return { default: () => {} };
      if (name === "$lib/utils/format") return { formatBytes: String };
      throw new Error("Unexpected compiled import " + name);
    },
  };
  const dispose = client.effect_root(() => runInNewContext(commonjs, context));
  ctx.after(dispose);
  client.flush();
  return exports;
}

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
