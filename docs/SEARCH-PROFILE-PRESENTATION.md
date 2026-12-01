# Search profile presentation138 (development, unverified)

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

The sole verifier will cover natural/leading-zero/case/Unicode ordering, immutable
input, exact action identity after reordering, actual localized dialog/menu and
128-character unbroken names at320px. Root ran no product or format checks.
No broad TODO is checked; complete official Find/Open scope topology stays open.
