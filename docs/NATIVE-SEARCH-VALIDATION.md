# Native search validation142–144 (development, unverified)

Native-only advanced queries now pass the actual Rust matcher admission before
the dialog applies them. `validate_advanced_search_query` is main-only and uses
the same Matcher::new as matching:4096 UTF-16 keyword/tag limits, finite fields,
128 simple terms and bounded native regex compilation. Unsupported lookaround,
backreferences or oversized compiled patterns return a fixed regex category.
This does not implement .NET regex or make unsupported expressions compatible.

The validation command does not open, resolve, scan or modify a vault. Its
AdvancedSearchRequest wipes owned keyword/tag strings on drop. One independent
validation permit stays with the blocking worker through actual completion,
including caller abandonment/panic, so retries cannot queue another validation
while that worker still owns the slot. The search/cancel owner stays independent.
Regex/framework temporaries are not claimed zeroized or process-memory erased.

`services/advanced-search-validation.ts` sends a copied finite query, classifies
only fixed failure codes and has a1500ms renderer timeout. Timeout does not recall
an already queued/running native worker; its admission remains held until it ends.
The service never returns input/pattern contents. Browser calls fail closed.

The dialog shows the shared busy Apply button while checking. It binds the exact
draft identity (all conditions and range) and a component generation/disposal
guard; edits, Cancel/Clear, source replacement or unmount defeat a late result.
Native rejection preserves the draft, active filter and last-used options and
shows fixed localized guidance. The page's source/range acceptance still runs
after successful syntax validation. The existing JS checks own public-only
preview queries; no new JS regex execution deadline is claimed.

Direct menu Find retains native matching's existing rejection/error path; explicit
named Save retains its own frontend syntax gate and can store a native-unsupported
expression for later correction. Only dialog Apply gains this prevalidation.
No schema/setting, vault/provider/clipboard/input operation, CSS or token is added.
The next batch verifier will exercise exact matcher/command worker ownership,
bounded regex/terms, main refusal, service timeout/categories and actual pending/
edit/cancel/close/stale-dialog behavior. Root ran no product/format checks.
This development is outside frozen130–138. No TODO is checked.
