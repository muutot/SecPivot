# Explicit file URI normalization (development record)

Final combined acceptance is recorded in
[BATCH-CONVERGENCE-VERIFICATION-20261208.md](BATCH-CONVERGENCE-VERIFICATION-20261208.md).
The sections below retain the original preparation history; use that report for
executed results and remaining compatibility/platform boundaries.

Requested parsed URL components now admit explicit file URI backward separators
and internal literal spaces. The original source still supplies SCM/RMVSCM.
Only file: input takes the new normalization branch: backward separators become
forward separators and literal spaces become %20 before the pinned parser.
Fragment separation and ordinary URI escapes remain. The later G5 repair
escapes question-mark/query text into PATH and leaves QUERY empty. A subsequent
repair decodes one layer of explicit-file escaped dots/slashes/backslashes before
pinned path compression, matching the executed Windows probes. Raw implicit DOS/UNC paths still escape
those characters as filename text before parsing. See
[AUTOTYPE-FILE-QUERY-REPAIR.md](AUTOTYPE-FILE-QUERY-REPAIR.md) and
[AUTOTYPE-FILE-PATH-ESCAPE-REPAIR.md](AUTOTYPE-FILE-PATH-ESCAPE-REPAIR.md).
No file, share, provider, network, command, nested macro or OS input is opened.

Controls and input over65536 UTF-8 bytes refuse before normalization. Leading
and trailing whitespace remains outside the component gate. Existing drive/
authority/host/userinfo/port and terminal/output bounds remain. Non-file network
URIs retain their whitespace/backslash refusal. Internal encoded spaces and
large source normalization stay subject to the final sequence output budget.
The parsed temporary source buffer does not claim whole-process erasure.

Two complete metadata groups prepare nine DOS/UNC/localhost and URI-percent/
query forms/all81 components plus control/UTF-8/expanded-space/refusal boundaries.
One actual entry group prepares read-only literal macro compilation, Text-only
tokens, finalization without HOTP consumption and whole DB/cache/session equality.
Four prior negative strings for now-supported spaces/backslashes are replaced
by still-invalid trailing-space or drive-relative sources. Their complete
inverse plus removal of the additions restores the entire old metadata fixture;
all earlier actual entry bytes remain untouched.

The expected .NET rules are source-reviewed from the retained read-only URI.cs
PrivateParseMinimal and path canonicalization under ignored
.workbuddy/references/autotype-url (SHA-256
a5ed80fa3cfbe22a018bff93e8ad8326f8b7abf724eba0629bc1bc3825e41d69).
These prepared expectations are not an executed official oracle. The sole
verifier must run actual Windows System.Uri and official literal helpers against
the full forms, preserve mismatches/legacy query quirks and check all original
HTTP/date/FTP/file/implicit-source and native terminal/HOTP regression bodies.
Full .NET Uri dialects and actual native input remain explicit boundaries.

This logical unit follows implicit-path2db8bca9 and is outside frozen
G4 Main480944cb. Both later units/eight prepared groups join one subsequent
assembled acceptance; they do not alter the ongoing ten-group G4 source. Root
performs development and source/Git review only. The sole verifier executes
checks and independent repair owns real failures. Complete commits integrate
with cherry-pick -x, and no broad TODO is checked.
