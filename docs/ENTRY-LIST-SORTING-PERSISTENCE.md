# Entry list sorting persistence

Ordinary list sorting now survives settings reload and restart. The View sorting
menu, table header's ascending/descending/database-order cycle and existing Use
database order action share the Page sortCol/sortDir/databaseOrder state and one
reactive persistence binding. Rearrangement's accepted sorting deactivation uses
the same state. Report presentation does not write ordinary sorting; clicking a
sortable report header exits the report and saves the resulting ordinary choice.
This is a display preference and never marks the vault dirty.

general.entryListSorting is a camelCase TS/Rust config object containing column,
direction and databaseOrder. Defaults preserve SecPivot's existing title/asc/false
behavior. The remembered column and direction remain stored when database order
is enabled. IDs are stable across column reordering or hiding. Hidden or missing
custom columns stay remembered; the menu's existing current-visible admission
still refuses their direction actions until they are visible. A custom ID stores
only its name, never the field value.

Both normalizers admit the exact sortable builtin IDs and exact custom: IDs,
including empty names and Unicode/whitespace/control characters. The complete ID
budget is 2Mi UTF-16 units; overflow refuses to the fallback without truncation.
Password, TOTP, unknown builtins and wrong types refuse. Each malformed field
uses an independently validated caller fallback in TS and the corresponding
native default in Rust. Direction accepts only asc/desc and databaseOrder only
booleans. Old missing fields and arbitrary wrong-shaped JSON load safely without
discarding unrelated valid configuration. Native normalize_config also validates
direct typed ConfigStore::set calls, beyond serde deserialization.

useEntrySortPersistence.svelte.ts subscribes to the actual shared settings store.
Synchronous subscription publication is untracked using client Svelte untrack,
so saved-state comparison cannot retrigger subscription or cleanup. Initial or
late settings load applies saved metadata without publishing startup defaults.
Unrelated settings publications with the same saved sort leave a pending user
choice intact. One second effect normalizes live state and calls updateGeneral
only for a real difference. The existing single-flight queue suppresses stale
native write acknowledgements when a newer choice has been queued. External
saved-sort changes apply without feedback writes. Cleanup unsubscribes and rejects
late callbacks. No new IPC command, vault read, markup or CSS is introduced.

Pinned official source is the local KeePass2.x-VS2022 archive under
.workbuddy/todo-verification/xml-official-source. AceMainWindow.cs exposes
MainWindow.ListSorting; MainForm.cs restores it and MainForm_Functions.cs saves
the ListSorter. ListSorter.cs defaults Column=-1 and Order=Ascending, whereas
SecPivot retains its existing title/asc initial display. Official sorting stores
a positional column index and comparison flags; SecPivot stores a stable field ID
and uses its current field comparators. This implements remembered sorting with
stable-ID enhancement, not complete .NET/ListSorter/culture equivalence.

Prepared verification comprises four helper/settings groups, nine full client
composable/real-store/complete-Page groups and five native config groups. The
frontend fixture compiles the entire production module and actual Page binding
with real Svelte client runes and the same client untrack. Complete Page menu,
header cycle, database-order dispatcher, report exit and rearrangement's accepted
deactivation before mutation are observed through
that binding. Synthetic IPC covers late initial load, one save/no-op, unrelated
updates, in-flight stale ACK, normalization and remount. Separate store seams
cover subscription count, delayed baseline, external changes, correction and
disposed late callbacks. Native tests use real TempDir ConfigStore load/set/fresh
reload, full sortable-ID/direction/mode matrix, malformed shapes/fields, casing
and UTF-16 limits. No real vault/provider/input/clipboard is used.

These are preparation counts, not executed results. Root performs source/Git
review and complete-commit cherry-pick integration only; the sole verifier owns
the next latest-Main combined formatter/check/build/frontend/native and actual
menu/header/reload acceptance. The current detail/topmost freeze excludes these
later bytes. No broad TODO is checked on preparation evidence.
