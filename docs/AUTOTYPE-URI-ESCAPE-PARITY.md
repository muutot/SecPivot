# Auto-Type URI escape parity

This bounded development unit addresses the URL projection differences
retained by the December 8 batch: WebSocket escaped PATH components, explicit
file URLs whose drive marker is not followed by a literal root separator, and
legacy V2 trailing-dot/all-dot PATH segments confirmed by the December 18
System.Uri oracle matrix.

## Bounded System.Uri behavior

Windows PowerShell 5.1 (`5.1.29712.1000`), CLR `4.0.30319.42000`, and .NET
Framework `System.Uri` establish the design inputs used here. This
characterization guides implementation and does not replace the sole verifier's
independent official/native comparison.

`ws:` and `wss:` decode one layer of path `%2E`, `%2F`, and `%5C` (in either hex
case) before ordinary dot-segment compression. Other escapes retain their
encoding, and query/fragment ownership is unchanged. For example,
`ws://example.com/a%2Fb%5Cc%2Ed` projects PATH as `/a/b/c.d`; `%252F` remains
`%252F`; and `a%2F..%2Fb` compresses to `/b`. The extra decode pass remains
absent for HTTP, HTTPS, and FTP, while rooted implicit DOS/UNC paths retain
literal percent signs.

System.Uri legacy V2 compression also strips trailing ASCII `.` from every path
segment and removes all-dot segments longer than two (`...`, `....`, and so
on) before ordinary `.`/`..` compression. Repeated slashes are preserved. The
ordering is observable for `.../../`: `a/.../../b` projects `/b`, while
`a/.../b` projects `/a/b` and a final all-dot segment leaves its preceding
slash (`a/...` becomes `/a/`). WS(S) and explicit file URLs apply one `%2E`
decode layer before this normalization (`a%2E%2E/b` becomes `/a/b`), whereas
HTTP/FTP retain `%2E` (`a%2E/b` stays `/a%2E/b`), double-encoded `%252E`
remains encoded, and implicit DOS/UNC percent text stays literal. HTTP/FTP
segments that are already WHATWG dot segments (isolated `%2E`, `%2E.`,
`.%2E`, whole `%2E%2E`, and their case variants) retain the pinned URL
parser's pre-existing behavior and remain outside this trailing-dot repair.
Trailing-dot trimming shields newly shortened segments from a second WHATWG
dot-segment pass, so `a/%2E../b` projects `/a/%2E/b`.

For an explicit file URL with no authority, a literal ASCII drive marker
(`letter:` or `letter|`) must be followed by `/` or `\`. Thus
`file:///C:%2FSynthetic/a`, `file:///C:%5CSynthetic/a`,
`file:///C:%252FSynthetic/a`, `file:///C|%2FSynthetic/a`, and
`file:///C:foo` refuse as invalid URL inputs. An encoded marker such as
`file:///C%3A/Synthetic/a%2Fb` is an ordinary rooted path whose later encoded
separator still decodes. A real authority retains its UNC ownership:
`file://server/C:%2FSynthetic/a` and
`file://localhost/C:%2FSynthetic/a` keep the host and normalize PATH to
`/C:/Synthetic/a`.

## Source and prepared coverage

`src-tauri/src/platform/autotype/metadata.rs` reuses its one-pass
dot/separator decoder for WS(S) and explicit file paths, extracts the
pre-parser path for legacy segment normalization, shields HTTP/FTP segments
that trimming would otherwise turn into WHATWG dot segments, and then
delegates standard `.`/`..` compression to the pinned URL parser.
Empty-authority file admission rejects a drive-like prefix unless its third
byte is a literal separator. No network, DNS, filesystem, provider, clipboard,
command, or OS input operation is added.

The existing three complete metadata groups prepare WS(S) escape/compression,
malformed empty-authority file roots, and accepted encoded-marker/host
controls. The 33-row metadata matrix checks all nine URL selectors against the
official System.Uri results for WS/WSS, explicit file, HTTP, FTP, implicit
DOS/UNC, trailing dots, all-dot segments, `.../../`, repeated slashes, encoded
controls, and query/fragment ownership. A 14-case HTTP/FTP regression group
checks that trimming-created encoded dots are not reinterpreted as WHATWG dot
segments, including marker-collision and repeated-slash controls. A
lightweight entry group exercises protected and unprotected values through
compile/finalize and verifies terminal text, read-only state, HOTP zero, and
unchanged database/cache/session metadata. The original HTTP/FTP and
implicit-path controls remain intact.

The sole verifier must execute a fresh Windows `System.Uri` vector comparison,
the affected metadata and entry tests, and the unified verification gate before
any TODO closure. The historical
[URL acceptance report](AUTOTYPE-URL-VERIFICATION-20261207.md) and
[convergence report](BATCH-CONVERGENCE-VERIFICATION-20261208.md) remain
unchanged records of the earlier bounded differences. IPv6/IDNA HOST
forms, full .NET URI behavior, complete SprEngine behavior, and real platform
input remain separate.
