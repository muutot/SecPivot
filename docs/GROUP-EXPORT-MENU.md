# Group export menu development 257–258

The group menu opens the existing XML or encrypted KDBX export dialog with the
clicked group as its initial scope. It does not change the tree selection, browse
range, search filters or selected entries. The dialog receives an empty selected
entry list, so an unrelated list selection cannot become an export choice.

`GroupTree` and recursive `GroupNode` expose optional
`onexport(uuid, format, sourceRoot)` with exactly `xml` and `kdbx`. The compact
`export` parent admits only its enabled direct `export-xml` and `export-kdbx`
leaves. Node carries a separate `exportSourceRoot`; menu and long-press captures
retire when that root changes. Desktop native capability is required; read-only,
root and recycle-bin groups remain eligible because export does not mutate them.
See `GROUP-EXPORT-MENU-LAYOUT.md` for the independent 258 implementation.

## Page and dialog ownership

`handleGroupExport` validates the exact format, current page root, group membership
and desktop capability before entering the existing export handlers. Command
surfaces and reload blockers refuse a competing request. Those handlers preserve
the current busy, close, reload and Auto-Type guards and capture the current
session view and epoch. A group request additionally requires the page session ID
to match the captured view and a non-null raw vault publication.

The optional draft `sourceCurrent` closure compares `vault.get()` with that exact
raw publication and the page root with the captured page root. It never compares
the raw publication with a Svelte proxy. Both export-current guards call it before
confirmation, after picker completion and through the existing service callback.
A replacement publication invalidates the group draft even if its revision or
group UUID is unchanged. Generic toolbar exports retain their previous draft
shape and captured selection behavior.

Both dialogs accept optional `initialScope: all | group`, defaulting to `all`.
Their keyed mount captures this preference once with `untrack`; a valid group
request initially chooses `group`. The existing scope selector remains visible:
the user can explicitly choose the entire database. The shared parent-group
preference remains available. XML keeps its plaintext/history/attachment warning;
KDBX keeps session-key or user-selected output-key behavior, password confirmation
and transient key cleanup. No credentials are copied into the page draft.

## Existing native behavior and official comparison

No new IPC, configuration, KDBX field or native export engine is introduced. The
existing `XmlExportScope::Group` path resolves the selected native group and
exports the complete modeled subtree; virtual root resolves to whole-database
content. Existing scoped XML/KDBX validation, resource preservation, destination
checks and detached output database remain responsible for export correctness.

The pinned official source in `.workbuddy/todo-verification/xml-official-source/`
shows `MainForm.cs::OnGroupExport` calling
`PerformExport(GetSelectedGroup(), true)`. The complete
`MainForm_Functions.cs::PerformExport` checks the active database and export
policy, supplies the selected group (or root) to `PwExportInfo`, and invokes
`ExportUtil.Export`. This development adds the corresponding group entry point
for the two supported formats. It is not evidence of full exporter/plugin,
policy, foreign-metadata or GUI-client parity.

## Verification boundary

257 owns page/dialog source binding; 258 owns the compact group menu. Product
checks, formatting, rendered inspection and actual export regression acceptance
are pending the designated verifier's next assembled batch. Neither belongs to
the frozen 245–256 source. No broad TODO is checked. The primary thread performs
source/diff review and Git integration only; it does not run product tests or a
second build. Real vaults, providers, shared clipboard and OS input are untouched.
