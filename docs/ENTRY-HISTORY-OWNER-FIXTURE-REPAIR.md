# Entry history owner fixture repair

## Frozen source and retained failure

This 2026-12-04 repair addresses two native acceptance failures in the bounded
257–273 batch. The immutable gate archive is
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/entry-batch-257-273-gate-20261203-v1`.
Its source directory contains the complete assembled production dependency closure.

- Git baseline: `a10c1fb180af7019dc71f3728d493242dc485735`.
- Baseline tree: `a8e4d292355fdbf54ef4585344d340c1e60102f0`.
- `freeze.json` SHA-256:
  `bd10c76a50a807195909ddf0dfa19dd801c0424f5b162dd2e6a55ba3ec90fb12`.
- Frozen `src-tauri/src/vault/entry_batch_257_273_tests.rs`: 21,140 bytes,
  SHA-256 `425dd9c8071b435373354d93fa966ea08f2a06a874f4bc1d5600c618e578516c`.
- Original `unexecuted-test-rust.log` SHA-256:
  `c3d2958c5989af0b0a0fbb3c0aabc7ec2e2a78fd651684f6a5ecf75e80e2c4ae`.

The sole verifier's previously unexecuted Rust stage finished with 1,517 passes,
two failures and three ignored cases. Both failures occurred at full modeled
value equality after actual encrypted KDBX save, close and reopen:

- `entry_move_mixed_sources_same_parent_duplicates_root_exact_append_and_reopen`,
  original line 298.
- `entry_previous_parent_mixed_destinations_toggle_provenance_and_save_reopen`,
  original line 439.

Their current-entry values and historical payloads agree. The historical parent
projection differs because its expected value retained the old in-memory parent.
The original failed stage and full gate remain RED; this commit does not claim
that execution has passed.

## Complete serialization contract

The actual patched Keepass `EntryMut::move_to` changes the live entry's parent
and previous-parent identities and its old/new group membership. It leaves the
complete historical entries unchanged. The original fixture's full before/after
history equality therefore remains necessary before saving.

The XML `Entry` DTO has no parent field. Its recursive `db_to_xml` serializer
preserves historical fields, protection, attachments, times, previous-parent
metadata and other exposed payload. During `xml_to_db_handle`, each historical
slot is constructed with `Entry::with_id(id, target.parent)` and then receives
its complete historical XML content through its actual owner/path. Nested history
is rebuilt by the same method. Every historical parent consequently binds to
the live owner's current parent after reopening. Historical previous-parent
metadata is loaded separately and must retain its recorded value.

The frozen `modeled` helper projects each actual `entry.historical(index)` and
recurses through the complete history. Its parent field observes that real
loaded historical parent. Neither that helper nor any production method changes.

Contract source SHA-256 identities:

- `src-tauri/src/vault/entry_duplication_tests.rs`:
  `ad13a01ee0fd99f6bd5145222d041cbd354b4f8d56caffcc639deb2ab25b073c`.
- `src-tauri/vendor/keepass-0.13.22/src/db/types/entry.rs`:
  `5219a957b481fab340b57a0313f157d7d3335264635957485f8f4db613fbf2f9`.
- `src-tauri/vendor/keepass-0.13.22/src/format/xml_db/entry.rs`:
  `9bb5c9e4b97fb867090ab906dd9c7d3c6917da6db8fe3679ecf5fc0b200f5775`.

## Expected owner correction

The expected-only helper runs on the captured modeled value before save. It
first asserts that the current parent equals the explicitly known final owner,
then recursively assigns only historical parent fields to that owner:

- Mixed move: `same`, `second`, `id` and `root_entry` all belong to `target`.
- Previous-parent move after the second toggle: `id` belongs to `previous`;
  `root_entry` and `other` belong to `source`.

The known owner comes from the fixture's chosen destination, never from the
reopened actual value. The original full modeled equality remains unchanged.
Every current/history field, protection bit, attachment content and protection,
times, icon, Auto-Type setting, previous-parent value, history shape and order
continues to participate in that equality. The original pre-save comparisons,
refusal/atomicity checks, movement vectors and all real save/open calls remain.

Static reconstruction removes the new helper and reverses only the three
expected-collection edits; the result matches every original fixture byte.
All nine test registrations and all 58 original assertion occurrences are
unchanged. The added known-current-parent assertion brings the total to 59.
This reconstruction does not execute the fixture or establish native parity.

Repaired fixture: 22,014 bytes, SHA-256
`8a523efa79b62f036eceec5a7b9bbbf398e0d92fb3fc4db6cd2af35993742540`.
The independent ignored patch is
`C:/Users/admin/.codex/worktrees/bitwarden-uri-worker-guard/SecPivot/.workbuddy/entry-history-owner-repair-20261204-v1.patch`,
SHA-256 `00b0f8e129222a2c6e2f67bca49ad770051e1827b334f0501ca82f9d99e379e6`.
Its matching receipt and `prepare-entry-history-owner-repair.py` record the
original/repaired hashes, source identities and exact static reconstruction.

## Integration and pending execution

The native acceptance file was additional to the Git baseline, so the repair
is supplied as a complete portable add-file commit. Integrate it against the
recorded frozen dependency closure, including the existing module registration.
No production, vendor, helper or shared reference file is copied or modified.
The primary agent owns matching shared-reference currency integration.

Only static source, artifact and whitespace checks ran in the repair checkout.
The designated sole verifier owns affected native/formatting execution and
unexecuted gate continuations. No product test, build, type check, formatter or
Cargo command ran here. Original RED evidence is retained, and no TODO is closed.
All fixture data is synthetic; no real vault, credential provider, shared
clipboard, OS input or native WebView coverage is claimed.

Root integration registers only this acceptance child in the current
`entry_duplication_tests.rs`, matching the frozen private-helper scope. It does
not import unrelated ignored fixtures or widen production/helper visibility.
Matching project/maintenance references are updated in the same integration
commit. Product/formatter evidence remains delegated to the sole verifier.
