# Native search validation142–144 (bounded composite verified)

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
guard. Every dialog close entry (Cancel, ModalShell Escape/close, successful Apply
or accepted Clear) synchronously marks the component disposed and advances its
generation before notifying `onclose`. Pending validation then cannot call
`onapply`, change validation feedback or write last-used options, even when the
caller delays unmount. Retired Apply/Clear and duplicate close calls are refused;
`onapply`/`onclear` returning false retains the current draft for retry. Actual
unmount keeps its existing disposal guard, and draft edits invalidate feedback.
Native rejection preserves the draft, active filter and last-used options and
shows fixed localized guidance. The page's source/range acceptance still runs
after successful syntax validation. The existing JS checks own public-only
preview queries; no new JS regex execution deadline is claimed.

The main page already clears its exact draft identity synchronously on close and
rejects stale Apply/Clear callbacks, including source replacement. That caller
guard protects the page before actual component destruction. Synchronous dialog
retirement additionally protects standalone or other callers that delay unmount;
this is not evidence of a filter/preference failure in the guarded main page.
Renderer retirement does not cancel the existing native worker or its permit.

Direct menu Find retains native matching's existing rejection/error path; explicit
named Save retains its own frontend syntax gate and can store a native-unsupported
expression for later correction. Only dialog Apply gains this prevalidation.
No schema/setting, vault/provider/clipboard/input operation, CSS or token is added.
The139–152 composite exercises exact matcher admission without database access,
complete command module with real Tokio running/queued abort and worker-held
panic/admission controls. Seven renderer groups execute actual dialog functions
and the complete service: all17 draft changes, concurrent Apply, fixed errors/
retry, synchronous Cancel/Clear/Apply retirement, delayed unmount/reentry,
1500ms timeout, browser refusal and late completion. Mounted scenes also cover
native rejection/retry and delayed-unmount Cancel.

Retired nativeValidating can remain true. Disposed/generation guards make that
state inert: no action, feedback or remembered options are published. Retirement
does not cancel/release the worker. This is not a live busy-state or preference/
filter vulnerability. See SEARCH-MENU-REGEX-VERIFICATION.md. Native IPC/WebView
and production queue/CPU behavior remain open; no broad TODO is checked.
