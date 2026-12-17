# Toolbar visibility layout

The saved `general.showToolbar` preference controls business action buttons
inside the existing compact AppToolbar. Its optional `showToolbar` prop defaults
to `true`, preserving the previous display. When folded, both full-order sides,
legacy primary/secondary actions and Close database stop rendering. Business
dividers stop with their owning actions.

The same header retains the search input, advanced/clear-search controls,
mobile group-drawer toggle, read-only badge, More button, configured window
controls and deep drag region. More remains visible in folded legacy layouts;
folded full layouts append it only when the supplied order lacks it. Existing
window visibility/platform settings remain authoritative. No component CSS,
token, font, control size, spacing or breakpoint changes.

One direct View `toggle-toolbar` leaf follows `toggle-detail`, reusing compact
ContextMenu check/grid chrome and the new bilingual `menu.showToolbar` label.
`ToolbarMenuInput.showToolbar` defaults to `true` and
`canSetToolbarVisibility` defaults to `false`; checked reflects the saved bool,
and busy or missing capability disables the action.

Only folded menus add direct top-level `toolbar-new-entry` and `toolbar-save`
leaves before Save As, using existing bilingual `menu.newEntry`/`menu.save`
labels and plus/save icons. Their independent `canCreateEntry` and
`canSaveEntryChanges` capabilities default to `false` and refuse while busy.
Root passes `toolbarItems: undefined` while folded so all existing pinned
business actions remain reachable through More. Later work superseded the
default-mode overflow ranking: More now renders canonical action groups with
boundary dividers independent of `toolbarOrder`, and full-toolbar dividers are
suppressed when no visible button follows. See
`docs/SETTINGS-TOOLBAR-GROUPING.md`; the folded behavior above is unchanged.

## Directly inspected official source

The pinned local archive is under
`.workbuddy/todo-verification/xml-official-source/KeePass2.x-VS2022`.
`AceToolBar.Show` defaults to `true`. MainForm startup restores that value to
`m_toolMain.Visible` and the View check; complete `OnViewShowToolBar` negates
the saved value and updates both. The designer places Show Toolbar directly
in View before Show Details View. SecPivot retains its approved menu order
and folds business actions within its only header, because More/search/window
chrome otherwise become inaccessible. This is a documented adaptation, not
WinForms rendering equivalence.

Read-only SHA-256 identities:

- `KeePass/App/Configuration/AceToolBar.cs`:
  `3f717514780c4a79467f191f026694c15e8b262e18c8c84cac544940fe39d88c`
- `KeePass/App/Configuration/AceMainWindow.cs`:
  `c16b80307eb446fb074d03641344cb00b4aa8c54a51ea13c07acc6dd38bd8d06`
- `KeePass/Forms/MainForm.cs`:
  `0487d4339a241bae4c360b964f14d2367a778f479b6dd855affb229811a65153`
- `KeePass/Forms/MainForm.Designer.cs`:
  `d0246926b5e7fbbf0b7fb9c0f282129cdfcc37054724e2e8805878c094f0a93e`

## Ownership and prepared verification

The layout agent owns AppToolbar, menu-items, this document and the independent
`toolbar-visibility-layout.test.mjs` fixture. Root owns strict TS/Rust defaults,
normalization/persistence, Page preference/capability bindings, exact source-bound
View and direct recovery-leaf dispatch, bilingual locale additions, shared
references and existing fixture updates. Integration uses complete commits with
`cherry-pick -x`.

Six groups prepare complete actual AppToolbar/AppIcon/WindowControls server
rendering with real Svelte runtime and synthetic settings/window boundaries;
legacy/full ordering, left/right chrome, missing More, locales/mobile flags and
default compatibility; complete modern AST/drag/nav ownership and original CSS
hash; and real menu preference/busy/capability/recovery matrices. Server output
does not prove client reactivity, native window behavior or rendered geometry.

Only source/Git whitespace/diff review runs locally. No product tests, parser,
compiler, formatter, check, build, Cargo or UI executes in this development unit.
Toolbar and detail visibility are later than the frozen Columns/Sorting/
persistence batch; the sole verifier runs the next assembled version once and
only affected continuations after failures. Actual desktop/narrow/short/theme,
live preference changes, persistence, menu dispatch and focus return remain
pending. No broad TODO is checked.

The documentation currency gate identifies the new prop, optional menu inputs,
hierarchy and compact-header behavior; Root updates the corresponding shared
references in the same integration batch. Stable skill/workflow rules do not
change, and the existing semantic style ownership remains intact.
