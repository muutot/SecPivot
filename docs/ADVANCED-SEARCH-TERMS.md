# Quoted and negative search terms121–123 (development, unverified)

Match all terms adds an explicit advanced-search mode for words, quoted phrases
and negative terms. It defaults false, retaining legacy literal/regex behavior.
The existing public scopes, entry filters and explicit Apply lifecycle remain.

## Official source and bounded semantics

Read-only pinned KeePassLib/Utility/StrUtil.cs::SplitSearchTerms separates space,
tab, CR and LF only while outside double quotes. Quotes toggle grouping and
are removed; unclosed quotes retain the remainder. Backslashes have no escaping
role and non-ASCII whitespace remains literal. PwGroup.Search.cs::SrsmSearch
uses a leading hyphen as negation only when the resulting token has at least
two UTF-16 units, and narrows the candidate list successively for every term.

SecPivot's parser follows those separators, quote grouping and hyphen behavior.
There is no outer trim in term parsing: quoted leading/trailing spaces survive.
All positive terms must match and every negative term must be absent. Each term
matches any selected public scope; different terms may match different scopes.
Global inversion applies once after the complete conjunction. Empty terms are
discarded; zero terms disable only the text rule, including inversion. A lone
hyphen is literal. Regex takes precedence and retains one complete pattern,
even if the saved matchAllTerms flag is true.

When term mode uses legacy all, it expands the six original public scopes into
independent candidates; quoted phrases cannot bridge title/username/URL/notes
boundaries. Explicit selections override field. Tags/custom retain the existing
scope projections rather than full official per-tag/per-custom-string semantics.
UUID preserves raw and validated uppercase compact candidates, and selected
group paths retain root/newline behavior. Password/history/dereference reads
and complete .NET collation remain outside this implementation.

Input is limited to4096 UTF-16 units and128 terms, with NUL rejected. This is a
bounded SecPivot enhancement, not the full official string domain. Budget or
invalid-input refusal returns no entries even with inversion. The parser and
case normalization run once per prepared query; longer terms are tried first.
Each candidate scope is projected/lowercased once per entry in this mode. No
query text or derived candidate is added to automatic preference persistence.

## Contract and UI

AdvancedSearchQuery, native named queries and general.lastUsedSearchOptions add
false-default matchAllTerms/match_all_terms. TS normalization requires exactly
boolean true; native container defaults load older config and serde retains
wrong-type errors. Named Save, Apply, Load, Reset/Clear and settings reload carry
the flag. Cancel and unmount do not write; external settings do not replace an
open draft. Remembered options still drop keyword and tag-condition text.

The keyword row reuses its compact toggle, aria-pressed and bilingual labels.
Regex disables this toggle while preserving its dormant flag for later use.
The existing settings-note explains phrases/negative terms; its warn variant
shows budget/input refusal. No CSS, dimensions, fonts, tokens or new primitive
are added. Shared RadioGroup/default public scope constants retain ownership.
Actual keyboard, three-theme and320px behavior is pending the sole verifier.

## Pending combined evidence

This work is scheduled with field-name matching in the103–126 unified batch.
Independent custom/tag candidates are a later127–129 development overlay; see
ADVANCED-SEARCH-VALUE-BOUNDARIES.md for the change to the original projection above.
The sole verifier should compare the independent official term helper with an
explicit corpus: four separators, NBSP/other whitespace, empty/adjacent/unclosed
quotes, concatenated quoted segments, literal backslashes, lone/double/quoted
hyphens, supplementary characters and leading/trailing quoted spaces. Execute
actual prepared matching for cross-scope AND/negative absence, phrase boundaries,
case/UUID/group paths, empty selections/terms, one global inversion and unchanged
regex/legacy behavior. Cover4096/4097 units,128/129 terms and NUL refusal with
inversion, expiry/favorite/tag/quality and group admission still enforced.
Verify strict old/new frontend/native configuration reload, Save/Load/Apply/
Cancel/Reset/Clear and no automatic text/tag persistence. Preserve full existing
handler bodies/assertions when adding matchAllTerms and helper import seams.
No broad TODO is checked; actual native WebView, complete official search and
performance under large real vaults remain open.
