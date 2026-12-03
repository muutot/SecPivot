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

## Frontend integration (275 development)

`expiry-find.ts` owns the typed literal range catalog, strict action decoder,
complete snapshot membership/duplicate/sparse result refusal and a browser-only
calendar demo. Native `vault.findExpiry(range,revision,requestId,whenCurrent?)`
captures exact raw publication/root, active epoch/topology and revision before
IPC, then repeats every guard before returning a freshly copied complete ID
list. It supports read-only sessions and never publishes a database snapshot.
No settings flush is needed because this query consumes no application setting.
Both date paths bound years to the official 1–9999 domain. Browser local-time
ambiguity handling follows JavaScript Date and does not prove native/.NET parity.

Page captures source/view/epoch/revision and the existing filter/browse owners
when the toolbar opens. A closure retains raw filter identity across the menu
Svelte-proxy boundary. After close it reauthorizes exactly one enabled Search
ancestor, expiry submenu and fixed direct leaf, before clearing keyword/advanced/
tag filters and selection and opening the whole-database result view. Its raw
owner has only source fields, range/request ID and locally reactive status; it
does not retain a linked chain of previous views. In-flight results remain empty
and `EntryTable.searchPending` plus the existing toolbar filter label explain
the state. Failure shows the localized retry message; choosing a range retries.
The existing list filter consumes exclusive current IDs in database traversal
order; saved column sorting still applies. No secret is read by the filter.

Clear, typed quick search, advanced/tag queries, explicit tree selection, source
publication/revision, busy/reload/close, session view/epoch changes and disposal
retire the expiry owner. Effect cleanup cancels its exact native request,
including explicit clears and newer queries. Stale IDs match no entries before
retirement effects run. The bounded date result is captured at invocation and
does not refresh from a timer. Ctrl+G/Locate in tree retains this explicit global
result view while revealing the selected parent. Result focus repeats generation/
source/filter/browse/selection/surface guards after tick; later navigation or
selection keeps its own focus.

The existing toolbar indicator and clear button are reused; Page style bytes
are unchanged and no extra settings card or dialog is introduced. Layout276
adds the fixed compact submenu separately. Static source/whitespace/identity
review is not runtime acceptance; the next combined verifier owns actual
components, raw/proxy/late-response/cancellation and native/official boundaries.

The279 browser-identifier correction is described in
`ENTRY-EXPIRY-BROWSER-IDS.md`: the bundled opaque demo IDs use a separate bounded
read-only membership context; native Page/service/result UUID admission remains
strict. Actual demo acceptance is queued for the same next combined batch.
