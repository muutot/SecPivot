# Entry editor tab label centering

`EntryEditorDialog`'s secondary `.editor-tab` buttons keep the existing compact
tab metrics (12px inline padding, 10px total vertical padding, non-shrinking
one-line labels) and now declare `padding: 6px 12px 4px` instead of
`5px 12px`. The inherited normal line box already reserves descender space
below the glyphs, and the hover background paints through the transparent 2px
bottom border that becomes the active underline, so label ink sat roughly
1.5px above the hover-box center. Moving one pixel of padding from bottom to
top optically centers CJK and Latin labels without changing the tab width,
row height or 26px default tab height.

No color, theme token, label, tab order, focus, overflow or persistence change
is introduced. `tests/entry-editor-tab-centering.test.mjs` locks the balanced
vertical padding, symmetric inline padding and preserved compact tab rules.

## Rendered verification

Checked against the Vite dev server through Chrome DevTools Protocol (zh-CN,
liquid-dark, 1280×800, demo vault create-entry editor):

- At the default 11px secondary font size, the hovered 自动填充 box stays
  68×26px and ink gaps change from top 6 / bottom 9 px to top 7 / bottom 8 px.
  元属性, 网址规则, KeyVault, 自定义字段 and 附件 settle at top 8 / bottom 8 px;
  inline ink gaps stay balanced at 12 / 12 px (±1px glyph side bearing).
- With configured secondary font sizes 13px and 15px, the same padding keeps
  tab widths, box heights (28px and 31px) and row heights unchanged while ink
  gaps become top 8 / bottom 8 px and top 9 / bottom 9 px for CJK labels.
- At a 360px viewport the 320px modal keeps its horizontal tab scroll
  (278px client width, 452px scroll width) and the inset focus outline offset
  stays at `-2px`.
