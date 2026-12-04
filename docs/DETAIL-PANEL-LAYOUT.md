# Right and bottom detail layout

The main page places the detail panel in actual desktop grid tracks. Right keeps
the approved default layout: group tree, shrinking entry list and the remembered
detail width. Bottom uses two columns and two rows: the group tree spans both
rows, the entry list occupies the upper right and the detail panel the lower
right. A hidden detail has a zero-width or zero-height track and is unmounted.
The entry list is no longer covered by an absolute desktop detail overlay.

The complete `AppToolbar` and `VaultTabs` remain in their original order inside
one shrinking `workspace-header` grid item. This preserves the shell's existing
three rows (header, bounded main content, status bar) whether one or several
databases are open; a visible tab bar increases header height naturally instead
of pushing main content into an implicit auto-height row.

`usePanelLayout` owns the position, remembered width/height, visibility, actual
container bounds, pointer capture/cancellation, keyboard adjustment and saved
settings. The page binds `mainContentElement` so the controller can reserve list
space from actual dimensions. The controller supplies `detailPosition`,
`detailHeight`, separator value/min/max and `handleDetailResizeKey`; it shares
the existing `startDetailResize` entry point for right X and bottom Y dragging.
Root owns this controller and the native/TypeScript configuration contract.

The existing 10px resize target overlays only each panel boundary. Right uses a
vertical separator and column cursor; bottom a horizontal separator from the
group boundary to the right edge and a row cursor. The separator is focusable,
names its controlled detail panel and exposes current ARIA orientation/value/
bounds. Its keyboard handler is controller-owned. The global row/column drag
cursor classes preserve visible direction during capture.

At 720px and below both positions retain the existing full-width, full-height
detail overlay. The entry panel keeps its height chain, the group tree remains
the existing drawer, and desktop resize handles are hidden. More-specific
mobile rules override bottom borders and positioning. No second horizontal
track or bottom height is imposed on the mobile overlay.

`DetailLayoutSettings.svelte` composes the shared setting card, AppIcon and
wrapping RadioGroup. Its `position`/`onchange` props leave settings mutation and
persistence with Root's containing panel. The three localized labels are
`general.detailPanePosition`, `general.detailPaneRight` and
`general.detailPaneBottom`. It defines no scoped card/control CSS or theme token.

`tests/detail-panel-layout-markup.test.mjs` prepares six structural/attribute
groups using complete actual Svelte markup and CSS rules: header ownership,
visible/hidden track values, both desktop grid arrangements, separator contract,
mobile override and shared settings controls. It executes actual layout-only
attribute expressions with synthetic controller state and a forbidden entry-read
getter. It does not mirror a grid geometry algorithm or invoke vault operations.

Development performed source review and `git diff --check` only. Product checks,
the batch build and actual dark/light, English/Chinese, desktop/320px/short-window,
one/multiple-tab, hidden/reopen, pointer/keyboard, list-scroll and persistence
acceptance belong to the sole verifier on final assembled sources. Structural
rules do not prove rendered bounds, real WebView interaction or saved-state
round-trip. No broad TODO is checked by this unit.

Documentation currency: Root must update shared `css-theming.md`,
`settings-panels.md`, `project-structure.md`, `data-contracts.md` and maintenance
notes with the final controller/configuration/integration ownership. This agent
owns only the Page header/main layout and its matching CSS, the new setting
component, this document and its new markup fixture; shared references are not
edited concurrently.
