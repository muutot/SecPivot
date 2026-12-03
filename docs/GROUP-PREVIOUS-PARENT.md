# Group previous-parent movement (253–254, development, unverified)

The existing rearrangement submenu gains Move to previous parent group. It
moves an ordinary complete subtree to the group recorded in KDBX as its previous
parent and appends it there. A subsequent invocation can return it to the parent
it just left. No destination picker, setting or automatic save is added.

The locally inspected pinned official MainForm_Functions.cs methods
GetPreviousParentGroupSafeI, GetPreviousParentGroupSafe(PwGroup, PwGroup),
GetPreviousParentGroupCmdInfo, ConfirmMoveToPreviousParentGroup and
MoveToPreviousParentGroup(false) require an existing nonzero previous identity,
a different parent and a destination outside the source subtree. They remove
the group from its old collection, AddGroup it to the destination and record
the old parent. SecPivot uses the existing complete native subtree mover to
preserve identities, values, resources, histories and group metadata while
changing parent, previous parent and LocationChanged once.

The official client permits recycle-bin paths, labels restoration and confirms
recycling with a default-No prompt. SecPivot retains its existing mover policy:
sources and destinations inside the configured bin are refused; deletion and
restoration remain their existing explicit operations. This difference is
intentional and does not establish full official menu or client parity.

## Source and publication contract

VaultGroup gains optional previousParentUuid / previous_parent_uuid. Existing
KDBX provenance is projected as a nonsecret UUID only; a missing native target
is omitted and the actual database root maps to the renderer's virtual root
identity. Root itself has no projected previous parent. The browser mover
records previousParentUuid only when crossing parents; same-parent reorder
preserves it. No KDBX schema or dependency patch is introduced.

group-previous-parent.ts builds a bounded iterative preorder tree with contiguous
subtree ranges, validates parent links/duplicates/sparse children, aggregates bin
membership and resolves existing distinct previous parents in O(n). Self and
descendant rejection uses range membership. GroupReorderContext.previousParents
shares this result once per root with menu rows. The context builder also uses
the validated metadata-only groups for the existing reorder/duplicate/sort maps;
it does not read entry values or build per-row descendant lists. Malformed or
oversized trees return empty eligibility instead of executing an action.

vault.moveGroupPreviousParent(uuid, revision, whenCurrent?) captures the exact
current raw publication, session ID and epoch; it resolves the expected target
from that snapshot, obtains the existing entry_quick_edit_offer and strictly
flushes settings. Publication/owner changes during an await cancel before the
next stage. The command move_group_previous_parent accepts only
{sessionId,uuid,expectedRevision,token}; the target is resolved again from the
actual native database. It captures active origin before awaiting and owns the
existing shared group/icon worker and persistence permits through completion.

The native method checks revision/lifetime/writability, pending history leases,
100,000 group/entry limits, complete raw-ID tree membership, parent links,
duplicate/cyclic/unreachable groups and a coarse five-second planning deadline.
It rejects root, missing/nonzero-invalid/same-parent/self/descendant/bin paths
before calling move_group. Invalid eligibility is a refusal without a fallback
destination. Success returns EntryQuickEditResult {changed:1,state}; the service
requires exact next revision, writable state, a valid returned tree and the
source's exact expected new parent and old-parent provenance before committing.

The existing mover owns candidate preparation and database/dirty/revision/
modified/cache rollback. A separately identified possible pending_file_reload
loss on snapshot failure remains under direct verifier investigation; this
development record does not claim that pending reload rollback is verified.
The planning deadline does not interrupt a database clone, snapshot or ongoing
mover. No whole-process CPU/memory or arbitrary-depth runtime guarantee is made.

The page captures root proxy, session view, epoch, request and busy ownership,
rejects lock/close/reload/read-only/disposal changes, and uses vault.get() for raw
publication identity. A successful move reveals only a source still selected
and browsed in that publication, checking again after tick. A newer selection,
snapshot or operation cannot receive a late reveal or stale error. Browser
preview uses its existing reduced mover/revision semantics and provides no
desktop IPC, KDBX or provider evidence.

## Combined acceptance required

Unit254 owns the compact fixed menu leaf, documented separately in
GROUP-PREVIOUS-PARENT-LAYOUT.md. All product checks, formatting, one build,
official comparisons, synthetic KDBX/native/service and actual-component
acceptance belong to a later combined batch after frozen240–244 and245–252.
Root has only developed and statically reviewed sources and Git diffs.

Required evidence includes root/nested targets and two-way repeated moves;
missing/zero/same/self/descendant/bin targets; single-child eligibility; malformed
and bounded trees; previous-parent DTO root mapping; same-parent provenance
preservation; complete metadata/current/history/resource and save/reopen
preservation; snapshot refusal/retry and pending reload; stale revision/lifetime,
caller cancellation, worker/persistence admission and A-to-B-to-A; current-source
service/page disposal/selection/tick guards; fixed submenu authorization and
keyboard/touch/locale/theme/320px/short-window rendering. Real native WebView,
OS/provider/full-client and whole-process limits remain open. No broad TODO is
checked and this unit is not a final combined correctness claim.
