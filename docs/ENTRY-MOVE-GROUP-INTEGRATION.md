# Captured entry move-to-group integration (270–271 development)

## Metadata and service

`entry-move-group.ts` reuses the complete identity/order/provenance capture from
`entry-reorder.ts`. A plan deduplicates selected IDs in captured selection order,
skips same-parent members, preserves all remaining saved source orders and
appends relocated members to the exact target. Available targets exclude the
actual bin/descendants and an all-same-parent destination. One ineligible source
refuses the complete selection. Root is supported.

The target chooser captures names and full root-to-group paths once; it reads
no entry field values. Names are bounded to4,096 UTF-8 bytes, paths to16,384 bytes,
all display metadata to8MiB and the walk to100,000 groups. Invalid Unicode/NUL or
an incomplete/over-budget list refuses preparation before any mutation. Empty
names use bilingual root/unnamed labels. The complete admitted target list is
passed to the shared chooser; its100-result display limit is only presentation.

`vault.moveEntriesToGroup(uuids, groupUuid, revision, whenCurrent?)` is native
only. It copies IDs and group provenance before any await and binds the exact
raw publication/root, active session, epoch, topology generation, writable flag
and source revision at offer, strict settings flush, IPC and completion. The
existing quick-edit offer and origin validator supply the native lifetime token.
Reply admission requires the planned changed count, exact native revision and
dirty status, complete unchanged identity sets, group parent/bin/provenance and
child orders, exact outgoing/target entry orders, and actual moved old-parent
provenance with every unmoved entry unchanged. Only then is the complete state
published at the captured session epoch. No field-value comparison is needed;
native/KDBX checks own content/history/time/resource preservation.

## Page and menu

The exact fixed direct `entry-move-to-group` leaf is reauthorized through the
single enabled `entry-rearrange` ancestor. Its enablement is independent of the
four saved-order actions and previous-parent action. A raw-store/source-root
closure plus Page root/view/epoch/revision bind the captured IDs. The new keyed
chooser draft owns copied groups and a reactive local busy/error status. It adds
one explicit surface to the existing shortcut/close registry, with view/disposal
cleanup and idle stale-source retirement. During mutation, service/native source
checks remain independent; owned publication does not retire the modal before
its completion callback. Busy confirms/close/Escape refuse; errors keep the same
admitted target available for retry.

Both entry-move paths and rearrangement share the existing exclusive pending
entry operation slot and global operation generation. Completion requires the
exact published raw state, current Page owner and expected effective revision.
The current selected entry is refreshed from that publication; selection IDs,
browse scope and search are retained. Root's Page style block is unchanged.
Existing drag-and-drop `moveEntriesFlow` is outside this new menu path.

## Pending combined acceptance

No broad TODO is closed. All formatting, checks/build, native/KDBX, complete
service/command, official and real mounted component verification is delegated
to the sole verifier after exact Git integration. Cover selection changes,
source replacement/ABA/read-only/reload/close, mixed/current-parent and duplicate
IDs, missing/nil/actual bins, root, exact append order/previous-parent, rejection
without publication, error retry, stale/canceled chooser, all-no-op revisions,
long/duplicate names/deep paths and100+ searchable matches. Full native WebView,
OS/provider/client and whole-process resource behavior are distinct limits.
