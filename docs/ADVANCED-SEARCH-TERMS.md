# Quoted and negative search terms121–123 (bounded composite verified)

Bounded103–129 composite verification is complete. See
[ADVANCED-SEARCH-VERIFICATION.md](ADVANCED-SEARCH-VERIFICATION.md) for exact frozen
source/receipts,1061 distinct frontend tests,1405 fully exercised non-provider
native tests,24 actual-component scenes and68 official search cases with11
explicit differences. One full verify remains red; source-matched continuation
is recorded separately. Native WebView/platform and full official search remain
open. The scope lists below record the implemented and exercised design; their
original preparation requirements are historical, not outstanding product gates.
No broad TODO is checked.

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
boundaries. Explicit selections override field. The127–129 overlay uses independent public custom values and individual inherited tags.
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
Actual keyboard, three-theme and320px component checks pass in the composite.

## Verified combined scope

This work is covered with field-name matching in the103–129 composite.
Independent custom/tag candidates are the verified127–129 overlay; see
ADVANCED-SEARCH-VALUE-BOUNDARIES.md for the change to the original projection.
The independent official term helper corpus covers four separators, NBSP/other
whitespace, empty/adjacent/unclosed quotes, concatenated quoted segments, literal
backslashes, lone/double/quoted hyphens, supplementary characters and leading/
trailing quoted spaces.

Actual prepared matching covers cross-scope AND/negative absence, phrase
boundaries, case/UUID/group paths, empty selections/terms, one global inversion
and unchanged regex/legacy behavior. Tests cover4096/4097 units,128/129 terms
and NUL refusal with inversion, with expiry/favorite/tag/quality and group
admission still enforced. Frontend/native checks exercise strict old/new reload,
Save/Load/Apply/Cancel/Reset/Clear and automatic text/tag omission. Complete
handler bodies and original assertions retain the required matchAllTerms/import
bindings. No broad TODO is checked; native WebView, complete official search
and performance under large real vaults remain open.
