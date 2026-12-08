# Native implicit DOS and UNC URL projections (development record)

Final combined acceptance is recorded in
[BATCH-CONVERGENCE-VERIFICATION-20261208.md](BATCH-CONVERGENCE-VERIFICATION-20261208.md).
The sections below retain the original preparation history; use that report for
executed results and remaining compatibility/platform boundaries.

Requested URL components now recognize rooted drive paths and UNC paths without
an explicit file: prefix. The entire operation is a bounded string projection.
It does not open a file, share, network connection, provider or OS input target.
SCM/RMVSCM still process the original text first with the official first-colon
and exact-two-slash literal rules, including apparent macros and credentials.

A drive path starts with an ASCII letter, colon or legacy vertical bar, and a
forward or backward root slash. UNC starts with two slash characters and must
have a nonempty host followed by a path delimiter; additional leading slashes
are compressed. Device hosts . and ? are rejected. Drive-relative paths, lone
root slashes, UNC hosts without a path delimiter and leading/trailing whitespace
are outside this admission. Internal spaces are admitted for implicit paths.
Control characters and input over65536 UTF-8 bytes still reject before parsing.
That unit leaves explicit URI whitespace/backslash admission unchanged; the
later explicit-file extension is recorded in
docs/AUTOTYPE-FILE-URI-NORMALIZATION.md.

Only the parsed-component branch normalizes backward separators, drive bars and
leading UNC slashes. Implicit source percent signs, query/fragment delimiters
and spaces are escaped before the pinned URI parser: raw percent sequences stay
literal, and ?/# belong to the filename rather than QUERY/fragment. File PORT
is -1, DOS PATH drops its leading URI slash, UNC PATH retains it, and the
existing localhost projection applies. All values pass through native terminal
escaping and the existing sequence/output budgets; no nested macro or HOTP is
executed. Library temporary buffers and whole-process erasure remain separate.

Three complete metadata groups prepare twelve forms/all108 components, root,
space, separator, raw-percent, query/fragment, dot-path and localhost cases,
whole-component refusal, control/UTF-8 bounds and explicit-versus-implicit
reserved-character distinction. Two actual entry groups prepare read-only
terminal compilation/finalization, Text-only macro tokens, complete DB/cache/
session equality and deferred-HOTP refusal without counter consumption.
One obsolete negative raw-rooted path in the earlier lexical group changes to a
still-rejected drive-relative string. Removing the additions and reversing
that one string restores the entire prior fixture. All metadata test bytes
and all production bytes outside the complete admission block/comment remain.

These expected rules are source-reviewed, not executed PASS evidence. The
read-only .NET Framework URI.cs ParseSchemeCheckImplicitFile, PrivateParseMinimal
and implicit-reserved-character handling are retained under ignored
.workbuddy/references/autotype-url with SHA-256
a5ed80fa3cfbe22a018bff93e8ad8326f8b7abf724eba0629bc1bc3825e41d69.
The next sole-verifier composition must execute the actual official literal
helpers and Windows System.Uri against every synthetic form, preserve any
mismatch and verify existing HTTP/date/FTP/explicit-file regressions. Unicode,
escaped-dot/separator dialects, explicit file whitespace/backslashes, all
.NET Uri variants and actual platform input remain open boundaries.

This complete unit is later than frozen G4 Main480944cb and is not included
in that ten-group URL acceptance. Root performs development and source/Git
review only. The sole verifier accepts a later combined composition; actual
failures go to an independent repair agent. Full logical source commits
integrate with cherry-pick -x. No broad TODO is checked.
