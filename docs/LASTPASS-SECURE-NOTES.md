# LastPass protected secure notes

Development source, 2026-12-05; later assembled verification is pending.
This unit is outside the frozen import/icons/layout v2 candidate.

Previously a LastPass secure note was imported with its `http://sn` sentinel as
the URL and its complete `extra` contents as ordinary visible Notes. The CSV
mapper now recognizes a LastPass header containing all six source names
`url`, `username`, `password`, `extra`, `name`, `grouping`, case-insensitively.
Presence of canonical `title`, `notes` or `group` disables this dialect so mixed
and ordinary CSV retain canonical precedence. The URL must equal `http://sn`
case-insensitively, without trimming or suffix matching.

For this exact source dialect, the sentinel URL is removed and all original
note text, including empty values and CR/LF spelling, is retained in protected
`LastPass Source Note`. Standard Notes becomes empty. A leading `NoteType:`
enables structured blocks: labels are trimmed, the first colon separates the
value without trimming it, CR/LF variants become LF in the parsed block, and
following lines continue the block. Exact `Notes` starts the final free-text
block; later colons stay literal. Every parsed block is a protected custom
field. Duplicate labels and literal numeric suffix collisions allocate unused
names without replacing any source block or the source archive.

The first nonempty initial value of an exact official password alias populates
Password only when the outer CSV Password is empty. Original Password and all
other repeated values remain intact; no fuzzy password inference is used.
Account, URL, bank and other structured fields stay protected custom fields
rather than becoming ordinary visible UserName/URL/Notes. This is an explicit
privacy enhancement over the official importer, not a claim of identical
standard-field output. NoteType is retained; it does not create a new native
entry type, website matching policy or auto-type recipe.

Preparation rejects a source note over 1,048,576 UTF-16 code units or more than
4,096 generated fields, including the protected archive. The whole row is
prepared before replacing its output fields. A limit failure produces the
existing content-free `CsvParseError`, which IO translates to the existing
invalid-CSV message before any group or entry is submitted. No aggregate CSV
limit, byte-exact source CSV archive or native-only CSV parser is claimed.
The existing CSV picker and bulk importer still carry the chosen CSV plaintext
in frontend session memory; the new protected flags apply to native storage
and snapshots, not to complete process-memory erasure.

The inspected primary implementation is the retained official KeePass source:

`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/xml-official-source/KeePass2.x-VS2022/KeePass/DataExchange/Formats/LastPassCsv2.cs`

Its SHA256 is
`e1f56a0950902cd8e16dc44c5861355e134121fb6f7583c1733af09e183de5f7`.
`ImportUtil.cs` supplies the exact password aliases (SHA256
`0106c778b9f55eadf52ff1beda8abafafb6dc3d09a309e714fc79969da89e72b`); no localized resource or
fuzzy aliases are evaluated. The source was inspected without executing the
official importer, so official runtime comparison remains pending.

Six complete mapper groups cover quoted source/newlines, aliases, duplicates,
suffix collisions, outer password, exact Notes tail, empty/unstructured notes,
dialect isolation and resource boundaries. One complete CSV-to-bulk test
compares the actual serialized IPC inputs against the shared public synthetic
`tests/fixtures/lastpass-secure-note-wire.json`. Two native tests deserialize
that same wire and cover actual bulk publication, protected values and masked
snapshots before and after encrypted temporary KDBX reopening, and invalid
batch target rejection followed by successful retry. Original fixture bodies
and the native publisher are retained. Root prepares but does not run these
tests, formatting, compilers, builds or product UI. The sole verifier accepts
this with later features in one frozen composition.

Backslash group-path development follows in `LASTPASS-GROUP-PATHS.md` and
remains outside the same frozen v2 scope. Exact source group whitespace, full
official field mapping and real export/client/provider behavior remain open.
Explicit old Chrome entity decoding follows in `LASTPASS-XML-ENTITIES.md`, also
outside the frozen v2 scope; its literal default retains the note contract here.
Unselected source columns are preserved by later development in
`LASTPASS-SOURCE-COLUMNS.md`, also outside the frozen v2 scope. No broad TODO
is checked, and no setting or visual surface changes.
