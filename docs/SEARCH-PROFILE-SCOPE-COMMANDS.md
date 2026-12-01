# Search profile scope commands140/148 (bounded composite verified)

Each named profile now has four explicit More menu actions: Find in database,
Find in selected group, Open for database and Open for selected group. These
match the four operation/range combinations in the pinned official
`MainForm_Functions.UpdateFindProfilesMenu` / PerformSearchMenu. Group actions
are disabled without a concrete selected group and are rechecked at dispatch.
Find installs the copied saved conditions immediately; Open changes a local
dialog draft only, preselecting the requested range for the eventual Apply.

The shared recursive menu now presents each naturally sorted profile as a named
parent with four concise localized child actions; see SEARCH-PROFILE-TOPOLOGY.md.
It retains exact JSON-name leaf identities. The older current-view
run/open identifiers remain accepted for compatibility, while newly rendered
menus use the four explicit commands. Invalid/native-unsupported queries disable
Find but can still be opened to correct their conditions.

Database scope follows the existing All entries range, including its deliberate
bin exclusion; selected group includes its subtree and effective searching rules.
No scope UUID is persisted with a profile. Direct Find clears old toolbar text,
sets scope and remembers finite switches only after the page accepts the query.
The same source/range helpers own menu and dialog Apply behavior.

No new CSS/token, schema or native IPC is added. Complete page handlers execute
all four actions, exact identities, deleted-group refusal, invalid/native queries,
busy/reload retry and current/bin/recursive candidates. Actual parent/four-leaf/
separator rendering and localized narrow menus pass in40 mounted scenes. See
SEARCH-MENU-REGEX-VERIFICATION.md. Native WebView and complete official search
parity remain open; no broad TODO is checked.
