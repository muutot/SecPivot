# Idle exit RunEvent fixture module repair (development record)

Final combined acceptance is recorded in
[BATCH-CONVERGENCE-VERIFICATION-20261208.md](BATCH-CONVERGENCE-VERIFICATION-20261208.md).
The sections below retain the original compiler failure and preparation history;
the final report records the affected Windows and alternate-platform passes.

## Retained compiler failure

The sole verifier's first convergence `test:idle-exit` attempt stopped at
Rust E0428 before executing tests. The generated fixture declared `platform`
at lines 2078 and 3597. The original source already had one platform module
for its Auto-Type and credential seams; the new callback controls added a
second top-level platform module for the unconditional clipboard-clear trap.

The original log remains unchanged at
`.workbuddy/todo-verification/batch-convergence-gate-20261208-v1/idle-exit-v1.log`.
Its independently rechecked SHA-256 is
`013fc418b3b2595d88ef0e9c62f48c28a3a9e1a54429f0d24b21cde074cb72cd`.
The repair base is Main `31a1b7ebe4e13d531af346321ca76484be288b60`.

## Bounded fixture correction

`tests/fixtures/idle-exit.rs` moves the entire existing clipboard trap child
module into the original platform module. Its return type and exact panic
remain unchanged. The old duplicate outer module is removed. Existing
`platform::autotype` and `platform::credential` seams retain their complete
bodies and original behavior.

The unchanged runner still extracts the complete final `lib.rs` `app.run`
call and injects it at the original `PRODUCTION_RUN_EVENT` marker. A direct
unconditional `platform::clipboard::clear_clipboard` in that callback still
resolves to the same immediate synthetic failure. This fixture accesses no
OS clipboard, user vault, provider or native input.

All three complete callback groups, their event dispatch, cleanup-failure and
close-failure controls, feature selectors, timeouts and original assertions
retain bytes. The source-wide 41 annotated test declarations and 206 assertion
calls are unchanged. These are static preservation counts, not executed
coverage or a passing compilation claim.

## Whole-file preservation

Builtin UTF-8/string/byte/hash review removed only the moved child and restored
the original duplicate wrapper at its exact old location. The complete
recovered fixture matches its base Git blob byte for byte.

| File                          | Original bytes | Prepared bytes | Original SHA-256                                                   | Prepared SHA-256                                                   |
| ----------------------------- | -------------: | -------------: | ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| `tests/fixtures/idle-exit.rs` |          77235 |          77225 | `a766449fcb31792e0543f6dab197e45a8258e6f9664565dc6d91a27f88e1b823` | `6265ec61b8b9e9d4d7e2c229e760f5dc818a98860c5189ce44844a36293175bf` |

Eighteen supporting files were separately compared with complete base Git
blobs. The runner, `lib.rs`, `exit.rs`, all idle/system lock modules, complete
entry-list/vault-close/vault/clipboard commands, platform clipboard module,
publication runner/fixture and Cargo manifest/lock remain byte-identical.
The unchanged runner is 9039 bytes, SHA-256
`bffca8bdedb09ae1ea7fc70b0d62b956c4bce81a23b8684ab73728d808d39957`.
The unchanged production library is 33974 bytes, SHA-256
`aa070e2919f16bb48550e3e1ddfd52a462c1fc183e4699bfebe16c470d47b508`.
The complete exit handler is 7413 bytes, SHA-256
`aafe09e9314c61001bb55a977a7e7b02953c263b436795feeab96ae363c7e2ed`.

## Delegated continuation

The repair agent performed source/Git and builtin static review only. No
product test, Cargo command, compiler, formatter, build or UI ran here.
The sole verifier retains the original E0428 log and owns compilation plus
the complete affected idle/exit callback continuation for both existing
feature selections. Previously successful scopes and the final build remain
within the current unified convergence gate.

The documentation currency gate finds the production contracts unchanged;
this focused document records the fixture wiring correction and its pending
execution. Shared references and TODO remain with Root. Integrate the complete
logical repair commit through `cherry-pick -x`; no production file copy or
broad TODO closure is part of this repair.
