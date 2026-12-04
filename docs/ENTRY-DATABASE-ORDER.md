# Entry database order (263–264, development)

Current sorting persistence supersedes the original local-only configuration
scope below. general.entryListSorting now remembers databaseOrder and the prior
column/direction through one shared Page binding, including this menu and header
cycle. Source/mode admission, filter traversal and non-mutating vault behavior
remain. See ENTRY-LIST-SORTING-PERSISTENCE.md for the complete contract and later
delegated verification; the original263–264 notes describe their historical bytes.

The toolbar View cascade exposes Use database order. This local display mode retains the existing filter result order: group traversal plus each group's saved current-entry collection order. Search/tag/advanced/subgroup eligibility remains the current filter's responsibility. Saved order bypasses favorite-first and column-key collation; it never sorts/mutates a vault collection, fetches a value, marks dirty, saves a database or persists a new setting. Initial title/ascending sorting is unchanged. Toggling off restores the retained previous column and direction.

Column clicks now follow ascending, descending, database order for the same column, matching the statically inspected pinned KeePass MainForm_Functions.cs SortPasswordList (1683 onward). A click from database order or on another column begins that column ascending. EntryTable accepts sortCol:null to display no active sorting glyph while database order is selected; all existing row/column chrome and sizing remain.

The toolbar menu captures session view/epoch, Page root proxy, enabled mode and a closure over the independently captured raw publication. The exact toggle-database-order callback receives this captured target after menu close. Current publication/root/view/epoch/mode, busy, reload/close and disposal guards must all hold before changing local display state. Repeated/stale callbacks do not toggle a newer mode or session. Read-only and browser previews may use this display mode because it does not mutate data; a missing current source remains disabled.

Menu264 adds only one checkbox inside the existing View cascade after List grouping, using the existing database icon. Both optional menu-input flags default false; disabled checked state remains visible. No CSS/theme token/font/metric or settings/native schema changes. Source review confirms no extra top-level menu row, local state only and complete fixed-leaf dispatch. See ENTRY-DATABASE-ORDER-LAYOUT.md for menu ownership.

Product, formatter, behavior, actual component and official comparisons are pending in the next unified257–264 batch, with one product build. Frozen245–256 and its original failures remain separate; repair agents own the reported native/vendor/fixture issues. Root performs development/static/Git review only. No broad TODO is closed.

Acceptance must cover group/entry traversal order, equal titles/favorites and all grouping modes, filtered subsets/native ID results/tag/advanced/subgroup views, empty/current/read-only/browser sources, repeated toggle/prior direction restoration, all three column-click states and new columns, null sort glyph/accessibility behavior, source replacement/root proxy/raw publication/view/epoch/busy/reload/close/disposal rejection, unchanged selection/browse/query/config/dirty and existing menu leaves. Actual menus/table require both locales, themes,320px/short windows, keyboard scrolling and focus return. This local mode does not itself add persisted entry rearrangement, full native WebView/client or arbitrary-depth/resource guarantees.
