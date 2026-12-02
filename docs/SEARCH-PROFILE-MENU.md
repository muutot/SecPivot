# Search profile menu137/148 (bounded composite verified)

More has an Advanced search submenu with Open, Clear filters and one named
parent for each saved profile, containing four scoped Find/Open actions. See
SEARCH-PROFILE-TOPOLOGY.md for the latest148 hierarchy. Find replaces the old
toolbar text and advanced conditions within the explicit database/group scope;
Open initializes a separate copied dialog draft and editable profile name.
Cancelling that draft leaves the active filter intact. An explicit profile save
still persists independently of Apply or Cancel.

Menu actions serialize the exact name with JSON, avoiding unstable array-index
identity and lone-surrogate URI encoding failures in legacy names. Dispatch
looks up the current saved list by that identity; deleted or forged actions
are refused. A replaced profile uses its latest saved conditions. Copying retains
every normalized switch and isolates field arrays from later draft edits.
Applying remembers only finite last-used options and refuses invalid or browser
native-only queries. Invalid/unsupported profiles remain editable for correction.

The page rechecks open-vault, busy, close, reload and existing command-surface
guards at dispatch and dialog opening. Active-session changes clear profile
drafts with the existing dialog cleanup. Clear filters leaves named profiles
and remembered options intact. Existing toolbar Open now uses that same guard.

The shared recursive ContextMenu and MenuItem primitives own focus, keyboard,
viewport clamping and scrolling; no independent profile menu or CSS/token is added.
The official pinned `MainForm_Functions.UpdateFindProfilesMenu` / PerformSearchMenu
has database-wide and selected-group Find/Open actions. This implementation
now provides all four operation/range combinations under each profile name.
Find/Open now have the official separator. The153–155 overlay adds
independent ASCII access-key assignment and explicit Alt activation; ordinary
typing remains prefix navigation. See MENU-ACCESS-KEYS.md for WinForms differences.

The139–152 bounded composite verifies actual dispatch/range/source handlers,
profile hierarchy, settings reload and mounted themes/narrow menus;130–138
freezes the initial flat menu version. The153–165 composite adds57 allocation
comparisons and40 actual-component mnemonic/profile-cascade scenes. See
SEARCH-MENU-REGEX-VERIFICATION.md and SEARCH-TAG-MENU-VERIFICATION.md. The156
old-DOM re-admission refusal branches and native WebView/platform behavior
remain open; no broad TODO is checked.
