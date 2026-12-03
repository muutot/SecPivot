# Entry filter generation repair

## Retained failure and source

The sole 274–286 gate on 2026-12-04 reported three production failures after
executing complete Page functions and real markup callbacks. An old
`captureExpiryFindTarget()` remained current after search input A→B→A, GroupTree
A→B→A, and applying an advanced profile then clearing back to the captured
filter values. Actual mounted-component search input reproduced the same issue.

Original evidence remains in
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-274-286-gate-20261204-v1`:

- `freeze.json` SHA-256:
  `59e80a87dd6873b2c50ffe6ad17ad6fcd88ca1df21f457ca24b4c6b182aeb8d4`.
- Original `verify.log` SHA-256:
  `249ba4ccc2c0f5c98c701328ed85149a12ca92054fd03453a04c18a4212003e6`.
- Fixed failure index:
  `entry-batch-274-286-first-failure-index-20261204-v1.json` in the archive's
  parent directory.
- New Page fixture original tests at lines 672, 686 and 698 retain the input,
  tree and advanced-plus-clear refusal assertions.

This independent production repair starts from
`194fb3dab61ba9a80adb88aa43e135d83a2d0e85`. Later duplicate-report Page support
is present in that development baseline and remains outside the frozen gate.
The verifier owns acceptance fixture compatibility and affected continuation;
the repair agent does not edit its new five-file fixture family.

## Independent owner

Page now owns `entryFilterOwner = $state.raw<object>({})`. Each accepted filter
transition assigns a fresh object. Capturing an expiry/report target stores
that raw object in the existing closure; `filterCurrent` requires its exact
identity before performing every existing query, advanced, tag, browse, selected
group, expiry and report-owner comparison.

The raw owner crosses no menu proxy or serialization boundary. Fresh object
identity cannot return through value ABA or numeric-counter overflow. Assignment
does not read the owner inside an effect, so invalidation does not create a
reactive self-dependency. Captured targets retain only one small owner and no
chain of previous views. Focus generations and tree reveal request generations
remain independent.

Invalidation covers these existing Page boundaries:

- Every actual toolbar search input, including a same-value input event, and
  the existing type-to-search seed path.
- Every GroupTree selection gesture, including returning to the same group.
- Accepted advanced/profile application and clear actions, dialog clear,
  toolbar clear and shortcut clear; opening a dialog alone changes no filter.
- Accepted tag, expiry, metadata-report and duplicate-report entry actions.
- Report exit through column sorting, database-order toggle or accepted
  rearrangement confirmation; existing sorting and mutation behavior remains.
- Parent navigation, group-copy/group-move browsing completion, selection
  following and deletion/maintenance removal of selected or browsed groups.
- Session close/switch, disposal and existing stale tag/expiry/report cleanup.
- The existing View action that changes descendant-entry browsing.

Rejected commands leave the owner unchanged. Existing search/selection cleanup,
source and session guards, cancellation, report result ownership, focus and
reveal callbacks retain their original bodies. The only target predicate
addition is the independent owner comparison. Applying a new report creates
its normal new report owner after retirement; its current/result guard continues
to use the existing source and report identity.

## Integration and pending verification

The additional dependency for extracted complete-function fixtures is
`entryFilterOwner`, initialized to any distinct object. Their real callback
bodies must retain owner replacement; fixtures must not shorten production
functions or replace the original refusal assertions. The designated verifier
owns the new acceptance files, and separate old fixture compatibility repairs
follow this production commit.

The theme-token gate preserves every Page style byte, component primitive,
layout metric, token and user-facing label. Markup edits add only owner
replacement inside existing callbacks. This is static source evidence; actual
rendered/runtime continuation remains with the sole verifier.

Only static source/diff/whitespace inspection ran here. No product test, build,
check, formatter or Cargo command ran. The primary agent integrates the commit
with `cherry-pick -x` and owns matching shared-reference currency updates.
The original full gate remains RED, and no TODO is checked. No real vault,
credential, shared clipboard or OS input was accessed.

Static reconstruction removes the owner declaration, 32 owner replacements,
capture comparison and only their associated conditional braces; every original
Page byte is recovered. Baseline SHA-256 is
`fe3da76a2aba5800ee0a3b69e8ac4e70a266e9144fa485d9f97516580c827016`;
repaired Page is 263,197 bytes, SHA-256
`59392cbbb64feb955e5fd2601c01ae0920bb85ff5870ff489ba68f7330a828c1`.
The ignored `.workbuddy/entry-filter-generation-repair-20261204-v1.patch` has
SHA-256 `46cde7829f2c4269a831d59d0a369859d85ae1580581d4a5be2ca697aee978e9`.
Its static preparation helper and matching receipt retain this reconstruction.
