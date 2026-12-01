# Search draft ownership141 (bounded composite verified)

The page now owns one AdvancedSearchDraft object containing its continuous
visible-session token, vault publication epoch, captured current/selected group
targets, initial range and copied profile. The keyed dialog callbacks bind that
exact draft. Apply/Clear require matching draft identity, continuous view,
current session and unchanged vault epoch; old callbacks cannot change filters,
remembered options or a later dialog. Close clears only its own draft identity.

The captured epoch has type `symbol | undefined`, matching the read-only
`vault.getSessionEpoch(sessionId)` lookup. The symbol is an opaque session-lifetime
identity; ordinary numeric snapshot revisions do not replace it.

Lock/close and active-session switching dispose the draft. The reactive source
guard also disposes it after same-session replacement/reload changes the epoch,
including A→B→A. Ordinary snapshot revision updates retain a draft when its view
and native lifetime remain current; the eventual query uses the current snapshot.
Busy/close/reload refusal retains a current draft and preferences for retry.

Current view Apply uses the captured browse scope. An existing nonnull current
or selected-group target must still exist; deletion is refused rather than
widening the scope. Database scope remains the existing All entries/bin policy.
Direct profile actions use the same group admission, and legacy current-view
actions bind browseGroup rather than the selection-followed tree highlight.

The dialog receives a boolean acceptance before updating last-used options for
Apply or Clear. Named Save remains an explicit app-level profile action, separate
from changing a vault's active query. No new schema, IPC, CSS or token is added.
The139–152 composite executes complete current page handlers and actual
source-retirement effect, including symbol epoch/view/draft identity, ABA,
deleted targets, refusal/retry and retired callbacks. Actual dialog functions
and mounted components exercise asynchronous validation/close ownership. See
SEARCH-MENU-REGEX-VERIFICATION.md. Native WebView remains open; no broad TODO is
checked and the earlier130–138 freeze is unchanged.
