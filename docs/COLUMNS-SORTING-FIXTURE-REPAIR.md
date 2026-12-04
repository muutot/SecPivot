# Columns and sorting fixture repair preparation

This is prepared fixture repair, not verified acceptance. The independent B-drive worktree starts
at the complete sole-verifier formatter commit `24df4ac7a9d8bdc62ff0b560b58578be7b7a129b` for
fixed Main `38bdc35878dd9d9f3e7ca4422bb70ba7e1a89ea1`. Root integrates the complete repair with
`git cherry-pick -x`; only the designated verifier executes failed or affected continuation.

## Retained original failures

The gate directory is `.workbuddy/todo-verification/columns-sorting-view-gate-20261204-v1`.
These original artifacts were read and their recorded SHA-256 values were checked:

| Artifact              | SHA-256                                                            |
| --------------------- | ------------------------------------------------------------------ |
| `verify.log`          | `95a94f47ee3ccbdd9e39a99212098a86dbfe0ed70cebe99283f83298558ff2e6` |
| `verify-receipt.json` | `5a6d6e145e471e0b9bbaffa8099d2722bc4dbd7293315b054432bdfce4e32dc1` |
| `freeze.json`         | `2f7a6395144fddebf1ef597b3d82cb057a7c4723f97b16c76fef7d3003c87734` |

The sole full verify retained three frontend failures: a formatting-sensitive pagination count
match, a complete configuration comparison with mismatched input shapes and a missing actual
metadata resolver in the complete Page dispatcher context. Original RED artifacts are unchanged.

## Prepared corrections

`entry-sort-persistence.test.mjs` imports the actual `resolveEntryMetadataFindAction` and supplies
it to the eighth complete-Page context. The real dispatcher reaches this helper before its database
order branch. Its actual module and catalog resolve the unrelated sorting action to null; no
success-returning stub, shortened handler or replacement result is introduced. Complete composable,
Page declarations, persistence binding, menu/header/reorder bodies and all original calls remain.

`entry-list-sorting.test.mjs` retains its original normalized control and adds a complete control
with explicit empty `general`, matching the tested nested input shape. The real normalizer uses
`source.general ?? fallback.general`: absent general reads the complete fallback, while explicit
partial general follows existing toolbar migration. Missing separator arrays normalize to empty.
Two independent assertions retain the existing `['saveAs']` versus `[]` behavior. The final oracle
still compares the whole normalized configuration and changes only the expected sorting field on
the matching control. No field is deleted or excluded from the full comparison.

`entry-columns-dialog.test.mjs` changes only the pagination count regular expression in its final
complete-markup group. Whitespace may vary around the same ordered shown/matched/total properties
and their exact page.rows.length/matches.length/draft.length values. The real component text is
still read unchanged; complete parsed markup, source slicing and all existing assertions remain.

## Static preservation and execution boundary

The original 4 sorting, 9 persistence and 7 dialog groups are retained. The 147 original assertion
source lines remain, with two added control assertions. Seventeen of the twenty complete test bodies
are exact; the three affected bodies contain only their described fixture correction. Stale ACK,
external updates, one-write/no-op, cleanup, full Page/root/reorder behavior and all complete source
extraction remain. Reversing the exact edited text reconstructed every file to its frozen Git bytes.
These are static preservation counts, not passing execution counts.

The repair agent runs only builtin text/hash and Git inspection, plus `git diff --check`. No product
test/check/build, Cargo, formatter, TypeScript/Svelte parser, renderer or UI is executed here.
Production, helpers, Page, shared references, settings defaults, theme tokens and TODO are unchanged.
The existing single product build is not repeated by this repair agent.

Documentation currency gate: this independent file records fixture ownership and the existing
configuration-shape pitfall. Root owns shared reference currency at integration. Runtime acceptance
and the affected continuation receipts remain the sole verifier's responsibility.
