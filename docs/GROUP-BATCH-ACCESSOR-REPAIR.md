# Later group publication accessor repair

This separate repair starts from development baseline
`4bd15b348a209bb02ad6bfe8801854f149f994b2` and retains the frozen
240–244 accessor repair as an explicit dependency. It changes exactly five
reads in `src/routes/+page.svelte`, covering later group duplication, sorting
and subtree expansion. It adds no acceptance to the frozen 240–244 batch.

## Source and dependency identities

The first repair's source commit is
`c0154d2aa804b0fec54e475ecb814402a2f5871e`, originally based on
`a820b8e26cdc11cc6abca45c20bd8643e8ae671b`.
It was applied to the later baseline with `git cherry-pick -x`, producing
dependency commit `3603c2ca0357cc8f1da139516c402e761cb49182`.
The later repair's parent is that dependency commit. Integrate both source
repairs with `git cherry-pick -x`; preserve their separate scope identities.

The original frozen-batch failure and its immutable log hash remain in
GROUP-REARRANGE-ACCESSOR-REPAIR.md. The later five reads were found by static
source review; no later product gate failure is claimed or manufactured.

## Five owned reads

- `confirmGroupDuplication`: the result publication capture and the post-tick
  comparison use `vault.get()`. The page captures its own root proxy and keeps
  publication, newer-selection, request, busy-operation, session, epoch,
  writability and disposal conditions intact.
- `sortGroups`: the result publication comparison uses `vault.get()`.
  Source/revision, request, busy-operation, session, epoch, reload, close and
  disposal guards retain their original conditions.
- `expandGroupSubtree`: the immediate and post-tick raw publication
  comparisons use `vault.get()`. The operation still returns the page's own
  current Svelte root proxy only after the existing source/revision, request,
  session, epoch, busy, reload, close, modal and disposal guards admit it.

The actual `VaultStore` exposes `get(): VaultState | null`, implemented as
`get(state)` over a module-private writable. It exposes no `state` property.
No service implementation, type, DTO, IPC, preference, schema, native mutation,
markup or CSS changes are required for these five corrections.

## Unified verification pending

The repair agent performs source/diff review and Git commits only. Product
checks, builds, Cargo commands and formatters remain delegated to the sole
verifier after the related later features are assembled. Frozen 240–244
continuation stays separate; preserve existing successful evidence only when
its supporting source bytes match.

Existing tests and fixtures are unchanged. Any fixture adjustment requires an
actual affected frontend gate failure first. No TODO is checked and no test,
runtime, platform, persistence or rendered acceptance is claimed here.
