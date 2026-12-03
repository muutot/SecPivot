# Group rearrangement publication accessor repair

This repair is scoped to the two raw-publication reads in
`src/routes/+page.svelte::reorderGroup` on baseline
`a820b8e26cdc11cc6abca45c20bd8643e8ae671b`.
It belongs to the frozen 240–244 batch; later duplicate, sort and subtree
expansion work is excluded from this acceptance.

## Retained failure

The original unified gate stopped in `npm run check` with
`Property 'state' does not exist on type 'VaultStore'` at page lines 3797
and 3817. Provenance and formatting had passed; the first product build and
the later gate stages had not run.

The immutable log remains at
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/group-transform-reorder-240-244-gate-20261203-v1/verify.log`.
Its SHA-256 is
`1b1aad730abf50bb08ba68d52ed330fa0ac1505d4460de8e12c5091492f4c2cd`.
The corresponding frozen source directory is the adjacent `source/`.
Neither the log nor that source is modified by this repair.

## Accessor and ownership contract

`src/lib/services/vault.ts` exposes `VaultStore.get(): VaultState | null`.
Its implementation returns `get(state)` from the module-private writable;
the public object exposes no `state` property. Both page reads now use
`vault.get()`.

The service-result comparison still uses raw publication identity. The page
separately captures its own Svelte root proxy for the post-`tick()` comparison.
Request generation, visible session and epoch, source admission, writability,
selected/browsed group and intervening-publication guards retain their original
conditions. The existing public accessor is sufficient; no service, type, IPC,
configuration or security contract is expanded.

## Unified continuation pending

The repair agent performs only source and diff review. Product checks, builds,
Cargo commands and formatters belong to the designated verifier. The verifier
should continue the affected frontend check, then execute the first build and
the unexecuted stages of the frozen batch. Preserve the initial failure as
separate evidence; do not call the original full gate green or run a second
full gate.

Existing frontend fixtures are unchanged. Adjust an accessor fixture only if
the actual affected frontend gate demonstrates that its seam is stale.
No TODO is checked and no test, runtime or rendered acceptance is claimed here.
