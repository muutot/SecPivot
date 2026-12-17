import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const component = readFileSync(
  new URL("../src/lib/components/CustomIconsDialog.svelte", import.meta.url),
  "utf8",
);
const { en } = await import("../src/lib/i18n/en.ts");
const { zhCN } = await import("../src/lib/i18n/zh-CN.ts");

function rule(source, selector) {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const match = source.match(new RegExp(`(?:^|[\\r\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`));
  assert.ok(match, `${selector} rule must exist`);
  return match[1];
}

function indexOfOnce(source, needle) {
  const index = source.indexOf(needle);
  assert.notEqual(index, -1, `${needle} must exist`);
  assert.equal(source.indexOf(needle, index + 1), -1, `${needle} must be unique`);
  return index;
}

const modal = component.match(/<ModalShell\b([^>]*)>/s)?.[1] ?? "";
const style = component.slice(component.indexOf("<style>"), component.lastIndexOf("</style>"));
const gridRule = rule(component, ".icon-grid");
const tileRule = rule(component, ".icon-tile");
const footerRule = rule(component, ".icon-footer");

test("manager uses a large modal with full-width search and scoped subview headers", () => {
  assert.ok(modal, "one ModalShell surface");
  assert.match(modal, /\bsize="large"/);
  assert.match(modal, /\bscrollable\b/);
  assert.match(modal, /\bshowClose=\{!busy\}/);
  assert.match(modal, /\bcloseOnEscape=\{!busy\}/);
  assert.match(modal, /\btone=\{deletion \? "danger" : "default"\}/);
  assert.match(
    modal,
    /description=\{deletion \|\| rename \? undefined : t\(lang, "customIcons\.description"\)\}/,
    "rename/delete steps do not repeat the manager description",
  );

  const search = component.indexOf('id="custom-icon-search"');
  assert.ok(search > 0);
  assert.match(
    component.slice(search - 260, search + 400),
    /placeholder=\{t\(lang, "customIcons\.find"\)\}/,
    "search exposes the existing localized placeholder",
  );
  assert.doesNotMatch(component, /\bicon-field-row\b|\bicon-list\b|\bicon-row\b|\bicon-actions\b/);
  assert.match(component, /class="icon-form"/);
  assert.match(rule(component, ".icon-form .settings-label"), /margin:\s*0 0 5px/);
  assert.match(component, /class="settings-label confirm-lead"/);
  assert.match(rule(component, ".confirm-lead"), /margin:\s*0/);
  assert.match(rule(component, ".confirm-list"), /max-height:\s*180px/);
  assert.match(rule(component, ".confirm-list"), /overflow:\s*auto/);
});

test("manager places selection/file actions above a responsive thumbnail grid", () => {
  const search = indexOfOnce(component, 'id="custom-icon-search"');
  const toolbar = indexOfOnce(component, 'class="icon-toolbar"');
  const grid = indexOfOnce(component, 'class="icon-grid"');
  const fileHint = indexOfOnce(component, '"customIcons.fileHint"');
  assert.ok(search < toolbar && toolbar < grid && grid < fileHint);

  const toolbarSlice = component.slice(toolbar, grid);
  for (const key of [
    "customIcons.selectVisible",
    "customIcons.clearSelection",
    "customIcons.selected",
    "customIcons.refresh",
    "customIcons.import",
  ]) {
    assert.ok(toolbarSlice.includes(key), `toolbar includes ${key}`);
  }
  assert.ok(!toolbarSlice.includes("customIcons.export"));

  const footerStart = indexOfOnce(component, 'class="icon-footer"');
  const footerEnd = component.indexOf("{/snippet}", footerStart);
  const footerSlice = component.slice(footerStart, footerEnd);
  const order = ["customIcons.export", "customIcons.rename", "common.delete", "common.close"].map(
    (key) => footerSlice.indexOf(key),
  );
  assert.ok(order.every((value) => value >= 0));
  assert.deepEqual(
    [...order].sort((a, b) => a - b),
    order,
  );
  assert.ok(!footerSlice.includes("customIcons.import"));

  assert.match(gridRule, /display:\s*grid/);
  assert.match(
    gridRule,
    /grid-template-columns:\s*repeat\(auto-fill,\s*minmax\(min\(100%,\s*72px\),\s*1fr\)\)/,
  );
  assert.match(gridRule, /gap:\s*6px/);
  assert.match(gridRule, /max-height:\s*min\(440px,\s*52vh\)/);
  assert.match(gridRule, /overflow-y:\s*auto/);
  assert.match(tileRule, /display:\s*flex/);
  assert.match(tileRule, /flex-direction:\s*column/);
  assert.match(tileRule, /padding:\s*9px 5px 8px/);
  assert.match(tileRule, /min-width:\s*0/);

  assert.match(rule(component, ".icon-preview"), /width:\s*36px/);
  assert.match(rule(component, ".icon-preview img"), /width:\s*32px/);
  assert.match(rule(component, ".icon-preview img"), /object-fit:\s*contain/);
  assert.match(rule(component, ".icon-name"), /-webkit-line-clamp:\s*2/);
  assert.match(rule(component, ".icon-refs"), /font-variant-numeric:\s*tabular-nums/);
  assert.match(rule(component, ".icon-check"), /position:\s*absolute/);
  assert.match(rule(component, ".icon-tile.selected .icon-check"), /display:\s*inline-flex/);
  assert.match(footerRule, /display:\s*flex/);
  assert.match(footerRule, /flex-wrap:\s*wrap/);
  assert.match(footerRule, /justify-content:\s*flex-end/);
  assert.match(footerRule, /width:\s*100%/);
  assert.match(rule(component, ".icon-footer__selection"), /margin-right:\s*auto/);
});

test("narrow and short viewports keep one scroll owner and wrap controls cleanly", () => {
  const compactGrid = component.slice(
    component.indexOf("@media (max-width: 520px), (max-height: 760px)"),
  );
  const compactRule = rule(compactGrid, ".icon-grid");
  assert.match(compactRule, /max-height:\s*none/);
  assert.match(compactRule, /overflow:\s*visible/);
  assert.match(compactRule, /margin:\s*8px 0 0/);
  assert.match(compactRule, /padding:\s*0/);

  const narrowToolbar = component.slice(component.indexOf("@media (max-width: 520px) {"));
  assert.match(narrowToolbar, /\.icon-toolbar\s*\{[^}]*justify-content:\s*flex-start/);
  assert.match(narrowToolbar, /\.icon-toolbar__group\s*\{[^}]*display:\s*contents/);
  assert.match(
    component,
    /@media \(max-width: 340px\)\s*\{[\s\S]*\.icon-footer,\s*\.icon-footer__selection\s*\{[^}]*gap:\s*6px/,
  );
});

test("tile metadata, keyboard movement and theme tokens stay semantic", () => {
  assert.ok(component.includes("rowTitle(row)"));
  const titleHelper = component.slice(
    component.indexOf("function rowTitle"),
    component.indexOf("function toggle"),
  );
  assert.match(titleHelper, /row\.uuid/);
  assert.match(titleHelper, /row\.lastModificationTime/);
  assert.match(titleHelper, /customIcons\.references/);
  assert.match(component, /aria-label=\{t\(lang, "customIcons\.rowLabel"/);
  assert.match(
    component,
    /customIcons\.referenceSummary", \{ count: totalReferences \}/,
    "tiles expose a compact reference summary",
  );
  assert.equal(en["customIcons.referenceSummary"], "Refs {count}");
  assert.equal(zhCN["customIcons.referenceSummary"], "引用 {count}");

  const keyboard = component.slice(
    component.indexOf("function moveFocus"),
    component.indexOf("</script>"),
  );
  assert.match(keyboard, /closest<HTMLElement>\("\.icon-grid"\)/);
  assert.match(keyboard, /querySelectorAll<HTMLButtonElement>\("\.icon-tile"\)/);
  assert.match(keyboard, /getComputedStyle\(grid\)\.gridTemplateColumns/);
  for (const key of ["ArrowRight", "ArrowLeft", "ArrowDown", "ArrowUp", "Home", "End"]) {
    assert.ok(keyboard.includes(`case "${key}"`));
  }
  assert.match(keyboard, /focusedUuid = rows\[next\]\?\.uuid \?\? null/);
  assert.match(keyboard, /Math\.min\(index \+ columns, buttons\.length - 1\)/);
  assert.match(keyboard, /Math\.max\(index - columns, 0\)/);

  assert.doesNotMatch(style, /#[0-9a-f]{3,8}\b|\brgba?\(|\bhsla?\(/i);
});

test("manager structure is preserved across the three existing actions", () => {
  for (const callback of [
    "onreload",
    "beginImport",
    "beginExport",
    "beginRename",
    "beginDelete",
    "submitRename",
    "submitDelete",
    "toggle",
    "close",
  ]) {
    assert.ok(component.includes(`${callback}`), `keeps ${callback}`);
  }
  assert.match(component, /role="group"/);
  assert.match(component, /role="checkbox"/);
  assert.match(component, /aria-checked=\{isSelected\}/);
  assert.match(component, /tabindex=\{row === focusedRow \? 0 : -1\}/);
  assert.match(component, /oninput=\{\(\) => \{\s*focusedUuid = null;/);
  assert.match(component, /customIcons\.mobileExport/);
  assert.match(component, /const canExport = \$derived\(canSelect && chosen\.length > 0\)/);
  assert.match(en["customIcons.mobileExport"], /ZIP archive/);
  assert.match(zhCN["customIcons.mobileExport"], /ZIP 压缩包/);
  assert.match(component, /common\.cancel/);
  assert.match(component, /common\.save/);
  assert.match(component, /variant="danger"/);
  assert.match(component, /variant="primary"/);
});
