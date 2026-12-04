# Native 1PUX import admission

Development on 2026-12-04 adds the native lifetime and single-parser admission
to the existing 1PUX file command. Acceptance belongs to the next assembled
batch; no broad TODO is closed.

The command captures `native_import_lifetime(target)` before any file read.
`complete` carries that opaque UUID into `import_1pux_for_lifetime`, which compares
it with the currently resolved database lifetime before cloning or changing the
session. Closing and reopening a registry slot with the same session ID cannot
make an old prepared plan current. A tab switch can still finish into its
unchanged parked source, as the existing command contract permits. Target
existence and writability are checked again at completion.

A process-wide semaphore admits one blocking 1PUX parser at a time. Acquisition
is immediate: a busy request receives the fixed busy error before file I/O. The
owned permit moves into the actual blocking worker and releases on preparation
success, refusal or unwind, even if its async waiter disappears. It covers
preparation rather than the later locked publication. ZIP, text, binary, field
and group ceilings are unchanged. Input remains Zeroizing worker memory; no
credentials, archive contents or master keys enter status or logs.

The complete candidate publication body remains in the guarded method. Existing
synchronous vault tests use a test-only adapter that captures the current native
lifetime before calling that body. There is no production unguarded deferred
entry point. The wire arguments, masked reply and request-owned status channel
are unchanged. Reading/parsing/application observations are not success replies.

The sole verifier will cover the complete worker and command paths, parked
source, same-ID replacement, busy-before-I/O, permit release and retry, masking,
existing KDBX/rollback regressions and the final assembled Rust/format gate.
Root reviewed source and Git only. A started worker is not immediately cancelled
by close; provider latency and allocator-wide erasure remain outside this change.
