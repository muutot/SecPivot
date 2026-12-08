# Native WebSocket URL projections (development record)

Final combined acceptance is recorded in
[BATCH-CONVERGENCE-VERIFICATION-20261208.md](BATCH-CONVERGENCE-VERIFICATION-20261208.md).
The sections below retain the original preparation history; use that report for
executed results and remaining compatibility/platform boundaries.

Requested URL components now admit absolute ws: and wss: URIs with a nonempty
explicit authority. The existing pinned special-URL parser owns HOST, encoded
PATH/QUERY/USERINFO/USERNAME/PASSWORD, path compression and root slash. PORT
uses80 for ws and443 for wss, including omitted/explicit defaults, and retains
explicit nondefault ports. SCM/RMVSCM still process the complete original text
first with its existing first-colon/exact-two-slash rules.

The retained read-only .NET Framework UriSyntax.cs registers ws/wss with80/443
and the same HttpSyntaxFlags as HTTP(S): authority/userinfo/port/rooted path/
query/fragment. Its SHA-256 is
d583859c7ed5757b81f4ede0c6ba98e982e84fb33eda95c53a9c705f572eb468.
Locked url2.5.8 src/parser.rs has matching SpecialNotFile and default_port
registrations for ws/wss. This source review prepares expectations; it does not
prove an executed official/native result or full .NET dialect compatibility.

Existing raw controls/65536 UTF-8 byte budget, whitespace/backslash and missing/
empty authority refusal, host/port validation and final sequence/output bounds
apply unchanged. Output remains encoded terminal text. No WebSocket/network
connection, DNS/provider/file/command launch, OS input, nested macro or HOTP is
executed. URL credentials remain native and never enter renderer/config/logs.
Library temporary buffers do not establish whole-process erasure.

Two complete metadata groups prepare seven forms/all63 components, root path,
uppercase source/host, omitted/explicit default and nondefault ports, dot path,
encoded credentials/path/query, empty query, fragment and complete refusal/
control/ASCII byte-boundary cases. One actual entry group prepares read-only
terminal compilation, Text-only apparent macros, finalization without HOTP
consumption, full DB/cache/session equality and deferred-HOTP refusal. Both
entire prior fixture files remain byte-identical prefixes; no old expectation
or official source/oracle is changed.

This logical unit follows implicit DOS/UNC2db8bca9, explicit-filefe2c9a6d and
mailto11518ac6, outside frozen G4. Their combined14 prepared groups await one
subsequent sole-verifier acceptance with actual Windows System.Uri/official
literal helpers, native output/refusal/HOTP/readonly and affected replay closure.
Existing HTTP/date/FTP/file/mailto/implicit source regressions remain required;
IPv6/IDNA/.NET escaped-path dialects and actual platform input remain boundaries.
Root performs development and source/Git review only. Independent repair owns
real failures. Complete logical commits integrate through cherry-pick -x;
no broad TODO is checked.
