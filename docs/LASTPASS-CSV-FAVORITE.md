# LastPass CSV favorite flag

Development source, 2026-12-05; assembled verification is pending.

The existing CSV importer recognized LastPass name/extra/grouping aliases but
ignored its fav column. The source flag now maps to the existing favorite
metadata: 1/true selects favorite, 0/false clears it, and an empty cell leaves
the import metadata absent. Header matching remains case-insensitive and the
canonical Favorite column retains priority when both names occur. Invalid
explicit values use the existing content-free whole-import error. Credentials,
quoted notes, groups, source order and ordinary positional CSV behavior retain
the existing mapper.

The official LastPass generic CSV documentation identifies fav and its 1/0
semantics. Source inspected on 2026-12-05:

https://community.lastpass.com/kb/articles/56-import-data-into-lastpass-using-a-generic-csv-file%EF%BB%BF

The retained official KeePass source also registers a fav handler that marks
favorite entries. The source inspected without executing it is:

`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/xml-official-source/KeePass2.x-VS2022/KeePass/DataExchange/Formats/LastPassCsv2.cs`

SHA-256: `e1f56a0950902cd8e16dc44c5861355e134121fb6f7583c1733af09e183de5f7`. The existing SecPivot favorite metadata
representation is retained; the flag alias does not reproduce every official
boolean dialect or unknown source field.

Root prepares two complete mapper groups and one real CSV-to-bulk-wire group;
all original fixture bodies and the native favorite publisher remain unchanged.
This small alias fix joins the later complete import/icons/layout composition
on the sole verifier, with one final build. Root runs no tests, compiler,
formatter or UI. This does not prove full LastPass schema, secure-note type
mapping, unknown fields or real-client/provider compatibility; no broad TODO
is checked. No setting, locale, markup, CSS or clipboard behavior changes.

Later protected secure-note development is documented separately in
`docs/LASTPASS-SECURE-NOTES.md` and is outside the frozen favorite v2 scope.
