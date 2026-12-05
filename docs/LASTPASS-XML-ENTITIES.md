# LastPass explicit legacy Chrome decoding

Development source, 2026-12-05; assembled verification is pending.
This fourth LastPass unit joins protected notes, backslash groups and unselected
columns after the current frozen import/icons/layout v2 composition.

The retained official LastPass importer unconditionally replaces exact lowercase
`&lt;`, then `&gt;`, then `&amp;` in its input to support older Chrome-extension
exports. Those spellings can also be literal password data in other exports.
SecPivot therefore offers an explicit per-import source choice only when the
complete isolated six-column LastPass dialect and one of those spellings occur.
The default preserves literal text; ordinary, partial and mixed canonical CSV
remain isolated, and no choice is saved in application settings.

`CsvImportOptions.lastPassXmlEntities` applies only for exact boolean true and
the LastPass dialect. Chosen conversion uses the same case-sensitive ordered
replacements after existing strict CSV parsing. These three replacements cannot
create a CSV quote, comma or record separator, so per-cell conversion preserves
the parsed CSV structure. It is not recursive HTML/entity decoding: for example
`&amp;lt;` becomes literal `&lt;`, while uppercase, numeric and other named
entities remain untouched. Standard values, group segments, secure-note parsed
blocks and unselected display labels/values follow the chosen conversion.

Any changed row or header causes a protected complete `LastPass Source Row`
archive even when all columns are mapped. Its original decoded CSV header/cell
arrays retain the pre-conversion spellings, positions, duplicates and lengths.
`LastPass Source Note` retains the original pre-conversion note; parsed note
blocks use the chosen values and existing collision-safe protection. Default
literal imports retain the earlier output, including no row archive when
there are neither unselected columns nor changed data. This is not a byte-exact
CSV archive. Existing4096-column/cell/custom-field,1048576-raw-row and8388608
added-source-output UTF-16 limits also apply to compatibility-created archives.

`chooseLastPassCsvDecoding` owns detection and repeats view, activity and native
epoch admission around the host choice. The host receives only a captured view
and current-owner callback, never file text, names, fields or credentials.
`importTextFile` adds an optional async prepare stage, unmounting its generic
progress shell before an interactive dialog and resuming the same opaque
activity only when accepted and still current. Cancellation performs no group
or entry command and produces no success/error message. Existing callers
without prepare keep their prior flow. Hosts without a choice callback retain
literal import. CSV plaintext still lives in the existing frontend local flow;
no native-only parser, global cache or whole-process erasure is claimed.

Page mounts the shared small dialog by exact prompt identity. A closure holds
the original raw masked-snapshot identity outside deep `$state` proxying; view,
native epoch, snapshot identity, read-only, file-reload, close and caller activity
guards refuse stale confirmations. The lifecycle effect, active-tab subscription
and disposal cancel pending choices. Replaced or repeated prompt callbacks
cannot resolve a later prompt. The Page CSS is unchanged;
`LASTPASS-CSV-DECODE-DIALOG.md` records semantic-token/compact primitive reuse
and the pending locale/theme/narrow/short-window/keyboard scenes.

Five mapper groups, three actual Page/CSV/bulk-wire groups, two complete progress
flow groups, four complete Page-owner callback/effect groups and one native
KDBX group are prepared. The shared
`tests/fixtures/lastpass-xml-entities-wire.json` binds the actual frontend input
to native protected source and decoded standard values before and after
synthetic encrypted save/reopen. All prior test bodies remain, with only two
import/actual-helper fixture seams adapted. Root reviews source/Git/bytes and
prepares tests without executing tests, compiler, formatter, build or UI; the
sole verifier accepts the later whole composition once.

Inspected primary source: retained `KeePass/DataExchange/Formats/LastPassCsv2.cs`
under `B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/xml-official-source/KeePass2.x-VS2022`,
SHA256 `e1f56a0950902cd8e16dc44c5861355e134121fb6f7583c1733af09e183de5f7`.
The source transformation is aligned when explicitly selected; official runtime
comparison, real exports/providers, full standard-field mapping and exact source
group whitespace remain separate gaps. No broad TODO is checked.
