# Password-report passive values — development299

`password_find_values.rs` supplies read-only `UUID`, `GROUP`, `GROUP_PATH`,
legacy `GROUPPATH` and `GROUP_NOTES` to duplicate and quality finders through
an explicit optional `Dereferencer.passive_values` context. Plain Quick Find and
advanced-search Deref mode keep the context absent, preserving their original
field/reference scope. There is no new IPC, setting, UI, password read or mutation.

The UUID is the current entry's uppercase32-digit identity. Group name and notes
are the exact raw parent strings, including empty values. Dot-separated paths
skip the topmost ancestor except when the entry belongs to that root; empty names
and literal dots are not normalized. The path walks raw parent IDs iteratively,
rejecting nil/cyclic/missing identities, more than100000 ancestors and output
above64KiB. Every walk/copy participates in the same cancellation/time/step/text
budget as field expansion. Reports already validate whole topology before reads.

Returned group strings may themselves contain placeholders; expansion uses the
same current-entry context and existing recursion stack/depth limit. A REF target
uses its actual current parent. Existing cyclic-token literal behavior remains;
this is not an assertion of complete official recursive-fill order equivalence.
Group name/notes/path values are zeroizing from their first owned copy; traversal
buffers contain only group IDs. Only final IDs/aggregate estimates leave native
reports. No group notes, paths, matched text or password body is returned or logged.

The local official SprContext/SprEngine and PwGroup.GetFullPath bodies establish
entry-property/Group flags separately from Deref, uppercase UUID, recursive group
fills and raw dot paths with root exclusion. They remain read-only references;
this change does not distribute official code. Full NonActive date/path/env/text/
clipboard/plugin/selected-group semantics and the independent quality model's
official-score difference remain explicit open scope, not completed TODOs.

Root only reviewed source/contracts/owned-buffer bounds and committed the unit.
The sole verifier will exercise exact/raw/empty/root/deep/cyclic/missing/REF/group
recursion and cancellation, plus preserve ordinary Deref vectors in the later
combined287+ batch. No product command or formatter ran on Root; acceptance is
pending outside frozen274–286.
