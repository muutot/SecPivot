# Entry editor compact top spacing

`ModalShell` accepts an optional `compactTop` prop. It defaults to `false`,
so every existing dialog keeps the shared 20px top inset. `EntryEditorDialog`
opts in because its secondary tab row already owns the transition below the
header; the opt-in mode changes only the shell's top padding, currently 10px,
half of the shared 20px inset.

The editor pairs that opt-in with a `-4px` top margin on `.editor-tabs`
instead of the earlier `-12px`. The scrollable body keeps its existing `-8px`
outer margin and 8px focus padding, so the tab row begins 4px inside the
scrollport's padding box instead of extending 4px outside it. Short-height
scrolling does not clip the row's top edge or focus outline.

The 10px shell top inset equals the 10px gap between the header and the tab
row (14px head margin-bottom, -8px body margin, 8px body padding, -4px tabs
margin-top), so the title's distance from the top border matches the spacing
above the tabs. Earlier revisions used a 12px compact inset and then a 6px
halving; 10px is the half of the shared 20px default requested from the
surrounding dialog. No color, theme token, label, tab behavior, focus order,
persistence field or other modal layout changes.
`tests/entry-editor-compact-top.test.mjs` checks the opt-in boundary, the half
default inset, the header-to-tabs equality and the non-negative scrollport
inset. Rendered short-height, narrow, locale, theme and focus acceptance
remains with the sole verifier.
