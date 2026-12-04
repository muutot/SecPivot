# Frozen entry icons and RPC fixture repair

This independent fixture repair is based exactly on formatter commit
`2d3c5e3ba079e0fa33f6614daa714f21fa8976c1`, after frozen Main
`add397a369564e9ce3a77e896beef2fc4f9da745`. Product source and later template
inheritance development are excluded. Only three frontend fixtures and this
document change.

## Immutable original failure

The sole full verify retained passing check and one product build before
the frontend stage reported 1,658 cases, 1,655 passing and three failures.
The frozen formatted source contains 1,417 blobs and has SHA-256
`d73dae1ddb368e38b6e3e347456acd6646d5b1344daa5004fb38bf4d88b0ef91`.
The original gate remains under
`.workbuddy/todo-verification/entry-icons-rpc-gate-20261204-v1/` in the B-drive
repository. Its `verify.log` SHA-256 was directly checked as
`f72cc0017575b6fb9a1df5a6caaa7cd5a098567703de6f59d6481139ddadc6e4`.

The original three failures remain recorded:

- The custom-icon editor fixture stopped during its top-level import.
  Node 24 strip-only loading rejected the actual `VisiblePasswordCache`
  TypeScript parameter-property constructor in `password-hiding.ts`.
  None of that fixture's seven declared test groups ran in the original
  frontend stage; its file-level failure is not seven executed failures.
- The toolbar visibility fixture line 371 retained the old positional
  expectation that Show Toolbar immediately follows Show Details. The
  approved View order places Show Toolbar immediately before Show Details,
  with Details Position following Show Details.
- The View layout fixture line 200 expected an absent separator property
  for descending sorting. Direct source inspection confirms the failure is
  `separatorBefore`, not `disabled`: the complete direction map explicitly
  emits `direction === "asc"`, producing false for descending.

## Prepared corrections

The custom-icon fixture evaluates the complete actual password-hiding
module through TypeScript's existing CommonJS transpile boundary, preserving
all classes, functions and source bodies. Its type-only imports disappear;
an unexpected runtime import still refuses. The entire production editor
script, effects, lifecycle, source capture, submit/runSave and existing seven
tests remain unchanged. One additional group requires all five actual
exports and exercises the actual parameter-property constructor's callback
through `VisiblePasswordCache.clear`.

The toolbar fixture retains its strict object identity and complete leaf
capability/checked/default/path assertions, changing only the reviewed
adjacent index from `detailIndex + 1` to `detailIndex - 1`. The separate View
layout fixture retains exact full menu ordering and separators.

The sorting separator assertion remains strict: ascending is true,
descending is false and column leaves omit the property. No truthiness
normalization, disabled assertion or production map is changed. All other
original View runtime/AST state expressions, ancestry, CSS hash and complete
component assertions remain.

## Handoff and documentation currency

These are preparation facts, not execution acceptance. The repair agent
performed source/Git inspection and `git diff --check` only, without running
fixtures, a parser/compiler, formatter, build, Cargo or UI. Root integrates
the complete English gitmoji commit with `git cherry-pick -x`; the sole
verifier owns formatting and affected or previously unexecuted continuation
for the three files. Successful frontend groups and the single product
build retain their original source-bound evidence.

No product contract, theme token, layout implementation or stable skill
routing changes. This document records the fixture boundaries and exact
original source/failure identities. Root owns shared acceptance/reference
links; no TODO is checked by this repair.
