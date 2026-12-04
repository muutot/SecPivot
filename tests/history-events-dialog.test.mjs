import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import test from "node:test";
import { runInNewContext } from "node:vm";
import ts from "typescript";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { t } = await import("../src/lib/i18n/index.ts");
const { formatLocalDate } = await import("../src/lib/utils/date.ts");
const component = readFileSync(
  new URL("../src/lib/components/HistoryEventsDialog.svelte", import.meta.url),
  "utf8",
);
const match = component.match(/<script lang="ts">([^]*?)<\/script>/);
assert.ok(match, "One complete production script is required");
const source = ts.createSourceFile(
  "HistoryEventsDialog.ts",
  match[1],
  ts.ScriptTarget.Latest,
  true,
);
const functions = [
  "changeLabel",
  "eventLabels",
  "eventKey",
  "eventPage",
  "groupRows",
  "timeOfDay",
  "selectRow",
];
const constants = ["PAGE_SIZE", "FIELD_LABELS"];
const declarations = [];
const constantNodes = new Map();
for (const name of constants) {
  const matches = source.statements.filter(
    (node) =>
      ts.isVariableStatement(node) &&
      node.declarationList.declarations.length === 1 &&
      ts.isIdentifier(node.declarationList.declarations[0].name) &&
      node.declarationList.declarations[0].name.text === name,
  );
  assert.equal(matches.length, 1, `Unique complete constant ${name}`);
  declarations.push(matches[0].getText(source));
  constantNodes.set(name, matches[0].declarationList.declarations[0].initializer);
}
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

function fixture(initial = []) {
  let rows = initial;
  let loading = false;
  let failed = false;
  const selected = [];
  const context = { t, formatLocalDate, onselect: (entryId) => selected.push(entryId) };
  Object.defineProperties(context, {
    rows: { get: () => rows },
    loading: { get: () => loading },
    failed: { get: () => failed },
  });
  const api = runInNewContext(`${js}\n({${functions.join(",")}})`, context);
  return {
    api,
    selected,
    replace(value) {
      rows = value;
    },
    pending(value) {
      loading = value;
    },
    fail(value) {
      failed = value;
    },
  };
}

const row = (entryId, ordinal, time = "2026-12-04T09:08:07Z") => ({
  event: { entryId, ordinal, time, created: false, changes: [] },
  entry: { uuid: entryId, title: "Current title", username: "Current user" },
  groupName: "Current group",
});

test("history event keys retain every same-time version and distinct current entry", () => {
  const { api } = fixture();
  const rows = [row("A", 0), row("A", 1), row("B", 0)];
  assert.equal(new Set(rows.map(api.eventKey)).size, 3);
  assert.equal(rows.map(api.eventKey).join("|"), "A:0|A:1|B:0");
  assert.match(component, /\{#each group\.rows as row \(eventKey\(row\)\)\}/);
  assert.doesNotMatch(component, /entryId\s*\+\s*.*time|uuid\s*\+\s*.*time/);
});

test("complete event label helpers show creation, unchanged and all named changes", () => {
  const { api } = fixture();
  assert.equal(
    api.eventLabels({ created: true, changes: [] }, "en")[0],
    t("en", "historyEvents.created"),
  );
  assert.equal(
    api.eventLabels({ created: false, changes: [] }, "en")[0],
    t("en", "historyEvents.unchanged"),
  );
  const changes = [
    { kind: "customField", name: "same name", change: "added" },
    { kind: "attachment", name: "same name", change: "removed" },
    { kind: "customData", name: "same name", change: "modified" },
    { kind: "organization", name: null, change: "modified" },
    { kind: "password", name: null, change: "modified" },
  ];
  const labels = api.eventLabels({ created: false, changes }, "en");
  assert.equal(labels.length, changes.length);
  assert.equal(
    labels[0],
    t("en", "timeline.fieldChange", { name: "same name", change: t("en", "timeline.added") }),
  );
  assert.equal(
    labels[1],
    t("en", "timeline.attachmentChange", {
      name: "same name",
      change: t("en", "timeline.removed"),
    }),
  );
  assert.equal(
    labels[2],
    `${t("en", "history.tabCustomData")} same name${t("en", "timeline.modified")}`,
  );
  assert.equal(labels[3], t("en", "historyEvents.organization"));
  assert.equal(labels[4], t("en", "tcato.password"));
  const long = '<tag>&"'.repeat(500);
  assert.ok(
    api.changeLabel({ kind: "customData", name: long, change: "added" }, "zh-CN").includes(long),
  );
  assert.match(component, /\{#each labels as label, index \(index\)\}/);
  assert.match(component, /class="change" title=\{label\}>\{label\}/);
  assert.doesNotMatch(component, /\{@html/);
});

test("event pages preserve complete order, bounded mounts and the final partial page", () => {
  const { api } = fixture();
  const rows = Array.from({ length: 205 }, (_, index) => row("A", index));
  const collected = [];
  for (let index = 0; index < 3; index += 1) {
    const page = api.eventPage(rows, index);
    assert.equal(page.count, 3);
    assert.equal(page.index, index);
    assert.equal(page.first, index * 100 + 1);
    assert.equal(page.last, Math.min(205, index * 100 + 100));
    assert.equal(page.total, 205);
    assert.ok(page.rows.length <= 100);
    collected.push(...page.rows);
  }
  assert.deepEqual(collected, rows);
  assert.equal(api.eventPage(rows, -1).index, 0);
  assert.equal(api.eventPage(rows, 999).index, 2);
  assert.equal(api.eventPage(rows, NaN).index, 0);
  const empty = api.eventPage([], 9);
  assert.equal(empty.first, 0);
  assert.equal(empty.last, 0);
  assert.equal(empty.rows.length, 0);
  assert.equal(empty.count, 1);
});

test("day grouping and seconds retain chronological input without duplicate day keys", () => {
  const { api } = fixture();
  const first = row("A", 2, "2026-12-04T09:08:07Z");
  const same = row("A", 1, first.event.time);
  const older = row("B", 1, "2026-12-01T09:08:07Z");
  const returned = row("B", 0, first.event.time);
  const groups = api.groupRows([first, same, older, returned], "en-US");
  assert.equal(groups.length, 3);
  assert.equal(groups[0].rows.length, 2);
  assert.equal(new Set(groups.map((group) => group.key)).size, 3);
  assert.equal(
    groups
      .flatMap((group) => group.rows)
      .map(api.eventKey)
      .join("|"),
    "A:2|A:1|B:1|B:0",
  );
  assert.match(api.timeOfDay(first.event.time), /^\d{2}:\d{2}:07$/);
  assert.equal(api.timeOfDay("invalid"), "invalid");
});

test("complete row activation refuses detached rows and loading or failure", () => {
  const original = row("A", 1);
  for (const key of ["password", "totp", "customFields", "attachments", "notes", "url"]) {
    Object.defineProperty(original.entry, key, {
      get() {
        throw new Error(`Forbidden read ${key}`);
      },
    });
  }
  const f = fixture([original]);
  f.api.selectRow(original);
  assert.deepEqual(f.selected, ["A"]);
  f.pending(true);
  f.api.selectRow(original);
  f.pending(false);
  f.fail(true);
  f.api.selectRow(original);
  f.fail(false);
  f.replace([row("A", 1)]);
  f.api.selectRow(original);
  assert.deepEqual(f.selected, ["A"]);
});

test("dialog reuses shared scroll, focus and controls and reads only current metadata", () => {
  assert.match(component, /<ModalShell[\s\S]*?size="large"[\s\S]*?scrollable[\s\S]*?closeOnEscape/);
  assert.match(component, /<Button variant="primary" onclick=\{onclose\}/);
  assert.match(component, /row\.entry\.title/);
  assert.match(component, /row\.entry\.username/);
  assert.match(component, /row\.groupName/);
  assert.match(
    component,
    /<HistoryIconPreview\s+index=\{row\.entry\.icon\}\s+imageUrl=\{row\.iconUrl\}\s+size=\{16\}\s*\/>/,
  );
  assert.match(component, /overflow-wrap:\s*anywhere/);
  assert.match(component, /@media \(max-width: 480px\)/);
  const fieldLabels = constantNodes.get("FIELD_LABELS");
  assert.ok(ts.isObjectLiteralExpression(fieldLabels), "Actual field labels are a complete object");
  const passwordLabels = fieldLabels.properties.filter(
    (node) =>
      ts.isPropertyAssignment(node) && ts.isIdentifier(node.name) && node.name.text === "password",
  );
  assert.equal(passwordLabels.length, 1, "One actual password field label is required");
  const label = passwordLabels[0].initializer;
  assert.ok(ts.isStringLiteral(label), "A label must not evaluate any entry value");
  assert.equal(label.text, "tcato.password");
  const scriptOffset = match.index + match[0].indexOf(match[1]);
  const labelStart = scriptOffset + label.getStart(source);
  const labelEnd = scriptOffset + label.end;
  assert.equal(component.slice(labelStart, labelEnd), label.getText(source));
  // Exclude only this admitted static label literal. Every actual expression,
  // import, other string and markup byte still participates in the original gate.
  const metadataSource = component.slice(0, labelStart) + '""' + component.slice(labelEnd);
  assert.doesNotMatch(
    metadataSource,
    /\$lib\/services\/vault|\.password\b|\.totp\b|\.customFields\b|\.attachments\b/,
  );
});
