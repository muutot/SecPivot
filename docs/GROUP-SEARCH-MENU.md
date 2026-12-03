# Group search menu (255–256, development, unverified)

Group context menus gain Find in this group and the existing named searches.
Find opens the shared AdvancedSearchDialog with the exact context group's
subtree as its initial range. Each named profile has the existing four commands:
Find in database, Find in selected group, Open for database, Open for selected
group. Open edits a captured copy and applies only on confirmation; Find applies
the supported profile immediately and requests guarded result-list focus.

The locally inspected pinned official MainForm.OnFindInGroup delegates to
PerformSearchDialog(null,true). Complete MainForm_Functions.PerformSearch,
PerformSearchDialog, UpdateFindProfilesMenu, PerformSearchMenu and its four
handlers select the current group or database root, sort profiles by name and
either execute or open the profile. The context menu uses the same profile
catalog as the main search menu. This feature follows that separation using
SecPivot's existing supported search fields/options and bounded engines; it
does not implement additional official search dialects or full client parity.

## Context and ownership

group-search-menu.ts owns a fixed find-in-group action and four exact
searchProfileAction(name,command) identities per profile. JSON encoding preserves
exact case-sensitive names, punctuation and lone UTF-16 surrogates. Display
copies use the existing locale-aware natural sorter without reordering saved
settings. A profile snapshot copies the supported query once; all four actions
share that snapshot and the resolver returns a fresh copy for the editor.

The context retains root identity, the raw immutable saved-search publication,
locale and native capability. It admits at most1,000 profiles,4,096 UTF-16 units
per name and1MiB aggregate encoded supported name/query bytes. Sparse/duplicate/
missing/nonstring/NUL or malformed catalogs refuse the whole dynamic list;
no partially admitted profiles survive. The independent Find action remains
available. These are explicit local admission limits, not a change to stored
profile settings or a whole-process resource guarantee.

Direct Find leaves are disabled for invalid supported input or a native-only
query in browser preview; Open leaves allow editing such an admitted profile.
No row reads entry values, expands references, searches a vault, logs query
content or automatically stores a keyword. Names and existing user-authored
queries come only from the existing saved-search setting.

Unit256 builds this context once in GroupTree and passes it to recursive nodes.
Its profile source is a separate state.raw settings publication, so page and
component identity checks compare the same raw array at appSettings. They do
not compare independent Svelte settings proxies. Menu/long-press snapshots bind
the context and root; catalog, locale, source or owner replacement retires them.
Only the fixed Find top-level leaf and the exact profile leaf with its two
enabled ancestors receive search authorization. Read-only/bin sources can
search, while existing mutation and read-only expansion/property guards remain
separate. Layout details are in GROUP-SEARCH-MENU-LAYOUT.md.

The page checks current root, raw profile publication, locale, native capability,
actual group membership, session view and busy/close/reload/dialog gates. It
resolves only an admitted exact action; opening uses the captured context group,
even if tree selection has subsequently followed a result. Group-source dialogs
also retain the original root across asynchronous native input validation and
refuse a replacement/renamed/deleted source instead of targeting another group.
After the dialog opens, its query copy is independent of later profile edits;
saving a profile inside the dialog does not retire its own draft.

Opening adds no scope change beyond the menu's existing right-click selection
behavior. Cancel keeps the current view. Apply commits the selected range and
the normal query. Explicit root scope keeps the All entries tree row selected
through its null tree selection while retaining the actual root browse scope.
Immediate profile Find remembers only the existing field/switch options and
binds result focus to view/epoch/root/query/browse/generation; newer typing,
tag/search/selection/snapshot/close actions cannot receive its late focus.

Search execution remains in the existing public/native ID-only engines and
page subtree filter. A selected group includes descendants independently of
the ordinary Show entries of subgroups setting. Search-enabled/expiry/history/
reference rules remain those of the profile. The existing whole-database view
excludes bin groups; explicit selected-root/group scope uses its actual subtree
and normal search participation. Browser preview supports only its existing
public query subset. No IPC, config default, KDBX write or native engine change
is introduced. Real native WebView/OS/providers, full official dialects,
whole-process resource limits and existing search differences remain open.

## Combined acceptance pending

Root performed development and static source/Git review only. Product checks,
formatting, official comparison and actual-component tests belong to a later
combined batch after240–244 and245–252. No broad TODO is checked.

The sole verifier should cover exact names/surrogates/natural ordering and four
profile actions; malformed/empty/over-budget catalogs and no partial admission;
invalid/native-only Find versus editable Open; source-root/raw-settings and
locale/capability replacement; root/nested/empty/bin/read-only groups; the exact
clicked group with another current selection; cancel, apply, dialog profile
save and native validation after root replacement; query/browse/typing/tick and
session A-to-B-to-A focus guards; root tree highlight; descendants when ordinary
subgroup display is off; disabled-search/expiry/history/reference semantics;
fixed enabled ancestry/foreign/parent/mutation IDs; long-press and keyboard
ownership; and both locales/themes/320px/short-window cascade rendering.
Current complete production handlers and helpers must remain in the fixtures.
