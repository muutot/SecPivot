# Auto-Type URI escape parity

This bounded development unit addresses the two URL projection differences
retained by the December 8 batch: WebSocket escaped PATH components and explicit file
URLs whose drive marker is not followed by a literal root separator.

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
dot/separator decoder for WS(S) and explicit file paths. Empty-authority file
admission rejects a drive-like prefix unless its third byte is a literal
separator. No network, DNS, filesystem, provider, clipboard, command, or OS
input operation is added.

Three complete metadata groups prepare WS(S) escape/compression, malformed
empty-authority file roots, and accepted encoded-marker/host controls. One
complete entry group prepares protected and unprotected URL values, terminal
text tokens, read-only state, HOTP zero, and complete database/cache/session
preservation for both accepted and refused forms. The original HTTP/FTP and
implicit-path controls remain intact; only the former WS known-difference
expectation moves to the official result.

The sole verifier must execute a fresh Windows `System.Uri` vector comparison,
the affected metadata and entry tests, and the unified verification gate before
any TODO closure. The historical
[URL acceptance report](AUTOTYPE-URL-VERIFICATION-20261207.md) and
[convergence report](BATCH-CONVERGENCE-VERIFICATION-20261208.md) remain
unchanged records of the two differences this unit addresses. IPv6/IDNA HOST
forms, full .NET URI behavior, complete SprEngine behavior, and real platform
input remain separate.
