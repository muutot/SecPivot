import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire, register } from "node:module";
import { pathToFileURL } from "node:url";
import test from "node:test";
import ts from "typescript";
import { compileModule, parse } from "svelte/compiler";
import { get, writable } from "svelte/store";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
globalThis.localStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
globalThis.window = globalThis;
const { DEFAULT_APP_SETTINGS } = await import("../src/lib/services/settings.ts");
const require = createRequire(import.meta.url);
const client = await import(pathToFileURL(require.resolve("svelte/internal/client")).href);
const component = readFileSync("src/lib/components/EntryEditorDialog.svelte", "utf8");
const modules = new Map();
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
const passwordHidingSource = readFileSync(
  new URL("../src/lib/utils/password-hiding.ts", import.meta.url),
  "utf8",
);
const passwordHidingCode = ts.transpileModule(passwordHidingSource, {
  compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS },
}).outputText;
const passwordHiding = {};
new Function("exports", "require", passwordHidingCode)(passwordHiding, (name) => {
  throw new Error(`Unexpected complete password-hiding module import ${name}`);
});
modules.set("$lib/utils/password-hiding", passwordHiding);

// Compile the complete production script, including effects, source capture,
// lifecycle, real handlers, template application, submit and runSave. Only
// props/store syntax and service/component boundaries belong to this fixture.
const scripts = [...component.matchAll(/<script lang="ts">([^]*?)<\/script>/g)];
assert.equal(scripts.length, 1);
const script = scripts[0][1]
  .replaceAll("$props()", "globalThis.fixtureProps")
  .replaceAll("$appSettings", "globalThis.fixtureSettings")
  .replaceAll("$fileReloadApplying", "globalThis.fixtureFileReloadApplying")
  .replaceAll("$vaultClosePending", "globalThis.fixtureVaultClosePending");
const hooks = `
export const fixtureRead = () => ({ iconIndex, iconTouched, customIconUuid,
  customIconSelected, customIconUrl, iconPicker, saving, templateLoading,
  editorCurrent, targetGroupUuid, title, password, templateUuid, templateError, appliedTemplateUuid,
  templateIconFallback, ready: passwordReady && totpReady && protectedFieldsReady });
export const fixtureHandlers = { openEntryIconPicker, closeEntryIconPicker,
  applyEntryIconPicker, entryIconSourceCurrent, entryIconPickerCurrent,
  pickIcon, pickCustomIcon, applyTemplate, submit };
export const fixtureBatchRead = () => ({ initialEntryUuid: initialEntry?.uuid ?? null,
  capturedUuids: [...sourceBatchEntryUuids], targetUuids: entries.map(item => item.uuid),
  protectedFieldsReady, current: entryIconSourceCurrent() });
export const fixtureInject = (stage: string) => {
  if (stage === "alive") templateAlive = false;
  if (stage === "current") editorCurrent = false;
  if (stage === "saving") saving = true;
  if (stage === "template") templateLoading = true;
  if (stage === "sequence") sequenceDraft = {} as EntrySequenceDraft;
  if (stage === "password") passwordReady = false;
  if (stage === "totp") totpReady = false;
  if (stage === "protected") protectedFieldsReady = false;
  if (stage === "group") targetGroupUuid = "other-group";
  if (stage === "operation") templateOperation++;
  if (stage === "title") title = "Created entry";
  if (stage === "targets") entries = entries.map((item) => ({ ...item, uuid: "replaced-target" }));
};
`;
const compiled = compileModule(ts.transpile(script + hooks, { target: ts.ScriptTarget.ESNext }), {
  generate: "client",
}).js.code;
const code = ts.transpile(compiled, {
  target: ts.ScriptTarget.ES2022,
  module: ts.ModuleKind.CommonJS,
});

const originalUuid = "11111111-1111-4111-8111-111111111111";
const otherUuid = "AaAaAaAa-2222-4222-8222-222222222222";
const originalUrl = "data:image/png;base64,aWNvbjE=";
const otherUrl = "data:image/png;base64,aWNvbjI=";
function entry(overrides = {}) {
  return {
    uuid: "entry",
    groupUuid: "root",
    title: "Existing entry",
    username: "",
    url: "",
    notes: "",
    hasPassword: false,
    hasTotp: false,
    hasWebsiteRules: false,
    qualityCheck: true,
    customFields: [],
    attachments: [],
    icon: 5,
    customIcon: originalUuid,
    ...overrides,
  };
}
function fixture(ctx, options = {}) {
  // The actual useEntryEditor multi branch passes no single entry and at least two targets.
  const initialEntry = options.create || options.multi ? null : entry(options.entry);
  const selectedEntries = options.multi
    ? [entry(options.entry), entry({ uuid: "entry-second", icon: 37, customIcon: undefined })]
    : [];
  const template = entry({
    uuid: "template",
    icon: 9,
    customIcon: undefined,
    title: "Template entry",
    ...options.template,
  });
  const seed = {
    path: "C:/synthetic/editor-icons.kdbx",
    fileName: "editor-icons.kdbx",
    revision: 1,
    readOnly: false,
    customIcons: { [originalUuid]: originalUrl, [otherUuid]: otherUrl, ...options.catalog },
    root: {
      uuid: "root",
      parentUuid: null,
      name: "Root",
      children: [],
      entries: [template, ...(initialEntry ? [initialEntry] : []), ...selectedEntries],
    },
  };
  const state = writable(seed);
  const reload = writable(false),
    closed = writable(false);
  const reads = [],
    mutations = [],
    saves = [],
    destroyers = [],
    exports = {};
  let active = "synthetic-editor",
    epoch = Symbol("editor-epoch"),
    passwordFailure = false,
    destroyed = false;
  const vault = {
    subscribe: state.subscribe,
    getActiveSessionId: () => active,
    getSessionEpoch: () => epoch,
    callInSession: (_id, action) => action(),
    getEntryPassword: async () => {
      reads.push("password");
      if (passwordFailure) throw new Error("Synthetic template read failure");
      return options.readPassword?.() ?? "";
    },
    setEntryIcon: (...args) => mutations.push(["setEntryIcon", args]),
    saveEntry: (...args) => mutations.push(["saveEntry", args]),
  };
  const appSettings = {
    ...writable(structuredClone(DEFAULT_APP_SETTINGS)),
    updateSecurity: () => {},
  };
  const reloading = client.state(false),
    closing = client.state(false);
  const unsubscribeReload = reload.subscribe((value) => client.set(reloading, value));
  const unsubscribeClose = closed.subscribe((value) => client.set(closing, value));
  const context = {
    fixtureProps: {
      mode: options.multi ? "edit-multi" : options.create ? "create" : "edit",
      groups: [seed.root],
      groupUuid: "root",
      entry: initialEntry,
      entries: selectedEntries,
      templates: [template],
      onclose: () => {},
      onsaved: (...args) => {
        saves.push(structuredClone(args));
        return options.onSave?.();
      },
    },
    fixtureSettings: get(appSettings),
    get fixtureFileReloadApplying() {
      return client.get(reloading);
    },
    get fixtureVaultClosePending() {
      return client.get(closing);
    },
  };
  function load(name) {
    if (name === "svelte/internal/client") return client;
    if (name === "svelte")
      return { onDestroy: (fn) => destroyers.push(fn), untrack: client.untrack };
    if (name === "svelte/store") return require(name);
    if (name === "$lib/services/vault")
      return {
        vault,
        fileReloadApplying: reload,
        vaultClosePending: closed,
        isVaultClosePending: () => get(closed),
      };
    if (name === "$lib/services/settings") return { appSettings, isTauriRuntime: () => false };
    if (modules.has(name)) return modules.get(name);
    if (name.endsWith(".svelte")) return { default: () => {} };
    throw new Error(`Unexpected complete-script import ${name}`);
  }
  const dispose = client.effect_root(() => {
    new Function("exports", "require", "globalThis", code)(exports, load, context);
  });
  function destroy() {
    if (destroyed) return;
    destroyed = true;
    destroyers.forEach((fn) => fn());
    dispose();
    unsubscribeReload();
    unsubscribeClose();
  }
  ctx.after(destroy);
  client.flush();
  return {
    ...exports.fixtureHandlers,
    read: exports.fixtureRead,
    readBatch: exports.fixtureBatchRead,
    inject: exports.fixtureInject,
    saves,
    reads,
    mutations,
    seed,
    template,
    destroy,
    changeSource(stage) {
      if (stage === "session") active = "another-editor";
      if (stage === "epoch") epoch = Symbol("replacement-epoch");
      if (stage === "reload") reload.set(true);
      if (stage === "closed") closed.set(true);
      if (stage === "inplace-revision")
        state.update((value) => {
          value.revision++;
          return value;
        });
      state.update((value) => ({
        ...value,
        ...(stage === "revision" ? { revision: value.revision + 1 } : {}),
        ...(stage === "readonly" ? { readOnly: true } : {}),
        ...(stage === "path" ? { path: "C:/synthetic/another.kdbx" } : {}),
        ...(stage === "root" ? { root: { ...value.root, uuid: "another-root" } } : {}),
      }));
    },
    failTemplateRead() {
      passwordFailure = true;
    },
  };
}
async function settle() {
  for (let i = 0; i < 2; i++) {
    await new Promise(setImmediate);
    client.flush();
  }
}
const plain = (value) => JSON.parse(JSON.stringify(value));

test("complete editor selects an existing UUID locally and submits it once with no builtin", async (ctx) => {
  let finish;
  const saving = new Promise((resolve) => (finish = resolve));
  const f = fixture(ctx, { onSave: () => saving });
  await settle();
  assert.equal(f.read().ready, true);
  f.openEntryIconPicker();
  const picker = f.read().iconPicker;
  assert.deepEqual(plain(picker.selection), { kind: "custom", uuid: originalUuid });
  const readsBefore = f.reads.length;
  f.applyEntryIconPicker(picker, { kind: "custom", uuid: otherUuid.toLowerCase() });
  assert.equal(f.read().customIconUuid, otherUuid);
  assert.equal(f.read().customIconUrl, otherUrl);
  assert.equal(f.read().iconPicker, null);
  assert.equal(f.saves.length, 0);
  assert.equal(f.reads.length, readsBefore);
  assert.deepEqual(f.mutations, []);
  f.submit();
  f.submit();
  assert.equal(f.saves.length, 1);
  assert.equal(f.saves[0][0].customIcon, otherUuid);
  assert.equal(Object.hasOwn(f.saves[0][0], "icon"), false);
  assert.equal(f.saves[0][1], null);
  assert.equal(f.read().saving, true);
  finish();
  await settle();
  assert.equal(f.read().saving, false);
  assert.deepEqual(f.mutations, []);
});

test("complete editor preserves untouched icons and Cancel preserves the current draft", async (ctx) => {
  for (const overrides of [{}, { customIcon: undefined, icon: 12 }]) {
    const f = fixture(ctx, { entry: overrides });
    await settle();
    const before = plain(f.read());
    f.openEntryIconPicker();
    const picker = f.read().iconPicker;
    f.submit();
    assert.equal(f.saves.length, 0);
    f.closeEntryIconPicker(picker);
    assert.deepEqual(plain(f.read()), before);
    f.submit();
    await settle();
    assert.equal(f.saves.length, 1);
    assert.equal(Object.hasOwn(f.saves[0][0], "icon"), false);
    assert.equal(Object.hasOwn(f.saves[0][0], "customIcon"), false);
  }
  const f = fixture(ctx);
  await settle();
  f.openEntryIconPicker();
  f.applyEntryIconPicker(f.read().iconPicker, { kind: "custom", uuid: otherUuid });
  f.openEntryIconPicker();
  const old = f.read().iconPicker;
  f.closeEntryIconPicker(old);
  f.openEntryIconPicker();
  const current = f.read().iconPicker;
  f.closeEntryIconPicker(old);
  assert.equal(f.read().iconPicker, current);
  f.applyEntryIconPicker(old, { kind: "custom", uuid: originalUuid });
  f.applyEntryIconPicker({ ...current }, { kind: "custom", uuid: originalUuid });
  assert.equal(f.read().iconPicker, current);
  assert.equal(f.read().customIconUuid, otherUuid);
  f.closeEntryIconPicker(current);
  assert.equal(f.read().customIconUuid, otherUuid);
  assert.equal(f.read().customIconUrl, otherUrl);
});

test("complete editor builtin clicks clear custom before a repeated click resets", async (ctx) => {
  const f = fixture(ctx);
  await settle();
  f.pickIcon(5);
  assert.equal(f.read().iconIndex, 5);
  assert.equal(f.read().customIconSelected, false);
  assert.equal(f.read().customIconUuid, null);
  f.submit();
  await settle();
  assert.equal(f.saves[0][0].icon, 5);
  assert.equal(Object.hasOwn(f.saves[0][0], "customIcon"), false);
  f.pickIcon(5);
  f.submit();
  await settle();
  assert.equal(f.saves[1][0].icon, null);
  f.pickCustomIcon();
  assert.equal(f.read().customIconUuid, originalUuid);
  f.openEntryIconPicker();
  f.applyEntryIconPicker(f.read().iconPicker, { kind: "builtIn", index: 68 });
  assert.equal(f.read().iconIndex, 68);
  assert.equal(f.read().customIconUrl, undefined);
  f.openEntryIconPicker();
  f.applyEntryIconPicker(f.read().iconPicker, null);
  f.submit();
  await settle();
  assert.equal(f.saves.at(-1)[0].icon, null);
  assert.equal(Object.hasOwn(f.saves.at(-1)[0], "customIcon"), false);
});

test("complete editor refuses invalid and ambiguous custom identities without touching the draft", async (ctx) => {
  for (const selection of [
    { kind: "custom", uuid: "11111111" },
    { kind: "custom", uuid: "33333333-3333-4333-8333-333333333333" },
    { kind: "builtIn", index: -1 },
    { kind: "builtIn", index: 69 },
    { kind: "builtIn", index: 1.5 },
  ]) {
    const f = fixture(ctx);
    await settle();
    f.openEntryIconPicker();
    const picker = f.read().iconPicker;
    f.applyEntryIconPicker(picker, selection);
    assert.equal(f.read().iconPicker, picker);
    assert.equal(f.read().iconTouched, false);
    assert.equal(f.read().customIconUuid, originalUuid);
    assert.deepEqual(f.saves, []);
    assert.deepEqual(f.mutations, []);
  }
  const f = fixture(ctx, { catalog: { [otherUuid.toLowerCase()]: otherUrl } });
  await settle();
  f.openEntryIconPicker();
  f.applyEntryIconPicker(f.read().iconPicker, { kind: "custom", uuid: otherUuid });
  assert.equal(f.read().iconTouched, false);
  assert.equal(f.read().customIconUuid, originalUuid);
});

test("complete editor rejects stale sources and save readiness blockers", async (ctx) => {
  for (const stage of [
    "alive",
    "current",
    "saving",
    "template",
    "sequence",
    "password",
    "totp",
    "protected",
    "group",
    "operation",
    "session",
    "epoch",
    "reload",
    "closed",
    "revision",
    "readonly",
    "path",
    "root",
    "destroy",
  ]) {
    const f = fixture(ctx);
    await settle();
    f.openEntryIconPicker();
    const picker = f.read().iconPicker;
    if (stage === "destroy") f.destroy();
    else if (
      ["session", "epoch", "reload", "closed", "revision", "readonly", "path", "root"].includes(
        stage,
      )
    )
      f.changeSource(stage);
    else f.inject(stage);
    assert.equal(f.entryIconPickerCurrent(picker), false, stage);
    f.applyEntryIconPicker(picker, { kind: "custom", uuid: otherUuid });
    assert.equal(f.read().iconTouched, false, stage);
    assert.equal(f.read().customIconUuid, originalUuid, stage);
    assert.deepEqual(f.saves, [], stage);
    assert.deepEqual(f.mutations, [], stage);
  }
  // An already accepted custom draft must also refuse final Save when its
  // editor/source or secret-readiness guard is lost. A changed picker revision,
  // group or operation retires that picker without discarding a prior draft.
  for (const stage of [
    "alive",
    "current",
    "saving",
    "template",
    "sequence",
    "password",
    "totp",
    "protected",
    "session",
    "epoch",
    "reload",
    "closed",
    "readonly",
    "path",
    "root",
    "destroy",
  ]) {
    const f = fixture(ctx);
    await settle();
    f.openEntryIconPicker();
    f.applyEntryIconPicker(f.read().iconPicker, { kind: "custom", uuid: otherUuid });
    if (stage === "destroy") f.destroy();
    else if (["session", "epoch", "reload", "closed", "readonly", "path", "root"].includes(stage))
      f.changeSource(stage);
    else f.inject(stage);
    f.submit();
    assert.equal(f.read().customIconUuid, otherUuid, stage);
    assert.deepEqual(f.saves, [], stage);
    assert.deepEqual(f.mutations, [], stage);
  }
});

test("complete create/template and multi flows retain their existing icon contracts", async (ctx) => {
  const f = fixture(ctx, { create: true });
  await settle();
  f.inject("title");
  f.openEntryIconPicker();
  f.applyEntryIconPicker(f.read().iconPicker, { kind: "custom", uuid: otherUuid });
  f.failTemplateRead();
  await f.applyTemplate(f.template.uuid);
  assert.equal(f.read().customIconUuid, otherUuid);
  assert.equal(f.read().customIconSelected, true);
  const fresh = fixture(ctx, { create: true });
  await settle();
  fresh.openEntryIconPicker();
  fresh.applyEntryIconPicker(fresh.read().iconPicker, { kind: "custom", uuid: otherUuid });
  await fresh.applyTemplate(fresh.template.uuid);
  assert.equal(fresh.read().customIconUuid, null);
  assert.equal(fresh.read().customIconSelected, false);
  fresh.submit();
  await settle();
  assert.equal(fresh.saves[0][0].icon, 9);
  assert.equal(Object.hasOwn(fresh.saves[0][0], "customIcon"), false);
  for (const reset of [false, true]) {
    const multi = fixture(ctx, { multi: true });
    await settle();
    multi.openEntryIconPicker();
    assert(multi.read().iconPicker);
    multi.closeEntryIconPicker(multi.read().iconPicker);
    multi.pickIcon(8);
    if (reset) multi.pickIcon(8);
    multi.submit();
    await settle();
    assert.equal(multi.saves[0][0], null);
    assert.deepEqual(multi.saves[0][1], reset ? { clearIcon: true } : { icon: 8 });
    assert.equal(multi.saves[0][2], null);
  }
});

test("complete component retains shared picker, compact grid and guarded nested markup", () => {
  const tree = parse(component, { modern: true });
  const nodes = [];
  function walk(value, ancestors = []) {
    if (!value || typeof value !== "object") return;
    if (Array.isArray(value)) {
      value.forEach((child) => walk(child, ancestors));
      return;
    }
    if (value.type) nodes.push({ node: value, ancestors });
    for (const [key, child] of Object.entries(value)) {
      if (key !== "parent") walk(child, value.type ? [...ancestors, value] : ancestors);
    }
  }
  walk(tree.fragment);
  const pickers = nodes.filter(
    ({ node }) => node.type === "Component" && node.name === "EntryIconDialog",
  );
  assert.equal(pickers.length, 1);
  assert(pickers[0].ancestors.some((node) => node.type === "KeyBlock"));
  const pickerMarkup = component.slice(pickers[0].node.start, pickers[0].node.end);
  assert(pickerMarkup.includes("customIcons={sourceCustomIcons}"));
  assert(pickerMarkup.includes("busy={!entryIconPickerCurrent(picker)}"));
  assert(pickerMarkup.includes("onreset={() => applyEntryIconPicker(picker, null)}"));
  assert.equal(
    pickers[0].node.attributes.some((attr) => attr.name === "onmanage"),
    false,
  );
  const buttons = nodes.filter(({ node }) => node.type === "Component" && node.name === "Button");
  const chooser = buttons.filter(({ node }) =>
    component.slice(node.start, node.end).includes("onclick={openEntryIconPicker}"),
  );
  assert.equal(chooser.length, 1);
  assert.equal(
    chooser[0].ancestors.some(
      (node) =>
        node.type === "IfBlock" && component.slice(node.test.start, node.test.end) === "!multi",
    ),
    false,
    "The same shared chooser is available in ordinary and multi editing",
  );
  const librarySlot = chooser[0].ancestors.find(
    (node) =>
      node.type === "RegularElement" &&
      node.attributes?.some(
        (attr) => attr.name === "class" && attr.value?.[0]?.data?.includes("icon-library-slot"),
      ),
  );
  assert(librarySlot, "The shared chooser sits in the trailing icon-grid library slot");
  const librarySlotMarkup = component.slice(librarySlot.start, librarySlot.end);
  assert(librarySlotMarkup.includes("--icon-library-span: ${iconLibrarySpan}"));
  assert(
    chooser[0].ancestors.some(
      (node) =>
        node.type === "RegularElement" &&
        node.attributes?.some(
          (attr) => attr.name === "class" && attr.value?.[0]?.data?.includes("icon-grid"),
        ),
    ),
  );
  const choicesEachStart = component.indexOf("{#each KEEPASS_ICON_CHOICES as index}");
  const choicesEachEnd = component.indexOf("{/each}", choicesEachStart);
  assert(choicesEachStart >= 0 && choicesEachEnd > choicesEachStart);
  assert(
    chooser[0].node.start > choicesEachEnd,
    "The library chooser follows every built-in icon in the final grid row",
  );
  assert(pickerMarkup.includes("count={multi ? sourceBatchEntryUuids.length : 1}"));
  assert(component.includes("{#each KEEPASS_ICON_CHOICES as index}"));
  assert(component.includes("{#if customIconSelected && customIconUrl}"));
  assert(component.includes("closeOnEscape={!saving && !sequenceDraft && !iconPicker}"));
  const panels = nodes.filter(
    ({ node }) =>
      node.type === "RegularElement" &&
      node.attributes?.some((attr) => attr.name === "role" && attr.value?.[0]?.data === "tabpanel"),
  );
  assert.equal(panels.length, 7);
  for (const { node } of panels) {
    const inert = node.attributes.find((attr) => attr.name === "inert");
    assert(inert, "Every underlying panel is inert while the picker owns focus");
    assert(component.slice(inert.start, inert.end).includes("iconPicker"));
  }
});

test("complete create template preserves its custom UUID and native fallback in one save", async (ctx) => {
  for (const fallback of [37, undefined]) {
    const f = fixture(ctx, { create: true, template: { customIcon: otherUuid, icon: fallback } });
    await settle();
    await f.applyTemplate(f.template.uuid);
    assert.equal(f.read().title, "Template entry");
    assert.equal(f.read().customIconUuid, otherUuid);
    assert.equal(f.read().customIconUrl, otherUrl);
    assert.equal(f.read().templateIconFallback, fallback ?? null);
    assert.deepEqual(f.mutations, []);
    f.submit();
    await settle();
    assert.equal(f.saves.length, 1);
    assert.equal(f.saves[0][0].customIcon, otherUuid);
    assert.equal(f.saves[0][0].customIconFallback, fallback ?? null);
    assert.equal(Object.hasOwn(f.saves[0][0], "icon"), false);
    assert.deepEqual(f.mutations, []);
    f.pickIcon(68);
    f.submit();
    await settle();
    assert.equal(f.saves[1][0].icon, 68);
    assert.equal(Object.hasOwn(f.saves[1][0], "customIcon"), false);
    assert.equal(Object.hasOwn(f.saves[1][0], "customIconFallback"), false);
  }
});

test("complete template icon refusal preserves every draft value before hidden reads", async (ctx) => {
  for (const template of [
    { customIcon: "invalid", icon: 37 },
    { customIcon: "33333333-3333-4333-8333-333333333333", icon: 37 },
    { customIcon: otherUuid, icon: 69 },
  ]) {
    const f = fixture(ctx, { create: true, template });
    await settle();
    f.inject("title");
    f.openEntryIconPicker();
    f.applyEntryIconPicker(f.read().iconPicker, { kind: "builtIn", index: 5 });
    const before = f.read();
    const readCount = f.reads.length;
    await f.applyTemplate(f.template.uuid);
    assert.equal(f.read().title, before.title);
    assert.equal(f.read().password, before.password);
    assert.equal(f.read().iconIndex, 5);
    assert.equal(f.read().customIconUuid, null);
    assert.equal(f.read().templateLoading, false);
    assert.equal(f.read().templateUuid, "");
    assert(f.read().templateError);
    assert.equal(f.reads.length, readCount);
    assert.deepEqual(f.saves, []);
    assert.deepEqual(f.mutations, []);
  }
});

test("complete template prefill retires stale reads and cannot override a later blank template", async (ctx) => {
  for (const stage of [
    "session",
    "epoch",
    "revision",
    "inplace-revision",
    "root",
    "path",
    "readonly",
    "reload",
    "closed",
    "group",
    "destroy",
  ]) {
    let finish;
    const read = new Promise((resolve) => {
      finish = resolve;
    });
    const f = fixture(ctx, {
      create: true,
      template: { customIcon: otherUuid, icon: 37 },
      readPassword: () => read,
    });
    await settle();
    f.inject("title");
    const pending = f.applyTemplate(f.template.uuid);
    assert.equal(f.read().templateLoading, true, stage);
    if (stage === "destroy") f.destroy();
    else if (stage === "group") f.inject(stage);
    else f.changeSource(stage);
    finish("synthetic-template-password");
    await pending;
    assert.equal(f.read().title, "Created entry", stage);
    assert.equal(f.read().password, "", stage);
    assert.equal(f.read().customIconUuid, null, stage);
    assert.deepEqual(f.saves, [], stage);
    assert.deepEqual(f.mutations, [], stage);
    if (stage !== "destroy") assert.equal(f.read().templateLoading, false, stage);
  }
  let finish;
  const read = new Promise((resolve) => {
    finish = resolve;
  });
  const f = fixture(ctx, {
    create: true,
    template: { customIcon: otherUuid, icon: 37 },
    readPassword: () => read,
  });
  await settle();
  const pending = f.applyTemplate(f.template.uuid);
  await f.applyTemplate("");
  assert.equal(f.read().title, "");
  assert.equal(f.read().customIconUuid, null);
  finish("synthetic-retired-password");
  await pending;
  assert.equal(f.read().title, "");
  assert.equal(f.read().password, "");
  assert.equal(f.read().customIconUuid, null);
  assert.equal(f.read().templateLoading, false);
  assert.equal(f.read().appliedTemplateUuid, "");
});

test("complete template admission refuses unknown and already stale sources before publishing selection", async (ctx) => {
  for (const stage of ["unknown", "session", "epoch", "readonly", "reload", "closed"]) {
    const f = fixture(ctx, { create: true, template: { customIcon: otherUuid, icon: 37 } });
    await settle();
    f.inject("title");
    const before = f.read();
    const readCount = f.reads.length;
    if (stage !== "unknown") f.changeSource(stage);
    await f.applyTemplate(stage === "unknown" ? "missing-template" : f.template.uuid);
    assert.equal(f.read().title, before.title, stage);
    assert.equal(f.read().password, before.password, stage);
    assert.equal(f.read().templateUuid, before.templateUuid, stage);
    assert.equal(f.read().templateLoading, false, stage);
    assert.equal(f.reads.length, readCount, stage);
    assert.deepEqual(f.saves, [], stage);
    assert.deepEqual(f.mutations, [], stage);
  }
});

test("complete password-hiding module retains its parameter-property constructor and exports", () => {
  assert.deepEqual(Object.keys(passwordHiding).sort(), [
    "PasswordHidingWorkspace",
    "VisiblePasswordCache",
    "entryPasswordEmpty",
    "entryWindowPasswordHidden",
    "hiddenPasswordText",
  ]);
  let changes = 0;
  const cache = new passwordHiding.VisiblePasswordCache(() => {
    changes += 1;
  });
  cache.clear();
  assert.equal(changes, 1, "The complete constructor retains the actual changed callback");
});

test("complete multi editor custom selection stays local and saves one combined patch", async (ctx) => {
  const f = fixture(ctx, { multi: true });
  await settle();
  const reads = f.reads.length;
  f.openEntryIconPicker();
  const cancelled = f.read().iconPicker;
  f.closeEntryIconPicker(cancelled);
  f.submit();
  assert.deepEqual(f.saves, [], "Cancel and untouched batch icons send no patch");
  f.openEntryIconPicker();
  f.applyEntryIconPicker(f.read().iconPicker, { kind: "custom", uuid: otherUuid });
  assert.equal(f.read().customIconUuid, otherUuid);
  assert.deepEqual(f.mutations, []);
  f.submit();
  await settle();
  assert.equal(f.saves.length, 1);
  assert.deepEqual(f.saves[0], [null, { customIcon: otherUuid }, null]);
  assert.equal(f.reads.length, reads, "No unchanged target password is fetched");
  f.pickIcon(68);
  f.submit();
  await settle();
  assert.deepEqual(f.saves[1][1], { icon: 68 });
  f.openEntryIconPicker();
  f.applyEntryIconPicker(f.read().iconPicker, null);
  f.submit();
  await settle();
  assert.deepEqual(f.saves[2][1], { clearIcon: true });
});

test("complete multi editor refuses stale targets and source or modal blockers", async (ctx) => {
  for (const stage of [
    "targets",
    "session",
    "epoch",
    "revision",
    "readonly",
    "root",
    "reload",
    "closed",
    "saving",
    "sequence",
    "destroy",
  ]) {
    const f = fixture(ctx, { multi: true });
    await settle();
    f.openEntryIconPicker();
    const picker = f.read().iconPicker;
    assert(picker, stage);
    if (stage === "destroy") f.destroy();
    else if (["targets", "saving", "sequence"].includes(stage)) f.inject(stage);
    else f.changeSource(stage);
    f.applyEntryIconPicker(picker, { kind: "custom", uuid: otherUuid });
    f.submit();
    await settle();
    assert.equal(f.read().customIconUuid, null, stage);
    assert.equal(f.read().iconTouched, false, stage);
    assert.deepEqual(f.saves, [], stage);
    assert.deepEqual(f.mutations, [], stage);
  }
});

test("multi fixture retains actual null single-entry and complete captured target admission", async (ctx) => {
  const f = fixture(ctx, { multi: true });
  await settle();
  const before = f.readBatch();
  assert.equal(before.initialEntryUuid, null);
  assert.deepEqual(before.capturedUuids, ["entry", "entry-second"]);
  assert.deepEqual(before.targetUuids, before.capturedUuids);
  assert.equal(before.protectedFieldsReady, true);
  assert.equal(before.current, true);
  assert.equal(f.read().ready, true);
  for (const uuid of before.capturedUuids) {
    assert(f.seed.root.entries.some((item) => item.uuid === uuid));
  }
  assert.deepEqual(f.reads, []);
  f.openEntryIconPicker();
  assert(f.read().iconPicker);
  f.inject("targets");
  const retired = f.readBatch();
  assert.deepEqual(retired.capturedUuids, before.capturedUuids);
  assert.deepEqual(retired.targetUuids, ["replaced-target", "replaced-target"]);
  assert.equal(retired.current, false);
  assert.deepEqual(f.saves, []);
  assert.deepEqual(f.mutations, []);
});
