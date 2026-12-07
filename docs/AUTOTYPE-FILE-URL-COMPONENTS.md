# Native file URL components (development, unverified)

Requested native URL components now admit explicit file URIs beside HTTP(S)
and FTP. This opens only the metadata projection path; no file, share, provider
or network is opened. The existing 65536-byte UTF-8, whitespace/control and
backslash checks remain. Unknown selectors still return no resolution first.

File syntax can have an empty host. Explicit DOS-rooted file:C:/, file:/C:/,
file://C:/ and file:///C:/ forms are admitted; a relative file: source and a
single-slash non-DOS file:/path remain outside the current gate. DOS recognition
uses the original file payload after its leading forward slashes, a letter,
colon/legacy vertical bar and a root slash. The pinned parser still owns URI
canonicalization and percent escaping; this helper never resolves a local path.

PORT for file is -1. PATH drops the parser's leading slash only for a source
recognized as DOS-rooted. A host-prefixed drive keeps its leading path slash.
The original localhost authority is preserved as lowercase localhost even
though the WHATWG file parser removes that host. SCM/RMVSCM continue to return
bounded literal source projections without recursive macro or OTP evaluation.
Raw unprefixed DOS/UNC paths, whitespace/backslash acceptance, all file dialects,
encoded path separator/dot behavior, mailto/other schemes and full System.Uri/
SprEngine parity remain explicit gaps; this unit does not close them.

Two complete metadata groups prepare ten file forms/all ninety components and
relative/root/userinfo/port/whitespace/control/backslash/size refusals. One
actual entry group prepares native compilation and HOTP finalization with
literal macro text, encoded file PATH, text-only tokens, no password-reference
flag/counter consumption and complete Database/cache/session metadata equality.
All earlier metadata and native test bytes are retained without rewriting any
prior test body or oracle. These are prepared cases, not executed PASS evidence.

The expected file rules are reviewed from the read-only Microsoft .NET
Framework reference source URI.cs ParseMinimal/AbsolutePath and _UriSyntax.cs
FileSyntaxFlags. Ignored source copies under .workbuddy/references/autotype-url
have SHA-256 a5ed80fa3cfbe22a018bff93e8ad8326f8b7abf724eba0629bc1bc3825e41d69
and d583859c7ed5757b81f4ede0c6ba98e982e84fb33eda95c53a9c705f572eb468.
The sole verifier must compare the full synthetic vectors with the actual
independent official literal helpers and Windows System.Uri, preserving any
mismatches; source reading is not an executed official oracle.

This is the third complete development unit after literal-projection03484791
and FTPe0f505ee in isolated codex/autotype-url-lexical. The frozen G3
import/icon composition has completed its unique final build; none of these
later URL bytes were included. All three units/ten prepared groups join one
later assembled verifier batch and its final build. Root does source/Git review
only, and independent repair owns executed failures. Full source commits
integrate through cherry-pick -x. No broad TODO is checked.
