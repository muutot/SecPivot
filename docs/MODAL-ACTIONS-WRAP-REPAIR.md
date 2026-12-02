# Modal actions wrapping repair

The 166–182 frozen source is `70ee1c3ac6c39a0dcc7895e68956412592d16795`.
The retained original `ui-results-v3/light-en-320-color.png` in
`.workbuddy/todo-verification/tag-quick-edit-166-182-gate-20261202-v1/`
shows the left side of Cancel clipped in EntryColorDialog's English 320px view.

ModalShell's shared actions footer now uses `flex-wrap: wrap`. Complete buttons
flow onto right-aligned rows while preserving source order, the existing 8px
gap, Button dimensions, theme tokens, modal surface and keyboard handlers.
EntryColorDialog and other callers share this footer rather than owning separate
overflow rules. No settings, IPC contract or vault data changes.

The theme gate reviewed ModalShell, Button, EntryColorDialog, EntryIconDialog,
EntryTagDialog, EntryDuplicationDialog and the canonical wrapping settings
primitives. The sole verifier owns affected component rendering, narrow-width
geometry, keyboard checks and the assembled batch checks. This implementation
commit has no new passing product evidence and checks no TODO item.

Affected-v5 verification now passes; see `TAG-QUICK-EDIT-VERIFICATION.md`.
The original failure remains frozen. No broad TODO is checked.
