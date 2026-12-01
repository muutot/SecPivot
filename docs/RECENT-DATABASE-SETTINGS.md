# Recent database capacity97–99

Bounded composite verification is recorded in
[RECENT-TEXT-OPTIONS-VERIFICATION.md](RECENT-TEXT-OPTIONS-VERIFICATION.md).
Seven new frontend groups, two native config groups and actual General/Welcome
previews pass. The single full gate retains its aggregate Bitwarden oracle
failure; unchanged isolation and uncovered continuation are explicitly separate.

`general.recentFilesMax` makes the existing recent-database capacity configurable.
The default remains12, matching the pinned KeePass AceMru.DefaultMaxItemCount.
The older inventory's fixed-eight description was stale: TS/Rust constants were
already12 before this batch. This batch adds the saved setting and clear actions.

## Capacity and persistence

The compact implementation accepts integers0–100. Zero disables recent recording
and clears paths/names. Invalid TS values preserve a valid caller fallback;
invalid native numeric ranges normalize to12 and wrong JSON types remain serde
errors. Native container defaults load older files without the new setting.
This bounded range is a SecPivot choice; it is not the full official uint range.

Both full settings normalization and native config normalization trim paths,
retain the first exact duplicate, preserve newest-first order and cap to the
saved capacity. TS drops nonstring input instead of converting it into paths.
Names remain only for retained paths. Changing capacity/list/names through the
actual store normalizes the three fields in one store update, so shrinking,
clearing or disabling cannot leave stale display names. Raising the capacity
does not recover paths already removed from the current configuration.

The successful vault open/create/save-as paths use the saved capacity through
the existing rememberRecent owner. Existing exclusions remain: remote paths,
transient document URIs and provider-refused persistent grants are not added.
Android persistable content URIs retain bounded readable names. No provider
grant is acquired/released by these settings or clear actions.

The General page adds a shared RecentFilesSettings card with numeric input,
current count and Clear. Invalid or empty drafts show the shared error note
and never persist. External settings replacement refreshes the draft. Clear
also appears under the Welcome recent list and is disabled during existing
busy operations. The list scrolls within240px/32vh with the existing6px row
gap and scrollbar token, keeping Clear and the existing guard controls outside
the long-list scroll area. Both actions use the same atomic list normalization.

These operations affect the configured recent paths/names only. They do not
delete database files, change an open session, modify vault/master-key bytes,
forget credentials or change the independent remember-last-database preference.
Other existing settings/log/backup storage is not a history-erasure guarantee.
Configuration write failure retains the existing settings error behavior;
clearing an in-memory list is not proof of successful disk persistence.

## Theme and evidence boundary

The card composes existing setting-card/heading/row/note, AppIcon, numeric
TextField(size=control) and action Button. It reuses the existing96px numeric
wrapper without new control CSS, palette or theme token. Welcome adds the shared
field Button and a bounded list scroll wrapper; its original row chrome remains.
No page redesign is added.

The completed combined checks cover strict0/12/100/default/invalid fallback, fresh native
and frontend save/load, old configs, atomic pruning/no stale names, disabled
successful-open/create/save-as behavior, preserve existing remote/transient
exclusions and settings write failures. Actual card/Welcome previews cover
three themes, two languages and1280/320px, numeric invalid drafts, clear/reset
state and absence of vault/provider operations during clearing. Use the one
combined gate and only affected continuation after failure.

Native WebView/Android/provider grants and full official MRU connection-info,
case-insensitive display-name identity and credential-source semantics remain
open. Development is not a broad TODO completion or a history-erasure claim.
