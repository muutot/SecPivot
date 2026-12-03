# Atomic entry move to group (268 development)

## Contract and source ownership

`move_entries_to_group({ sessionId, uuids, groupUuid, expectedRevision, token })`
returns the existing `EntryQuickEditResult { changed, state }`. The command
uses `entry_quick_edit_offer`, writable lifetime/revision admission, the shared
icon worker reservation and persistence permit. The native session re-resolves
the destination; the renderer cannot submit parent maps or a replacement tree.
The new files are `commands/entry_move_group.rs` and `vault/entry_move_group.rs`.
No settings, credential, resource or persisted schema changes are introduced.

## Plan, candidate and no-op

A nonempty selection is capped at 10,000 input IDs and deduplicated in captured
row order. Before cloning, a metadata-only complete-tree walk checks unique
nonnil identities, raw parent links, reachability and actual current-entry
ownership, with 100,000 group/current-entry bounds and a coarse five-second
deadline. The existing raw `Group::parent_id` accessor is reused; there is no
new dependency patch. The virtual `root` destination resolves natively.
Absent or nil bin identities mean unassigned. Nonnil missing/root bin metadata
refuses; sources and targets inside an actual bin use Delete/Restore instead.

Same-parent members are skipped without changing order, provenance or times.
Other members append to the target in captured selection order, record their
actual old parent through `EntryMut::move_to` and share one location-change
time. Content, history, other timestamps, group fields and resource ownership
are not edited. Candidate deadline/failure drops the unpublished clone.
A complete no-op retains dirty/revision/time; an effective batch publishes once
through the existing complete-candidate rollback boundary. `changed` counts
only actually relocated distinct current entries.

## Official comparison

Read-only reference is the local pinned KeePass2.x-VS2022 source under the main
repository's ignored `.workbuddy/todo-verification/xml-official-source` archive.
The complete `MainForm_Functions.cs::MoveOrCopySelectedEntries`,
`UpdateEntryMoveMenu` and `OnEntryMoveToGroup` bodies were reviewed. The official
move skips same-parent entries, appends moved entries in selected order and
records PreviousParentGroup. Its dynamic target list is root-first preorder and
includes the recycle bin. SecPivot deliberately uses the admitted searchable
chooser and Delete/Restore bin policy. Official UI marks an all-no-op invocation
modified; SecPivot preserves clean no-ops. These are explicit differences, not
claims of full client parity.

## Acceptance boundary

This is development evidence only. The primary thread performs source review,
logical commits and exact cherry-pick integration. The sole verifier owns
formatting, type/build, native/KDBX, complete command/service, official and actual
component acceptance at the next combined milestone. Cover mixed/same-parent,
root, duplicate/invalid/stale/readonly/ABA, absent/nil/missing/actual bins,
append order, provenance/time/history/resource preservation and snapshot rollback.
The frozen 257–267 source remains separate. No TODO item is closed here.
