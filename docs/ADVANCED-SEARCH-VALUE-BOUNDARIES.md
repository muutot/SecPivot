# Public search value boundaries127–129 (bounded composite verified)

Development157–162 (unverified) now refuses lossy tag serialization, aligns
editable delimiters and adds positive quoted exact current-own-tag conditions.
See TAG-STORAGE-INTEGRITY.md and ADVANCED-SEARCH-TAG-CONDITIONS.md. This overlay
does not change Tags keyword-scope normalization or the sealed127–129 evidence
below; its old delimiter-loss observations remain historical facts.

Bounded103–129 composite verification is complete. See
[ADVANCED-SEARCH-VERIFICATION.md](ADVANCED-SEARCH-VERIFICATION.md) for exact frozen
source/receipts,1061 distinct frontend tests,1405 fully exercised non-provider
native tests,24 actual-component scenes and68 official search cases with11
explicit differences. One full verify remains red; source-matched continuation
is recorded separately. Native WebView/platform and full official search remain
open. The scope lists below record the implemented and exercised design; their
original preparation requirements are historical, not outstanding product gates.
No broad TODO is checked.

Explicit Custom field values and Tags scopes match each available value
independently. The dialog also provides Select all scopes, Default scopes and
Clear selection actions in its existing multiple-field mode. These changes
are covered by the103–129 composite; no broad TODO is checked.

## Official source and matching

The read-only pinned KeePassLib/PwGroup.Search.cs::SrsmIsMatch searches every
nonstandard string value independently when SearchInOther is enabled, and each
GetTagsInherited result independently when SearchInTags is enabled. Field names
use their separate SearchInStringNames switch. PwEntry.GetTagsInherited combines
entry and ancestor-group tags and normalizes them through StrUtil.NormalizeTags.

SecPivot's explicit custom scope now tests each public custom value separately
instead of concatenating name:value pairs. Names are searched using the existing
Field names scope. Protected and linked values are excluded, including their
empty masked placeholders. No resolver or secret-fetch API is called. This is a
public snapshot subset; official KeePass can also search actual protected values.

Tags scope tests entry and inherited group tags separately. A phrase or anchored
regex cannot cross two tags or custom values. Plain/regex matching keeps OR over
candidates and one final inversion; term matching keeps AND/negative absence
over all selected candidates and one final inversion. Different terms may match
different individual values. Empty public custom values remain candidates for
explicit expressions such as ^$; a missing or protected value is no candidate.

Native entry and group DTOs always serialize tagNames, including empty arrays,
by cloning their own stored tags. This preserves individual values even when a
tag contains punctuation or spaces. Search copies trim surrounding whitespace,
replace ASCII comma/semicolon with dot and remove empty/exact-duplicate tags,
following the official normalization shape without mutating stored data. JS
trim/case/regex and .NET behavior may differ; full Unicode collation is not claimed.
Only representable tags have verified KDBX round-trip. The vendor writer joins
with semicolon; its reader splits semicolon/comma/Tab and trims. Tags containing
these delimiters or surrounding whitespace can lose their individual stored
boundaries on reopen. Literal in-memory DTOs do not repair this existing loss.
An explicit empty native array overrides display-text fallback. Older/browser
snapshots split the existing display string on comma/fullwidth comma; this
fallback cannot reconstruct a delimiter inside a lost individual tag. Browser
entry/batch/group edits discard old native tag hints when changing display tags.

tree.ts::buildSearchGroupTagIndex walks the complete snapshot root, caches by
root object identity and combines ancestor tags for each group. Selected subtree
boundaries do not redefine ancestry. PreparedAdvancedSearch.needsGroupTags builds
this index only for selected Tags scope, including the default public scopes in
term mode. The filter captures one snapshot and supplies one parent context per
group. Ordinary/Quick Find admission and recycle-bin boundaries retain their
existing behavior. Direct matcher callers without group context search own tags.

The legacy non-term all-fields projection still uses its previous joined text,
including custom names. Explicit custom/tag selection and default term-mode
scopes use the new independent candidates. This compatibility distinction must
remain visible in tests; it is not a claim that all search modes match KeePass.

## Draft actions and presentation

Select all scopes creates a fresh array of the ten concrete public scopes;
the legacy all code is excluded. Default scopes creates the existing six-scope
public selection. Clear selection creates an explicit empty array. All actions
change only the current draft; Save/Apply carry it through the existing finite
TS/Rust selection contract, while Cancel does not write it. None of these actions
changes the keyword, tag condition, filter switches or saved-search list.

The shared RadioGroup retains cursor/focus ownership. New bilingual Buttons use
the existing field variant and wrapping toggles container. Existing settings-note
text explains custom/public and inherited-tag boundaries. No CSS, spacing metric,
palette, font, theme token or separate control primitive is introduced.

## Verified combined scope

Tests cover literal own/parent/root tags, subtree ancestry, snapshot replacement/
cache reuse, empty arrays versus old display fallback, punctuation/space/empty/
duplicate normalization and native DTO serialization. Actual KDBX save/reopen
covers only representable tags, with delimiter/trim loss retained as a limitation.
Individual custom-value/name checks cover missing/empty/protected/linked values,
anchored patterns and phrases, cross-value AND/negative terms, one global
inversion and preserved legacy all behavior. Complete filter/store fixtures keep
the original assertions with the required imports and context.

Actual dialog tests exercise all/default/none actions, fresh selection arrays,
dormant single-selector cursor, Save/Load/Apply/Cancel/Reset and unchanged keyword/
tags/switches. Browser entry/batch/group tests verify tag edits discard stale
native hints. Actual-component checks cover three themes, both languages and
1280/320px widths. Native WebView, complete protected/history/dereference search
and large real-vault performance remain open.
