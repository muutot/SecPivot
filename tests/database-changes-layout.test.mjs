import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import test from "node:test";
import { runInNewContext } from "node:vm";
import ts from "typescript";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { formatLocalDate } = await import("../src/lib/utils/date.ts");
const component = readFileSync(
  new URL("../src/lib/components/DatabaseChangesDialog.svelte", import.meta.url),
  "utf8",
);
const scripts = [...component.matchAll(/<script lang="ts">([^]*?)<\/script>/g)];
assert.equal(scripts.length, 1, "One complete production script is required");
const source = ts.createSourceFile(
  "DatabaseChangesDialog.ts",
  scripts[0][1],
  ts.ScriptTarget.Latest,
  true,
);
const functions = [
  "filterRows",
  "changePageRows",
  "groupRows",
  "timeOfDay",
  "scrollToStart",
  "resetPage",
  "changeObjectFilter",
  "changeActionFilter",
  "changeNameFilter",
  "changePage",
  "locateRow",
];
const declarations = [];
const constants = source.statements.filter(
  (node) =>
    ts.isVariableStatement(node) &&
    node.declarationList.declarations.length === 1 &&
    ts.isIdentifier(node.declarationList.declarations[0].name) &&
    node.declarationList.declarations[0].name.text === "PAGE_SIZE",
);
assert.equal(constants.length, 1, "Unique complete production page-size constant");
declarations.push(constants[0].getText(source));
for (const name of functions) {
  const matches = source.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert.equal(matches.length, 1, `Unique complete function ${name}`);
  assert.ok(matches[0].body, `Complete body ${name}`);
  declarations.push(matches[0].getText(source));
}
const js = ts.transpileModule(declarations.join("\n"), {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;

// Only props, Svelte state and the modal DOM boundary are synthetic. Every
// selected callback/helper above is the whole current production declaration.
function fixture(initial = []) {
  let rows = initial;
  let pending = false;
  let error = null;
  let objectFilter = "all";
  let actionFilter = "all";
  let nameFilter = "";
  let pageIndex = 0;
  const located = [];
  const scrolled = { scrollTop: 71 };
  const outside = { scrollTop: 93 };
  let hasRegion = true;
  let api;
  const context = {
    formatLocalDate,
    onlocate: (row) => located.push(row),
    contentRef: {
      closest(selector) {
        assert.equal(selector, "[data-modal-scroll-region]");
        return hasRegion ? scrolled : null;
      },
    },
  };
  Object.defineProperties(context, {
    rows: { get: () => rows },
    pending: { get: () => pending },
    error: { get: () => error },
    objectFilter: { get: () => objectFilter, set: (value) => (objectFilter = value) },
    actionFilter: { get: () => actionFilter, set: (value) => (actionFilter = value) },
    nameFilter: { get: () => nameFilter, set: (value) => (nameFilter = value) },
    pageIndex: { get: () => pageIndex, set: (value) => (pageIndex = value) },
    // This explicitly models the two named production $derived expressions;
    // the actual filtering and page computations still use complete helpers.
    page: {
      get: () =>
        api.changePageRows(api.filterRows(rows, objectFilter, actionFilter, nameFilter), pageIndex),
    },
  });
  api = runInNewContext(`${js}\n({${functions.join(",")}})`, context);
  return {
    api,
    located,
    scrolled,
    outside,
    state: () => ({ objectFilter, actionFilter, nameFilter, pageIndex }),
    replace(value) {
      rows = value;
    },
    pending(value) {
      pending = value;
    },
    error(value) {
      error = value;
    },
    page(value) {
      pageIndex = value;
    },
    region(value) {
      hasRegion = value;
    },
  };
}

function row(id, overrides = {}) {
  return {
    id,
    batchId: "one batch",
    time: "2026-12-07T09:08:07Z",
    objectType: "entry",
    objectId: "entry A",
    name: "Current title",
    action: "modified",
    changes: ["Title", "Password"],
    locatable: true,
    ...overrides,
  };
}

test("change pages retain all 205 rows, same-time objects and the final partial page", () => {
  const { api } = fixture();
  const rows = Array.from({ length: 205 }, (_, index) =>
    row(`change ${index}`, { objectType: index % 2 === 0 ? "entry" : "group" }),
  );
  const collected = [];
  for (let index = 0; index < 3; index += 1) {
    const page = api.changePageRows(rows, index);
    assert.equal(page.index, index);
    assert.equal(page.count, 3);
    assert.equal(page.first, index * 100 + 1);
    assert.equal(page.last, Math.min(205, index * 100 + 100));
    assert.equal(page.total, 205);
    assert.ok(page.rows.length <= 100);
    collected.push(...page.rows);
  }
  assert.deepEqual(collected, rows);
  assert.equal(new Set(collected.map((value) => value.id)).size, 205);
  assert.equal(api.changePageRows(rows, -1).index, 0);
  assert.equal(api.changePageRows(rows, 999).index, 2);
  assert.equal(api.changePageRows(rows, NaN).index, 0);
  assert.equal(api.changePageRows(rows, 0.5).index, 0);
  const empty = api.changePageRows([], 3);
  assert.equal(empty.first, 0);
  assert.equal(empty.last, 0);
  assert.equal(empty.count, 1);
  assert.equal(empty.rows.length, 0);
});

test("object, action and literal name filters combine without changing source references", () => {
  const { api } = fixture();
  const source = Object.freeze([
    Object.freeze(row("A", { name: "Alpha [x].*" })),
    Object.freeze(row("B", { name: "Alpha [x].*", objectType: "group" })),
    Object.freeze(row("C", { name: "Alpha [x].*", action: "created" })),
    Object.freeze(row("D", { name: "Other title" })),
    Object.freeze(row("E", { name: "Alpha [x].*", objectType: "icon", action: "deleted" })),
    Object.freeze(row("F", { name: "Database", objectType: "database", action: "restored" })),
  ]);
  assert.equal(api.filterRows(source, "all", "all", "").length, source.length);
  const matched = api.filterRows(source, "entry", "modified", "  ALPHA [x].*  ");
  assert.equal(matched.length, 1);
  assert.equal(matched[0], source[0]);
  assert.equal(api.filterRows(source, "all", "all", "[x].*").length, 4);
  assert.equal(api.filterRows(source, "all", "all", "[unclosed").length, 0);
  assert.equal(api.filterRows(source, "icon", "deleted", "")[0], source[4]);
  assert.equal(api.filterRows(source, "database", "restored", "")[0], source[5]);
  assert.equal(source.map((value) => value.id).join("|"), "A|B|C|D|E|F");
});

test("filtered pagination preserves order and duplicates across every page", () => {
  const { api } = fixture();
  const rows = Array.from({ length: 407 }, (_, index) =>
    row(`event ${index}`, {
      name: index % 2 === 0 ? "same [name]" : "another name",
      changes: Object.freeze(["Repeated label", "Repeated label", '<tag>&"'.repeat(500)]),
    }),
  );
  const filtered = api.filterRows(rows, "entry", "modified", "[name]");
  const collected = [];
  for (let index = 0; index < 3; index += 1) {
    collected.push(...api.changePageRows(filtered, index).rows);
  }
  assert.equal(collected.length, 204);
  assert.deepEqual(
    collected,
    rows.filter((_, index) => index % 2 === 0),
  );
  assert.equal(collected[0].changes, rows[0].changes);
  assert.equal(collected[0].changes.length, 3);
});

test("day groups preserve consecutive input blocks and same-batch objects without sorting", () => {
  const { api } = fixture();
  const rows = [
    row("entry"),
    row("group", { objectType: "group" }),
    row("older", { time: "2026-12-01T09:08:07Z" }),
    row("database", { objectType: "database", objectId: null }),
  ];
  const groups = api.groupRows(rows, "en-US");
  assert.equal(groups.length, 3);
  assert.equal(groups[0].rows.length, 2);
  assert.equal(groups[0].key, "entry");
  assert.equal(groups[1].key, "older");
  assert.equal(groups[2].key, "database");
  // Rows cross the vm realm boundary; compare identity by key instead of prototype.
  assert.equal(
    JSON.stringify(Array.from(groups, (group) => Array.from(group.rows, (item) => item.id))),
    JSON.stringify([rows.slice(0, 2).map((item) => item.id), [rows[2].id], [rows[3].id]]),
  );
  assert.equal(groups[0].day, formatLocalDate(rows[0].time, "en-US"));
  assert.match(api.timeOfDay(rows[0].time), /^\d{2}:\d{2}:07$/);
  assert.equal(api.timeOfDay("invalid"), "invalid");
});

test("filter changes reset the page and only the owning modal scroll region", () => {
  const f = fixture(Array.from({ length: 205 }, (_, index) => row(`event ${index}`)));
  for (const [method, value, key] of [
    ["changeObjectFilter", "group", "objectFilter"],
    ["changeActionFilter", "created", "actionFilter"],
    ["changeNameFilter", "new name", "nameFilter"],
  ]) {
    f.page(2);
    f.scrolled.scrollTop = 71;
    f.api[method](value);
    assert.equal(f.state()[key], value);
    assert.equal(f.state().pageIndex, 0);
    assert.equal(f.scrolled.scrollTop, 0);
    assert.equal(f.outside.scrollTop, 93);
  }
  f.pending(true);
  const original = f.state();
  f.api.changeObjectFilter("icon");
  f.api.changeActionFilter("restored");
  f.api.changeNameFilter("ignored");
  assert.deepEqual(f.state(), original);
  f.region(false);
  f.api.resetPage();
});

test("full pagination callbacks clamp both edges and refuse pending or error state", () => {
  const f = fixture(Array.from({ length: 205 }, (_, index) => row(`event ${index}`)));
  f.api.changePage(-1);
  assert.equal(f.state().pageIndex, 0);
  f.api.changePage(1);
  assert.equal(f.state().pageIndex, 1);
  f.api.changePage(1);
  f.api.changePage(1);
  assert.equal(f.state().pageIndex, 2);
  f.pending(true);
  f.scrolled.scrollTop = 71;
  f.api.changePage(-1);
  assert.equal(f.state().pageIndex, 2);
  assert.equal(f.scrolled.scrollTop, 71);
  f.pending(false);
  f.error("");
  f.api.changePage(-1);
  assert.equal(f.state().pageIndex, 2);
  f.error(null);
  f.api.changePage(-1);
  assert.equal(f.state().pageIndex, 1);
  assert.equal(f.scrolled.scrollTop, 0);
});

test("location refuses detached, filtered-out, page-excluded and unavailable rows", () => {
  const rows = Array.from({ length: 101 }, (_, index) => row(`event ${index}`));
  rows.push(row("unavailable", { locatable: false }));
  const f = fixture(rows);
  f.api.locateRow(rows[0]);
  assert.deepEqual(f.located, [rows[0]]);
  f.api.locateRow(rows[100]);
  f.api.locateRow(rows[101]);
  f.api.locateRow({ ...rows[0] });
  f.pending(true);
  f.api.locateRow(rows[0]);
  f.pending(false);
  f.error("");
  f.api.locateRow(rows[0]);
  f.error(null);
  f.api.changeObjectFilter("group");
  f.api.locateRow(rows[0]);
  f.api.changeObjectFilter("all");
  f.api.changeActionFilter("deleted");
  f.api.locateRow(rows[0]);
  f.api.changeActionFilter("all");
  f.api.changeNameFilter("absent");
  f.api.locateRow(rows[0]);
  f.api.changeNameFilter("");
  f.replace(rows.map((value) => ({ ...value })));
  f.api.locateRow(rows[0]);
  assert.deepEqual(f.located, [rows[0]]);
});

test("locatable is authoritative for database objects with no object ID", () => {
  const database = row("database", { objectType: "database", objectId: null });
  const unavailable = row("deleted", { objectType: "group", action: "deleted", locatable: false });
  const f = fixture([database, unavailable]);
  f.api.locateRow(database);
  f.api.locateRow(unavailable);
  assert.deepEqual(f.located, [database]);
});

test("complete display helpers and activation never read historical or secret values", () => {
  const metadata = row("metadata");
  for (const key of [
    "password",
    "masterKey",
    "oldValue",
    "newValue",
    "history",
    "fields",
    "customFields",
    "attachments",
    "notes",
    "totp",
  ]) {
    Object.defineProperty(metadata, key, {
      get() {
        throw new Error(`Forbidden read ${key}`);
      },
    });
  }
  Object.freeze(metadata);
  const f = fixture([metadata]);
  assert.equal(f.api.filterRows([metadata], "entry", "modified", "title")[0], metadata);
  assert.equal(f.api.changePageRows([metadata], 0).rows[0], metadata);
  assert.equal(f.api.groupRows([metadata], "zh-CN")[0].rows[0], metadata);
  f.api.locateRow(metadata);
  assert.deepEqual(f.located, [metadata]);
  assert.doesNotMatch(
    component,
    /\{@html|\$lib\/services\/vault|\b(?:invoke|localStorage|sessionStorage)\s*[.(]|\.(?:password|masterKey|oldValue|newValue|history|fields|customFields|attachments|notes|totp)\b/,
  );
});
