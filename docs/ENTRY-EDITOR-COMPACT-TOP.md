# Entry editor compact top spacing

`ModalShell` accepts an optional `compactTop` prop. It defaults to `false`,
so every existing dialog keeps the shared 20px top inset. `EntryEditorDialog`
opts in because its secondary tab row already owns the transition below the
header; the opt-in mode changes only the shell's top padding, currently 6px
after halving the earlier 12px compact inset.

The editor pairs that opt-in with a `-4px` top margin on `.editor-tabs`
instead of the earlier `-12px`. The scrollable body keeps its existing `-8px`
outer margin and 8px focus padding, so the tab row begins 4px inside the
scrollport's padding box instead of extending 4px outside it. Short-height
scrolling does not clip the row's top edge or focus outline.

Halving the shell top inset from 12px to 6px moves the header and tab row up
6px relative to the modal top while keeping that 4px scrollport inset. No
color, theme token, label, tab behavior, focus order, persistence field or
other modal layout changes. `tests/entry-editor-compact-top.test.mjs` checks
the opt-in boundary, halved inset and non-negative scrollport inset. Rendered
short-height, narrow, locale, theme and focus acceptance remains with the sole
verifier.
