# Similarity report occurrence selection — development316

Pair and cluster reports repeat UUIDs in distinct rows. UUID-only first-index
range selection can select unrelated groups when the clicked occurrence repeats.
The complete bounded occurrence context records physical positions, entry IDs
and group membership under independent row IDs. It rejects sparse rows, missing
occurrence IDs, repeated group/occurrence keys, members duplicated within a group,
empty/single-member groups, more than1000 groups/2000 members per group and
102000 total rows. Empty completed reports remain valid.

EntryTable forwards occurrence identity through pointer clicks, long-press/native
context menus, accessible keyboard menus, row Enter and title-button activation.
Page uses physical occurrence endpoints for Shift ranges and deduplicates actual
UUID membership before selection. Plain/Ctrl selection still uses the existing
composable. An occurrence anchor captures exact report/context, selected Set,
selection version and primary/UUID anchor; report/row/source replacement or newer
selection refuses it. A Shift action without a valid anchor starts a new single
selection. Cleanup retires anchors on context change/disposal.

Entry selection, edit/reveal/copy and Ctrl+A continue to address real entries once,
regardless of presentation repeats. The complete occurrence context also provides
current pair/cluster group IDs for the subsequent captured group-selection menu
integration. No CSS, font/token/control metric, database or settings write is
added. Page and EntryTable style blocks retain identical bytes.

Root completed static source/Git review only. Sole-verifier combined occurrence/
range/selection-ABA/keyboard/touch/accessibility/projection and formatter evidence
remains pending after frozen287–307; no TODO is closed.
