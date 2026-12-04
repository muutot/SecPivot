# Current similarity group selection — development318

The entry context menu can select the complete pair or overlapping cluster of
the clicked report occurrence. It does not infer a group from a repeated UUID.
EntryTable forwards occurrence identity; Page copies its group IDs from the
complete current occurrence context and keeps them in a closure owned by the
exact raw report body/context/source and menu generation.

Raw source/view/epoch/revision, current report/context/display rows, pending/error
state and selection Set/version/primary admission must all still hold for display
and dispatch. Another entry occurrence menu, blank/toolbar/column menu, manual
close or foreign context-menu owner retires the earlier menu generation. The
normal synchronous after-close action remains valid. Missing or stale sources
provide no selection leaf.

Before selecting, the complete group is checked against current visible entries,
with2–2000 unique IDs and the clicked primary included. Dispatch re-creates the
unique enabled direct selection leaf and rejects nested/duplicate/disabled leaves.
Selection retains the clicked primary, copies actual UUIDs exactly once, clears
range anchors and advances selection generation. It performs no mutation, native
IPC, settings save, password read or automatic editor opening. Readonly reports
remain selectable.

One conditional menu row reuses the existing compact ContextMenu check icon and
bilingual count label. Page style bytes and shared visual primitives stay
unchanged. Root reviewed source/diff/Git only; the sole verifier owns combined
repeated-UUID group/selection/menu-ABA/after-close/keyboard/touch/theme/narrow and
formatter checks after frozen287–307. No TODO is closed.
