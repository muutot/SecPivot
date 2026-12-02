# Delete old history169–171 (bounded composite verified)

Current bounded acceptance is recorded in `TAG-QUICK-EDIT-VERIFICATION.md`;
the implementation notes below retain their development chronology. Synthetic
frontend/native/command and actual-component evidence now passes. No broad TODO
is checked; native platform and complete cross-client parity remain open.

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

170 connects bounded native candidate maintenance, the oldHistory kind and
optional historyDays command/service contract. Offers expose the stored 0–3650
days or365 fallback. Other kinds refuse an explicit days payload. Confirmed
days are remembered in native MaintenanceHistoryDays; even zero deletions mark
the candidate dirty when that metadata changes. When both count and metadata
are unchanged, dirty/revision/history stay unchanged.171 adds explicit day-count
confirmation. Missing historical modification dates are retained instead of
inventing an age. Only top-level history membership is filtered, matching the
official operation; deleting a version also removes its nested body. Surviving
nested trees must remain exact. Current fields/times, attachments and resources
held by surviving owners remain; removed history-only attachment ownership is
reindexed. Publication failure must restore the complete session. No automatic
save, secret IPC/logging, provider or system clipboard/input is added.

Batch native/KDBX/rollback/resource and complete-command/actual-dialog evidence
is delegated to the sole verifier. No TODO is checked from development.

171 exposes oldHistory in the existing maintenance menu and shared confirmation
dialog. The offer restores remembered days; the transient numeric draft rejects
empty/fractional/exponent/out-of-range input. Preparing/working disables editing,
and Run rechecks phase/readiness. Cancel changes no metadata. Accepted days are
captured before strict settings flush/IPC, with existing view/epoch/revision/token
and worker/persistence guards. Results report historical-version count and save
guidance; existing result-dialog preference remains independent of confirmation.
TextField/ModalShell/Feedback/Button and settings markup reuse all existing CSS
and tokens. Actual runtime/visual/official evidence remains pending.

172 adopts the same index-only retention in existing count/size retention and
single-version deletion helpers. Surviving nested histories are preserved;
membership/order/cap decisions and attachment reindex ownership are retained.
The old rebuild-through-add_entry path flattened those survivors. No new history
or timestamp is created. This extension awaits the next unified regression.
