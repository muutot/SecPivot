# History events compact display

`HistoryEventsDialog.svelte` presents Root's complete, source-bound native history
event result. The dialog has no IPC, persistence, clipboard or vault mutation.
Root owns captured-source admission, cancellation, error classification and
current-entry navigation. Rows carry current entry metadata, current group name
and an optional current-snapshot custom-icon URL; historical values are not read.

The existing large, scrollable `ModalShell` supplies the surface, natural header
and footer, short-window fallback, focus trap and Escape handling. Existing
`Button`, `AppIcon` and `keepassIconName` own action/icon presentation. The scoped
layout uses the canonical text, hover, border, font and control-radius variables;
no theme token, shared control metric or parallel modal is introduced.

The compact row shows local seconds, current icon/title/user/group and names-only
changes. The earliest retained event shows Created; an empty change list shows
No changes. Custom fields, attachments and custom data keep separate labels and
change kinds. Organizational fallback remains visible. Full labels stay as text
and in title attributes. Names wrap anywhere; metadata ellipsizes inside shrinking
tracks. Below 480px, change text spans the row. Duplicate text labels use index
keys; event rows use entry ID plus version ordinal, preserving same-time events.

Pages contain at most 100 events, with total/range and Previous/Next controls in
the shared wrapping footer. Every event remains accessible, including the final
partial page; this is paging, not truncation. Page changes scroll only the nearest
shared modal body. Replacement rows reset the page and old row callbacks refuse
rows absent from the current result; Root repeats stronger source/navigation guards.

`tests/history-events-dialog.test.mjs` extracts unique, complete production helper
declarations through the TypeScript AST. Its synthetic cases prepare same-time
identity, creation/unchanged/custom-data/organizational labels, duplicate labels,
unbroken names, complete paging, day grouping, local seconds and detached/loading/
failed activation coverage. Current-metadata and theme/markup contracts are also
asserted. These tests have not been executed by this development agent.

The sole verifier must run these with the final assembled Root/Main sources and
the batch's single build. Actual dark/light, English/Chinese, 320px, short-window,
large-font, duplicate-time/long-name/paging, keyboard/focus and custom-icon scenes
remain pending. Source/helper assertions do not prove rendered geometry or native
WebView/assistive-technology behavior. No broad TODO is checked by this unit.

Documentation currency: Root owns shared references and locales. Before final
integration it must add this component/ownership contract to `project-structure.md`
and this compact/paging pattern to `css-theming.md`, alongside data/security
contracts for the complete finder. This unit only changes its three owned files.
