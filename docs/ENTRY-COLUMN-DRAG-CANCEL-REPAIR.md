# Entry column drag pointer cancellation repair

Column dragging now captures its starting pointer ID. Only that pointer may
activate or move the drag, release it, or cancel it. Events from a second
pointer leave the active gesture, drop index and subscriptions unchanged.

The owned `pointercancel` uses a separate terminal handler. It retires and
detaches the drag and clears its visible state without reordering columns,
saving layout or scheduling sort suppression. Captured callbacks remain
retired afterward. A normal owned primary release keeps the existing
threshold, drop-index calculation, reorder/save and short sort-suppression
path.

This correction is confined to the complete `startColDrag` body. Resize
formulas, limits, report budgets, CSS, theme tokens and persisted settings
are unchanged.

The complete-function fixture `tests/entry-report-column-drag.test.mjs`
retains its eight existing groups and adds two groups for foreign-pointer
events and owned cancellation before/after activation. It has ten declared
groups and 114 assertion source lines; these are static counts, not executed
coverage. The original ordinary release/save assertions remain.

The source unit follows gesture retirement
`51c5f4e6c31ad175dbebab7415a79c0a6d80530b` and complete layout-fixture alignment
`883374fcff901adfc492ba0d23a0b45d82bf29cb`. Static source/diff review is complete.
The sole verifier owns later formatting, product/fixture and actual pointer
interaction checks on the next latest assembled batch. Earlier frozen
287–307 evidence remains separate and no TODO is closed.
