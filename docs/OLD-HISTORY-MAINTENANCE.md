# Delete old history169–171 (development, unverified)

The pinned KeePass 2.59 `DatabaseOperationsForm.OnBtnDelete` captures one UTC
instant and removes top-level history versions whose last-modification age is
at least the selected day count. The control permits 0–3650 days and remembers
`MaintenanceHistoryDays` in database metadata, default365. Current entries are
unchanged; zero days still retains versions dated in the future.

169 adds vendor `History::retain_indices`: an index-only callback removes
selected snapshots while retaining surviving bodies, order and nested histories
without cloning/reconstruction through `History::from_entries`. The owner must
precompute resource-bounded decisions and reindex its attachment references.
This API does not read fields, mutate retained snapshots or perform I/O. Only
the already patched `types/mod.rs` changes; untouched package bytes remain.

170–171 connect bounded native candidate maintenance and explicit day-count
confirmation. Missing historical modification dates are retained instead of
inventing an age. Only top-level history membership is filtered, matching the
official operation; deleting a version also removes its nested body. Surviving
nested trees must remain exact. Current fields/times, attachments and resources
held by surviving owners remain; removed history-only attachment ownership is
reindexed. Publication failure must restore the complete session. No automatic
save, secret IPC/logging, provider or system clipboard/input is added.

Batch native/KDBX/rollback/resource and complete-command/actual-dialog evidence
is delegated to the sole verifier. No TODO is checked from development.
