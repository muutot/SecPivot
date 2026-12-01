# XML export scope (85–87 development)

This batch is implemented and awaits unified verification by the designated
verifier. Source inspection does not prove a passing build, real WebView
behavior, platform dialogs or full external-client interoperability.

## Scope and settings

Desktop XML export now offers the entire database, the current browsing group
with all descendants, or the explicitly selected entries. Tree highlighting is
independent of browsing; the dialog captures `browseGroup`, not `selectedGroup`.
Selections are captured when opening and are not changed by subsequent selection
updates. Entry selection is limited to 4096 supplied UUIDs. Native parsing rejects
empty, oversized, invalid or missing selections; parsed duplicates are deduplicated.
The output retains source database traversal order.

`database.exportParentGroups` maps to KeePass `Defaults.ExportParentGroups`,
defaults to false, and is a strict boolean on both sides of the saved config.
The shared database-page control and XML dialog use the same persisted setting.
Browser and mobile settings controls are disabled. Browser/mobile XML, CSV and
HTML retain their existing export behavior; scope selection is desktop XML only.

With parent groups enabled, the native subset retains the real root and every
required ancestor, with only selected descendants and entries in those shells.
Without parent groups, the selected group becomes the root, including empty
selected groups. Selected entries are flattened into a synthetic `Entries` root.
Choosing All or the real/aliased root uses the existing complete XML exporter.

## Content and boundaries

The subset copies complete selected current and historical entries and only
their required attachment/icon resources, including group icons. Attachment
IDs, bytes and in-memory protection are retained inside the subset; the existing
PlainXml format/client protection limitations remain. Field references and
Auto-Type text stay literal; referenced entries are not automatically exported.

Group, entry and historical previous-parent bookkeeping outside the subset,
last-visible-entry pointers and the four database group pointers are removed.
Historical internal parent ownership is adjusted only when outside the subset.
Scoped export omits deletion tombstones. These pointer changes are a local
privacy enhancement over official cloning, not an exact metadata clone claim.
Other database metadata and settings are retained, and the plaintext warning
explicitly includes database metadata, passwords, protected fields, attachments
and entry history. Full/root export retains its original orphan/deletion behavior.

Selection, parent-child reachability, cycles, missing resources and pending
history leases are checked before owned content copies. The consuming subset
serializer clears its owned unprotected entry/history field strings and
attachment buffers on return or unwind. Protected values keep their existing
drop behavior. This is scoped ownership cleanup, not complete metadata or
whole-process memory erasure. The live database is not changed.

## IPC and cancellation

`export_xml` accepts optional tagged `scope`: `{kind:"all"}`, `{kind:"group",
uuid}`, or `{kind:"entries",uuids}`. Missing scope preserves old calls. Unknown
tag/field shapes are rejected by native serde. CSV/HTML services reject scope.
`vault.exportText` snapshots supplied entry arrays before any await and strictly
flushes settings before native admission.

The dialog captures its session view and backend lifetime epoch. Lock/close,
tab switches including A→B→A, replacement, reload application and busy admission
invalidate it. A late picker, export reply or finally cannot clear a new dialog.
The existing worker origin and operation guards remain. Queued workers hold
only nonsecret identity/scope metadata; content is prepared and written inside
the current source lock. The saved parent-group flag is checked before content
preparation and immediately before writing; a changed flag refuses publication.
Already started file I/O retains its existing behavior. Post-export actions use
the same saved preferences and completed-file guards as before.

## Reference and remaining work

The pinned KeePass 2.59 `ExportUtil.WithParentGroups` source collects selected
groups/entries and their ancestor chains, then filters the original hierarchy
in database order. Independent execution of those official methods is part of
the intended validation, alongside native synthetic KDBX, production frontend
handlers, config persistence, cancellation and theme/narrow-window rendering.

`Defaults.ExportMasterKeySpec` requests a separate output master key for export
formats that support encryption. It is independent and is now connected in the
unverified encrypted KDBX development overlay; see `ENCRYPTED-KDBX-EXPORT.md`.
Real Windows/WebView selectors, Android/provider output, full foreign metadata
semantics and complete cross-client interoperability remain open. Keep the
existing broad XML TODO partial until its entire wording has evidence.

The85–87 combined verification has now passed with retained initial failures and
four test-only repairs. See `SCOPED-XML-EXPORT-VERIFICATION.md` for current exact
coverage, immutable receipts and remaining runtime/client limitations.
