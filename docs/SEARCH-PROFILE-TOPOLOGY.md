# Search profile topology148–149 (bounded composite verified)

More → Advanced search now presents each saved profile as one naturally sorted
named parent, followed by its four child actions: Find in database, Find in
selected group, Open for database and Open for selected group. This matches the
profile-name/four-actions hierarchy in the pinned official
MainForm_Functions.UpdateFindProfilesMenu, using the newly recursive shared
ContextMenu. The profile name appears once; actions have concise localized
labels, with ellipses for the two dialog-opening actions. When no profiles are
saved, a disabled No saved searches row explains the empty list.

The same four exact JSON-name action IDs and page range/source admission remain
in force. Parent IDs are distinct menu-only IDs and never search actions.
Missing selected groups disable only group actions. Invalid or browser-native
queries disable direct Find but retain Open for correction. A closed/busy source
disables the profile parent. No query, selected UUID, scope schema, IPC or action
semantics changes. The old flat/current-view identities remain dispatch-compatible.

Menu rows retain the existing wrapping MenuItem, icons, source-copy ordering,
viewport constraints and theme tokens. A noninteractive separator between Find
and Open mirrors the official action grouping. The153–155 overlay
adds per-level ASCII access-key assignment and Alt activation, preserving
unmodified typeahead; see MENU-ACCESS-KEYS.md for explicit WinForms differences.
Recursive
renderer keyboard/pointer/scroll ownership is described in
NESTED-CONTEXT-MENUS.md; native Windows/WebView behavior remains unverified.

The139–152 composite executes exact dispatch/source/range handlers and verifies
named parents/four leaves/Find-Open separator/disabled-empty state/settings
reload/natural order. Forty mounted scenes cover expansion/exact actions, long
labels, both languages, five themes including liquid modes and1280/320px. See
SEARCH-MENU-REGEX-VERIFICATION.md. Bounded per-level allocation/Alt activation
and the actual saved-profile cascade are exercised in153–165; see
SEARCH-TAG-MENU-VERIFICATION.md. Unmodified WinForms mnemonics,156 old-DOM
re-admission refusal branches and native Windows/WebView remain open; no broad
search TODO is checked.
