# Captured parent-group navigation (272–273 development)

The official complete `OnFindParentGroup` handler invokes
`ShowSelectedEntryParentGroup`, which resolves `GetSelectedEntry(false)`, selects
its actual parent, ensures the tree node visible and retains the selected entry.
The full `GetSelectedEntry` overloads use the focused entry, then the first
selected item. The pinned local official bodies in MainForm.cs and
MainForm_Functions.cs were read directly. No full-client parity is inferred.

SecPivot now exposes its existing Locate in tree behavior through the current
Search cascade, using the same label as Ctrl+G. It adds no top-level overflow
row, entry-menu row, settings, IPC or content mutation. The common
`entry-parent-navigation.ts` helper resolves only actual current-entry ownership
through the complete copied metadata context. Root entries explicitly select the
root header with `selectedGroup=null`, retaining an explicit root browse scope;
normal and displayed recycle-bin parents use their actual UUID. Read-only and
browser sessions can navigate because no writable operation is requested.

Menu opening captures the primary entry UUID, exact raw-store publication,
Page root proxy, source revision, session view and epoch. The toolbar callback
receives that captured target after menu close. It reauthorizes the unique enabled
Search ancestor and enabled direct fixed `locate-entry-parent` leaf. Changed
selection/publication/root/revision/view/epoch, busy/reload/close or another open
command surface refuses the old invocation. Tree button and Ctrl+G capture the
same target at their own invocation and use the same planner/guards.

Navigation selects the containing group, clears only the tag view and preserves
search/advanced-query text and entry selection. A fresh null-to-ID reveal still
works after repeated full collapse. Its animation-frame callback repeats source,
selection, browse/tree, query and command-surface admission with one generation
shared by all navigation paths; newer navigation, view/source change or disposal
cannot be overwritten. Page's style block and existing tree/table primitives
remain unchanged. Entry-table scroll/focus and native full-client behavior are
separate from this bounded group-tree reveal contract.

This is source-reviewed development, separate from frozen257–271 acceptance.
The sole verifier owns later formatting, behavior/type/build and mounted menu,
root/bin/readonly/browser, multi-selection, repeated reveal, stale callbacks,
source/session ABA, query/newer-selection and narrow/theme checks on the final
assembled batch. No broad TODO is checked here.

Browser demo IDs are opaque rather than strict UUIDs. The original272–273
ownership default did not admit the bundled demo IDs;283 adds a separate
read-only browser context for all three navigation paths. Native/default and
mutation admission stay strict. See ENTRY-PARENT-NAVIGATION-BROWSER-IDS.md
for the corrected implementation and pending composed acceptance.
