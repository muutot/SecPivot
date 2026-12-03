# Frozen group batch frontend fixture repair (unverified)

The frozen source is `ec0643cf10038bb9c6b9e222463725e5f451c7bd`, tree
`508dd1ba93094a80ca06014163c61d92d72dd24d`. Its original frontend continuation
retains 22 old fixture failures across four files, separate from the actual
subtree service ABA failure repaired in `GROUP-SUBTREE-ACTIVITY-REPAIR.md`.
Preserve `group-batch-245-256-gate-20261203-v1/unexecuted-test-frontend.log`,
SHA-256 `a0d3545a146db7d5c9f110667b163e65866e0542dd06b0c361813d8a1b8282ef`.

- `escape-action.test.mjs`: six failing cases lacked `groupDuplicationDraft`
  in the complete current Page command-surface predicate. The synthetic surface
  catalog now includes it; the existing refusal loop also exercises it.
- `menu-keyboard.test.mjs`: one failing case lacked the same draft. Its context
  and existing independent Save-refusal loop now include that surface.
- `group-menu-ownership.test.mjs`: twelve failing cases lacked new expansion,
  search and sort dependencies in complete current component bodies. The harness
  imports the actual expansion/search helpers, extracts the complete current
  helper functions and derived initializers, and supplies the added optional
  callback props and root expansion lifetime state. Root reorder/expansion
  contexts remain stable until root identity changes; root search context also
  follows raw profile-array, locale and native-capability changes. All original
  ownership, readonly, source, hold, fixed-leaf and nested-action assertions remain.
- `search-profiles.test.mjs`: three failing cases lacked the synthetic vault's
  `root.uuid`, required by current root-selection normalization. The vault fixture
  now includes that root without changing extracted Page bodies or assertions.

Every original test and assertion is retained. The frozen group-menu fixture's
existing multiline nested-leaf control is also retained. No production body is
replaced, truncated or bypassed, and no production source changes in this commit.
The separate strict subtree offer/ABA refusal oracle remains unchanged.

No product tests, checks, builds or formatters ran on this repair agent. Static
diff review does not establish frontend or runtime acceptance. The sole verifier
owns matching-source affected continuation; the original failed full gate,
frontend failure and previously completed build remain separate evidence.
No TODO is checked.
