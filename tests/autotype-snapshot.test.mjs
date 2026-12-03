import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import { pathToFileURL } from "node:url";
import test from "node:test";
import ts from "typescript";
import { compileModule } from "svelte/compiler";
import { get } from "svelte/store";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.localStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
globalThis.window = globalThis;
const cases = JSON.parse(readFileSync("tests/fixtures/autotype-snapshots.json", "utf8"));
// Native tests compare these exact wire projections to full/cached/light DTOs.
// Attach only unrelated identities/tree/defaults; never rename Auto-Type keys.
function snapshot() {
  const groups = cases.groups.map((wire, index) => ({
    uuid: index ? `group-${index}` : "root",
    parentUuid: index ? "root" : null,
    isRecycleBin: false,
    isExpanded: true,
    enableSearching: true,
    searchingSetting: null,
    children: [],
    entries: [],
    ...structuredClone(wire),
  }));
  groups[0].children = groups.slice(1);
  groups[0].entries = cases.entries.map((wire, index) => ({
    uuid: `entry-${index}`,
    groupUuid: "root",
    username: "",
    url: "",
    notes: "",
    hasPassword: false,
    hasTotp: false,
    hasWebsiteRules: false,
    qualityCheck: true,
    customFields: [],
    attachments: [],
    ...structuredClone(wire),
  }));
  return {
    path: "C:/synthetic/wire.kdbx",
    fileName: "wire.kdbx",
    revision: 1,
    statusRevision: 0,
    dirty: false,
    readOnly: false,
    customIcons: {},
    root: groups[0],
  };
}
let live;
const calls = [];
globalThis.__TAURI_INTERNALS__ = {
  async invoke(command, args = {}) {
    calls.push({ command, args });
    switch (command) {
      case "open_vault":
        live = snapshot();
        return { sessionId: "synthetic-owner", state: live };
      case "list_sessions":
        return [
          { sessionId: "synthetic-owner", fileName: "wire.kdbx", path: live.path, dirty: false },
        ];
      case "close_all_vaults":
        return;
      case "get_entry_password":
        return "";
      case "set_config":
        return args.config;
      case "update_group_autotype":
        return { ...live, revision: ++live.revision, dirty: true, customIcons: undefined };
      default:
        throw new Error(`Unexpected synthetic command ${command}`);
    }
  },
};
const vaultService = await import("../src/lib/services/vault.ts");
const { vault, fileReloadApplying, vaultClosePending } = vaultService;
const settingsService = await import("../src/lib/services/settings.ts");
const { appSettings } = settingsService;
const require = createRequire(import.meta.url);
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);
const modules = new Map();
const hidingExports = {};
const hidingCode = ts.transpileModule(readFileSync("src/lib/utils/password-hiding.ts", "utf8"), {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
}).outputText;
new Function("exports", hidingCode)(hidingExports);
modules.set("$lib/utils/password-hiding", hidingExports);
for (const name of [
  "i18n",
  "utils/password",
  "utils/format",
  "utils/date",
  "utils/match-url",
  "utils/session-state",
  "utils/templates",
  "utils/keepass-icons",
  "utils/tree",
  "utils/autotype-sequence",
  "utils/website-rule-draft",
  "utils/linked-field-draft",
]) {
  modules.set(`$lib/${name}`, await import(`$lib/${name}`));
}
function compile(name, exports) {
  const script = readFileSync(`src/lib/components/${name}.svelte`, "utf8")
    .match(/<script lang="ts">([^]*?)<\/script>/)[1]
    .replaceAll("$props()", "globalThis.fixtureProps")
    .replace(
      "let { group, onclose }: Props = globalThis.fixtureProps;",
      "let group = $state(globalThis.fixtureProps.group); const onclose = globalThis.fixtureProps.onclose;",
    )
    .replaceAll("$appSettings", "globalThis.fixtureSettings")
    .replaceAll("$fileReloadApplying", "globalThis.fixtureFileReloadApplying")
    .replaceAll("$vaultClosePending", "globalThis.fixtureVaultClosePending");
  const compiled = compileModule(
    ts.transpile(script + exports, { target: ts.ScriptTarget.ESNext }),
    { generate: "client" },
  ).js.code;
  return ts.transpile(compiled, { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.CommonJS });
}
const entryCode = compile(
  "EntryEditorDialog",
  `
export const read = () => ({ enabled: autoTypeEnabled, defaultSequence: autoTypeDefaultSeq, associations: autoTypeAssociations, ready: passwordReady && totpReady && protectedFieldsReady });
export const submitFixture = submit;
export const templateFixture = applyTemplate;
export const editAssociationFixture = () => {autoTypeAssociations[0].window = "Changed *";};
`,
);
const groupCode = compile(
  "GroupAutoTypeDialog",
  `
export const read = () => ({enableChoice, defaultSeq});
export const saveFixture = save;
export const replaceFixture = (next) => {group = next;};
`,
);
function mount(ctx, code, props) {
  const destroyers = [],
    exports = {};
  const reloadApplying = client.state(get(fileReloadApplying));
  const closePending = client.state(get(vaultClosePending));
  const unsubscribeReload = fileReloadApplying.subscribe((value) =>
    client.set(reloadApplying, value),
  );
  const unsubscribeClose = vaultClosePending.subscribe((value) => client.set(closePending, value));
  let rendered;
  const context = {
    exports,
    fixtureProps: props,
    fixtureSettings: get(appSettings),
    get fixtureFileReloadApplying() {
      return client.get(reloadApplying);
    },
    get fixtureVaultClosePending() {
      return client.get(closePending);
    },
    require(name) {
      if (name === "svelte/internal/client") return client;
      if (name === "svelte")
        return { onDestroy: (fn) => destroyers.push(fn), untrack: client.untrack };
      if (name === "svelte/store") return require(name);
      if (name === "$lib/services/vault") return vaultService;
      if (name === "$lib/services/settings") return settingsService;
      if (modules.has(name)) return modules.get(name);
      if (name.endsWith(".svelte")) return { default: () => {} };
      throw new Error(`Unexpected compiled import ${name}`);
    },
  };
  const dispose = client.effect_root(() => {
    new Function("exports", "require", "globalThis", code)(exports, context.require, context);
    client.render_effect(() => {
      rendered = exports.read();
    });
  });
  ctx.after(() => {
    unsubscribeReload();
    unsubscribeClose();
    destroyers.forEach((fn) => fn());
    dispose();
  });
  client.flush();
  return { ...exports, read: () => rendered };
}
async function open() {
  await vault.closeAll();
  await vault.open("C:/synthetic/wire.kdbx", "synthetic-master");
  calls.length = 0;
  return vault.get();
}
async function settle() {
  for (let i = 0; i < 2; i++) {
    await new Promise(setImmediate);
    client.flush();
  }
}
function editor(ctx, state, entry = null, mode = entry ? "edit" : "create") {
  const saves = [];
  const component = mount(ctx, entryCode, {
    mode,
    groups: [state.root],
    groupUuid: "root",
    entry,
    entries: entry ? [entry] : [],
    templates: state.root.entries,
    onclose: () => {},
    onsaved: (...args) => saves.push(structuredClone(args)),
  });
  return { ...component, saves };
}

test("native wire configs survive production service publication and complete editor saves", async (ctx) => {
  const state = await open();
  for (const entry of state.root.entries) {
    const f = editor(ctx, state, entry);
    await settle();
    assert.equal(f.read().ready, true);
    assert.equal(f.read().enabled, entry.autoType?.enabled ?? true);
    assert.equal(f.read().defaultSequence, entry.autoType?.defaultSequence ?? "");
    assert.deepEqual(
      JSON.parse(JSON.stringify(f.read().associations)),
      entry.autoType?.associations ?? [],
    );
    f.submitFixture();
    await settle();
    assert.equal(f.saves.length, 1);
    assert.deepEqual(f.saves[0][2], {
      enabled: entry.autoType?.enabled ?? true,
      defaultSequence: entry.autoType?.defaultSequence || undefined,
      associations: entry.autoType?.associations ?? [],
    });
  }
});
test("template prefill retains native config and owns independent ordered associations", async (ctx) => {
  const state = await open(),
    template = state.root.entries[0];
  const original = structuredClone(template);
  const f = editor(ctx, state);
  await settle();
  await f.templateFixture(template.uuid);
  client.flush();
  f.submitFixture();
  await settle();
  assert.deepEqual(f.saves[0][2], template.autoType);
  assert.equal(f.saves[0][0].groupUuid, "root");
  f.editAssociationFixture();
  client.flush();
  assert.deepEqual(template, original);
  await f.templateFixture("");
  client.flush();
  assert.equal(f.read().enabled, true);
  assert.equal(f.read().defaultSequence, "");
  assert.deepEqual(JSON.parse(JSON.stringify(f.read().associations)), []);
});
test("root and child group editors retain disabled, enabled and inherited wire choices through IPC", async (ctx) => {
  const state = await open();
  for (const group of [state.root, ...state.root.children]) {
    const f = mount(ctx, groupCode, { group, onclose: () => {} });
    assert.equal(
      f.read().enableChoice,
      group.autoType?.enabled === undefined ? "inherit" : group.autoType.enabled ? "on" : "off",
    );
    assert.equal(f.read().defaultSeq, group.autoType?.defaultSequence ?? "");
    await f.saveFixture();
    const call = calls.at(-1);
    assert.equal(call.command, "update_group_autotype");
    assert.deepEqual(call.args, {
      sessionId: "synthetic-owner",
      uuid: group.uuid,
      input: {
        ...(group.autoType?.enabled === undefined ? {} : { enabled: group.autoType.enabled }),
        defaultSequence: group.autoType?.defaultSequence ?? "",
      },
    });
  }
});
test("group replacement resets the compiled editor from the new native wire config", async (ctx) => {
  const state = await open();
  const f = mount(ctx, groupCode, { group: state.root, onclose: () => {} });
  f.replaceFixture(state.root.children[2]);
  client.flush();
  assert.deepEqual(f.read(), { enableChoice: "inherit", defaultSeq: "{USERNAME}" });
});
