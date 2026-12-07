# Native FTP URL components (development, unverified)

The parsed native Auto-Type URL component gate now admits absolute FTP beside
HTTP(S). HOST, PORT, PATH, QUERY, USERINFO, USERNAME and PASSWORD use the same
locked URL parser and the existing nonempty-authority, whitespace/control,
backslash and 65536-byte input limits. The existing port_or_known_default path
supplies FTP's port21; an explicit nondefault port remains its source value.
SCM/RMVSCM retain the earlier bounded literal operations and original case/text.

This changes only native sequence projection. It does not connect to an FTP
server, open a URL, read a provider, add a launcher scheme or expose credentials
to the renderer. Requested credentials remain terminal native sequence text.
Explicit file URI components are developed in the subsequent file unit; raw
file paths, mailto/other schemes and full System.Uri canonicalization remain
compatibility boundaries. See docs/AUTOTYPE-FILE-URL-COMPONENTS.md.

The existing independent official fixture's ftp row supplies all nine expected
components, including port21 and empty userinfo/query. One new metadata group
prepares that complete nine-component comparison, default/explicit ports, case,
malformed authority, whitespace/control/backslash, unknown scheme and size
refusals. It uses the untouched official row; its original compatibleCandidate
annotation described the historical HTTP-only subset, not a current verdict.
One new actual entry group prepares both ordinary FTP and source credentials,
complete selected-component compilation/finalization, unconsumed HOTP and full
Database/cache/dirty/revision/modified-time equality.

Exactly three obsolete negative FTP fixture values are replaced with valid
mailto text, which remains outside the parsed gate. Their containing original
test bodies, assertions and every other case retain their source. Removing the
two new groups and reversing these three replacements restores both complete
prior test files. No existing HTTP/date/lexical projection oracle is weakened.
These are source-preservation checks and prepared cases, not executed passes.

This is the second complete development unit in isolated
codex/autotype-url-lexical, after literal-projection source
03484791d9a25ded7f0cd3b21df56a660c18306b. Both remain outside the completed frozen
G3 import/icon build and join a later assembled sole-verifier batch, including
native/command/regression/official/format checks and one final build. Root
performs source/Git review only; independent repair owns executed failures.
Complete source commits integrate through cherry-pick -x. No broad TODO closes.
