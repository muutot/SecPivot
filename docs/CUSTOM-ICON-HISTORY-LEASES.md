# Pending custom icon history owners195 (bounded composite verified)

Icon-management183–196 bounded composite acceptance is complete; see
`docs/ICON-MANAGEMENT-VERIFICATION.md` for frozen sources, retained original
failures and reviewed supporting-byte reuse. Coverage is1175 distinct frontend
cases,1451 fully exercised non-provider native cases plus ACL2,56 specialized
KeePass cases,11 complete icon-command groups and24 actual-component/Page
scenes/148 PNGs with four manual inspections. Full pinned official method/library
bodies execute69 enum/11 rename/4 depth65 deletion/2 import/partial import/9
filename vectors (4 filename agreements/5 explicit differences). All29 canonical
stages have composed passing evidence; the only full verify remains RED. No
broad TODO is checked. Real native WebView/OS/IME/input/provider/SAF/system picker,
full .NET/GDI+/client parity and whole-process/arbitrary-depth limits remain open.
Earlier development notes below are historical;197 onward is a separate batch.

An EntryTrack holds an old entry outside the stored history until it is dropped.
Changing its current icon can make that old custom icon appear unreferenced.
Deleting the icon at that point would later append a history entry whose UUID
has no backing pool object. Stored reverse indexes cannot represent this owner.

The database now keeps a separate, counted pending_history_icons map. A tracked
snapshot acquires its custom icon lease alongside attachment leases. Drop appends
the snapshot if its entry survives, then releases this guard's lease and rebuilds
ownership. Removal or unwinding also releases the lease; nested guards cannot
release each other's owners. Releasing an icon lease never deletes an unreferenced
pool object or creates a tombstone.

CustomIconMut::try_remove returns CustomIconPendingHistoryError before changing
any current/history entry, group, raw builtin fallback, metadata or pool bytes
when the target has a pending owner. The compatible remove method leaves that
target unchanged. Without a pending owner, explicit removal keeps the existing
recursive fallback restoration. Callers that need an acknowledgement use
try_remove; first-party icon catalogs refuse active resource history operations
before preparing a candidate, including readonly catalog and file jobs.

Database::has_pending_history covers both attachment and icon leases at the
existing import, export-copy, duplicate and merge preparation/finalization gates.
Constructors and clones start without leases; guards borrow their original
database and never move to a clone. Serde excludes the icon lease map. No KDBX,
application settings, renderer DTO or persisted history schema changes.

Verification is delegated to the designated batch verifier. Required evidence
includes tracked custom-to-builtin/custom changes, nested same/different-icon
guards, explicit deletion refusal with full database equality, removal and panic
release, clone/serde/gate behavior, retained builtin values and KDBX save/reopen
after guard completion. These are development claims until that evidence is
recorded. Recursive stored-history owner paths are a separate change; this does
not close the complete custom-icon TODO or prove real platform behavior.
