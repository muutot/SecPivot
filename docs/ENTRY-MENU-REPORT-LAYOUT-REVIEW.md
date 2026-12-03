# Grouped entry and metadata report layout review

This bounded static review uses baseline
`21669d0a6633cddddefc76dd56d44f69d9845c4f`. It covers the grouped entry menu,
metadata Find leaves, existing menu/toolbar primitives and report column wiring.
It is not rendered, runtime or platform acceptance.

## Visible report selection repair

The two metadata Find leaves originally kept their `clock` / `database` icons
even when `checked` was true. `ContextMenu.svelte` forwards that property to
MenuItem's class and `aria-checked`; MenuItem's only checked visual rule is
scoped to `.viewport-menu--column-config`. Ordinary ContextMenu therefore has
no visual checked glyph for these leaves.

The builder now uses `check` for the selected metadata report and its original
icon otherwise. This follows the existing `listGrouping` leaf pattern in the
same builder. Labels, IDs, disabled conditions, checked accessibility state,
order and row count are unchanged. No shared primitive, markup, CSS, token,
spacing or persisted setting is added.

## Static layout findings

- Grouped entry menus retain 12 single-selection and 15 multiple-selection
  top-level rows. Copy has three direct children; Auto-Type keeps its default,
  password, conditional advanced and TCATO hierarchy. The advanced command
  level remains below ContextMenu's existing eight-level limit.
- Root and cascade menus cap width at viewport minus 16px and use contained
  scrolling below viewport height minus 18px. Cascade coordinates are clamped
  and updated for parent scrolling and viewport/content changes. Menu labels
  wrap, and keyboard focus calls the existing nearest-item scroll helper.
  These structural provisions do not prove short-window or touch reachability.
- At 320px, AppToolbar uses its existing two-row grid. Report labels reuse the
  search placeholder, full input title and accessible label; the existing
  clear action remains visible while a report is selected.
- Page forces full horizontal columns for metadata reports, supplies a
  temporary missing modification/size column at 190/110px, and passes the
  report column with descending sort state to EntryTable. Modification text
  includes localized seconds; size text uses the existing whole-unit KeePass
  formatter. Ordinary cells retain ellipsis and full-value titles.
- With automatic column resizing enabled, EntryTable's equal-width grid takes
  precedence over Page's column template. A 320px panel with five visible data
  columns distributes about 43px per column, with an existing 30px minimum.
  The sole renderer must cover this setting with long dates and sizes; this
  review does not prescribe a new narrow layout from source alone.

The primary agent owns the separately identified temporary report-width and
gesture-owner repair, and metadata report admission capability separation.
Those Page/EntryTable changes are outside this layout commit.

The existing touch path also deserves an actual event-sequence witness:
`pointerHover` permits touch `pointerenter` to open a parent, while that
parent's subsequent `onclick` toggles an already expanded path closed. The
opposing source transitions were reported to the primary agent; no observed
touch outcome or shared-primitive repair is claimed here.

## Integration and verification boundary

On 2026-12-04, the layout agent reviewed source and staged diffs and checked Git
whitespace only. No product check, test, build, formatter or renderer ran. The
sole verifier retains actual short/320px/desktop, Chinese/English, theme,
keyboard, touch, advanced-visibility and auto-resize scenarios. Existing frozen
257–273 artifacts and their affected continuations remain untouched.

The documentation currency gate requires the primary agent to reference this
visible selection pattern in `project-structure.md` and matching shared
references in the assembled cherry-pick commit. This layout commit owns only
the builder and this independent record, avoiding shared-reference conflicts
with the primary agent's report repairs. No broad TODO is closed.
