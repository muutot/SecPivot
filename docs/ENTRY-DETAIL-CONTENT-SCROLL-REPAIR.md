# Entry detail content scroll repair

The sole verifier's original detail-content receipt is retained at
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/detail-layout-view-gate-20261204-v1/detail-content-ui-results-red-v1/receipt.json`
with SHA-256 `dda766ba348af2dc50d9469045e0c12aa1f0963d0f9edac1d0329cde258e07bb`.
It covers formatter baseline `d8f26bf2cc4a64f7946a86a3d07a0c7925cc7acf`.
The four original failures and their images remain unchanged.

At 1280x550 and 721x550, the default 220px bottom pane left a 130px/129px body.
Its 140px minimum notes surface forced the shrinkable field list to zero height,
despite 254px/264px of actual field contents. At 320x180 with enlarged fonts, the main
pane was only 33px tall and clipped the header, tabs and body. The 1280x220 fitted
55px pane also clipped its contents. These are actual rendered failures, rather
than evidence from a geometry model or a build.

`EntryDetail.svelte` now owns one complete overflow path. Its bounded outer
surface scrolls vertically with the existing thin scrollbar token and 8px focus
reveal padding. Header and tabs retain natural, nonshrinking height. Tabs can wrap
complete controls when localized or enlarged labels exceed the available width.
The body grows into spare space and refuses flex shrinking. Its field list has
natural height and visible overflow, so every field remains in the scrollable
content rather than disappearing behind the notes minimum. The fields layout
uses automatic height with a 100% minimum, preserving the notes surface's use of
spare height when everything fits. Overflowing default bottom panes and very
short right/mobile panes scroll their complete header, tabs, fields and notes.

The original notes surface keeps its 140px minimum, input background, edge
margins, read/edit modes and internal long-text scrolling. No field, notes,
secret-reveal, session, debounce, link, attachment or history handler changes.
The complete production script and markup before the style block remain exactly
the normalized baseline bytes: SHA-256
`2b046e49da2a52bae47972dab0913ed7ae52d84a501ceb3364ef3d936dc88762`.
This is a source preservation guard, not runtime behavior acceptance.

The theme-token gate adds no palette, font, control metric, token alias, shared
primitive or layout observer. Existing semantic surfaces/borders/fonts and all
field control metrics are preserved. Only this component's scoped overflow,
flex and tab wrapping rules change. Page, controller, settings, shared references,
TODO and user-protected paths are outside this agent's ownership.

`tests/entry-detail-content-scroll.test.mjs` prepares seven groups. It parses the
complete actual Svelte markup and stylesheet, admits unique full CSS rules,
checks the frozen complete script/markup bytes, and extracts unique complete
production notes functions. Prepared synthetic cases cover outer overflow and
nonshrinking content, natural field/notes order, every tab and close handler,
notes keyboard/focus/reflow, input/blur/800ms notes-only persistence and isolated
link activation. Synthetic DOM, timers and IPC observations never access user
vaults, providers, shared clipboard or OS input. Structural tests cannot establish
rendered dimensions or actual browser scrolling.

This development agent performs source review and static Git checks only.
No formatter, check, build, Rust command or product test is executed. The sole
verifier owns affected frontend/formatter checks and actual first/last-field,
notes read/edit, every tab, close, keyboard, mouse/touch, dark/light, EN/ZH,
1280x550, 721x550, 320x180, 1280x220 and larger-window continuation. It must retain
the original REDs and inspect actual reachability rather than accepting hidden
content from geometry alone. Root integrates the complete commit with
`cherry-pick -x` and updates shared documentation currency at integration.
This repair starts from the fixed detail/view batch and contains no later
Configure Columns source. No broad TODO is checked.
