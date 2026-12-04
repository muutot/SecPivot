# View sorting menu

View → Sorting exposes each currently visible sortable column, followed by
explicit Ascending/Descending actions. Built-in labels use the same localization
as the table; custom labels/IDs preserve their spelling. Password, TOTP and other
columns marked non-sortable do not become sortable through this menu. The
existing Use database order action and header's three-state sort cycle remain.

Choosing a different column, or choosing a column from database order, starts
ascending order. Repeating the active column preserves its direction. Direction
actions reactivate the remembered column only while it remains visible and
sortable. Checks reflect the current active column/direction; database order
shows neither check. No database mutation or vault command is performed. The
shared sorting persistence binding saves display preferences through existing
settings IPC. The sortedEntries projection and comparator implement the
actual ordering. Report views retain their native report order and disable this
ordinary sorting menu; their existing column-header behavior is unchanged.

`entry-sort-menu.ts` copies names-only visible metadata. It refuses malformed,
duplicate or incomplete catalogs and more than256 sortable columns or64Ki UTF-16
ID/label units; it publishes no truncated catalog. The input scan is bounded
to8192 displayed columns. Action IDs encode complete IDs with canonical JSON,
preserving quotes, Unicode and separators. Only a unique enabled terminal leaf
under the unique enabled View/Sorting ancestry authorizes a change.

Page reuses the toolbar's captured session-view/epoch/raw-source/root target,
including busy/reload/close/disposal checks. It rebuilds the live metadata menu
at dispatch and rechecks ownership after resolution. A hidden column, a report
transition or source retirement refuses a queued action. All state changes stay
inside the existing sortCol/sortDir/databaseOrder variables. Their shared
useEntrySortPersistence binding loads and saves general.entryListSorting,
including the remembered column/direction while database order is active.
Component markup, CSS and shared theme tokens are unchanged. See
ENTRY-LIST-SORTING-PERSISTENCE.md for defaults, strict normalization and ownership.

Four helper/menu groups and four complete Page-handler groups are prepared,
covering metadata-only reads, malformed/budget refusal, canonical action IDs,
complete enabled ancestry, locale/check matrices, repeated/explicit sorting,
read-only/non-mutating behavior, hidden fields and interrupted-source admission.
Root performs static source/Git review only. The sole verifier will execute the
assembled Columns/Sorting batch with one build and actual menu/header ordering
and keyboard/touch/theme/narrow scenes, including the later sorting-persistence
source and prepared round-trip/reactive fixtures. The stable-column persistence
implements the ListSorting purpose with documented default/comparator differences;
full .NET ListSorter or native WebView/client parity is not claimed. No broad TODO
is closed. Earlier detail/topmost acceptance excludes these sources.
