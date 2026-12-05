# LastPass unselected source columns

Development source, 2026-12-05; later assembled verification is pending.
This unit joins protected secure notes and backslash group paths outside the
frozen import/icons/layout v2 candidate.

The complete six-column LastPass dialect now retains columns that the fixed CSV
mapper does not select. This includes unknown columns, repeated known columns,
an ignored `fav` when canonical `Favorite` takes precedence, unnamed columns and
extra trailing cells. The same selected column indices that populate standard
fields determine which columns remain; mapped Password/UserName/URL/Notes and
Favorite keep their existing meanings. Ordinary, partial and mixed canonical CSV
keep their previous output.

When any column remains, a protected `LastPass Source Row` custom field stores
decoded JSON with `{columns, cells}` containing the complete original header and
cell arrays. Array order, repeated header names, raw cell text and array lengths
preserve the distinction between a missing cell and an explicit empty cell.
This is a decoded row archive, not byte-exact CSV storage: quoting, BOM and
record separators are handled by the existing CSV parser. Each unselected cell
also becomes a protected `LastPass <label>` field, including an empty value.
Trimmed labels over 256 UTF-16 code units or without a name use `Column N`; the
complete original label remains in the archive. Repeated labels, literal numeric
suffixes and fields already prepared from a secure note all share collision-safe
allocation, so no source block or archive is overwritten.

Admission limits are 4,096 header columns, 4,096 cells and 4,096 total generated
custom fields per row, including secure-note fields and the row archive. An
archived row allows at most 1,048,576 UTF-16 code units across its original
header/cell strings. New source-column field names and values, including JSON
escaping and repeated complete archives, share an 8,388,608-code-unit budget
across the document. This bounds this feature's added output; it does not claim
a global CSV input, secure-note-only or whole-process memory limit. Complete
field preparation precedes row publication, and any limit failure becomes the
existing content-free `CsvParseError` before IO starts group or entry commands.

The existing frontend CSV picker/parser holds chosen plaintext in session
memory. Protected fields use the existing native bulk importer, masked public
snapshots and encrypted KDBX storage; no new native command, logging, config or
automatic save is added. This is an explicit preservation enhancement over the
retained official LastPass importer's fixed source switch, rather than a claim of
identical official output or whole-process erasure.

The inspected primary source is retained locally at
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/xml-official-source/KeePass2.x-VS2022/KeePass/DataExchange/Formats/LastPassCsv2.cs`,
SHA256 `e1f56a0950902cd8e16dc44c5861355e134121fb6f7583c1733af09e183de5f7`.
Official runtime comparisons, real source exports/providers, old Chrome XML
entity behavior, full standard-field mapping and exact source group whitespace
remain separate gaps. No broad TODO is checked.

Four complete mapper groups are prepared for duplicates/canonical precedence,
missing/empty/long labels and secure-note name collisions, dialect isolation and
unknown-only entries, column/row/document budget boundaries. One complete real
CSV-to-native bulk wire group consumes
`tests/fixtures/lastpass-source-columns-wire.json`; an appended native group
consumes the same wire and checks actual import, masked snapshots and every
protected value before and after temporary synthetic encrypted KDBX reopening.
Original mapper, service and native fixture bodies remain byte-identical. Root
prepares source, fixtures, shared documentation and Git integration without
executing tests, formatter, compilers, builds or UI. The sole verifier accepts
this with the other LastPass features in one later frozen composition; failures
go to an independent repair agent.

Later explicit legacy decoding in `LASTPASS-XML-ENTITIES.md` also archives a
changed row/header with no unselected columns. The archive retains pre-conversion
source, while selected compatibility display fields use the chosen decoding.
Literal-mode output and this unit's original frozen boundaries remain unchanged.
