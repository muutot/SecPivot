# Entry parent navigation menu layout

Development unit 273 adds one fixed direct `locate-entry-parent` leaf to the
existing toolbar overflow Search cascade, after Advanced search and Clear
search filters and before the separated tag/profile region. It reuses
`shortcuts.locate-in-tree.label` and the `folder` icon. No top-level toolbar
row or entry context-menu row is added.

`ToolbarMenuInput.canLocateEntryParent` is optional and defaults to `false`.
The leaf requires both Search admission and its independent entry-parent
navigation capability, and remains disabled while busy. The Search parent's
existing disabled condition, item order and tag/profile separators remain.
The pure builder does not infer eligibility or read a selected entry's fields.

The existing `ContextMenu` owns compact rows, viewport overflow, keyboard
navigation and focus. No CSS declaration, theme token, font, metric, locale
dictionary or primitive changes. Root owns the page/helper connection to
existing selected-entry tree location, exact enabled Search ancestor/leaf
authorization and invocation/source guards. No native command or credential
access is added by this menu-data unit.

## Documentation and unified verification

The documentation currency gate identifies the new optional input and fixed
Search child. Root updates shared references in the same integration batch;
stable workflow rules do not change. Earlier frozen 257–271 work and main are
not edited by this unit.

Source and owned-file Git whitespace review are the only local checks.
No product test, check, build, formatter or renderer is run and no TODO is
checked. The next integrated verifier should cover default/false/true capability,
Search admission and busy combinations; exact enabled Search/leaf dispatch,
selection/source replacement and existing tree-location behavior; and the
actual cascade in both languages, themes, narrow/short windows with keyboard
scrolling and focus return. Page/helper lifecycle belongs to integrated 272.
