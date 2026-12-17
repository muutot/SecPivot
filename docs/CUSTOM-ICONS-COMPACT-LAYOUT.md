# Custom icon compact field layout

> Superseded 2026-12-18 by `docs/CUSTOM-ICONS-MANAGER-LAYOUT.md`. The current
> manager uses a full-width search field, stacked rename label, thumbnail tile
> grid, toolbar/footer action split and responsive single-scroll narrow/short
> behavior; the `icon-field-row` overrides described below are historical.

Development source, 2026-12-05; assembled verification is pending.

The custom-icon search and rename rows previously inherited the shared
settings-row pair grid, giving half of each row to a short label. A local
icon-field-row layout now uses a content-sized label and a minmax(0, 1fr)
input track. Center alignment and zero label margins suit these inline rows
while retaining the shared 10px gap and 30px TextField controls. This gives
long names and UUID searches the remaining dialog width without expanding
the shared modal or adding a second responsive control implementation.

Only the two native wrappers gain a class and three scoped layout declarations
are added. Shared TextField/Button/Feedback/ModalShell styles, all theme
variables and the complete script are preserved. Existing icon-name/UUID
wrapping, selection/management toolbar wrapping, confirmation lists, keyboard
navigation, source-bound callbacks, disabled/busy states and scroll ownership
remain in their existing owners.

The original component is 14164 bytes, SHA-256
a8d0675d1fad53f3d54e7e524b492f63f57cf9633d394ce822d86e18a294f7a1.
Its complete 6425-byte script retains SHA-256
1411ba03239732f8d08440a603f8f708a6d9ddeab6fb0f723b8b599fa95745b4.
Removing the two wrapper classes and the exact added CSS restores the entire
original component byte-for-byte; original semantic variable order is unchanged.
These are source-preservation checks, not rendered or runtime acceptance.

No tests, check, compiler, formatter, build or product UI were run by this
layout agent. The sole verifier accepts the later combined composition once,
including both languages, normal/maximum secondary font, 320px/desktop and
short-height search/rename/management/confirmation scenes with keyboard focus.
The current import/icons/layout freeze is unchanged and no broad TODO is
checked. Root owns the shared theme/structure documentation currency update
after complete cherry-pick -x integration.
