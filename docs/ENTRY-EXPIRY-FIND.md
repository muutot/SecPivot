# Fixed expiry searches (274 development)

The complete pinned KeePass `MainForm_Functions.cs::ShowExpiredEntries`, nine
`MainForm.cs::OnFindExp*` handlers and `PwDefs.IsTanEntry` were read directly.
The ranges are expired, 1/2/3 days, 1/2 weeks, 1/2 calendar months and any future
expiry. Past includes equality; future ranges exclude equality. Bounded ranges
add days or clamped calendar months to UTC now, convert to the local target date
and use exactly 23:59:59, matching the inspected official calculation. Calendar
months are not 30/60 days. Ambiguous/unresolvable local end-of-day or overflow
refuses the request; full .NET timezone/client parity remains unproved.

`find_expiry_entries({sessionId, revision, requestId, range})` returns the existing
`NativeAdvancedSearchResult {revision, entryIds}`. `vault/expiry_find.rs` owns the
fixed serde enum, captured clock/window and metadata-only complete current-tree
query. No expiry date, title, password, value or history is returned. The only
field borrowed is the current Title for the exact case-sensitive `<TAN>`
exclusion; no reference or OTP expansion occurs. Group searching follows nearest
explicit inheritance, including re-enabled children of disabled ancestors. The
recycle bin has no independent exclusion: its actual inherited searching state
controls eligibility, like the official explicit find. Missing/disabled expiry
is excluded. This is distinct from the pre-existing expiry maintenance dialog.

The whole native tree is bounded to 100,000 groups/current entries each, with
unique nonnil identities, raw parent/membership and final reachability checks.
An iterative root-first preorder avoids recursive stack growth; the existing
2-second cancellable Budget covers traversal. Failure returns no partial list.
No candidate, dirty flag, revision, timestamp, history, save or resource changes
occur. Read-only sessions are supported.

`commands/advanced_search.rs` exposes the command through its existing main-only
advanced-search caller slot and `cancel_advanced_search`. UUIDv4 admission, active
lifetime/revision capture before queueing, active-end ABA guard, caller-owned
cancellation and final worker checks are retained. An expiry query supersedes
an advanced query and vice versa; Page will keep these filters exclusive. The
clock/window is captured once before worker queueing. The invoke is registered
in `lib.rs` and domain exports in `vault/mod.rs`. No config or persisted schema
is added. Frontend/menu integration follows 275–276.

This is source-reviewed development, outside the frozen 257–273 verification
batch. Root ran no product tests/check/build/Cargo/formatter. The sole verifier
will cover deterministic equality/day/month/leap/DST boundaries, inheritance/
TAN/bin/readonly/root/current-only behavior, identity limits, source/caller ABA,
complete command/service/Page, browser demo agreement, actual theme/narrow/
keyboard menu scenes and one assembled build at the next combined milestone.
No broad TODO is checked and previous RED evidence stays retained.
