# Entry editor horizontal tab spacing

`EntryEditorDialog`'s `.editor-tab` buttons use `padding: 6px 10px 4px`
instead of `6px 12px 4px`: the inline padding drops from 12px to 10px while
the balanced 6px top / 4px bottom vertical centering from
`docs/ENTRY-EDITOR-TAB-CENTERING.md` is unchanged. The `.editor-tabs` row
keeps its `gap: 2px`, so label-to-label spacing measured from the text boxes
drops from 26px (12 + 2 + 12) to 22px (10 + 2 + 10), matching the compact
22px spacing of `VaultTabs` and the 10px inline padding used by the settings
navigation. Box-to-box separation remains 2px, so adjacent rounded hover fills
and the active underline do not touch.

Vertical padding (10px total), the default CJK tab box height (26px), the 11px
secondary font, the 2px bottom underline, the top-only 6px radius and the
inset `-2px` focus outline are unchanged. The active underline still spans the
full button; the shortest two-character tab is 42px wide (was 46px), leaving
6px of clearance inside the focus outline. At the configured 13px and 15px
secondary font sizes the inline padding and 22px label spacing stay fixed
while labels grow and the row keeps its horizontal scroll without clipping.

Seven default zh-CN labels measured 451.56px wide including gaps and now
measure 423.56px, 28px narrower. Inside the 500px modal the scrollable body's
scrollport is 448px wide, so the desktop dialog no longer shows the thin
horizontal tab scrollbar that the previous 3.56px overflow produced. At
narrower widths (380px/280px modals with 328px/228px scrollports, and the
320px modal at a 360px viewport with 278px) and with the larger fonts the row
still uses `overflow-x: auto`, the existing thin scrollbar token,
nearest-inline focus scrolling and the inset focus outline; the modal surface
is not widened. The compact top inset, `-4px` tabs margin-top and 10px
header-to-tabs gap are unchanged.

No color, theme token, label, tab order, focus order, persistence field,
`HistoryVersionDialog` or `EntryDetail` tab style changes.
`tests/entry-editor-tab-spacing.test.mjs` checks the 2px gap, symmetric 10px
inline padding, 22px label spacing, vertical padding total, scroll settings
and focus outline rule; `tests/entry-editor-tab-centering.test.mjs` keeps the
vertical 6px/4px balance. Rendered dark/light, create/edit, narrow and
enlarged-font acceptance remains with the sole verifier.
