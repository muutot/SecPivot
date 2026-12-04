# Frozen entry-table fixture repair

Preparation only, 2026-12-04. The sole verifier owns affected execution and
formatting. This agent runs only builtin file, hash and Git/source inspection;
no product, TypeScript parser, transpiler, test, build, Cargo or formatter is
executed. No TODO is closed from this prepared repair.

## Sealed failure and exact sources

The original full gate is retained at
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-308-current-gate-20261204-v1/verify.log`.
Its complete 149767 bytes were read and rehashed, and all recorded failure and
summary sections were inspected. SHA-256 remains
`756ab529c0a2cfbbc33a6ada1f330f5c1d95b549a1b098e2e7e91f7e8c71da03`.
The original gate registered 1480 frontend cases, with 1478 passing and two
failing. The old table file failed during module registration, so its five
ordinary groups were not executed in that gate.

The complete sealed `freeze.json` was independently read and rehashed:
`bb2c96a5ac39f84687962768da23593e7a0b4d1d1ebb70333f7d72770933d371`.
Its Main baseline is `a3064f8d08722bf828c73faeaa841c71d6b9bca0`, tree
`b951c80e36d4760948214bfd4200fd46de27bad2`, with exact execution sources under
the same artifact directory's `formatted-source`.

Root assigns the isolated worktree basis
`8c0642a91933df4a8e78aabd4763fa782fe9f734`. Both complete original owned
fixtures are byte-identical to their sealed execution sources. The Root
EntryTable differs from the sealed formatted file in seven fully reviewed
formatting hunks (wrapping, trailing commas and optional parentheses). Inverting
the complete actual Git diff reconstructs the sealed full table byte for byte.
The accessible-label, focus/page, group-owner and manual-grid reset bodies are
identical; row-key and resize bodies differ only in those recorded formatting
changes. This commit imports no production source or unrelated Root/Main work.

## Accessibility fixture boundary

The actual `accessibleRowLabel` now accepts a complete entry `DisplayRow` and
reads its `entry`, optional occurrence `id` and public report metadata. The old
paging test passed the bare entry, causing `projectedText` to receive undefined
and fail while reading `title`. The fixture now passes the actual row returned
by its existing current-row search. Its title, group, selected and expired
assertion remains unchanged; `projectedText` is not made permissive.

The fixture selects the unique actual `accessibleGroups` variable declaration,
validates its `$derived.by` arrow initializer and exports the complete actual
function body. The getter calls that actual function rather than maintaining
a separate UUID-only group map. The original seven complete handler extraction
names/bodies and all stale-focus, paging, selection and action-control oracles
remain intact.

One independent regression supplies two real row occurrences of the same
synthetic entry under separate group labels and report metadata. It checks
separate occurrence-owned labels, selected/expired annotations, the actual
index-to-occurrence keyboard selection/context-menu callbacks, and disabled
screen-reader behavior. No production row handler or guard changes.

## Manual-grid effect boundary

Two current effects contain `void columnLayoutOwner`: the transient manual-grid
reset and the column-gesture teardown. The old substring selector therefore
matched two effects and failed its original uniqueness assertion at import.

The selector now requires a single arrow/block argument and a direct AST
assignment with identifier `manualGridCols`, exact assignment operator and null
right-hand side, in addition to the existing owner reference. It selects the
actual manual-grid reset, retaining the original unique-result assertion.
It never chooses an arbitrary first match. The complete `startColResize`, reset
and destroy bodies still flow unchanged through the original extraction and
all five original resize/clamp/cancel/save/stale-owner tests.

## Complete preservation and source identities

Inverting each complete actual fixture Git patch reconstructs its complete
original frozen file byte for byte. All eight original accessibility groups
and 54 original assertion lines remain in order; the prepared file has nine
groups. All five original table groups and 24 assertion lines remain in order.
Actual production table bytes are unchanged in the repair worktree.

SHA-256 identities before the sole verifier's formatting continuation:

| Object                                       | SHA-256                                                            |
| -------------------------------------------- | ------------------------------------------------------------------ |
| Frozen complete EntryTable                   | `cfc54b6261c68f375d771a73ebcb959af0b52d34f65ed3ceee0525617a3c9ec2` |
| Unchanged complete Root EntryTable           | `3f5a3763edfce179fb8b04ef1485bf14801b202f12c4bb2db2011903090464b1` |
| Original/reconstructed accessibility fixture | `4ca1ea50c4d3a3386f2e840db5c8e23d9676fe4f85e96b8cb78c2fbd354c42fd` |
| Prepared accessibility fixture               | `9a35d07420cf6e10831515325ed66a715da0c40f89fb23eeb3f4e8b999f557ed` |
| Original/reconstructed table fixture         | `d22091472a3414f5c223fd98e0292fb342f2b184e17f3ed11ce8d52b71be35d8` |
| Prepared table fixture                       | `403a8475da0a804acb81eee24075fb80c0a4cb18d470166b4e98081091e9f30a` |
| Complete actual accessibleGroups declaration | `0ce5a39aa7de22477228939d1f37ab8bec8e80ae38d90cef10fbfed32dc61078` |
| Complete actual manual-grid reset effect     | `be2ca2846b25b57b0f47852ea8fe342cd88e10d422fe2ad1ccb92dc887fc9538` |

The scope is only the two complete fixtures and this independent note. The
original RED log/freeze/archive stay untouched. The designated verifier runs
the complete affected nine plus five groups and the formatting continuation,
then continues previously unexecuted native stages. The passing product build
and unrelated passing frontend cases are not repeated for this fixture repair.
Later metadata/menu/Page/localization development is outside this sealed scope.

Documentation currency gate: no production route, contract, theme token,
markup, style metric or security invariant changes. This note records the
bounded harness correction and source identities. Root owns the final shared
maintenance-reference review and assembled acceptance record; no execution
success is claimed here. Integrate by `git cherry-pick -x`.
