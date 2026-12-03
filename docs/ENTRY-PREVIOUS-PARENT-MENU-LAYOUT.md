# Entry previous-parent menu layout

Development267 supersedes the standalone262 layout described below. The exact
`entry-move-previous-parent` leaf now follows the four directional leaves and
a separator inside `entry-rearrange`, immediately before Duplicate. It keeps
independent eligibility; an otherwise unavailable reorder cascade can enable
for previous-parent alone. See ENTRY-REARRANGE-LAYOUT.md and
ENTRY-REARRANGE-INTEGRATION.md for current dispatch and layout. The remaining
sections record the historical262 implementation and its original pending
acceptance, rather than the current parent hierarchy.

Development unit 262 adds the fixed `entry-move-previous-parent` top-level leaf
immediately before Duplicate in ordinary single- and multi-selection entry
menus. It reuses the existing `groupnode.movePreviousParent` bilingual label
and `folder` icon. The item is outside Quick Edit, Data Exchange, delete and
restore scopes.

`EntryMenuInput.canMovePreviousParent` is optional and defaults to `false`.
The row remains visible but disabled unless both the existing `isDesktop`
capability and the supplied complete-batch eligibility flag are true. The
builder does not infer eligibility from the clicked entry, selected count,
duplication flags or an individual group's previous-parent metadata.

The page supplies the exact overall move plan and retains invocation/source,
selection, read-only, activity and session authorization in the integrated
260–261 implementation. This menu-data unit adds no action dispatcher, native
command, state mutation or credential access.

The existing `ContextMenu` owns row chrome, compact spacing, viewport bounds,
overflow, keyboard navigation and focus. No component markup, CSS declaration,
theme token, font, metric, locale dictionary or settings primitive changes.
Existing entry menu order is preserved around this single inserted row.

## Evidence and unified verification

Source review confirms one fixed top-level leaf, its position, existing label
and icon, the optional false default and the two-flag disabled condition.
Owned-file Git whitespace checks are the only local checks. Product tests,
builds, formatters and actual component acceptance are deferred to the primary
task's consolidated verification. No TODO is checked by this development unit.

The integrated checks should cover omitted/false/true eligibility for single
and multiple selections, desktop availability, exact leaf dispatch and stale
source/selection rejection; Quick Edit/delete/restore scope regression; and
the actual menu in both languages, themes, narrow and short windows, including
keyboard scrolling and focus return. Native moves and complete-batch planning
belong to the integrated 260–261 verification.
