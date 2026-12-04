# Configure Columns integration

View → Configure columns opens a complete local transaction for the current
database view. The existing header context menu remains available for quick
visibility changes. The catalog copies only IDs, localized labels, visibility
and widths; it never reads entry values. Saved order, unknown saved IDs and
custom-field spelling survive. Missing built-in/custom IDs append as hidden
columns with the existing 140px default; title retains its 0 default-width
sentinel. A complete catalog is refused above 8,192 columns or 2 Mi UTF-16 units
of IDs plus labels. There is no partial catalog or partial application.

`entry-column-settings.ts` validates full unique permutations and strict boolean
visibility/integer widths. Widths follow the existing TS/Rust configuration
contract: 30–400px, with 0 allowed only for title. Apply returns copied
`{id, visible, width}` objects and calls the existing
`appSettings.updateGeneral("entryColumns", result)` once. Cancel, unchanged
drafts and late callbacks perform no write. Merely opening the dialog does not
persist appended catalog defaults. No new schema, native command or setting
is introduced; the existing settings subscription/persistence chain applies it.

Page captures the session view, session epoch, exact raw store source and root
in a closure. Busy/reload/close/disposal refuse opening and application. The
captured saved-column baseline must still match by ID/order/visibility/width.
Source retirement and settings edits close the draft. Exact surface identity
prevents an older callback from closing or applying a replacement dialog. The
toolbar captures this target before dispatch and admits only the unique enabled
direct Configure columns leaf under the unique enabled View parent. Read-only
databases can configure their display without modifying database content.

The dialog shares `columnMenu`'s command-surface/Escape lifetime. Context-menu
owner cleanup retires the popup while preserving an active modal transaction.
Its raw keyed draft avoids proxy identity changes and is cleared on destruction.
The existing source/lock reset also clears this surface. Component ownership
and compact layout are recorded in `ENTRY-COLUMNS-DIALOG-LAYOUT.md`.

Four helper/menu groups and six complete Page function/effect groups are
prepared alongside the layout agent's seven component groups. They cover
names-only reads, catalog budgets, complete payloads, no-op/cancel, read-only
application, exact menu admission, source/session ABA, settings edits, disposal,
owner cleanup and late surface callbacks. Root performs static source/Git review
only. The sole verifier must run the next assembled Main batch's frontend,
settings/native round-trip, formatter/check/build and actual-component scenes.
The frozen detail/topmost batch excludes these subsequent sources. Actual
native WebView and full KeePass client parity remain unproved. No broad TODO
is checked by this development commit.
