# Frozen group batch native fixture repair (unverified)

Frozen `ec0643cf10038bb9c6b9e222463725e5f451c7bd` acceptance source includes
the complete `src-tauri/src/vault/group_batch_245_256_tests.rs` fixture and its
registration at the end of `entry_duplication_tests.rs`. These acceptance bytes
were additional to the Git baseline. The original fixture SHA-256 is
`9ed383c19d3d821d5551fceb09d41665ad54213fe4f2a48386a92070d664595c`.

Both native-test and lint continuations reported E0716 at line 288: chaining
`db.group_mut(source).unwrap().add_group()` drops the temporary parent handle
while the child handle still borrows it. The repair binds that parent handle
before `add_group`, retaining it through child naming and UUID collection.
Only this loop changes; every test, complete production call and assertion from
the frozen fixture is retained. The original registration is copied unchanged.

Preserve `group-batch-245-256-gate-20261203-v1/unexecuted-test-rust.log`, SHA-256
`17016332a69335736064d05d544c03e5a5f30908585c09ffd228f2d13ed94793`, and
`unexecuted-lint-rust.log`, SHA-256
`490a03aaf47a8a6aa97f7d775c990445317232b8bbd75b4d839dc7ff386dc8af`.
The complete repaired add-file is portable to Root. A verifier already retaining
the frozen fixture needs only the two-line loop correction.

No production implementation changes. No product tests, checks, builds or
formatters ran on this repair agent. Static source comparison does not establish
native or lint acceptance; the sole verifier owns the affected continuation.
No TODO is checked.
