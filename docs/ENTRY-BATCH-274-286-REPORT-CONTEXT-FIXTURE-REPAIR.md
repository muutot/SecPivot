# Legacy grouped-menu report context repair

Source preparation dated 2026-12-04. Formatting and affected runtime acceptance
remain with the sole verifier. No product script, test, build, compiler,
formatter, transpiler, Svelte/TypeScript parser or renderer ran in this repair.
Only static file/Git/hash and complete source-body comparisons were performed.

## Retained failures

The first frozen 287-307 gate stopped at the legacy expiry-effect import
assertion. Its original RED log SHA-256 remains
`5900323a093451f488278cee546500999f0c9259479de8850a9944b2a1315eaa`.
The independent selector repair is source commit
`2f09dff8ee77a98a98b833aba27a99cc55d454cb`, applied by the verifier before the
next affected run; its document and exact-one assertion remain intact.

That affected run executed the 14 original legacy Page groups: 12 passed and
two grouped-menu groups failed with `ReferenceError: entryReportViewCurrent` in
the complete actual `openEntryMenu` body. Those are retained RED results, not
passing acceptance. The immutable affected log is
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-287-307-page-affected-20261204-v1/page.log`.
Its independently checked raw SHA-256 is
`0c7d03afc9b09ffc864a6d9962f6f2b48746d08a1fc1f6627776bcd9ae79ec06`.

## Complete dependency binding

The legacy fixture already uniquely extracts the actual complete
`entryReportViewCurrent` derived initializer and exports it as
`c.exports.entryReportViewCurrent()`. The fixture now installs a live VM-context
getter invoking that existing expression after `runInNewContext`. It therefore
uses the production report/source/filter guard, including the already extracted
complete `expirySourceCurrent` and existing raw vault/root/view/epoch/revision,
reload/close/disposal dependencies.

The existing tests' explicit false assignments can suppress report-current
status. A true assignment only enables evaluation of the actual derived guard;
it cannot make an invalid/null report current or bypass production admission.
This preserves every original stale-control assertion while providing the
correct ordinary null-report result. No constant true/current bypass is used.

The complete frozen and latest `openEntryMenu` bodies were reviewed before
editing. Their added dependency inventory is:

| Dependency                                                               | Binding and reachability                                                                                                              |
| ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------- |
| entryReportViewCurrent                                                   | Live getter invokes existing complete actual derived expression; null ordinary report evaluates false                                 |
| entryReportView and source/filter metadata                               | Existing null ordinary report, actual extracted source guard and original complete synthetic raw/view/epoch/revision context retained |
| similarPasswordOccurrences                                               | Explicit null ordinary context; latest function reads it even with no report                                                          |
| entryMenuOccurrenceGeneration                                            | Explicit zero initial generation; latest actual function owns increment/capture                                                       |
| duplicatePasswordGroupIds                                                | Reached only for an admitted duplicates report; ordinary null report supplies no duplicate plan                                       |
| similarPasswordGroupIds, displayRows and similar generation/owner guards | Reached only behind an admitted similar report plus occurrence ID/context; ordinary null occurrence supplies no similar plan          |
| expirySourceCurrent, pending/error report checks                         | Existing complete production guard retained in conditional captured report-plan closures                                              |

The original grouped-menu tests exercise ordinary Copy/Auto-Type admission and
keep `entryReportView` null. They do not claim duplicate/similar report-group
selection or occurrence-rendering acceptance. Complete new report-plan branches
remain in the actual extracted function and dispatcher; they are neither sliced
away nor replaced with permissive helper stubs.

## Static preservation

The repair parent is `2f09dff8ee77a98a98b833aba27a99cc55d454cb`. Inverting the
actual Git patch reconstructs its complete original fixture exactly after LF
normalization. Original/inverse SHA-256:
`ce6e3f69583e7778bd8dcc656401b8b2cc3bacbaeb799d5a608423cf9531e99a`.
Prepared fixture SHA-256:
`de2bd44820a37519f4d7c3aa61f8378389043f5d1fc8de147c927e21c41ce72a`.

The entire original production function/derived/effect/callback extraction prefix
is byte-identical, including the prior selector repair. The complete original
helper/test suffix starting at `retire` is also byte-identical. All 14 original
test groups and 59 assertion lines remain in order, and the full original
fixture is reconstructed by removing only the context additions. These are
static preservation counts, not new passing test executions.

Complete frozen `openEntryMenu` LF SHA-256:
`174522d2da26c5a0d27c5a354f85a44a7ffd52ebb6475dc8b6c20a8e7a38080b`.
Latest reviewed source is Root `8fc552d6d54ccc648d094ab9c8a480560d265179`, with
complete Page LF SHA-256
`1cd69441018cc465e7c0d8d1d8deb3605ed32295c89cb5fbb93c8092e8241d29`
and complete `openEntryMenu` LF SHA-256
`bf09093933f78b183e50abc5aad23847518e7db04dce57a643e339263349779b`.
No source snapshot, production file, dependency, vault, provider, shared
clipboard or native input was changed or used.

## Currency and handoff

This logical commit changes only the legacy fixture context and this independent
document. No production contract, security invariant, layout, schema, shared
reference or TODO changes. The document records the bounded ordinary context
and retained failures; Root owns shared final documentation currency review.
No TODO is checked.

Integrate the full repair commit using `git cherry-pick -x`. The sole verifier
owns formatting, the same import/extraction constraints and the two failed
grouped-menu groups' affected continuation. Preserve both original RED logs and
record the new result separately; this repair performs no product rerun.
