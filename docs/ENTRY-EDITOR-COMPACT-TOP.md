# Entry editor compact top spacing

`ModalShell` now accepts an optional `compactTop` prop. It defaults to `false`,
so every existing dialog keeps the shared 20px top inset. `EntryEditorDialog`
opts in because its secondary tab row already owns the transition below the
header; the opt-in mode changes only the shell's top padding to 12px.

The editor pairs that opt-in with a `-4px` top margin on `.editor-tabs`
instead of the earlier `-12px`. The scrollable body keeps its existing `-8px`
outer margin and 8px focus padding. Moving 8px from the shell inset into the
body therefore leaves the observable tab position unchanged, while the tab row
now begins 4px inside the scrollport's padding box instead of extending 4px
outside it. Short-height scrolling no longer clips the row's top edge or focus
outline.

No color, theme token, label, tab behavior, focus order, persistence field or
other modal layout changes. `tests/entry-editor-compact-top.test.mjs` checks the
opt-in boundary, preserved visible offset and non-negative scrollport inset.
Rendered short-height, narrow, locale, theme and focus acceptance remains with
the sole verifier.
