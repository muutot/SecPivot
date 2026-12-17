# Detail visibility View menu layout

The existing `toggle-detail` action moves from the toolbar overflow's top level
to one direct View child, immediately after Detail pane position. Its static
`menu.showDetail` label, checked state and check/eye icon represent the saved
`general.showDetailOnSelect` preference. Temporarily closing the detail pane
does not change that preference or the menu check.

`ToolbarMenuInput.showDetailOnSelect` is optional and defaults to `true`;
`canSetDetailVisibility` is optional and defaults to `false`. The leaf is
disabled while busy or without that capability. The existing required
`detailVisible` API field remains compatible with callers, but no longer
supplies this leaf's label or state.

View remains available regardless of `toolbarItems.toggleDetail`. The one
detail action therefore remains reachable when the toolbar button is pinned
or hidden. There is no second top-level copy. Existing filtering of unrelated
overflow actions retains its behavior; the earlier overflow ordering and Save
As/Lock anchors were later superseded by canonical overflow groups (see
`docs/SETTINGS-TOOLBAR-GROUPING.md`).

## Visual and integration ownership

The theme gate reuses ContextMenu/MenuItem's existing compact checkable rows,
check/eye icons, cascade positioning, scrolling and keyboard focus. This unit
adds no component markup, CSS, theme token, palette, font, row metric or shared
control. Existing English and Chinese labels remain authoritative.

The layout agent owns only `src/lib/utils/menu-items.ts`,
`tests/detail-visibility-menu.test.mjs` and this document. Root owns the Page
preference/capability wiring, exact enabled View/leaf dispatch, persistence
behavior, shared references and source integration through `cherry-pick -x`.
The documentation currency gate identifies the changed menu hierarchy and two
optional inputs; Root updates the corresponding shared references in the
same integration batch. Stable skill and workflow rules do not change.

## Prepared verification

Five test groups exercise the complete actual menu builder and source AST:
localized saved/default preference crossed with temporary visibility and
busy/capability availability; omitted defaults; absent, individually pinned
and fully pinned toolbar choices; canonical overflow groups with ignored
toolbar order; and
unique complete builder/API declarations with the exact View/direct-leaf
ancestry. The existing actual source is imported through the repository alias
loader; no substitute builder is used.

Only source review and owned-file Git whitespace/diff review run locally.
Product tests, parser/compiler execution, formatting, check, build, Cargo and
rendered acceptance remain unexecuted by this agent. This later feature is
outside the frozen Columns/Sorting/persistence batch. The sole verifier should
cover the next assembled version's Page admission and persistence alongside
the prepared menu tests, plus actual View interaction in both locales, themes,
narrow/short windows and keyboard focus return. No broad TODO is checked.
