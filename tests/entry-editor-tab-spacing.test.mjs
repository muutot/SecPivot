import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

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

function pxList(block, property) {
  const match = block.match(new RegExp(`(?:^|[\\r\\n;])\\s*${property}\\s*:\\s*([^;]+);`));
  assert.ok(match, `${property} must be declared`);
  const values = match[1]
    .trim()
    .split(/\s+/)
    .map((token) => {
      const px = token.match(/^(-?\d+(?:\.\d+)?)px$/);
      assert.ok(px, `${property} value must be in px, got ${token}`);
      return Number(px[1]);
    });
  assert.ok(values.length >= 1 && values.length <= 4, `${property} must use 1-4 values`);
  if (values.length === 1) return [values[0], values[0], values[0], values[0]];
  if (values.length === 2) return [values[0], values[1], values[0], values[1]];
  if (values.length === 3) return [values[0], values[1], values[2], values[1]];
  return values;
}

test("entry editor tabs keep the 2px gap with compact 10px inline padding", () => {
  const tabs = rule(editor, ".editor-tabs");
  const tab = rule(editor, ".editor-tab");
  const [gap] = pxList(tabs, "gap");
  const [top, right, bottom, left] = pxList(tab, "padding");

  assert.equal(gap, 2);
  assert.equal(left, right);
  assert.equal(left, 10);
  // Label-to-label spacing (10 + 2 + 10 = 22px) matches VaultTabs and stays
  // inside the compact tab family; the vertical total keeps the 26px row.
  assert.equal(gap + right + left, 22);
  assert.equal(top + bottom, 10);

  assert.match(tabs, /overflow-x:\s*auto;/);
  assert.match(tabs, /scrollbar-width:\s*thin;/);
  assert.match(tab, /flex:\s*0 0 auto;/);
  assert.match(tab, /white-space:\s*nowrap;/);
  assert.match(tab, /border-bottom:\s*2px solid transparent;/);
  assert.match(rule(editor, ".editor-tab:focus-visible"), /outline-offset:\s*-2px;/);
});
