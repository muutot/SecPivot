# Compact group rearrangement menu (unit 243, development, unverified)

GroupTree accepts optional onreorder(uuid, movement, sourceRoot). It derives one
buildGroupReorderContext(root) result for the current root snapshot and passes
that same context/callback to every top-level and recursive GroupNode. Nodes do
not build a tree index or rewalk siblings while constructing their menu. Unit 242's
context owns eligible group IDs and their currently available movements.

Normal group menus add one Rearrange cascade instead of four top-level rows.
Its four fixed leaves come from GROUP_REORDER_ACTIONS, with IDs reorder-top,
reorder-up, reorder-down and reorder-bottom, existing localized labels and
upload/download icons. The parent uses the existing chevrons-down glyph.
All four leaves remain listed; sibling boundaries disable unavailable movements.
No available leaf, absent callback/context or read-only state disables the
entire parent. Root menus and recycle-bin/subtree menus omit rearrangement.
The existing read-only metadata/Auto-Type inspection exceptions are preserved.

Node menus and long-press sources capture both reorderContext identity and its
sourceRoot object in addition to the existing group/read-only/active-owner data.
Changing the context or root invalidates the captured hold and closes an old
menu even when a node/group UUID is reused. Long-press callbacks recheck those
identities, row connection, rename state and existing active-owner conditions.
GroupTree's root menu/hold also capture context identity alongside their existing
root/session/read-only ownership, without adding root rearrangement actions.
Destroy/cancel and distinct per-component menu owners keep their existing code.

Action handling first retires the menu and checks its captured active owner,
group/read-only/context/sourceRoot identity and property-inspection permission.
Only resolveGroupReorderAction's four fixed IDs enter the nested branch. That
branch rechecks the current Rearrange parent, exact enabled child leaf, callback,
nonroot/non-bin eligibility and the captured context's available movement. It
dispatches the captured group UUID, movement and sourceRoot object once.
The ordinary branch still requires an enabled top-level leaf; it does not
recursively authorize arbitrary children or accept the parent ID as a leaf.
Existing rename/icon/template/delete/restore/empty-bin/property actions retain
their explicit dispatch cases.

This component layer sends no native command and changes no group order itself.
Root's page/service/native implementation in unit 242 owns current-vault/root/source
admission, mutation, rollback, persistence and refreshed-tree publication. A
rendered enabled leaf is only a local affordance, not mutation authorization.
No entry value, password or vault key is inspected, logged or persisted here.

Theme-token review reuses ContextMenu children and its shared MenuItem chrome,
viewport-flipped bounded cascade, localized labels, access-key assignment,
keyboard navigation, guarded child focus, inner Escape and scrolling ownership.
One submenu level keeps the main menu compact. No CSS, token, palette, spacing,
font, control dimension, raw menu/button or extra modal is introduced. Both
GroupNode and GroupTree style blocks remain unchanged; tree selection, expansion,
drag/drop, reveal and row/long-press metrics retain their existing code.

Only static source/diff review and owned-file Git whitespace checks are performed.
No product check, test, build, formatter, Cargo or rendering runs in this layout
unit. Root commits unit 242 first, then integrates unit 243 with commit cherry-pick and
updates shared reference/TODO currency. The sole combined verifier should cover:

- First/middle/last/only siblings, normal groups and root/recycle-bin subtrees;
  missing callback/context, read-only state and property-inspection exceptions.
- Fixed leaf/parent/foreign/dangerous nested IDs, disabled parent/leaf, repeated
  callbacks and still-available movement; exact captured root callback identity.
- Context/root/group/session/owner replacement before reactive cleanup, same-UUID
  reuse, late long presses, disconnect/rename/destroy and native failure/retry.
- Pointer/Shift+F10/context-key entry; Right/Enter/Space into the cascade,
  Up/Down/Home/End, child Left/Escape return and root Escape/focus restoration.
- Both locales and five themes at desktop/320px, maximum configured text and
  short windows; bounded cascade placement, wrapping and keyboard scrolling.

The existing group-menu-ownership VM fixture extracts only its earlier menu
declarations/functions. Subsequent verifier adaptation must provide current
reorder context/action/resolver metadata and the new derived reorderMenuItems,
while keeping production handlers and ownership assertions intact. No fixture
or product acceptance is claimed here, and no broad TODO is checked.
