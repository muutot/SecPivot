Later native Page imports supersede the historical group-then-entry path below with one atomic candidate and exact source names; browser/legacy hosts retain that resolver. See `GROUP-PATH-ATOMIC-IMPORT.md`. Combined verification is pending.

# LastPass CSV group paths

Development source, 2026-12-05; later assembled verification is pending.
This unit and protected secure notes are outside the frozen import/icons/layout
v2 candidate.

The recognized six-column LastPass dialect now splits `grouping` on backslash
into optional `ImportCsvRow.groupParts`. Forward slashes remain literal text
inside a group name. In literal mode the original `group` string remains
available in the prepared row. Canonical, mixed canonical/source and partial
alias headers retain their existing slash-delimited path contract; detection matches the protected
secure-note gate described in `LASTPASS-SECURE-NOTES.md`.

`io.ImportEntry` carries optional source segments. `applyImportEntries` captures
all group strings, cloned segments and typed JSON cache keys before the first
asynchronous group creation. Explicit arrays and legacy strings have different
keys, so the same source text cannot accidentally share different group trees.
Empty explicit arrays resolve to the selected base group. Repeated paths reuse
the existing cache and child index. The resolver copies explicit segments before
awaiting, preserving source-session ownership on every create call.

Existing name trimming and empty-segment omission remain. This is a documented
difference from official KeePass, whose LastPass path splitting skips only empty
strings and preserves surrounding whitespace. The native `add_group` command
currently trims group names, so this unit does not pretend to preserve padded
or whitespace-only names. Source segments solve delimiter identity without
changing ordinary group editing or its native contract.

All group creation still uses the existing `add_group` route; one final
`import_entries` call contains only resolved group UUIDs and entry fields.
`groupParts` is frontend preparation metadata and never enters the native entry
wire. This does not turn the existing group-then-entry pipeline into an atomic
whole-tree import: a canceled or failed operation can retain groups already
created, while its late entry batch and old-view feedback are rejected.

The inspected official primary sources are the retained `LastPassCsv2.cs`
(`grouping` handler, backslash separator) and `KeePassLib/PwGroup.cs`
(`FindCreateSubTree`, exact child lookup and empty-string omission) under:

`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/xml-official-source/KeePass2.x-VS2022`

Source SHA256: LastPassCsv2
`e1f56a0950902cd8e16dc44c5861355e134121fb6f7583c1733af09e183de5f7`;
PwGroup
`1836977793c3f634bb94e2d3cd2b669f709ae0519bd80a0761b565ed245066d2`.
These sources were read without executing the official importer. Three mapper
groups cover backslashes, literal slash names, repeated separators, empty paths,
existing normalization, header isolation and reordered columns. Two full
resolver groups cover existing-child reuse, chosen base, async segment mutation
and captured owner. Two complete real service/wire groups cover source versus
same-text generic cache identity, repeated paths, selected-base placement,
captured paths and a late group response that stops before bulk entry creation.
Original fixture bodies/oracles remain. Root prepares these without running
tests, formatting, compiler, build or UI; the sole verifier accepts them with
later features in one frozen composition. No broad TODO is checked.

Later optional legacy decoding in `LASTPASS-XML-ENTITIES.md` applies the explicit
choice before group segmentation and protects the original complete source row.
The default literal delimiter and existing normalization policies stay unchanged.
