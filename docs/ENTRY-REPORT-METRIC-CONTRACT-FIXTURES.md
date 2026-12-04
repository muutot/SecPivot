# Report metric layout contract fixtures

This fixture-only unit adapts the existing complete Page and helper contracts
to the metric-priority layout at
`8fe48471a5bec900f19dae37cd5de512559dbdc0`. The separate gesture-retirement
unit is `51c5f4e6c31ad175dbebab7415a79c0a6d80530b`.

## Preserved complete contracts

| Fixture                     | Existing test declarations | Existing assertion lines | Prepared assertion lines |
| --------------------------- | -------------------------: | -----------------------: | -----------------------: |
| entry-batch-274-286-page    |                         14 |                       59 |                       70 |
| entry-batch-287-307-page    |                          7 |                       50 |                       55 |
| entry-batch-287-307-helpers |                          7 |                       32 |                       43 |

These are static source counts, not executed cases. Every original test
declaration and complete production-body extraction remains. One 274 assertion
of report-array identity changes to the promoted display-array contract; three
287 quality assertions move from the trailing index to the leading index.
All original value, hint, width, save/refusal, source and selection assertions
retain their intent. New assertions prove the promoted order, reuse of original
column objects and unchanged ordinary column values/order.

The 287 Page context now supplies ordinary
`similarPasswordOccurrences=null` and `entryMenuOccurrenceGeneration=0` for
the complete current `openEntryMenu` body, matching the already integrated
274 context. The actual report/source/selection guards remain in that body.

The column-header fixture binds `columnLayoutOwner=null` by default and
selects the complete actual `COLUMN_LABEL_KEYS` declaration and
`columnLabel` function from `columns.svelte.ts`. No label stub is used.
Report-owner vectors in both locales cover built-in and temporary labels,
valid/invalid hints, sort labels and return to ordinary reorder labels.

## Delegated acceptance

No product, parser, runtime or formatter check runs in this preparation unit.
The sole verifier runs these fixtures with the next latest assembled batch;
no older frozen 287–307 result is expanded or rewritten. No production
source, configuration, native command, TODO or prior failure artifact changes.

Documentation gate: no further skill/reference update is required for these
fixture adaptations. The preceding layout/retirement references already own
the production pattern; this document records only complete fixture coverage
and its current unexecuted status.
