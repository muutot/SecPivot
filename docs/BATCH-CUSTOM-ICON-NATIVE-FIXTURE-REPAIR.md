# Batch and editor fallback native fixture repair (prepared)

The native continuation at `89021d456d356663761255710c620fc27ebfbab0`
completed its first nineteen stages before `test:rust` refused library-test
compilation with E0753 and E0277. The immutable original log remains
`.workbuddy/todo-verification/entry-template-batch-layout-gate-20261204-v1/canonical-continuation.log`,
SHA-256 `a6f2d0f31c010b98150bfb0284becfbcbe258c760c173e9bebe4ca88a1691984`.
The main Rust tests, bin/doc stages and Clippy did not run in that attempt.
Earlier passing frontend/build scopes remain valid and are not repeated.

`batch_history_tests.rs` includes `batch_custom_icon_tests.rs` after its imports.
The included fixture's initial inner doc comment cannot annotate that expansion
point. It is now an ordinary file comment, without changing or attaching
documentation to the following helper. All four original complete batch test
bodies and assertions remain byte-for-byte unchanged.

The fallback JSON admission test previously attempted to serialize `EntryInput`.
That inbound DTO intentionally derives `Deserialize`, not `Serialize`, and its
`AttachmentInput` member has the same direction. The test now constructs a local
wire object from the complete actual `input_from` fixture: all fifteen current
EntryInput fields use their explicit camelCase keys and original values;
attachments retain both their complete name and data members. The existing
serializable CustomField representation remains intact. No product DTO gains
Serialize and no field is replaced with a placeholder.

An absent builtin icon is removed rather than encoded as an explicit null, so
the independent icon tri-state keeps its real meaning. The original fallback
key removal, explicit null and integer assignments still pass through the
actual `serde_json::from_value::<EntryInput>` decoder. All original absence,
clear and selected assertions and all six invalid values remain: negative,
fractional, boolean, numeric string, u32 overflow and array.

Direct locked KeePass source shows `Entry::with_id` initializing history as
`Some(History::default())`. The complete create, single-add and batch-add routes
use fresh entries without tracking an edit backup, and KDBX reopen retains
that empty container. As already established by the prior custom-icon history
fixture repair, zero prior versions means a present empty container with no
historical index zero. The owned fallback creation fixture now asserts both
conditions before and after reopen. Exact custom UUID, independent builtin
fallback, target count and single-publication revision assertions remain.
No product history behavior changes.

All five original complete fallback test declarations and route loops remain;
the other three fallback bodies are unchanged. Only the two owned fixtures and
this focused document change. The currency gate records no product, theme,
layout, command, dependency, security-policy or TODO change. Root owns the
shared maintenance reference and links this repair during whole-commit
`git cherry-pick -x` integration.

This repair agent performed source/Git/static diff review only and ran no
compiler, formatter, parser, Rust tests, frontend checks, build or native/UI
commands. The sole verifier preserves the original failed compilation evidence
and continues only the unexecuted native Rust/bin/doc/Clippy closure after
integration. These source repairs are prepared, not execution-accepted.
