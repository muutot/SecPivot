# Pending custom icon history owners195 (development, unverified)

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
