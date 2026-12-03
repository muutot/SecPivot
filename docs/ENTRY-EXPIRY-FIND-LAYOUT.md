# Entry expiry Find menu layout

Development unit 276 adds one fixed `search-expiry` cascade inside the existing
toolbar overflow Search menu, after `locate-entry-parent` and before tags.
The parent uses `expiryFind.menu`, the existing `clock` icon and a separator
before it. Existing Search order/disabled state and tag/profile separators
remain. No top-level row, entry root-menu row or new dialog is added.

The nine direct leaves are emitted in the shared `EXPIRY_FIND_ACTIONS` order:
`find-expiry-expired`, `find-expiry-day1`, `find-expiry-day2`,
`find-expiry-day3`, `find-expiry-week1`, `find-expiry-week2`,
`find-expiry-month1`, `find-expiry-month2` and `find-expiry-future`.
Each uses the helper's localized label key and `clock`. Labels and IDs come
from the fixed helper catalog, not dynamic vault or entry data.

`ToolbarMenuInput.canFindExpiry` defaults to `false` and
`selectedExpiryRange` defaults to `null`. The expiry parent and every leaf
share the exact `!canSearch || busy || !canFindExpiry` disabled condition.
Each leaf's checked state reflects exact range equality, including while
disabled. Read-only/browser admission is supplied by the page; the menu
builder adds no native/writable prerequisite or independent source inference.

The existing `ContextMenu` owns compact row chrome, check-state semantics,
cascade focus/keyboard navigation and viewport clamping/scrolling. No CSS,
theme token, font, metric or primitive changes. Root owns the helper/types,
new locale keys, expiry semantics and page connection, including exact enabled
Search/expiry-parent/direct-leaf authorization and invocation/source guards.
This menu unit performs no date calculation, entry-field read, native call,
mutation or credential access.

## Documentation and unified verification

The theme/documentation currency gate identifies the two optional inputs,
helper dependency and fixed nested menu contract. Root updates shared
references in the same integration commit before amendment; stable skill
workflow does not change. TODO and frozen 257–273/main sources are not edited.

Source and owned-file Git whitespace review are the only local checks.
No product test, check, build, formatter or renderer is run; the current batch
remains pending. The subsequent sole verifier should cover the nine fixed
IDs/order, default/null and selected check states, admission/busy combinations,
read-only/browser availability, exact enabled ancestors/leaves and stale-source
dispatch. Actual cascades should cover both languages, themes, narrow/short
windows, scrolling and keyboard focus return. Expiry date/time semantics,
query execution and page lifecycle belong to integrated units 274–275.

Root integration now supplies the actual literal helper/typed label keys, source-
bound service, Page dispatch, exclusive result view and existing pending/filter
indicator. The shared project/theme/maintenance references are updated in the
same integration commit. These are static integration facts; final formatter,
actual components and product acceptance remain delegated to the next batch.
