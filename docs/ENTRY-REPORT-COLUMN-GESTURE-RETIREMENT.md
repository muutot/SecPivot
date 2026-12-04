# Report column gesture retirement

A rendered report-owner or displayed-column-order change now retires the
current entry-table column gesture through one dedicated effect. The effect
runs after the gesture cleanup slot is declared and tracks only
`columnLayoutOwner` and `columnOrder`. Cleanup runs under the existing Svelte
`untrack`, so reading the current grid while restoring the DOM cannot turn
width or nested grid state into an extra effect dependency.

Both drag and resize callbacks carry a private retired flag. Detaching marks
the flag permanently before removing listeners; a retained move, release or
cancel callback cannot revive when an owner or order changes and then returns
to its earlier value. Ordinary release checks the flag before detaching and
then keeps its existing commit path. Resize cleanup also releases its owned
pointer capture and restores the shared grid.

Ordinary drag threshold, drop-index computation, resize bounds, automatic
manual-grid override, temporary-width save refusal, sort behavior and column
context menus retain their implementations. Width changes alone are not a
dependency of the new retirement effect. Both component style blocks and all
theme tokens remain unchanged.

## Complete-function fixture

`tests/entry-report-column-drag.test.mjs` selects the complete current
`startColDrag`, `computeColumnDropIndex` and `startColResize` functions, the
actual width-limit declarations and the complete new cleanup effect. Missing
or ambiguous declarations refuse preparation.

Its eight declared groups cover report drag refusal, ordinary threshold/drop/
save/sort suppression, report transition at move or release, owner/order ABA
with retained callbacks, ordinary resizing and cancellation, resize ABA with
capture/grid cleanup, and automatic temporary widths without layout saving.
Window listeners, rectangles, classes, capture, timers and `untrack` scheduling
are bounded synthetic seams. The effect body executes when explicitly invoked
by the fixture; this is not proof of mounted Svelte scheduling or native input.

This unit is prepared after the metric-priority layout integration at
`8fe48471a5bec900f19dae37cd5de512559dbdc0`. It changes no setting, IPC, native
command or TODO status. Only static diff review is complete; the sole verifier
owns formatting, product checks, actual report/ordinary interaction and
owner-transition rendering in the next latest-source batch. The older frozen
287–307 evidence is not expanded.
