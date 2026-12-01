# Exact tag conditions160 (development, unverified)

The separate Tags condition requires every positive tag to equal one current
entry tag, with case-sensitive ordinal equality. Double quotes group multiword
tags and preserve separators inside a tag. Outside quotes, space, Tab, CR, LF,
comma, semicolon and fullwidth comma separate conditions. Quotes toggle grouping
and are removed; an unmatched quote groups the remainder. Backslashes and leading
hyphens are literal. Non-ASCII whitespace stays literal. Empty conditions are
ignored, and duplicate conditions remain harmless positive requirements.

The query has the existing4096 UTF-16-unit/NUL gate and a new128-condition ceiling.
Invalid input refuses matching even under keyword inversion, and the dialog's
input validation refuses Apply before any preference/filter publication. Keyword
regex, case mode and Match all terms do not alter this independent tag condition.

Public matching uses native own tagNames when available, including authoritative
empty arrays. Each native tag remains literal; a word within a multiword tag no
longer satisfies a different exact tag condition. Older/browser display strings
use the editable comma/semicolon/Tab/fullwidth-comma parser, preserving interior
spaces. This fallback cannot recover already lost individual tag boundaries.
Ancestor tags and historical tags do not satisfy this separate current-own-tag
condition; the Tags keyword scope retains its independent inherited/history rules.

This is a SecPivot enhancement, not an assertion that official KeePass provides
the same separate required-tags UI. It intentionally replaces the old condition
matcher that split both query and actual tags at every whitespace/comma. Existing
ordinary one-word conditions continue to work; multiword/literal imported tags
now require complete equality. No stored tags or query/config schema are changed.
Named searches still explicitly persist query text, while automatic remembered
options still omit it. The157–159 storage/edit changes remain separately unverified.

The next combined verifier must cover literal/native and legacy/browser sources,
authoritative empty hints, multiword/punctuation/non-ASCII-space tags, quote
concatenation/unclosed quotes, literal hyphens/backslashes, all delimiters,
128/129 conditions and4096/4097 UTF-16 units including supplementary characters,
NUL, inversion and independent keyword case/regex/terms behavior. Native matching
and complete validation/command/config/draft/UI paths are still pending. Full
official/platform/provider behavior and tag storage remediation remain open;
no broad TODO is checked.
