import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

const modal = readFileSync(
  new URL("../src/lib/components/ModalShell.svelte", import.meta.url),
  "utf8",
);
const editor = readFileSync(
  new URL("../src/lib/components/EntryEditorDialog.svelte", import.meta.url),
  "utf8",
);

function rule(source, selector) {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const match = source.match(new RegExp(`(?:^|[\\r\\n])\\s*${escaped}\\s*\\{([^}]*)\\}`));
  assert.ok(match, `${selector} rule must exist`);
  return match[1];
}

function px(block, property) {
  const match = block.match(
    new RegExp(`(?:^|[\\r\\n;])\\s*${property}\\s*:\\s*(-?\\d+(?:\\.\\d+)?)px`),
  );
  assert.ok(match, `${property} must have a px value`);
  return Number(match[1]);
}

test("compactTop is an opt-in ModalShell surface mode", () => {
  assert.match(modal, /compactTop\?: boolean;/);
  assert.match(modal, /compactTop = false/);
  assert.match(modal, /class:modal-shell--compact-top=\{compactTop\}/);

  const openings = [...editor.matchAll(/<ModalShell\b([^>]*)>/gs)];
  assert.equal(openings.length, 1, "EntryEditorDialog owns one modal surface");
  assert.match(openings[0][1], /\bcompactTop\b/);
});

test("compact top halves the editor inset and matches its header-to-tabs gap", () => {
  const modalPaddingTop = px(rule(modal, ".modal-shell"), "padding");
  const compactPaddingTop = px(rule(modal, ".modal-shell--compact-top"), "padding-top");
  const headingMarginBottom = px(rule(modal, ".modal-shell__head"), "margin-bottom");
  const scrollBody = rule(modal, ".modal-shell__body--scrollable");
  const bodyMarginTop = px(scrollBody, "margin");
  const bodyPaddingTop = px(scrollBody, "padding");
  const tabsMarginTop = px(rule(editor, ".editor-tabs"), "margin");

  // The compact inset is half of the shared 20px surface inset.
  assert.equal(modalPaddingTop, 20);
  assert.equal(compactPaddingTop, 10);
  assert.equal(modalPaddingTop - compactPaddingTop, 10);

  // The gap between the header and the tab row equals the compact top inset,
  // so the title's distance from the top border matches the spacing above
  // the tabs.
  const headerToTabsGap = headingMarginBottom + bodyMarginTop + bodyPaddingTop + tabsMarginTop;
  assert.equal(headerToTabsGap, compactPaddingTop);
  assert.equal(headerToTabsGap, 10);

  // The tab row previously poked 4px above the scrollport's padding box.
  // Keeping this sum non-negative keeps its top edge and focus outline inside
  // the scroll region when short-height scrolling begins.
  assert.ok(bodyPaddingTop + tabsMarginTop >= 0);
  assert.equal(bodyPaddingTop + tabsMarginTop, 4);
});
