# Advanced-search input validation133–135 (bounded composite verified)

Development160–162 (unverified) adds a separate128 required-tag condition limit,
quoted positive exact own-tag parsing and localized refusal before Apply/Save.
See ADVANCED-SEARCH-TAG-CONDITIONS.md. The133–135 descriptions and frozen
verification below retain their original input boundary and evidence.

The dialog now validates its keyword and required-tag condition before Apply.
Both inputs allow4096 UTF-16 units and reject NUL. Simple-term parsing retains
its128-term limit; JavaScript regex syntax is checked with the selected case
mode. Fixed localized notes explain invalid regex or input bounds. Apply is
disabled and the actual handler refuses too, preserving the current search and
last-used options. Reset/Cancel and explicit named-profile saving remain available;
saving a draft does not authorize execution of its invalid expression.

`entry-search.ts::advancedSearchInputError` classifies limit/terms/regex failures
without returning the expression or parser exception. `prepareAdvancedSearch`
also enforces keyword/tag bounds and invalid-regex refusal for direct callers.
A malformed expression with Exclude enabled now matches no entries, rather than
turning regex compilation failure into an inverted whole-vault match. This is an
intentional correction to the old public matcher and its old inverted-failure
oracle; the frozen103–129 evidence retains that earlier behavior. Native130–132
already rejects invalid or unsupported Rust regex without inversion.

Pinned KeePassLib/PwGroup.Search.cs constructs its Regex before entry matching;
a compilation failure does not authorize inverse matching of every entry. This
change aligns the failure boundary, not the complete .NET expression language.
JavaScript-valid/native-unsupported constructs can still fail at the native
engine gate, with fixed failure guidance and empty IDs. No JS-regex deadline,
whole-process memory erasure or complete Unicode/.NET compatibility is claimed.

The UI uses existing settings-note/warn and disabled Button primitives; no CSS,
theme token, layout metric, palette or font is introduced. The130–138 composite
exercises text/tag limits, NUL,129 terms, invalid regex before inversion, direct
matcher and actual disabled/handler refusal, recovery and profile/Apply/Cancel
controls at three themes/two widths. Unbalanced quotes are valid in the official
parser; the corrected invalid-input fixture uses129 terms. See
NATIVE-ADVANCED-SEARCH-VERIFICATION.md for retained failures and runtime limits.
No broad TODO is checked.
