# Repeated similarity-report rows — development312

Similarity pairs and overlapping center clusters keep their native order and
repeated entries. `copySimilarPasswordFindReport` admits the complete copied DTO
and records unique entry membership/rank by first occurrence. The display builder
requires the complete current unique entry mapping; any missing/extra identity
refuses the whole presentation. It keeps the original entry objects and creates
independent occurrence IDs for pairs, centers and members.

`DisplayRow` has optional occurrence `id` and source-owned `reportValue` text for
one temporary column. EntryTable uses occurrence identity for keyed rows, entry
ordinals and accessible group labels, while all entry actions/selection/reveal
keep actual UUID identity. Secret dereference requests deduplicate repeated UUIDs
before the existing bounded controller; the visible-password cache already
deduplicates original entry objects. Keyboard and accessible paging continue to
walk physical rows. Counts describe report occurrences.

The existing compact separators and cell chrome render pair percentages, center
labels and member percentages; full separator labels have a title tooltip. No
CSS, theme token, font, spacing or settings primitive is added. Page/menu/temporary
column integration follows in subsequent work. Root completed static source/Git
review only. The sole verifier owns assembled rendering, accessibility, repeated
row/projection/interaction and formatter checks after frozen287–307; no TODO is
closed and no prior product PASS is extended.
