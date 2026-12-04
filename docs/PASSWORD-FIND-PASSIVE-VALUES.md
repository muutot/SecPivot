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

## Date and path values (development300)

The report-only context additionally supports all14 `DT_*`/`DT_UTC_*` components,
`DB_PATH`, `DB_DIR`, legacy `DOCDIR`, `DB_NAME`, `DB_BASENAME`, `DB_EXT`,
`APPDIR`, `ENV_DIRSEP` and Windows `ENV_PROGRAMFILES_X86`. Its database locator
is borrowed from the current native session; filename/directory/extension
projections are purely lexical, preserve raw spelling and separators, and never
open or normalize a file, decode a URL or use the value as an I/O/launch target.
The first owned projected string is zeroizing and bounded64KiB. Empty locators
produce empty database components. Plain Quick Find/advanced Deref still opt out.

Date components reuse the native SequenceTime implementation: one lazily captured
UTC instant and its local offset supply every date value throughout the finder.
This strengthens consistency across entries, while the official method captures
an instant inside each individual compile. Process/system path capture reuses
SequencePaths lazily once per finder; missing/native path failure refuses the
whole report. Windows ProgramFiles(x86) uses its existing named-variable/system
folder fallback; that token remains unavailable on other native platforms and
refuses if explicitly requested. Existing process-path validation/capture limits
remain. There is no arbitrary environment-variable enumeration in this unit.

Path values containing placeholders recurse in the same current-entry context,
with existing cycle/depth/text/cancel guards and zeroizing outputs. Dates, paths
or expanded values are not added to result DTOs, logs, preferences or renderer
state. Native clock/path/platform/recursive/cancellation and exact lexical
comparison evidence is pending in the sole verifier's later combined287+ batch.
Full selected-group/environment/text/clipboard/plugin/NonActive and official
quality-estimator parity remain open; no TODO is checked.
