# Group mover staged-reload rollback repair

This independent production correction starts from frozen baseline
`a820b8e26cdc11cc6abca45c20bd8643e8ae671b` and changes only
`src-tauri/src/vault/entries.rs::move_group`, plus matching documentation.
It applies to the mover used by frozen 240–244 rearrangement. Later features
that reuse the mover require explicit dependency propagation; they are excluded
from this frozen acceptance.

## Retained actual failure

The sole verifier's native stage finished with 1499 passed, one failed and
three ignored tests. The exact failure was
`vault::file_reload::tests::group_mover_snapshot_refusal_restores_the_real_staged_reload_candidate`:
`effective=true: refused mover lost the staged external candidate`.
The immutable affected-v2 `remaining-v1/test-rust.log` SHA-256 is
`9d007e18f77fcea12beada1b118acdbf7ab68e775c57a782f6c7ed8d4b052509`.

The frozen regression lives in `src-tauri/src/vault/file_reload/tests.rs`;
that complete frozen file SHA-256 is
`eba688e0319f07dd67e18da3a65b486343787ed6007e16b60a58dc4c9c6d892e`.
It creates disposable encrypted KDBX, stages an actual external reload,
retains the real token and candidate, then takes the session path to force
the actual snapshot method to refuse. Both boundary no-op and effective
movement retain full database/revision/dirty/modified/cache assertions.
Restoring the path must allow the same actual staged token to apply and expose
the external candidate. No mover, snapshot or reload body is stubbed.
The verifier already owns this exact regression; its independent integration
test commit is separate from this production correction.

## Owned rollback contract

`mark_dirty` clears `pending_file_reload`. The effective mover previously
saved database, dirty/revision/modifiedAt and cached snapshot but not the
owned staged candidate, so a snapshot refusal lost an otherwise valid reload.
The mover now takes that real object before `mark_dirty`, then restores it
in the existing refusal branch with the other saved fields. This uses the
same ownership pattern as the existing complete candidate publisher.

An effective successful publication still discards the old reload candidate.
The unchanged boundary no-op returns before the candidate ownership is taken.
Validation, subtree movement/order/location metadata, writability and other
existing rollback guards remain intact. No credential, user-file, DTO/IPC,
configuration or automatic save behavior is added or expanded.

The repair agent performs static source/diff review and Git commits only.
The sole verifier owns affected native continuation; no Cargo, product/build,
UI or formatter runs here. Original failure/source evidence stays immutable.
No TODO or repaired acceptance is claimed before that continuation passes.
