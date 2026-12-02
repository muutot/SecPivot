# Explicit tag storage repair163–165 (bounded verification)

The157 serializer refuses tag arrays that would change when saved/reopened.
Editing only a current tag cannot correct a nonrepresentable tag retained in its
history. The explicit native maintenance action repairs tag metadata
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
remain unchanged. The combined verifier reconstructs all60 package hashes and executes45 direct
dependency tests, including direct depth65 visitor/nesting/error controls.
Native/UI/save/reopen/rollback evidence is recorded in
SEARCH-TAG-MENU-VERIFICATION.md; no broad TODO is checked.

Native maintenance now accepts the explicit repairTags kind through the existing
source/revision/lifetime/writable/worker/persistence path. maintenance_tags.rs
analyzes all modeled groups/current entries/nested history tags before cloning
the database. Only lists that157 would refuse are changed: each affected tag
uses the serializer's Rust trim, comma/semicolon/Tab become dots, and a singleton
empty tag becomes an empty list. Valid lists retain exact tags, order, duplicates
and meaningful multiple empty elements. This is minimal storage repair, not the
official deduplicate/natural-sort normalization; Tab is an extra vendor delimiter.

The private candidate keeps all fields/protection, dates, history order/count/
nesting, IDs, attachment/icon ownership and source archives unchanged. No new
history is created containing the invalid original tags. An affected current,
history or group tag list counts once in result.changed; result.deleted is zero.
No-op returns the current snapshot without dirty/revision/history changes.
Failure before candidate publication leaves the source unchanged; publication
uses the existing complete rollback transaction. A later normal save persists
the repair, with the existing auto-save preference remaining independent.

Preflight and application share the existing5-second/2-million-step/128MiB
maintenance budget,4096 tags per list and64KiB per tag. History frontier also has
a2-million-member ceiling. These finite bounds do not prove total heap/clone
latency or process-memory erasure. Failure messages expose no tags or vault
contents. Combined verification exercises actual saved/reopened KDBX,
all modeled locations, nested/empty/duplicate/no-op, nontag equality, readonly/
stale/closed and partial candidate failure, publication rollback and existing
complete command/persistence guards. Confirmation/result UI is connected in165
and its bounded evidence is recorded.

The desktop writable-database maintenance menu now has a separated Repair tag
storage action. Its shared maintenance dialog explains the tag-name changes and
current/history/group scope before confirmation; Cancel and the existing source/
revision/lifetime/busy/config-flush guards remain. Result text reports repaired
tag lists, never deleted objects, and asks the user to save. The internal dialog
count prop is generic; native result.deleted and result.changed stay separate.
Browser/readonly/busy states cannot run this native action. Result-dialog hiding
retains completion messages and confirmations, with localized settings guidance.
The menu and dialog reuse shared MenuItem/ModalShell/Button/Feedback primitives
without CSS, tokens or new dimensions. Actual bilingual themes/narrow/keyboard/Cancel/failure/retry controls and complete
synthetic service/page/command evidence are recorded in
SEARCH-TAG-MENU-VERIFICATION.md. Nested-history preservation is directly tested;
tag-specific nested KDBX repair, remote/scoped/separate-key writer wrappers,
native WebView/IME/OS and complete heap/time/memory proof remain open.
