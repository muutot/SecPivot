# Saved entry order

Development265 implements `reorder_entries(sessionId, uuids, movement,
expectedRevision, token) -> EntryQuickEditResult`. Movement is `top`, `up`,
`down` or `bottom`; the native parent and current order come exclusively from
the captured database. The command reuses `entry_quick_edit_offer`, active
session/lifetime/revision ownership, writable policy, the shared bounded icon
worker and the asynchronous persistence permit through candidate publication.

Selection is nonempty, at most10,000 IDs and deduplicated. Before cloning, a
metadata-only walk validates at most100,000 groups/current entries, nonnil
identities, unique ownership, raw parents, complete reachability, bin ancestry
and a coarse five-second planning deadline. All selected entries must belong
to the same retained parent. Root entries are supported; ordinary bin entries
are refused in favor of existing Delete/Restore flows.

A nil recycle-bin UUID represents an unassigned bin, matching the official
PwDatabase default and KDBX writer. The vendor XML model preserves this as
Some(nil), so reorder normalizes only that local identity to absent before
checking an actual nonnil bin. A missing nonnil bin remains a refused malformed
source; no database metadata is rewritten. Nil-bin/native/KDBX acceptance is
included in the next delegated combined batch.

Up swaps selected source indices in ascending order; down uses descending
order. If the first selected index is zero, up is a complete no-op; down is a
complete no-op if the last selected index is already last. Top/bottom perform
a stable partition in the native collection order. Caller selection order
cannot reverse the selection. Only the selected current entries receive one
common location-change timestamp after an actual permutation; displaced
unselected entries retain all timestamps. Parent/previous-parent, fields,
history, group metadata and resources remain unchanged.

The already patched vendor `group.rs` adds raw `Group::parent_id` and
`GroupMut::reorder_entries`. The latter validates a bounded exact permutation
and actual ownership before replacing only the group's ordered identity set.
The native caller owns the location timestamp and complete transactional
publication/rollback. Only this file's existing zero-context patch section
and reviewed hash change. Static reverse reconstruction matches the recorded
original package SHA; other package bytes and sections are retained.

The pinned complete official `MainForm_Functions.cs::MoveSelectedEntries` and
`PwObjectList.cs::MoveOne`/`MoveTopBottom` were read directly. The algorithm and
same-parent requirement follow them. SecPivot's deliberate enhancement keeps
boundary no-ops clean, with unchanged revision and timestamps, instead of
touching location and marking the database dirty. Bin refusal remains the
existing first-party policy. Frontend/menu integration is development266–267.

Product checks, formatting, dependency/native/command tests, save/reopen,
official comparisons and actual menu rendering remain assigned to the sole
verifier at the next combined milestone. No TODO is closed. Metadata bounds
and the planning deadline do not prove full-process clone/serialization
memory/time bounds, native WebView, providers or complete KeePass-client parity.
