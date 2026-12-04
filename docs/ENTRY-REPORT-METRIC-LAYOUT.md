# Report metric column layout

The active report criterion now leads the entry grid, directly after the existing
icon track. A visible Title column follows it; every remaining ordinary column
keeps its relative order, object, width and visibility. The report view copies
the order without writing `general.entryColumns`.

The affected reports are:

| Report                    | Leading column    |
| ------------------------- | ----------------- |
| Last modified             | Modified          |
| Large entries             | Size              |
| Password quality          | Estimated quality |
| Similar pairs or clusters | Similarity        |

A missing criterion still uses the existing report-owned column and width.
An already visible Modified or Size column is promoted using its existing
object and width. Title remains hidden if the user hid it. Duplicate reports
have no numeric criterion and retain the ordinary visible order.

This resolves the initial-viewport problem in the retained 320px quality
screenshot from the 287–307 verification batch: ordinary Title and Username
previously preceded the quality column. Both saved and automatic widths stay
authoritative; the shared internal horizontal scroller, row metrics, theme
tokens, focus and virtualization retain their existing implementations.

## Column interaction ownership

While `columnLayoutOwner` identifies a report, header dragging cannot write
the report's projected indices into ordinary column preferences. An ordinary
drag that crosses into a report also retires without reordering or saving.
Ordinary dragging retains its threshold, drop computation and save callback.

Header resizing is unchanged: missing report columns keep their owner-local
30–400px width, while ordinary columns keep their existing persistence path.
Header sorting still exits the report through the existing Page handler.
The column context menu remains available. Non-sortable report headers show
their localized name and existing optional hint rather than promising reorder.

## Review and delegated acceptance

Static review confirms that both Page and EntryTable style blocks are unchanged.
No setting, IPC, native command, locale key or column service changes. No TODO
completion is claimed.

Product checks and rendering are delegated to the sole batch verifier after
integration, outside the frozen 287–307 evidence. Verify 320px and desktop
light/dark views for all five report kinds, saved and automatic widths, header
resizing, sort exit, column menu, ordinary drag and ordinary-to-report late
pointer release. Inspect that the criterion is at the leading edge and the
visible Title remains next, with no viewport overflow.

The older complete Page fixture
`tests/entry-batch-274-286-page.test.mjs` has one deliberate layout oracle change:
the test named “normal already-visible report column preserves existing width
and uses normal saving callback”, originally line 474, asserts array identity
with `columns.visibleCols`. The report now uses a promoted display array. Its
replacement oracle should assert `["modified", "title"]` order, reuse of both
original column objects and unchanged saved order/width, while retaining the
existing resize callback assertion. The fixture is owned by the repair/verifier
workflow and is not changed in this layout unit. Its hidden-metric two-column
length and all existing width/retirement assertions remain applicable.
