# Native mailto URL projections (development record)

Final combined acceptance is recorded in
[BATCH-CONVERGENCE-VERIFICATION-20261208.md](BATCH-CONVERGENCE-VERIFICATION-20261208.md).
The sections below retain the original preparation history; use that report for
executed results and remaining compatibility/platform boundaries.

Requested parsed URL components now admit the mail-to-style single authority
without leading slashes or a path. The seven components are projected entirely
inside native sequence compilation. HOST/USERINFO/USERNAME/PASSWORD use the
pinned authority parser; PATH is empty. PORT retains an explicit source port,
including80, and otherwise uses the System.Uri mailto registration default25.
QUERY retains its explicit question-mark prefix, including an empty query.
SCM/RMVSCM still use the exact original source before any URI parsing.

The inspected .NET Framework UriSyntax.cs registers MailToUri with port25 and
MailToLikeUri plus userinfo/port/query/fragment flags. Uri.cs authority handling
admits this syntax without two slashes. Retained read-only source hashes are
UriSyntax.cs d583859c7ed5757b81f4ede0c6ba98e982e84fb33eda95c53a9c705f572eb468
and Uri.cs a5ed80fa3cfbe22a018bff93e8ad8326f8b7abf724eba0629bc1bc3825e41d69
under ignored .workbuddy/references/autotype-url. Source inspection prepares
expectations; it does not prove executed official/native agreement.

This bounded subset rejects empty authorities, leading slashes, paths, comma/
semicolon address lists, repeated unescaped@, whitespace, backward separators,
invalid host/port, controls and source over65536 UTF-8 bytes. The native exact
byte limit is independent of the official runtime's smaller character limit.
All components remain encoded terminal text with existing sequence/output bounds.
No mail, DNS, network request, file/provider/command launch, OS input, nested
macro or HOTP is executed. URL credentials never enter renderer/config/logs.
Parser temporary buffers do not claim whole-process erasure.

Two complete metadata groups prepare six forms/all54 components, explicit80/
2525/default25, uppercase source/host, encoded credentials, query/fragment,
empty query, host-only input, complete refusal and ASCII/Unicode byte limits.
One complete actual entry group prepares read-only terminal compilation,
Text-only macro tokens, finalization without HOTP consumption, full DB/cache/
session equality and deferred-HOTP refusal. Four obsolete mailto negative-only
rows change to still-unsupported gopher sources; the existing positive lexical
mailto row stays intact. Removing additions and reversing those four strings
restores both entire prior fixture files exactly.

This logical unit follows implicit-path2db8bca9 and explicit-filefe2c9a6d,
outside the frozen ten-group G4 composition. Their combined eleven prepared
groups await one later sole-verifier acceptance, including actual Windows
System.Uri/official literal-helper output for every form and retained original
HTTP/date/FTP/file/implicit-path/terminal/HOTP/replay regressions. Empty-authority,
path/list forms, Unicode/IPv6 dialects, full .NET Uri/SprEngine behavior and
actual platform input remain explicit boundaries. Root performs development
and source/Git review only. Independent repair owns real failures. Complete
logical commits integrate with cherry-pick -x; no broad TODO is checked.
