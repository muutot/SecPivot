# Final exit clipboard ownership repair

Final combined acceptance is recorded in
[BATCH-CONVERGENCE-VERIFICATION-20261208.md](BATCH-CONVERGENCE-VERIFICATION-20261208.md).
The sections below retain the original preparation history; use that report for
executed callback/ownership results and remaining live OS clipboard boundaries.

Development repair based on complete Root source
`f949e8420d6b45aa8dd408beb028125554acbb5f`, 2026-12-07. This is a separate
later unit outside the sealed G4 URL acceptance and the next G5 URL/layout
freeze. Source, fixtures and this document form one complete repair commit.
The sole verifier owns later combined formatting, runtime checks and build.

## Actual source defect

The final `lib.rs` `RunEvent::Exit` branch stopped idle work and then called
`platform::clipboard::clear_clipboard()` unconditionally. On Windows this
opens and empties the shared OS clipboard. That call neither reads
`security.clipboardClearOnExit` nor checks the publication's current owned
generation, format, content fingerprint or committed clipboard sequence.
It can therefore erase a foreign replacement, override a disabled exit
preference or perform a second destructive operation after approved cleanup.

The native desktop `ExitRequested` branch already delegates to the complete
`exit::handle_request`. Ordinary save/discard/close approval and approved
manual/timed lock exits recheck the final empty workspace before calling
`commands::clipboard::clear_our_copy_on_exit`. That helper is the existing
Windows exit-policy and ownership boundary. A final `Exit` event carries no
such approval or copy origin and must not create a second clear path.

## Bounded correction and preserved behavior

Only the final unconditional platform clear and its obsolete comment are
removed from production. The final event still calls the complete unchanged
`idle_lock::stop`, including its worker-stop flag and wake notification. The
desktop `ExitRequested` delegation is unchanged; no new gate, command, setting,
dependency or clipboard state is added.

The existing cleanup and close contracts remain:

- Approved ordinary and lock exits call the policy-aware helper only after
  their final empty-workspace admission. A newly opened workspace must pass
  its own close gate; revoked lock policy or unavailable workspace admission
  prevents exit without cleanup.
- `clear_our_copy_on_exit` rereads the narrow saved exit flag. It does no
  clipboard I/O on unsupported platforms or when the flag is disabled;
  a configuration error retains the existing enabled default.
- `clear_owned_copy` serializes with publication and uses the same scheduler
  generation, format, zeroizing fingerprint and optional sequence checks.
  Changed or foreign native text/entry data survives. A returned clipboard
  error remains best effort and does not cancel an otherwise approved exit.
- Cancelled, busy, changed or failed workspace close leaves the native exit
  unapproved, returns the gate to its retry state, and does not invoke exit
  cleanup. Renderer notification and existing window recovery remain.
- Explicit `clipboard_clear` on lock remains unchanged, including cancellation
  of scheduled ownership and its explicit Windows clear. The separate
  policy-aware native lock cleanup and clipboard timer behavior also remain.

Non-Windows platform clear was previously a no-op. Removing that call adds no
native clear capability and does not claim renderer/plugin finalization or
cross-platform clipboard interoperability. A hard process kill, pending
renderer writes and complete process memory erasure remain separate boundaries.

## Prepared complete callback controls

The existing `test-idle-exit.mjs` fixture runner now extracts the complete
unique final `app.run` call from current `lib.rs`. It asserts the final source
boundary and adapts only its existing import/platform seams. The callback
body is not reconstructed or replaced with a copied predicate. Its prepared
source is 460 bytes, SHA-256
`12cc102f77b7828bd5639b8d72b7d011116f160ad17933c6184f10a41a56d126`.

The existing `idle-exit.rs` fixture supplies event dispatch and synthetic close
and cleanup result controls while retaining the complete native ExitGate
handler and idle-stop implementations. Any direct unconditional platform
clear in the real callback reaches an immediate synthetic trap. No OS
clipboard, user instance or provider is invoked by these controls.

Three appended groups prepare coverage for:

1. Final and unrelated events with open/closed sessions, empty/nonempty
   workspaces and unavailable configuration: final teardown stops idle work
   without clipboard I/O or newly admitting a close/exit. The existing runner
   prepares both Windows-desktop and non-desktop feature selections.
2. Complete ordinary and lock approval through the real callback: cleanup is
   attempted once before teardown, including a returned cleanup error; final
   teardown stops idle work without a second unconditional clear.
3. Cancelled, busy, changed and failed ordinary close through the complete
   callback/handler: the gate resets, two attempts remain possible, the
   workspace survives and neither cleanup nor actual exit is admitted.

All original fixture bodies and expected values remain unchanged. The full
existing publication runner/fixture also remain byte-identical; their real
clipboard-command bodies cover saved exit flags, generations, identical foreign
native replacements, both binary formats and returned clear errors. New event
controls are prepared coverage, not proof of live OS behavior or real KDBX save
failure. The repair agent has not executed either runner or a product check.

## Whole-file source preservation

Builtin UTF-8/byte/hash review inverted only the final production block,
complete callback runner insertion, appended groups and necessary event/state/
failure seams. Each complete recovered file exactly matches its base Git blob:

| File                          | Original bytes | Prepared bytes | Original SHA-256                                                   | Prepared SHA-256                                                   |
| ----------------------------- | -------------: | -------------: | ------------------------------------------------------------------ | ------------------------------------------------------------------ |
| `src-tauri/src/lib.rs`        |          34189 |          33974 | `7bc267315b463d293c17ef429aa0a2bfba1a31ec8bac348c50a18eb9256d2248` | `aa070e2919f16bb48550e3e1ddfd52a462c1fc183e4699bfebe16c470d47b508` |
| `scripts/test-idle-exit.mjs`  |           8487 |           9039 | `b9072ade86adbae8f95aec06b9c01842fbc4b30247156065640786a46001e9c5` | `bffca8bdedb09ae1ea7fc70b0d62b956c4bce81a23b8684ab73728d808d39957` |
| `tests/fixtures/idle-exit.rs` |          69678 |          77235 | `7ded3da81cef5454726df052210b92759f17ec0707d1c1f65dce2b511420a4c3` | `a766449fcb31792e0543f6dab197e45a8258e6f9664565dc6d91a27f88e1b823` |

Complete `exit.rs` (7413 bytes), `commands/clipboard.rs` (25304 bytes), native
idle/worker modules, platform clipboard module, publication runner/fixture and
Cargo manifest/lock were separately compared byte for byte with the base.
None changes. The complete exit handler SHA-256 is
`aafe09e9314c61001bb55a977a7e7b02953c263b436795feeab96ae363c7e2ed`;
the complete clipboard-command SHA-256 is
`f9ea5191f4de774aa2e4c32d82dde6a1788903799a3ccb195f2d1cbab3c36658`.

## Documentation currency and execution gap

The currency gate identifies the obsolete `security-model.md` statement that
tray quit explicitly clears at `RunEvent::Exit`. Root owns that shared reference
correction and maintenance currency at the later integration milestone. The
existing approved-exit ownership contract in security/data references remains
the intended behavior, now without the additional unconditional clear.
This focused document records the bounded repair without concurrent shared
reference or TODO edits. No broad TODO is checked.

The repair agent performs source/Git and builtin string/byte/hash review only.
It runs no parser, formatter, compiler, test, build, browser or product UI and
uses no real clipboard, user vault, provider or user process. The prepared
callback controls, formatting and assembled product remain pending the sole
verifier's later acceptance. Preserve prior passing evidence and integrate
this whole repair commit with `cherry-pick -x`; do not mix it into the earlier
G4/G5 source freeze or copy individual production files.
