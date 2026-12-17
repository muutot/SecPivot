# Custom icons manager layout

Development source and local browser verification, 2026-12-18.

The custom-icon manager previously inherited a narrow 400px `medium` modal and
rendered every icon as a tall metadata row: a 16px preview, a plus/check glyph,
the full UUID and the complete current/history/group reference sentence. At
18 icons the body was 1272px tall against a 682px viewport, and the six footer
buttons wrapped so Delete sat alone on a second left-aligned row. That did not
match the standard desktop pattern for a visual catalog manager.

## Standard pattern adopted

The layout follows the common icon-manager structure used by desktop asset and
icon pickers:

- A wider dialog dedicated to browsing a visual catalog.
- One full-width filter field at the top instead of a label column that steals
  width from the query.
- List-level selection and file actions in a compact toolbar directly above the
  catalog, with the selected count beside the selection controls.
- A responsive thumbnail-first grid. Each tile shows a large preview, the
  localized name, a compact total reference count and a top-right check badge
  when selected. The UUID, modification time and full reference breakdown stay
  in the native tooltip and checkbox ARIA label instead of dominating each row.
- Item actions grouped at the bottom-left (Export, Rename, Delete) with the
  dismiss action (Close) at the bottom-right, rather than six peer buttons in
  one footer cluster.
- Focused subviews for Rename and Delete that drop the generic manager
  description and keep only the step-specific question, hint and fields.

This mirrors the large-dialog/list conventions already used by
`EntryColumnsDialog` and `SystemFontFamilyDialog` while reusing shared
`ModalShell`, `TextField`, `Button`, `Feedback`, `AppIcon`, settings-note and
settings-label primitives. No shared primitive or theme token is added.

## Component layout

`CustomIconsDialog.svelte` now uses `ModalShell size="large"` (500px desktop,
`calc(100% - 40px)` below that), `scrollable`, `showClose={!busy}` and keeps
`closeOnEscape={!busy}`. Loading, busy, error, unavailable-preview and read-only
messages are grouped in one spaced `.icon-alerts` stack so they no longer leave
a dangling note between the header and content.

Normal view:

- `#custom-icon-search` is a full-width control-size `TextField` with the
  existing `customIcons.find` string as both placeholder and ARIA label.
- `.icon-toolbar` has two groups: Select shown / Clear selection / selected
  count on the left, Refresh / Import on the right. It wraps without clipping.
- `.icon-grid` is `repeat(auto-fill, minmax(min(100%, 72px), 1fr))` with a 6px
  gap: five columns in the 500px dialog and three columns at a 320px viewport.
  The grid is bounded to `min(440px, 52vh)` with its own thin scrollbar when
  the viewport is roomy, so 512 icons and large catalogs keep the search,
  toolbar, file hint and footer in place.
- Each `.icon-tile` is a `role="checkbox"` button with a 36px preview box (32px
  PNG or 22px fallback glyph), a two-line clamped name, a
  `customIcons.referenceSummary` line and a 16px check badge shown only when
  selected.
- Rename uses a stacked `.icon-form` label above the full-width field; Delete
  keeps the question, aggregate reference counts, warning hint and a bounded
  180px confirmation list.
- Empty search/catalog results render a centered dashed `.icon-empty` state.
- Normal footer `.icon-footer` places Export / Rename / Delete in a wrapping
  left group and Close at the right. Import and Refresh stay in the toolbar.

At widths `<=520px` or heights `<=760px`, the grid drops its inner maximum and
scrollbar (`max-height:none`, `overflow:visible`) and the ModalShell body owns
the single vertical scroll. This avoids nested scrollbars on phones and short
windows. At `<=520px` the toolbar groups become `display:contents` so their
controls flow as one wrapping row; at `<=340px` footer/selection gaps tighten
to 6px so the four footer buttons occupy two rows at 320px instead of three.

## Preserved behavior and accessibility

All script-side owners remain: keyed catalog identity and `selectUuid`
application, unnamed-first natural ordering, name/UUID filtering, selection
counts and Select shown/Clear selection, import limit 512, mobile one-icon
export guard, rename UTF-8/NUL validation, source-bound rename/delete callbacks,
busy/loading/readOnly/error gating, Escape and ModalShell focus trapping.

Tile arrow navigation is now grid-aware: ArrowLeft/ArrowRight move sequentially,
ArrowUp/ArrowDown move by computed grid columns and clamp at the ends, and
Home/End jump to the first/last tile. Tiles retain `role="checkbox"`,
`aria-checked`, the existing `customIcons.rowLabel` reference text and native
`title` containing name, UUID, modification time and full reference breakdown.
The grid uses a roving Tab stop: only the active tile has `tabindex="0"` and
arrow/Home/End movement or pointer selection updates it. A new search query
returns the Tab stop to the first match, while an imported `selectUuid` becomes
active when present.

## Theme-token gate

Only existing semantic variables are used: `--border-color`, `--input-bg`,
`--hover-bg`, `--card-bg`, `--selection-color`, `--text-primary`,
`--text-muted`, `--text-faint`, `--text-secondary`, `--scrollbar-color`,
`--settings-control-radius`, `--settings-note-size`, `--font-size-secondary`
and `--font-size-tiny`. No new token, palette value, raw color, font stack,
modal surface or global CSS rule is introduced. The only new i18n key is the
short `customIcons.referenceSummary` (`Refs {count}` / `引用 {count}`).

## Local verification

`tests/custom-icons-manager-layout.test.mjs` guards the modal sizing, full-width
search, tile-grid and footer structure, narrow/short single-scroll rules,
column-aware keyboard handler, semantic-token-only style block, metadata and
i18n key.

Headless Chrome/CDP against the temporary SSR-disabled preview route exercised
84 assertions with zero failures across zh-CN dark, English dark, English light,
320px narrow (zh/en/mobile UA) and 1264x520 short viewports: real-click tile
selection/check badges/count/footer enablement, Arrow/Home/End grid movement,
search filtering, Select shown/Clear selection, rename autofocus and Enter
callback, delete confirmation and callback, empty states, loading/busy/readOnly/
error states, header-close callback, and no horizontal overflow. Screenshots
confirmed five-column desktop and three-column narrow grids, single scroll
ownership on narrow/short layouts, and clean two-row footer wrapping at 320px.
The temporary preview route was removed after verification.

Repository checks after the final edit:

- `npm run check`: 424 files, 0 errors, 0 warnings.
- `npm run test:frontend`: 1864 tests passed, 0 failed (including the 5 layout
  guard tests).
- `npm run build`: completed and wrote the static site to `build`.
- `npm run format:check`: Prettier and rustfmt clean.
