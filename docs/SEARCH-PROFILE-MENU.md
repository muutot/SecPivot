# Search profile menu137 (development, unverified)

More now has an Advanced search submenu with Open, Clear filters and explicit
Apply here / Edit actions for each saved profile. Apply here replaces the old
toolbar text and advanced conditions within the visible current browse scope;
Edit initializes a separate copied dialog draft and editable profile name.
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

The existing two-level ContextMenu and MenuItem primitives own focus, keyboard,
viewport clamping and scrolling; no independent menu or CSS/token is added.
The official pinned `MainForm_Functions.UpdateFindProfilesMenu` / PerformSearchMenu
has database-wide and selected-group Find/Open actions. This implementation
provides current-view Apply/Edit, so that complete four-command topology is
still a documented difference rather than claimed parity.

Actual mounted page/menu/dialog actions, invalid/refusal/deletion/reorder,
native controller handoff, settings reload and themes/narrow layout are delegated
to the latest130–138 batch. Root ran no product or format checks. No broad TODO
is checked from this development commit.
