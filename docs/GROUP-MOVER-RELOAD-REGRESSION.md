# Real staged-reload mover regression

This separate test integration follows production source repair
`5572b80eb91e856e7f217b31bfa6e8684dc55103`, based on frozen
`a820b8e26cdc11cc6abca45c20bd8643e8ae671b`.
It retains the exact complete verifier file
`src-tauri/src/vault/file_reload/tests.rs` with SHA-256
`eba688e0319f07dd67e18da3a65b486343787ed6007e16b60a58dc4c9c6d892e`.
The immutable source is the same path under
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/group-transform-reorder-240-244-affected-20261203-v2/source`.

The only source diff is the existing 53-line test
`group_mover_snapshot_refusal_restores_the_real_staged_reload_candidate`.
It executes real disposable encrypted KDBX external staging, actual mover
and snapshot refusal, complete rollback comparisons and application of the
same retained reload token. Both no-op and effective cases remain unchanged.
The original native FAIL and repair contract are documented in
GROUP-MOVER-RELOAD-ROLLBACK-REPAIR.md; no assertion is weakened or replaced.

The frozen verifier already has this test and should apply only the separate
production repair. Root integration, which lacked this new regression, should
cherry-pick this exact test commit with `-x`. No production source is changed
here. Test evidence remains with the sole verifier; the repair agent runs no
Cargo, build, product/UI check or formatter, and no TODO or acceptance is claimed.

The documentation currency gate needs no additional skill/reference change:
the preceding production commit already documents this exact rollback
contract, regression path and delegated acceptance boundary.
