# RPC additional-field ownership cleanup

## Result and compatibility

AddLogin and UpdateLogin continue to store additional form fields as ordinary
KDBX strings. New RPC-created fields receive a protected versioned
SecPivot.RpcOwnedFields record. A later UpdateLogin omitting an unchanged
owned field removes it in the same native history/save transaction.

This is a conservative enhancement to the existing RPC writer. Existing
unmarked fields are never retroactively claimed or deleted. Explicit incoming
values retain the existing last-name-wins write behavior, including writes to
pre-existing user fields; those user fields are not claimed for future cleanup.
The plugin's private KPRPC JSON form-field representation is not implemented.
Real Kee extension/client behavior is not established by this development.

## Ownership and user edits

Each recognized record contains version 1 and unique additional-field names,
SHA-256 fingerprints of the last RPC value and its protection flag. Cleanup
requires an omitted name, a matching current value/protection, and no use as a
linked alias or linked source (including the four full-name sources). Standard
or reserved fields, KPRPC JSON, SecPivot.* and the known OTP seed/counter/
period/length/algorithm fields cannot be claimed for cleanup.

Generic custom-field edits, full editor synchronization and linked-field
changes retire changed or newly linked claims inside their existing candidate
transaction. Unchanged values keep the original record and no-op publication
semantics. Value/protection A-to-B-to-A through those native user-edit paths
cannot restore a retired claim. Arbitrary external tools rewriting both the
value and a previously saved record are outside this ownership guarantee.

A missing record represents no prior ownership. Malformed, unprotected,
future-version, duplicate-name, ineligible-name and oversized records grant
no cleanup permission and remain untouched. RPC attempts to write the managed
record directly are rejected before any entry creation/tracking/persistence.
The original website-rule and linked-field custom-write refusal remains.

## Bounded native transaction and memory

Records are limited to 262,144 UTF-8 bytes and 1,024 unique names, each at most
4,096 bytes and without NUL. If eligible new claims exceed either record
budget, their record is cleared and the existing writes still succeed; those
fields are retained on later omission. No truncate-and-delete approximation
is used. Ineligible additional names retain the existing write semantics.

rpc_owned_fields::prepare computes the complete remove/write/record plan
before entry creation or edit_tracking. hosts.rs consumes that plan in the
existing cloned prepare, durable persist and live completion/replay paths.
A failed persist does not clean live fields or alter their record. Concurrent
native user edits retire their claims before replay; unchanged RPC fields can
still be removed, with the newer user value/history kept in the dirty session.

The common metadata helper has no protocol/IPC dependency; desktop-only plan
and apply remain cfg(desktop). RESERVED_FIELDS includes the managed record so
ordinary snapshots, generic custom edits, history custom-field lists and
custom search do not expose or replace its fingerprints. Complete encrypted
KDBX/history model preservation remains; explicit native full exports follow
their existing protected-field export policy.

Fingerprints borrow existing values without copying plaintext into the record.
Owned fingerprint arrays wipe on Drop; comparison buffers wipe after use;
serialized records use Zeroizing<String> until moved into protected KDBX
storage. There is no new logging, Debug derivation, frontend DTO or config.
This is bounded allocation ownership, not proof of whole-process physical
memory erasure. Existing extra-field protection behavior is unchanged.

## Prepared evidence and delegated acceptance

src-tauri/src/vault/rpc_owned_fields_tests.rs is included by the existing
native vault tests under cfg(desktop). Eleven complete synthetic host/session
groups prepare: owned omission/history/KDBX reopening; unchanged versus
user-modified and pre-existing fields; missing/malformed/future metadata and
forged incoming record refusal; concurrent prepare/persist/complete replay;
failed persist/live-state preservation; linked aliases/sources; last-name-wins
and excluded OTP/metadata; invalid protection/schema/name/count/byte records;
new-claim count/encoded-size fallback; single-field value/protection ABA;
and full editor no-op/changed-field ABA.

All vaults are disposable TempDir fixtures with synthetic values. No real
vault/provider/credential, OS input target or shared clipboard is accessed.
Root performs complete source/Git review and prepares these tests without
running Cargo, formatter, checks, product build or tests. The sole verifier
runs one latest-Main assembled milestone with the icon contract/editor/layout
and final View/menu sources. Real failures go to an independent repair agent;
only affected or previously unexecuted stages continue after the one build.
No broad TODO is closed by this unexecuted development commit.
