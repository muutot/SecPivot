# Atomic entry exchange clipboard ownership

Development source, 2026-12-05. This enhancement joins clipboard privacy in
one final composed milestone. The initial privacy v1 tar remains an immutable
historical source; the later v2 freeze includes this complete commit. Root
reviews source/Git/static TypeScript AST only. The sole verifier owns one
final full verify/build, with affected/unexecuted continuations for real failures.

The former production flow published binary entries, returned to the renderer,
and then separately reserved a wipe generation by reading the clipboard.
Another copy between these steps could change which payload was scheduled,
or leave the first publication without its intended native deadline.

`VaultSession::prepare_entries_exchange_payload` now builds the addressed
entry document and encoded frame as owned zeroizing buffers without clipboard
I/O. The native `copy_entries_exchange` command reads only saved privacy/clear
scalars, prepares the selected entries under their session lock and calls
`copy_native_entries` before returning the original copied-count result.
Legacy direct library helper signatures and default privacy requests remain
available for their original synthetic/live-opt-in tests.

`write_clipboard_bytes_committed_with_privacy` uses the complete existing
Windows same-owner transaction. All requested metadata precedes the binary
payload. While that clipboard lock remains held, the commit callback obtains
the current nonzero OS sequence, reserves the shared generation and installs
the entry-format fingerprint/deadline. Only this nonsecret ownership record
survives. Publication/commit failure returns an error and attempts same-lock
rollback; no success is reported for an unscheduled frame. Owned document and
payload guards zeroize on success or error; this does not prove erasure of
all encoder, framework, DPAPI or OS memory copies.

The same publication mutex orders native text, native binary, explicit clears
and all wipe reservations. No clipboard I/O holds the scheduler mutex, and no
publication guard is held while subsequently acquiring a vault lock. An old
worker requires both its generation and captured OS sequence, so even an
external equal-byte replacement is preserved. Zero clear interval retains one
zeroizing fingerprint for approved exit/lock cleanup without starting a timer.
Legacy renderer scheduling cannot replace the current native generation.

`publishEntryExchange` shares the renderer's existing serialized write queue
with text and explicit clearing. It retires old operation/timer/fingerprint
ownership synchronously, before an asynchronous settings flush or native IPC.
The service snapshots UUIDs, session epoch and topology; after a successful
flush it validates both its source and the helper's current-operation guard
immediately before native publication. Queued cancelled entries never invoke
their publisher. A failed operation releases the queue; explicit clear drains
an already-started write. Page consumes the copied count after its existing
view check and no longer issues a second exchange-wipe IPC.

Prepared added evidence includes two full fake-Win32 binary commit groups,
five complete native publication groups and four frontend queue groups. It
covers metadata/payload-before-callback order, same-lock commit rollback,
all privacy combinations, text/binary replacement isolation, external identical
frames, write/sequence/deadline failure, zero-interval exit ownership, pending
text-before-binary ordering, queued binary cancellation, guard retirement and
failure recovery. All previous test bodies and oracles remain intact. Page
markup/styles are byte-identical, and no redundant presentation test is added.

This unit does not change the exchange frame/container format, entry payload
semantics or paste behavior. Official cross-client exchange, real shared
clipboard/native WebView/OS reader behavior and full process memory erasure
remain separate TODO boundaries; this document is development evidence only.
