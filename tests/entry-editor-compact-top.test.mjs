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

test("compact top preserves the visible inset while keeping tabs inside the scrollport", () => {
  const modalPaddingTop = px(rule(modal, ".modal-shell"), "padding");
  const compactPaddingTop = px(rule(modal, ".modal-shell--compact-top"), "padding-top");
  const headingMarginBottom = px(rule(modal, ".modal-shell__head"), "margin-bottom");
  const scrollBody = rule(modal, ".modal-shell__body--scrollable");
  const bodyMarginTop = px(scrollBody, "margin");
  const bodyPaddingTop = px(scrollBody, "padding");
  const tabsMarginTop = px(rule(editor, ".editor-tabs"), "margin");

  // The previous editor combined the 20px shell inset with a -12px tab
  // margin. Moving 8px from the shell into the scrollport keeps that
  // observable tab position unchanged.
  const defaultVisibleOffset =
    modalPaddingTop + headingMarginBottom + bodyMarginTop + bodyPaddingTop - 12;
  const compactVisibleOffset =
    compactPaddingTop + headingMarginBottom + bodyMarginTop + bodyPaddingTop + tabsMarginTop;
  assert.equal(compactVisibleOffset, defaultVisibleOffset);
  assert.equal(modalPaddingTop - compactPaddingTop, 8);

  // The tab row previously poked 4px above the scrollport's padding box.
  // Keeping this sum non-negative keeps its top edge and focus outline inside
  // the scroll region when short-height scrolling begins.
  assert.ok(bodyPaddingTop + tabsMarginTop >= 0);
  assert.equal(bodyPaddingTop + tabsMarginTop, 4);
});
