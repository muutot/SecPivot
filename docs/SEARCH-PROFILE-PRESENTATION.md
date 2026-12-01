# Search profile presentation138 (bounded composite verified)

Saved profiles in the dialog and More menu now use the same natural display
ordering. `utils/search-profiles.sortedSearchProfiles` sorts an array copy with
the selected UI locale's numeric, base-sensitivity Intl.Collator and exact string
tie-breaks. Account2 precedes Account10; equal collations keep distinct exact
identities deterministic. Settings arrays and queries are not sorted or mutated
on opening, loading or switching language.

The pinned official `AceSearch.SortProfiles` calls StrUtil.CompareNaturally.
Numeric display ordering is aligned in intent; JavaScript Intl versus .NET
collation, Unicode normalization and language-specific order are not claimed
identical. Exact-name profile matching remains case-sensitive and independent
of the display comparator.

The existing MenuItem label adds overflow-wrap:anywhere so long unbroken
profile names remain inside its existing viewport-clamped menu and submenu.
The dialog retains its existing ellipsized saved-name and full TextField editor.
No dimension, palette, font, spacing or new token changes. The shared label rule
also applies to existing entry/menu labels and needs narrow-theme regression.

Natural/leading-zero/case/Unicode ordering, immutable input and exact action
identity pass in the130–138 composite. Actual localized dialog/menu scenes cover
three themes and1280/320px, with120-unit unbroken profile labels inside the menu
viewport. See NATIVE-ADVANCED-SEARCH-VERIFICATION.md for evidence and open native
WebView/full Find/Open topology limits. No broad TODO is checked.
