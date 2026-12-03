# Entry rearrange menu layout

Development unit 267 replaces the previous-parent top-level row before
Duplicate with one fixed `entry-rearrange` cascade. The parent reuses
`groupnode.rearrange` and `chevrons-down`. Its direct leaves are, in order:

1. `entry-reorder-top` — existing Move to top label and `upload` icon.
2. `entry-reorder-up` — existing Move one up label and `upload` icon.
3. `entry-reorder-down` — existing Move one down label and `download` icon.
4. `entry-reorder-bottom` — existing Move to bottom label and `download` icon.
5. `entry-move-previous-parent` — existing label and `folder` icon, with a
   separator before it.

The four directional descriptors reuse `GROUP_REORDER_ACTIONS`; the emitted
entry IDs remain distinct from group IDs. Single- and multi-selection menus
share this compact cascade. No new locale, component markup, CSS declaration,
theme token, font or metric is introduced. The existing `ContextMenu` owns
row chrome, viewport bounds, scrolling, keyboard navigation and focus.

## Capability and ownership contract

`EntryMenuInput.entryReorderAvailable` is an optional `ReadonlySet<GroupReorder>`
with an empty-set default, and `canReorderEntries` defaults to `false`.
Directional leaves require desktop capability, overall reorder admission and
membership in that available-action set. Previous-parent keeps its separate
desktop/complete-batch eligibility condition. The parent enables whenever any
of the five direct leaves is enabled, including previous-parent alone.

The builder consumes flags and emits menu data only. Integrated units 265–266
own complete native/helper/service planning and page dispatch, including exact
enabled `entry-rearrange` ancestor/direct-leaf authorization and invocation,
selection, source, activity and session guards. Earlier unit 262's standalone
previous-parent row is superseded by this cascade. Quick Edit, Data Exchange,
delete, restore, duplication and other entry actions retain their scopes.
No credentials, native command or database mutation is accessed by this unit.

## Evidence and unified verification

Source review confirms the one parent/five fixed leaves, shared descriptor
order, previous-parent separator, empty/false defaults and independent leaf
conditions. Owned-file Git whitespace checks are the only local checks.
Product tests, builds, formatters and actual component/native acceptance belong
to the primary task's consolidated verification; no TODO is checked here.

Integrated checks should cover single/multiple selection, desktop capability,
empty and partial available-action sets, denied overall admission and an
independently enabled previous-parent leaf; exact ancestor/leaf scope and stale
source rejection; and the actual cascade in both languages, themes, narrow and
short windows with keyboard/pointer/touch navigation and focus return. Native
ordering, boundaries, multi-group planning and lifecycle require integrated
265–266 verification.
