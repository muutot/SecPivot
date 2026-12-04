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
shows neither check. No database mutation, settings write or native command is
performed. The existing sortedEntries projection and comparator implement the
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
inside the existing sortCol/sortDir/databaseOrder variables; there is no new
persistence contract. Component markup, CSS and shared theme tokens are unchanged.

Four helper/menu groups and four complete Page-handler groups are prepared,
covering metadata-only reads, malformed/budget refusal, canonical action IDs,
complete enabled ancestry, locale/check matrices, repeated/explicit sorting,
read-only/non-mutating behavior, hidden fields and interrupted-source admission.
Root performs static source/Git review only. The sole verifier will execute the
assembled Columns/Sorting batch with one build and actual menu/header ordering
and keyboard/touch/theme/narrow scenes. This menu enhancement does not claim
full KeePass ListSorting persistence or native WebView/client parity, and does
not close a broad TODO. Earlier detail/topmost acceptance excludes these sources.
