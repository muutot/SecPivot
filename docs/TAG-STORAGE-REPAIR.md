# Explicit tag storage repair163 (development, unverified)

The157 serializer refuses tag arrays that would change when saved/reopened.
Editing only a current tag cannot correct a nonrepresentable tag retained in its
history. The next native maintenance action will explicitly repair tag metadata
in modeled groups, current entries and existing nested historical snapshots.
It must retain all nontag data and the snapshots' order/count/nesting without
rebuilding history through the flattening History::from_entries factory.

The existing vendor-patched types/mod.rs now exposes History::try_visit_tags_mut,
an iterative tag-only visitor. It provides mutable tag lists, not mutable entry
fields, attachment ownership or snapshot containers. Callback failure can leave
prior visits applied; a caller must analyze finite resource bounds first, mutate
only a private candidate and publish through the existing rollback transaction.
The visitor does not clone secrets, normalize tags, touch dates or perform I/O.

Only this already patched vendor file changes in this unit. Its reviewed
candidate hash and corresponding zero-context patch section are regenerated
against the pinned archive; all other published package bytes and Cargo locks
remain unchanged. Root does not run product/format checks. Native/public UI
wiring, visitor order/nesting/error controls and final save/reopen/rollback
evidence remain pending; no TODO is checked.
