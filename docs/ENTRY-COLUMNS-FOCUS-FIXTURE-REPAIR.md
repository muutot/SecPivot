# Configure Columns focus continuation fixture (prepared, unverified)

This fixture-only unit starts from the sole verifier's exact formatted commit
`644f5bd0e3137202b3a04e728f1f3465f8a0c3ee`. The original
`tests/entry-columns-short-height.test.mjs` SHA-256 is
`5797568e5c947aebaa33a4ecb61a31a324542ba60c2afb2c4bd7a336fe4d80dc`, matching
the verifier's `focus-continuation-v1/final-source` file byte for byte.

The original affected execution passed Svelte checks and 14 of 15 component
groups. The first new short-height group failed at line 206. Its original diff
reported an empty actual focus array against the expected preferred-control
observation; the later exception rendering showed the now-populated array.
This is an asynchronous fixture ordering failure. The observations are host
arrays populated with host objects, so cross-realm canonicalization would not
resolve the missing completion wait.

The fixture previously released and awaited its host tick promise, while the
complete production `moveColumn` started `focusMovedColumn` with a void call.
The VM async function's continuation could finish after the test's focus
assertion. Direct focus groups already awaited their complete returned promise.

The fixture now retains the complete task returned by the original production
focus function when the production move caller starts it. `resume` releases the
same tick and also awaits those actual tasks. The wrapper only records and
returns the original promise; the complete production body, captured arguments,
guards and return/rejection behavior remain authoritative. There is no sleep,
guessed microtask count, expected-value change or observation projection.
All original test bodies and assertions remain except for this shared fixture
completion wait. Product source, normal component fixtures and shared references
do not change.

Original evidence stays under
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/columns-sorting-view-gate-20261204-v1/focus-continuation-v1/`:

- Final frozen-source identity SHA-256:
  `631cf6c1d05a0ba85e79692e13578e49b81141d9f7827fd054077c58c9617ce7`.
- `focus-frontend-continuation.log` SHA-256:
  `59510a1e400d3754d1178328d64641d957a658928e652f1c15330a35d5b81bf3`.

Only original evidence reading, owned source/diff inspection and
`git diff --check` are performed here. No parser/compiler, product test,
formatter, build, browser or application execution occurs in this development
unit. Root integrates the complete commit with `git cherry-pick -x`; the sole
verifier owns the affected continuation and retains the original RED. No TODO
is closed, and the prepared fix is not executed acceptance.

Documentation currency gate: no product/command/setting/ownership/theme/layout
contract changes. Existing skill and references remain accurate; this document
records the local fixture wait and its evidence limits.
