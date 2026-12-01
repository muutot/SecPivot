# Search profile scope commands140 (development, unverified)

Each named profile now has four explicit More menu actions: Find in database,
Find in selected group, Open for database and Open for selected group. These
match the four operation/range combinations in the pinned official
`MainForm_Functions.UpdateFindProfilesMenu` / PerformSearchMenu. Group actions
are disabled without a concrete selected group and are rechecked at dispatch.
Find installs the copied saved conditions immediately; Open changes a local
dialog draft only, preselecting the requested range for the eventual Apply.

The existing two-level menu presents these as labeled leaves grouped by profile,
using the same natural display ordering and exact JSON-name action identities.
It avoids adding a separate nested-menu implementation. The older current-view
run/open identifiers remain accepted for compatibility, while newly rendered
menus use the four explicit commands. Invalid/native-unsupported queries disable
Find but can still be opened to correct their conditions.

Database scope follows the existing All entries range, including its deliberate
bin exclusion; selected group includes its subtree and effective searching rules.
No scope UUID is persisted with a profile. Direct Find clears old toolbar text,
sets scope and remembers finite switches only after the page accepts the query.
The same source/range helpers own menu and dialog Apply behavior.

No new CSS/token, schema or native IPC is added. Menu keyboard/focus/viewport
behavior stays with the shared ContextMenu/MenuItem. Four actions, selected-group
changes/deletion, invalid queries, current/bin/recursive scopes and actual
localization/narrow layouts await the next combined verification. Root ran no
product or format checks; this work is outside frozen130–138. No TODO is checked.
