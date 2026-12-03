# Group export menu layout

Development unit 258 adds one **Export** cascade after the existing group search
rows in `GroupNode` and `GroupTree`. Its only children are the exact
`export-xml` and `export-kdbx` leaves. Parent/XML rows reuse the toolbar's
`download` glyph; encrypted KDBX reuses `lock`. Labels reuse `menu.export`,
`menu.exportXml` and `menu.exportKdbx`.

The existing `ContextMenu` owns compact rows, viewport clamping, cascade
scrolling, edge flipping and keyboard/focus behavior. Both group component
style blocks remain unchanged. No CSS declaration, theme token, font, metric,
dialog surface or settings primitive is added.

## Availability and source contract

- Export rows are displayed only when `isTauriRuntime() && !isMobile()`.
  Native mobile and browser contexts do not expose this desktop feature.
  Missing callbacks keep the desktop parent and both leaves disabled; a node
  without its explicit export root is also disabled.
- Root, ordinary, empty, recycle-bin and inside-bin groups allow export,
  including read-only databases. Only the two fixed direct leaves under an
  enabled exact `export` ancestor receive export authorization. The callback,
  desktop capability and node source root are checked again at dispatch.
  Arbitrary descendants or similarly named commands receive no exception.
- `GroupTree` passes its current root as the separate `exportSourceRoot` prop
  to each child; every `GroupNode` passes the same pointer recursively. Export
  does not borrow a reorder, expansion or search context's root.
- Both menu and long-press snapshots capture that independent pointer. Holds
  and menus retire when it is replaced; dispatch checks the captured source
  against the current source before forwarding
  `onexport(uuid, "xml" | "kdbx", sourceRoot)`. Existing group/root/session,
  read-only, menu-owner, reorder, expansion and search source guards remain.
  The invocation UUID and captured root are forwarded without another
  selection action.
- Integrated unit 257 owns source membership, view/epoch/publication guards,
  group-initialized scope, empty entry selection, existing XML plaintext
  confirmation and the KDBX optional output key. Components only expose the
  menu callback; they do not read entry values or credentials, invoke export,
  write output files or manage key material.

## Evidence and unified verification

This unit uses source review and owned-file Git whitespace checks only.
Product checks, builds, formatters, native commands and rendered acceptance
belong to the primary task's consolidated verification. No TODO is checked
by this development commit.

The integrated verifier should exercise desktop/browser/native-mobile
availability, missing callbacks/source root, every group branch and read-only
mode; exact leaf/ancestor authorization and source replacement during menu,
long press and dispatch before cleanup; invocation-group scope and dialog
cancellation without selection changes; and existing mutation/search/expansion
regressions. Actual `ContextMenu` scenes should cover both languages,
dark/light/custom themes, narrow/short windows, pointer/touch/keyboard cascade
navigation and focus return. Native export files, XML confirmation, KDBX keys
and page lifecycle require the integrated unit 257 checks.
