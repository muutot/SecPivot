# Entry batch 274–286 legacy fixture repair

Status: static repair preparation, 2026-12-04. Product and formatting acceptance
remain assigned to the sole verification agent. This document does not turn the
original RED receipt into a passing full verification.

## Original evidence and scope

- Original gate Git baseline: `2671685d13f9aebdfef452c07196d085c7fb9a11`.
- Repair parent: `451d887303867cc5a6efa9994149615e0d5713d9`.
- Original gate: `B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-274-286-gate-20261204-v1/verify.log`.
- Original log SHA256: `249ba4ccc2c0f5c98c701328ed85149a12ca92054fd03453a04c18a4212003e6`.
- Original failure index: `B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-274-286-first-failure-index-20261204-v1.json`.
- Failure-index SHA256: `1be4297a0429198140a694132f165a5e3f81ebbdf9c7372e454fe4f03a555ed1`.

The original execution used the immutable `gate/source` snapshot, including its
freeze-recorded source changes; the Git baseline alone does not identify all
frozen production bytes. The original frontend gate records 1,449 invocations,
1,413 passing and 36 failing.
Its build, type and formatting stages passed. Their receipts remain original;
this repair agent performed no build or product execution. The original log hash
was checked before writing this record and matched the retained receipt.

The owned repair consists of the nine existing frontend fixtures below and this
independent document. The new 274–286 fixtures, native command/expiry fixtures,
service-refresh fixture and UI artifacts remain verifier-owned. Production Page
filter-generation changes are already in the repair parent and are not part of
this commit. TODO and shared skill/reference files remain primary-agent owned.

## Exact fixture changes

| Fixture                                | Repair                                                                                                                                                                                        | Retained coverage                                                                                                                                   |
| -------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `autotype-advanced.test.mjs`           | Locate the fixed `entry-autotype-menu` parent, assert its presence, then find its direct `autotype-advanced` child.                                                                           | Existing visibility, ten-child count, replay and HOTP availability assertions.                                                                      |
| `entry-batch-257-273-page.test.mjs`    | Supply inactive expiry/report views and the filter owner; expose `entryParentNavigationContext` through the existing native previous-parent context or actual browser navigation helper.      | Complete extracted navigation, sorting, reorder, move, export and mutation bodies and all source/selection/lifecycle assertions.                    |
| `entry-batch-page.test.mjs`            | Identify the complete current `$effect` containing the tag-retirement condition instead of matching its obsolete one-line spelling; supply inactive expiry/report views and the filter owner. | The whole selected production effect, whole function bodies, current tag-ID getter and all original tag/quick-edit assertions.                      |
| `group-batch-page.test.mjs`            | Supply inactive expiry/report views and the filter owner to current advanced-range callbacks.                                                                                                 | Complete group Find/Open, draft and range bodies plus captured invocation, source, lifecycle and focus assertions.                                  |
| `group-move-page.test.mjs`             | Supply inactive expiry/report views and the filter owner to the complete move callback.                                                                                                       | Original success, readonly, stale-view, existing selection and delayed reveal assertions; original error catch remains unchanged.                   |
| `menu-items.test.mjs`                  | Flatten only the fixed Copy Values and Auto-Type parents by one level for existing leaf lookups.                                                                                              | Original desktop/empty-field disabled checks and English-label assertions; unrelated menu structures are unchanged.                                 |
| `native-advanced-search-page.test.mjs` | Supply inactive expiry/report views and the filter owner to actual advanced-range callbacks.                                                                                                  | Current full controller/composable/range/subtree extraction and all original native admission and filtering assertions.                             |
| `search-profiles.test.mjs`             | Supply inactive expiry/report views and the filter owner; enumerate only exact `search-profile-menu:` parents.                                                                                | Existing named-parent order, four leaf identities, separator, disabled-state, scope, retirement and persistence assertions.                         |
| `subgroup-browsing.test.mjs`           | Supply inactive expiry/report views and the filter owner to the complete Page filter initialization; supply the filter owner to the real toolbar dispatcher.                                  | Existing reactive `sortedEntries` getter, both complete selection effects, whole action dispatcher and every browsing/selection/settings assertion. |

The subgroup RED reports `sortedEntries is not defined`. Direct static comparison
shows that the original frozen fixture already has the getter returning
`filter.filteredEntries`; it is preserved byte-for-byte. The actual Page filter
initialization now reads report and expiry state through `expiryEntryIds` before
ordinary filtering. The inactive null contexts satisfy those current dependencies
without replacing the getter or returning successful synthetic rows. Runtime
confirmation of the repaired failure remains pending; this static inspection does
not claim that the getter itself was absent or that the full runtime cause was
reproduced.

## Preservation and inverse-patch evidence

A read-only file/Git audit compared all nine original frozen snapshot files with
the frozen Git baseline and the repair-parent blobs. Every file matched after
normalizing CRLF to LF; the repaired working files themselves use LF.

For each file, the audit consumed the actual current Git diff in reverse, checked
every context and added line against the repaired file, reconstructed the entire
original file in memory, and compared it byte-for-byte with the original Git blob.
All nine comparisons passed. The hashes below identify complete original and
repaired file contents, including unchanged assertions and extraction code.

| File                                         | Original SHA256                                                    | Repaired SHA256                                                    |
| -------------------------------------------- | ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| `tests/autotype-advanced.test.mjs`           | `fa81f758b7339b0182fb9df8c3fab262f6b7b07c11b0675d7dd20ff54edc2ced` | `0259db5cf2f0dfdaef61bd1e3d48786c2b6840375802a5500b5b079d67e023b8` |
| `tests/entry-batch-257-273-page.test.mjs`    | `da62cb3206cbdbd8c8ad17be8c5dde652fc19e368b74cd789c2393f0395d980e` | `0153b6170cf948181c0c00f2606ec886ccdb50cee073832a122fe8f222d32a1d` |
| `tests/entry-batch-page.test.mjs`            | `2e8651f684ab3c6fbf4100bcbab09a30d2cb3f57d04cc37da55258c2861eaebe` | `db39a20e6c59d7d8d067d37edcc953fb2f76dcc535ed906781b23c2e3e4a11d1` |
| `tests/group-batch-page.test.mjs`            | `5b6b31d7facedd6774131a69dd02221f2f66597343a7b16e11e194861351a315` | `663b13c0ab4289a14e7fd1e1497d3416ca06c69282f810faed1f237a775be009` |
| `tests/group-move-page.test.mjs`             | `f50e5ecc0a713488746e604aaae2f21dc1dec9e33e4d9271f955f3187e1cb1a9` | `0f7112861fab207018466f7112ff052af2b93ab1c5f6bfe35bb5f866eff84d10` |
| `tests/menu-items.test.mjs`                  | `83477779425581a3a13c45aeece1525931c7ad328d730179ac72deb69330ef60` | `f2d6fe05804f8ac13f89711a34adea73f421aae164434473648820b1680cfa46` |
| `tests/native-advanced-search-page.test.mjs` | `49243e633cb8fb725c4fc77280adc0583ccd1fa310b608b05397acddcbd49a9e` | `caafd392a54bc62fa3a8884155c54b7520cc1d07830f1be4b9bf8e767b22503f` |
| `tests/search-profiles.test.mjs`             | `919111e834a9858355e275a4fe781b9a713417b01dd0c5d6b4422acfc578b72a` | `d1a4877f3f9f5cd42f316519cb215e233b0c879ea958dc363d929209d9a6b3be` |
| `tests/subgroup-browsing.test.mjs`           | `c4452a785b6a7650850359c9b942199123008e85ed94f358b9de64d6d39fcc49` | `810a99fa9d65bb469d7f1ce90126be451681553e390985a32d864b17a0128d97` |

The audit also compared the ordered original assertion-source lines and all
`test`/`it`/`describe` declaration lines:

- All 406 original assertion lines are present unchanged and in order.
- The only added assertion is the Auto-Type parent-presence assertion, producing
  407 assertion lines.
- All 75 declaration lines are unchanged. These are static source counts, not
  executed case or parameter-vector counts.
- No existing assertion or extracted production body was deleted or abbreviated.
  The only extraction change selects the complete current tag-retirement effect.
- `git diff --check` passed for the nine-file repair before this document was
  added; `git diff --cached --check` also passed for all ten staged files.

The static audit used only file reads, SHA256, Git reads and in-memory inverse
patch reconstruction. It imported no product code, transpiler, formatter, test
module or renderer and invoked no npm/Cargo command. No real vault, credential,
provider, OS input or shared clipboard was accessed.

## Integration and documentation gate

Integrate the independent repair commit with `git cherry-pick -x <full hash>`.
The sole verifier then runs the affected checks against the assembled frozen
274–286 source plus reviewed repairs, preserves the original RED log, and records
its separate continuation. Reuse the original passing production build only under
the verifier's supporting-source comparison; this document grants no acceptance
for later development or changed production sources.

Documentation currency gate: the staged change restores test contexts and menu
lookups to interfaces already documented by the relevant feature records. It
changes no production route, command, schema, theme token, security contract or
workflow rule. This independent repair record supplies the exact failure and
preservation evidence; no shared `SKILL.md` or reference edit is needed for this
test-only commit. No TODO is checked.
