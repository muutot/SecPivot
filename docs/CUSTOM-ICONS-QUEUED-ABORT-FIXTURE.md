# Queued custom-icon caller abort fixture completion

This independent fixture repair is based exactly on formatted source
`2d3c5e3ba079e0fa33f6614daa714f21fa8976c1`. The original custom-icons command
continuation passed 26 cases and failed
`complete_group_properties_queued_caller_abort_releases_slot_without_mutation`
at its immediate `!busy` assertion. The retained
`entry-icons-rpc-gate-20261204-v1/canonical-continuation.log` under the B-drive
repository's `.workbuddy/todo-verification/` has verified SHA-256
`4a8525dfb5c47b75e6199737215f27c3cdb4675452cb3646bfa29e5a1431a76f`.

The complete production `acquire_persistence_async` uses a detached-capable
blocking task to wait on the persistence gate. Aborting and awaiting the
caller drops its JoinHandle but does not finish that blocking acquisition.
After the externally held permit is dropped, the detached task can wake,
acquire its own permit and then discard it with its unobserved result.
An immediate busy assertion races that lifecycle. Waiting only for
`!busy` also permits the transient idle gap before the awakened task acquires
the gate, so it does not prove completion.

The synthetic VaultSessions boundary gains a read-only count of owners of
the actual production persistence gate Arc. The existing test records the
baseline, waits until the external permit and detached acquisition both own
the gate before aborting, then waits for the actual owner count to return
to baseline after releasing the external permit. The complete production
gate/acquisition/drop, worker/cancellation and command bodies remain unchanged.
The observation neither takes the gate nor releases a worker slot.

All original watcher, reserved worker slot, cancelled caller, zero publication,
idle persistence and available worker slot assertions remain for both reads
and writes. The existing five-second bounded wait helper is reused; no
arbitrary delay, relaxed oracle or product cancellation change is added.

Source/Git review and `git diff --check` are the repair agent's only checks.
No native test, compiler, formatter, build or UI is executed here. Root
integrates this complete fixture-only commit with `git cherry-pick -x`;
the sole verifier resumes the affected original command fixture and the
previously unexecuted canonical stages. The original 26 PASS/one RED and
successful build remain recorded separately.

Documentation currency: this is an observation boundary correction with no
product contract, cryptographic, source ownership, theme or skill-routing
change. This independent document records the lifecycle evidence; Root owns
shared acceptance links. Later template bytes are excluded and no TODO is
checked by this repair.
