import assert from "node:assert/strict";
import { register } from "node:module";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";
import test from "node:test";
import ts from "typescript";
register("./helpers/lib-alias-loader.mjs", import.meta.url);
const duplicate = await import("../src/lib/utils/duplicate-password-find.ts");
const quality = await import("../src/lib/utils/password-quality-find.ts");
const { readableAutoEntryGrid } = await import("../src/lib/utils/entry-column-widths.ts");
const { t } = await import("../src/lib/i18n/index.ts");
export const id = (n) => "12345678-1234-4234-8234-" + n.toString(16).padStart(12, "0");
const G = id(1),
  B = id(2),
  E = Array.from({ length: 8 }, (_, n) => id(100 + n));
function source() {
  const e = (uuid, groupUuid, extra = {}) => ({ uuid, groupUuid, title: "public", ...extra });
  return {
    uuid: "root",
    parentUuid: null,
    name: "Root",
    enableSearching: true,
    entries: [e(E[0], "root"), e(E[1], "root", { title: "<TAN>" })],
    children: [
      {
        uuid: G,
        parentUuid: "root",
        enableSearching: true,
        name: "Group",
        children: [],
        entries: [e(E[2], G), e(E[3], G, { qualityCheck: false }), e(E[4], G)],
      },
      {
        uuid: B,
        parentUuid: "root",
        enableSearching: false,
        name: "Disabled",
        children: [],
        entries: [e(E[5], B)],
      },
    ],
  };
}
function forbidden(object) {
  for (const key of ["password", "customFields", "history", "notes"])
    Object.defineProperty(object, key, {
      get() {
        throw Error("Unexpected secret access " + key);
      },
    });
}
test("metadata contexts read topology and public eligibility without resolving secret values", () => {
  const root = source();
  for (const g of [root, ...root.children]) {
    forbidden(g);
    g.entries.forEach(forbidden);
  }
  const dc = duplicate.buildDuplicatePasswordFindContext(root);
  const qc = quality.buildPasswordQualityFindContext(root);
  assert.deepEqual([...dc.positions.keys()], E.slice(0, 6));
  assert.deepEqual([...dc.searchable], E.slice(0, 5));
  assert.deepEqual([...qc.eligible], [E[0], E[2], E[4]]);
  assert.equal(quality.PASSWORD_QUALITY_MODEL, "secpivot-pattern-v1");
});
test("whole duplicate DTO validation copies stable order and rejects malformed membership and ordering", () => {
  const root = source(),
    groups = [
      [E[0], E[2], E[4]],
      [E[1], E[3]],
    ];
  const report = duplicate.copyDuplicatePasswordFindReport(root, { revision: 7, groups }, 7);
  assert.deepEqual([...report.entryIds], [E[0], E[2], E[4], E[1], E[3]]);
  groups[0].push(E[5]);
  assert.equal(report.groups[0].length, 3);
  for (const result of [
    { revision: 8, groups: [] },
    { revision: 7, groups: Array(1) },
    { revision: 7, groups: [Array(2)] },
    { revision: 7, groups: [[E[0]]] },
    { revision: 7, groups: [[E[0], E[0]]] },
    { revision: 7, groups: [[E[2], E[0]]] },
    { revision: 7, groups: [[E[0], E[5]]] },
    { revision: 7, groups: [[E[0], "foreign"]] },
    {
      revision: 7,
      groups: [
        [E[2], E[4]],
        [E[0], E[1]],
      ],
    },
    {
      revision: 7,
      groups: [
        [E[0], E[2]],
        [E[1], E[3], E[4]],
      ],
    },
    {
      revision: 7,
      groups: [
        [E[0], E[2]],
        [E[2], E[4]],
      ],
    },
    { revision: 7, groups: Array(50_001) },
  ])
    assert.equal(duplicate.copyDuplicatePasswordFindReport(root, result, 7), null);
  const other = source();
  assert.equal(
    duplicate.copyDuplicatePasswordFindReport(
      other,
      { revision: 7, groups: [] },
      7,
      duplicate.buildDuplicatePasswordFindContext(root),
    ),
    null,
  );
});
test("whole quality DTO validation requires fixed model integer bounded score stable tie order and eligibility", () => {
  const root = source(),
    rows = [
      { entryId: E[4], quality: 3 },
      { entryId: E[0], quality: 8 },
      { entryId: E[2], quality: 8 },
    ];
  const result = { revision: 7, model: quality.PASSWORD_QUALITY_MODEL, rows };
  const report = quality.copyPasswordQualityFindReport(root, result, 7);
  assert.deepEqual([...report.entryIds], [E[4], E[0], E[2]]);
  rows[0].quality = 900;
  assert.equal(report.qualities.get(E[4]), 3);
  for (const rows of [
    Array(1),
    [null],
    [[E[0], 1]],
    [{ entryId: E[0], quality: -1 }],
    [{ entryId: E[0], quality: 4097 }],
    [{ entryId: E[0], quality: 0.5 }],
    [{ entryId: E[0], quality: NaN }],
    [{ entryId: E[1], quality: 1 }],
    [{ entryId: E[3], quality: 1 }],
    [{ entryId: E[5], quality: 1 }],
    [{ entryId: "foreign", quality: 1 }],
    [
      { entryId: E[0], quality: 8 },
      { entryId: E[2], quality: 3 },
    ],
    [
      { entryId: E[2], quality: 8 },
      { entryId: E[0], quality: 8 },
    ],
    [
      { entryId: E[0], quality: 8 },
      { entryId: E[0], quality: 8 },
    ],
    Array(100_001),
  ])
    assert.equal(quality.copyPasswordQualityFindReport(root, { ...result, rows }, 7), null);
  assert.equal(
    quality.copyPasswordQualityFindReport(root, { ...result, rows: [], model: "official" }, 7),
    null,
  );
  assert.equal(
    quality.copyPasswordQualityFindReport(root, { ...result, rows: [], revision: 8 }, 7),
    null,
  );
});
test("malformed raw topology nil identities duplicate membership and sparse groups refuse context capture", () => {
  for (const mutate of [
    (root) => (root.children[0].parentUuid = "foreign"),
    (root) => (root.entries[0].uuid = "bad"),
    (root) => root.children.push(root.children[0]),
    (root) => root.children[0].entries.push(root.entries[0]),
    (root) => (root.entries = Array(1)),
    (root) => (root.children = Array(1)),
    (root) => (root.enableSearching = null),
    (root) => (root.entries[0].uuid = "00000000-0000-0000-0000-000000000000"),
  ]) {
    const root = source();
    mutate(root);
    assert.equal(duplicate.buildDuplicatePasswordFindContext(root), null);
    assert.equal(quality.buildPasswordQualityFindContext(root), null);
  }
});
test("group rows and group selection preserve native order and refuse incomplete ambiguous foreign duplicate members", () => {
  const root = source(),
    report = duplicate.copyDuplicatePasswordFindReport(
      root,
      {
        revision: 7,
        groups: [
          [E[0], E[2]],
          [E[1], E[3]],
        ],
      },
      7,
    );
  const entries = [
    root.children[0].entries[1],
    root.entries[1],
    root.entries[0],
    root.children[0].entries[0],
  ].map((entry) => ({ entry }));
  const rows = duplicate.buildDuplicatePasswordDisplayRows(
    report,
    entries,
    (number, count) => `${number}: ${count}`,
  );
  assert.equal(rows.entryCount, 4);
  assert.deepEqual(
    rows.rows.filter((r) => r.kind === "entry").map((r) => r.entry.uuid),
    [E[0], E[2], E[1], E[3]],
  );
  assert.deepEqual(
    rows.rows.filter((r) => r.kind === "group").map((r) => r.label),
    ["1: 2", "2: 2"],
  );
  assert.deepEqual(duplicate.duplicatePasswordGroupIds(report, E[2]), [E[0], E[2]]);
  assert.equal(duplicate.duplicatePasswordGroupIds(report, E[5]), null);
  assert.equal(
    duplicate.buildDuplicatePasswordDisplayRows(report, entries.slice(1), String).entryCount,
    0,
  );
  for (const groups of [
    [
      [E[0], E[2]],
      [E[0], E[1]],
    ],
    [[E[0], E[0]]],
    [[E[0], "foreign"]],
  ])
    assert.equal(duplicate.duplicatePasswordGroupIds({ ...report, groups }, E[0]), null);
});
test("automatic widths retain semantic readable floors overflow and wide equal distribution without preferences", () => {
  const cols = ["title", "username", "modified", "size", "path"].map((id) => ({ id }));
  assert.equal(readableAutoEntryGrid(cols, 320), "34px 140px 110px 190px 110px 160px 70px");
  assert.equal(readableAutoEntryGrid(cols, 1280), "34px 235px 235px 235px 235px 235px 70px");
  assert.equal(readableAutoEntryGrid([{ id: "quality-estimate" }], 200), "34px 140px 70px");
  assert.equal(
    readableAutoEntryGrid([{ id: "uuid" }, { id: "historyCount" }], 400),
    "34px 240px 80px 70px",
  );
  for (const width of [0, -1, Infinity, NaN])
    assert.equal(readableAutoEntryGrid(cols, width), null);
  assert.equal(readableAutoEntryGrid([], 320), null);
  assert.deepEqual(
    cols,
    ["title", "username", "modified", "size", "path"].map((id) => ({ id })),
  );
});
test("actual column explanation retains localized sort action and refuses malformed nonsecret hints", () => {
  const full = readFileSync("src/lib/components/EntryTable.svelte", "utf8");
  const script = full.match(/<script lang="ts">([^]*?)<\/script>/)[1];
  const ast = ts.createSourceFile("table.ts", script, ts.ScriptTarget.Latest, true);
  const functions = ast.statements.filter(
    (n) => ts.isFunctionDeclaration(n) && n.name?.text === "columnHeaderTitle",
  );
  assert.equal(functions.length, 1);
  const labelSource = readFileSync("src/lib/services/columns.svelte.ts", "utf8");
  const labelAst = ts.createSourceFile("columns.ts", labelSource, ts.ScriptTarget.Latest, true);
  const labelKeys = labelAst.statements.filter(
    (node) =>
      ts.isVariableStatement(node) &&
      node.declarationList.declarations.some(
        (declaration) => declaration.name.getText(labelAst) === "COLUMN_LABEL_KEYS",
      ),
  );
  const labelFunctions = labelAst.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === "columnLabel",
  );
  assert.equal(labelKeys.length, 1, "complete actual label key declaration");
  assert.equal(labelKeys[0].declarationList.declarations.length, 1);
  assert.equal(labelFunctions.length, 1, "complete actual column label function");
  const code = ts.transpileModule(
    labelKeys[0].getText(labelAst) +
      "\n" +
      labelFunctions[0].getText(labelAst) +
      "\n" +
      functions[0].getText(ast) +
      "\nexports.run=columnHeaderTitle",
    { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS } },
  ).outputText;
  for (const lang of ["en", "zh-CN"]) {
    const c = { exports: {}, t, lang, columnLayoutOwner: null };
    runInNewContext(code, c);
    for (const sortable of [true, false]) {
      const base = t(lang, sortable ? "table.sortCycle" : "table.reorderOnly");
      assert.equal(
        c.exports.run({ sortable, hint: "Independent estimated model" }),
        `Independent estimated model — ${base}`,
      );
      for (const hint of [undefined, null, 1, "", " ", "bad\ntext", "x".repeat(2049)])
        assert.equal(c.exports.run({ sortable, hint }), base);
    }
    c.columnLayoutOwner = {};
    assert.equal(c.exports.columnLabel(lang, "size", "Ignored fallback"), t(lang, "columns.size"));
    assert.equal(
      c.exports.columnLabel(lang, "modified", "Ignored fallback"),
      t(lang, "columns.modified"),
    );
    for (const id of [
      "size",
      "modified",
      "quality-estimate",
      "similarity-score",
      "custom:Public",
    ]) {
      const column = { id, label: "Synthetic fallback", sortable: false };
      const base = c.exports.columnLabel(lang, id, column.label);
      assert.equal(c.exports.run(column), base);
      assert.notEqual(base, t(lang, "table.reorderOnly"));
      assert.equal(
        c.exports.run({ ...column, hint: "Independent estimated model" }),
        `Independent estimated model — ${base}`,
      );
      for (const hint of [undefined, null, 1, "", " ", "bad\ntext", "x".repeat(2049)])
        assert.equal(c.exports.run({ ...column, hint }), base);
    }
    const sortable = { id: "title", label: "Fallback", sortable: true };
    assert.equal(c.exports.run(sortable), t(lang, "table.sortCycle"));
    c.columnLayoutOwner = null;
    assert.equal(c.exports.run({ ...sortable, sortable: false }), t(lang, "table.reorderOnly"));
  }
});
