# Entry-input custom-icon history fixture repair (prepared)

The native final composition at `6a1bb3269da53cb9dac3170c21b0b3524a965690`
completed 1584 main Rust tests, with two failures and four ignored tests. All
eleven RPC ownership tests and all 27 custom-icon command tests passed. The
original main Rust failure log remains
`.workbuddy/todo-verification/entry-icons-rpc-gate-20261204-v1/native-final-continuation.log`,
SHA-256 `58e8793d0fa0e89784b98b588b674cbd0086daf6d784555f5c00a08d52d5ab29`.

Direct evidence from the locked KeePass implementation identifies two fixture
expectation errors. `History::add_entry` in `db/types/history.rs` inserts at
index zero. `EntryTrack::drop` in `db/types/entry.rs` uses that complete method;
`EntryRef::historical` indexes the stored owner path without reversing it.
After omission/title change, custom replacement, builtin selection and reset,
the four prior icons are therefore builtin 68, second custom, first custom,
first custom, in newest-first order. The former index-two expectation for the
second custom icon was incorrect.

The repaired test retains both legacy and modern full editor routes and the
existing four-version/current-icon/catalog assertions. It captures the complete
database before each of the four submissions and compares every final prior
version against those captured entries in reverse submission order, including
complete content, timestamps, raw builtin fallback and parent. Explicit icon
checks identify every slot, including both first-custom versions, and index four
must be absent. No snapshot is dropped and no test uses an unordered search.

`Entry::with_id` initializes `history` as `Some(History::default())`.
`GroupMut::add_entry_with_id` uses that constructor. The complete create,
single-add and batch-add product paths use those fresh entries without an edit
tracking backup. The XML `db_to_xml` path preserves `Some(empty)` and
`xml_to_db_handle` restores that empty container. The former `history.is_none()`
check confused optional storage representation with zero prior versions.

Creation/import checks now require the actual present container to be empty,
historical index zero to be absent, the chosen custom icon to remain exact and
the raw builtin fallback to remain absent, both before and after KDBX reopen.
The original entry count and single-publication revision checks remain.

All five original complete native test declarations and route loops remain.
Only the owned fixture and this focused document change; no product, dependency,
theme or TODO changes. This agent performed source/Git/diff review only and ran
no Rust/product/test/formatter tools. Root links this repair in the shared
maintenance reference and integrates the complete English gitmoji commit with
cherry-pick -x. The sole verifier preserves the original RED and continues only
the affected native closure plus previously unexecuted ACL/lint stages.
