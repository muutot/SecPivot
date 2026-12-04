import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { parse } from "svelte/compiler";
import ts from "typescript";

const component = readFileSync(
  new URL("../src/lib/components/EntryColumnsDialog.svelte", import.meta.url),
  "utf8",
);
const script = component.match(/<script lang="ts">([^]*?)<\/script>/);
assert.ok(script, "Complete production component script");
const source = ts.createSourceFile(
  "EntryColumnsDialog.ts",
  script[1],
  ts.ScriptTarget.Latest,
  true,
);
const names = [
  "captureColumns",
  "parseWidth",
  "filteredColumns",
  "columnPage",
  "movedColumns",
  "serializeColumns",
  "setWidth",
  "setVisibility",
  "updateSearch",
  "changePage",
  "moveColumn",
  "focusMovedColumn",
  "applyDraft",
  "cancelDraft",
];
const declarations = [];
const pageSize = source.statements.filter(
  (node) =>
    ts.isVariableStatement(node) &&
    node.declarationList.declarations.length === 1 &&
    ts.isIdentifier(node.declarationList.declarations[0].name) &&
    node.declarationList.declarations[0].name.text === "PAGE_SIZE",
);
assert.equal(pageSize.length, 1, "Unique complete PAGE_SIZE declaration");
declarations.push(pageSize[0].getText(source));
for (const name of names) {
  const matches = source.statements.filter(
    (node) => ts.isFunctionDeclaration(node) && node.name?.text === name,
  );
  assert.equal(matches.length, 1, `Unique complete function ${name}`);
  assert.ok(matches[0].body, `Complete body ${name}`);
  declarations.push(matches[0].getText(source));
}
const code = ts.transpileModule(declarations.join("\n"), {
  compilerOptions: { target: ts.ScriptTarget.ESNext, module: ts.ModuleKind.None },
}).outputText;

const column = (id, width = 100, extra = {}) => ({ id, label: id, visible: true, width, ...extra });
const plain = (value) => JSON.parse(JSON.stringify(value));

function fixture(columns) {
  let api;
  let captured;
  let draft;
  let query = "";
  let pageIndex = 0;
  let finished = false;
  let alive = true;
  let listRef;
  let whenTick = () => Promise.resolve();
  const applied = [];
  let closes = 0;
  const context = {
    tick: () => whenTick(),
    onapply: (value) => applied.push(plain(value)),
    onclose: () => {
      closes += 1;
    },
  };
  Object.defineProperties(context, {
    captured: { get: () => captured },
    draft: {
      get: () => draft,
      set: (value) => {
        draft = value;
      },
    },
    query: {
      get: () => query,
      set: (value) => {
        query = value;
      },
    },
    pageIndex: {
      get: () => pageIndex,
      set: (value) => {
        pageIndex = value;
      },
    },
    finished: {
      get: () => finished,
      set: (value) => {
        finished = value;
      },
    },
    alive: { get: () => alive },
    listRef: { get: () => listRef },
    page: { get: () => api.columnPage(api.filteredColumns(draft, query), pageIndex) },
  });
  api = runInNewContext(`${code}\n({${names.join(",")}})`, context);
  captured = api.captureColumns(columns);
  draft = captured ?? [];
  return {
    api,
    applied,
    get draft() {
      return draft;
    },
    get closes() {
      return closes;
    },
    get pageIndex() {
      return pageIndex;
    },
    get query() {
      return query;
    },
    stop() {
      alive = false;
    },
    setList(value) {
      listRef = value;
    },
    setTick(value) {
      whenTick = value;
    },
    replaceDraft(value) {
      draft = value;
    },
  };
}

test("column capture copies metadata once and refuses malformed or duplicate catalogs", () => {
  const original = [column("title", 0, { label: "Title" }), column("custom:Name", 170)];
  for (const row of original) {
    for (const secret of ["password", "notes", "totp", "value", "attachments"]) {
      Object.defineProperty(row, secret, {
        get() {
          throw new Error(`Forbidden ${secret} read`);
        },
      });
    }
  }
  const f = fixture(original);
  assert.deepEqual(plain(f.draft), [
    { id: "title", label: "Title", visible: true, widthText: "0" },
    { id: "custom:Name", label: "custom:Name", visible: true, widthText: "170" },
  ]);
  original[0].label = "Changed props";
  original[0].width = 300;
  assert.equal(f.draft[0].label, "Title");
  assert.equal(f.draft[0].widthText, "0");
  assert.equal(f.api.captureColumns([column("A"), column("A")]), null);
  assert.equal(f.api.captureColumns([column("")]), null);
  assert.equal(f.api.captureColumns([column("A", Infinity)]), null);
  assert.equal(f.api.captureColumns([column("A", 100, { visible: 1 })]), null);
  const sparse = [column("A"), , column("C")];
  assert.equal(f.api.captureColumns(sparse), null);
  assert.match(component, /captured = untrack\(\(\) => captureColumns\(columns\)\)/);
});

test("width parsing admits only integer bounds and the title auto sentinel", () => {
  const { api } = fixture([]);
  for (const text of ["30", "100", "400", "030"]) {
    assert.equal(api.parseWidth({ id: "username", widthText: text }), Number(text));
  }
  for (const text of [
    "",
    "0",
    "29",
    "401",
    "9999",
    "30.5",
    "3e2",
    "-30",
    " 30",
    "NaN",
    "Infinity",
  ]) {
    assert.equal(api.parseWidth({ id: "username", widthText: text }), null, text);
  }
  assert.equal(api.parseWidth({ id: "title", widthText: "0" }), 0);
  assert.equal(api.parseWidth({ id: "custom:title", widthText: "0" }), null);
});

test("search and complete paging preserve all metadata and global neighbor movement", () => {
  const original = [
    column("A", 100, { label: "Needle A" }),
    column("B"),
    column("C", 100, { label: "Needle C" }),
  ];
  const f = fixture(original);
  assert.equal(
    f.api
      .filteredColumns(f.draft, "needle")
      .map((row) => row.id)
      .join("|"),
    "A|C",
  );
  assert.equal(
    f.api
      .filteredColumns(f.draft, " b ")
      .map((row) => row.id)
      .join("|"),
    "B",
  );
  f.api.updateSearch("needle");
  f.api.moveColumn("C", -1);
  assert.equal(f.draft.map((row) => row.id).join("|"), "A|C|B");
  assert.equal(original.map((row) => row.id).join("|"), "A|B|C");
  assert.equal(f.api.movedColumns(f.draft, "A", -1), f.draft);
  assert.equal(f.api.movedColumns(f.draft, "B", 1), f.draft);
  assert.equal(f.api.movedColumns(f.draft, "missing", 1), f.draft);
  const many = fixture(Array.from({ length: 205 }, (_, index) => column(`custom:${index}`)));
  const ids = [];
  for (let index = 0; index < 3; index += 1) {
    const page = many.api.columnPage(many.draft, index);
    assert.equal(page.count, 3);
    assert.equal(page.first, index * 100 + 1);
    assert.equal(page.last, Math.min(205, index * 100 + 100));
    assert.ok(page.rows.length <= 100);
    ids.push(...page.rows.map((row) => row.id));
  }
  assert.equal(ids.join("|"), many.draft.map((row) => row.id).join("|"));
  many.api.moveColumn("custom:99", 1);
  assert.equal(many.pageIndex, 1);
  many.api.updateSearch("custom:204");
  assert.equal(many.pageIndex, 0);
  assert.equal(many.api.filteredColumns(many.draft, many.query).length, 1);
});

test("hidden and off-page invalid widths block a complete once-only apply", () => {
  const original = Array.from({ length: 205 }, (_, index) =>
    column(`custom:${index}`, index === 204 ? 401 : 100),
  );
  const f = fixture(original);
  f.api.setVisibility("custom:204", false);
  f.api.updateSearch("custom:0");
  f.api.applyDraft();
  assert.equal(f.applied.length, 0);
  f.api.setWidth("custom:204", "400");
  f.api.moveColumn("custom:0", 1);
  f.api.applyDraft();
  assert.equal(f.applied.length, 1);
  assert.equal(f.applied[0].length, 205);
  assert.equal(f.applied[0][0].id, "custom:1");
  assert.deepEqual(f.applied[0].at(-1), { id: "custom:204", visible: false, width: 400 });
  for (const row of f.applied[0])
    assert.deepEqual(Object.keys(row).sort(), ["id", "visible", "width"]);
  f.api.applyDraft();
  f.api.cancelDraft();
  assert.equal(f.applied.length, 1);
  assert.equal(f.closes, 0);
  assert.equal(original.at(-1).width, 401);
  assert.equal(original.at(-1).visible, true);
  const bad = fixture([column("A"), column("A")]);
  bad.api.applyDraft();
  assert.equal(bad.applied.length, 0);
});

test("cancel and disposal refuse every late write or application", () => {
  const original = [column("title", 0), column("username")];
  const f = fixture(original);
  f.api.setWidth("username", "200");
  f.api.setVisibility("username", false);
  f.api.cancelDraft();
  f.api.cancelDraft();
  f.api.applyDraft();
  f.api.setWidth("username", "300");
  assert.equal(f.closes, 1);
  assert.equal(f.applied.length, 0);
  assert.equal(f.draft[1].widthText, "200");
  assert.equal(original[1].width, 100);
  const stopped = fixture(original);
  stopped.stop();
  stopped.api.setWidth("username", "200");
  stopped.api.setVisibility("username", false);
  stopped.api.moveColumn("title", 1);
  stopped.api.updateSearch("username");
  stopped.api.applyDraft();
  stopped.api.cancelDraft();
  assert.equal(stopped.draft[1].widthText, "100");
  assert.equal(stopped.applied.length, 0);
  assert.equal(stopped.closes, 0);
});

test("complete moved-focus body keeps fixed selectors and refuses late or detached replies", async () => {
  const id = 'custom:A"]';
  const f = fixture([column(id)]);
  const focused = [];
  const selectors = [];
  const region = {
    scrollTop: 0,
    clientTop: 0,
    clientHeight: 100,
    getBoundingClientRect: () => ({ top: 0, bottom: 100 }),
  };
  const button = {
    disabled: false,
    focus: (options) => focused.push(options),
    getBoundingClientRect: () => ({ top: 95, bottom: 125 }),
  };
  const row = {
    dataset: { columnId: id },
    querySelector: (selector) => {
      selectors.push(selector);
      return button;
    },
    closest: () => region,
    getBoundingClientRect: () => ({ top: 95, bottom: 125 }),
  };
  const list = {
    isConnected: true,
    querySelectorAll: (selector) => {
      selectors.push(selector);
      return [row];
    },
  };
  f.setList(list);
  await f.api.focusMovedColumn(id, 1, f.draft);
  assert.equal(focused.length, 1);
  assert.equal(focused[0].preventScroll, true);
  assert.equal(region.scrollTop, 25);
  assert.deepEqual(selectors, ["[data-column-id]", '[data-move="down"] button']);
  for (const retire of [
    () => f.setList({ ...list }),
    () => {
      list.isConnected = false;
    },
    () => f.replaceDraft([...f.draft]),
    () => f.stop(),
  ]) {
    let release;
    f.setList(list);
    list.isConnected = true;
    f.setTick(
      () =>
        new Promise((resolve) => {
          release = resolve;
        }),
    );
    const waiting = f.api.focusMovedColumn(id, 1, f.draft);
    retire();
    release();
    await waiting;
    assert.equal(focused.length, 1);
  }
});

test("complete markup reuses shared modal controls and contains long metadata at narrow sizes", () => {
  const tree = parse(component, { modern: true });
  const components = [];
  const navigation = [];
  function visit(node) {
    if (!node || typeof node !== "object") return;
    if (node.type === "Component") components.push(node.name);
    if (node.type === "RegularElement" && node.name === "nav") navigation.push(node);
    for (const [key, value] of Object.entries(node)) {
      if (key === "parent") continue;
      if (Array.isArray(value)) value.forEach(visit);
      else if (value && typeof value === "object") visit(value);
    }
  }
  visit(tree.fragment);
  for (const name of ["ModalShell", "TextField", "Toggle", "Button", "AppIcon"])
    assert.ok(components.includes(name), name);
  assert.equal(navigation.length, 1, "Unique pagination navigation");
  const labels = navigation[0].attributes.filter(
    (attribute) => attribute.type === "Attribute" && attribute.name === "aria-label",
  );
  assert.equal(labels.length, 1, "Unique pagination label");
  const labelValues = Array.isArray(labels[0].value) ? labels[0].value : [labels[0].value];
  assert.equal(labelValues.length, 1, "Complete pagination label expression");
  const expression = labelValues[0]?.expression;
  assert.equal(expression?.type, "CallExpression");
  const labelSource = component.slice(expression.start, expression.end);
  for (const index of [0, 1, 2]) {
    const calls = [];
    runInNewContext(labelSource, {
      lang: "en",
      page: { index, count: 3 },
      t: (language, key, values) => {
        calls.push({ language, key, values: plain(values) });
      },
    });
    assert.deepEqual(calls, [
      { language: "en", key: "colconfig.pages", values: { page: index + 1, pages: 3 } },
    ]);
  }
  assert.match(component, /scrollable\s+closeOnEscape\s+onclose=\{cancelDraft\}/);
  assert.match(component, /disabled=\{!canApply\} onclick=\{applyDraft\}/);
  assert.match(component, /invalidColumns = \$derived\(draft\.filter/);
  assert.match(
    component,
    /shown:\s*page\.rows\.length,\s*matched:\s*matches\.length,\s*total:\s*draft\.length/,
  );
  assert.match(component, /\{#each page\.rows as column \(column\.id\)\}/);
  assert.match(component, /minmax\(0, 1fr\)/);
  assert.match(component, /overflow-wrap: anywhere/);
  assert.match(component, /@media \(max-width: 480px\)/);
  assert.doesNotMatch(
    component,
    /\$lib\/services\/vault|updateGeneral|backendInvoke|\.password\b|\{@html/,
  );
});
