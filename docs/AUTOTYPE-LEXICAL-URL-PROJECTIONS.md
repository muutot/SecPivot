# Literal URL scheme projections (development, unverified)

Native Auto-Type URL:SCM and URL:RMVSCM now follow the literal operations in
KeePass UrlUtil.GetScheme and UrlUtil.RemoveScheme before the parsed URI gate.
The first colon separates the scheme. Without a colon SCM is empty and RMVSCM
returns the entire value; a colon at index zero also gives an empty scheme.
Removal skips exactly two leading forward slashes after the colon. A single
slash and any additional slashes remain. Case, spaces, Unicode, backslashes,
percent escapes and the remaining punctuation are preserved without trimming.

This admits cmd://, mailto:, file paths and relative text for these two selected
projections. Both still reject an input exceeding 65536 UTF-8 bytes or containing
Unicode control characters, even when SCM would return an empty/short result.
Unknown selectors return no resolution before value validation. HOST, PORT,
PATH, QUERY, USERINFO, USERNAME and PASSWORD now admit absolute HTTP(S)/FTP
and explicit file URIs under the existing whitespace/control/backslash and byte
limits. File empty-host/DOS/localhost rules are in the later file component note.

The selected entry's raw URL remains inside native one-pass compilation. The
result is terminal literal text through ordinary planning and deferred HOTP
finalization. Braces, modifiers, comments and apparent command text in a value
are never recursively interpreted; no URL/command/network operation occurs.
No Tauri command, DTO, config field, menu item, UI or theme token is added.

The existing official fixture contains fifteen literal URL rows. Three new
metadata groups prepare all thirty scheme/removal projections, twenty-four
explicit command/path/colon/slash/Unicode cases and UTF-8/control/unknown-token
boundaries. Two complete native entry groups prepare actual compilation and
finalization, text-only tokens, literal macro/modifier preservation, full
Database/cache/metadata equality, unconsumed HOTP and unchanged parsed-URL
refusals. At the original lexical commit all previous metadata and entry test
bodies remained exact bytes. The later FTP unit replaces three obsolete
negative FTP values with unsupported mailto text; its whole-file inverse is
recorded in docs/AUTOTYPE-FTP-URL-COMPONENTS.md.
These are prepared groups and source review, not executed PASS evidence.

The official read-only source is KeePass/Util/Spr/SprEngine.cs FillUriSpecial
and KeePassLib/Utility/UrlUtil.cs GetScheme/RemoveScheme. FillUriSpecial selects
these literal helpers before constructing System.Uri; it also recursively
compiles source fields, whereas this client's native Auto-Type preserves its
existing terminal-value policy. Full SprEngine/.NET Uri parity, control-input
acceptance and real native input remain explicit boundaries.

Root develops in an isolated codex/autotype-url-lexical worktree based on Main
fcffb6e88490b9e8c4fb276c15842dc807d16dc0. The current atomic-import/icon G3
composition completed its actual UI and unique final product build without any
later URL bytes. This complete source commit is queued for the next
assembled batch; no per-feature build/check/formatter/compiler/UI is run by
Root. Complete commits integrate with cherry-pick -x, and independent repair
agents own any executed failures. The broad date/URL TODO remains partial.
