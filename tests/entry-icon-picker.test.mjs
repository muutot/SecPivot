import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { register } from "node:module";
import test from "node:test";

register("./helpers/lib-alias-loader.mjs", import.meta.url);
const { KEEPASS_ICONS, KEEPASS_ICON_CHOICES } = await import("../src/lib/utils/keepass-icons.ts");
const dialog = readFileSync(
  new URL("../src/lib/components/EntryIconDialog.svelte", import.meta.url),
  "utf8",
);

test("built-in picker choices keep one first-occurrence index per distinct glyph", () => {
  const seen = new Set();
  const expected = [];
  for (let index = 0; index <= 68; index++) {
    const glyph = KEEPASS_ICONS[index];
    assert.equal(typeof glyph, "string", `built-in icon ${index} must map to a glyph`);
    if (seen.has(glyph)) continue;
    seen.add(glyph);
    expected.push(index);
  }
  assert.deepEqual(KEEPASS_ICON_CHOICES, expected);
  assert.equal(
    new Set(KEEPASS_ICON_CHOICES.map((index) => KEEPASS_ICONS[index])).size,
    KEEPASS_ICON_CHOICES.length,
  );
});

test("shared icon picker renders deduplicated choices with real KeePass indices", () => {
  assert.match(
    dialog,
    /import \{[^}]*KEEPASS_ICON_CHOICES[^}]*\} from "\$lib\/utils\/keepass-icons"/,
  );
  assert.match(dialog, /const builtinOptions = KEEPASS_ICON_CHOICES\.map\(/);
  assert.doesNotMatch(dialog, /ALL_ENTRY_ICON_INDICES/);
  assert.match(dialog, /keepassIconName\(choice\.index\)/);
  assert.match(dialog, /\{ index: choice\.index \}/);
  assert.match(dialog, /class="icon-number">\{choice\.index\}</);
  assert.match(dialog, /data-icon-index=\{choice\.index\}/);
  assert.match(
    dialog,
    /builtinOptions\.findIndex\(\(choice\) => sameEntryIcon\(selection, choice\)\)/,
  );
});
