# Exact tag conditions160–162 (bounded verification)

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
options still omit it. The157–159 storage/edit changes share this bounded combined verification.

Native Matcher::new now prepares the same positive quoted conditions before
any database access, so the existing validation command uses the identical
admission. Parsed conditions use owned Zeroizing strings, including partial
parse failures. Session matching compares borrowed current-entry tags through
a bounded4096-member set without splitting, copying or normalizing stored tags.
The existing64KiB-per-tag and shared work/byte/deadline/cancellation guards apply;
the128-condition cap also applies when keyword text is empty or regex is enabled.
Only matching IDs and source revision are returned. No history/ancestor tag can
satisfy this condition, and no secret read/write, provider or input is added.

The dialog now labels these as Required tags and uses a localized quoted example
and shared wrapping settings-note to explain exact own-tag/case/128-condition
semantics. Too many conditions use the existing warning and TextField invalid
ring, with Apply and named Save retaining their actual input refusal. The field
has its own localized accessible name. No CSS, theme token, font, row metric or
replacement primitive is introduced; actual themes/narrow/accessibility evidence
is recorded in the combined verification.

Combined153–165 evidence exercises literal/native and legacy/browser sources,
authoritative empty hints, multiword/punctuation/non-ASCII-space tags, concatenated/
unclosed quotes, literal hyphens/backslashes, all delimiters,128/129 conditions,
4096/4097 UTF16 including supplementary characters, NUL, inversion and independent
keyword modes. Actual native admission/search, complete synthetic validation/
service/page graphs and40 mounted scenes are covered; see
SEARCH-TAG-MENU-VERIFICATION.md. Owned parsed text uses Zeroizing in source, but
this evidence does not prove whole-process erasure, full native WebView/IME,
foreign-client behavior or platform/provider parity. No broad TODO is checked.
