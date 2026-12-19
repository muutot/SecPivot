# Entry editor tab label centering

`EntryEditorDialog`'s secondary `.editor-tab` buttons keep the compact tab
metrics (10px inline padding, 10px total vertical padding, non-shrinking
one-line labels) and use `padding: 6px 10px 4px`. The vertical centering
moved one pixel from bottom to top padding; horizontal spacing is documented
in `docs/ENTRY-EDITOR-TAB-SPACING.md`. The inherited normal line box already
reserves descender space below the glyphs, and the hover background paints
through the transparent 2px bottom border that becomes the active underline,
so label ink sat roughly 1.5px above the hover-box center. Moving one pixel
of padding from bottom to top optically centers CJK and Latin labels without
changing the tab width, row height or 26px default tab height.

No color, theme token, label, tab order, focus, overflow or persistence change
is introduced. `tests/entry-editor-tab-centering.test.mjs` locks the balanced
vertical padding, symmetric inline padding and preserved compact tab rules.

## Rendered verification

Checked against the Vite dev server through Chrome DevTools Protocol (zh-CN,
liquid-dark, 1280×800, demo vault create-entry editor):

- At the default 11px secondary font size, the hovered 自动填充 box is 64×26px
  (10px inline padding) and vertical ink gaps change from top 6 / bottom 9 px
  to top 7 / bottom 8 px. 元属性, 网址规则, KeyVault, 自定义字段 and 附件 settle
  at top 8 / bottom 8 px; inline ink gaps stay symmetric at 10 / 10 px
  (±1px glyph side bearing).
- With configured secondary font sizes 13px and 15px, the same padding keeps
  tab widths, box heights (28px and 31px) and row heights unchanged while ink
  gaps become top 8 / bottom 8 px and top 9 / bottom 9 px for CJK labels.
- At a 360px viewport the 320px modal keeps its horizontal tab scroll
  (278px client width, 424px scroll width) and the inset focus outline offset
  stays at `-2px`.
