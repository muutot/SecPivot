# Compact subtree expansion controls (unit 251, development, unverified)

Official source was statically reviewed in the existing xml-official-source
archive: KeePass/Forms/MainForm.cs OnGroupExpand/OnGroupCollapse at lines
2418/2432, MainForm_Functions.cs at line 763 and MainForm.Designer.cs at
917/925. Expand calls the selected TreeNode's ExpandAll. Collapse uses
Collapse(false) for a nonroot node and collapses each root child while retaining
the root. Both methods preserve TopNode. The menu enables both fixed leaf
actions only when recursive subgroup count is positive. This is a source
comparison, not execution of the complete official client.

GroupTree derives one GroupExpansionContext for the current root and forwards
that same context through every GroupNode. Its preorder groups and ranges give
each row constant-time eligibility: the range must contain descendants and its
first group object must be the current source. Invalid contexts and leaf groups
disable both actions. Missing onexpand omits them. Root, ordinary, recycle-bin
and inside-bin menus use the same two independent top-level leaves from
GROUP_EXPANSION_ACTIONS: expand-recursive and collapse-recursive. No submenu,
dialog, extra toolbar control or per-row descendant list is introduced.

Only the two fixed expansion IDs are allowed as an additional read-only
exception, since the main implementation stores is_expanded without marking
vault content dirty. Existing read-only metadata/Auto-Type exceptions remain.
The expansion branch still requires an exact enabled top-level leaf; disabled,
parent, foreign or ordinary dangerous nested IDs receive no authorization.
Rearrangement and sorting keep their separate fixed-leaf submenu guards.

Menus and long-press sources capture expansion context and its separate root
object alongside the existing group/root/session/read-only/reorder-context/
active-owner data. Replacement invalidates holds, closes stale menus and is
rechecked at dispatch before reactive cleanup. Row connection, rename,
destruction and distinct menu ownership retain their previous guards. Nodes
only dispatch their captured UUID, boolean and source root; they do not mutate
the expanded Set, select a group or request reveal/scroll from the new action.

GroupTree's async applySubtreeExpansion checks the current source and helper
plan, then captures root, session ID, expanded Set identity and request sequence
before awaiting the page callback. Rejection returns null. A result is applied
only when the component is alive, the request remains newest, the session is
unchanged, no later toggle/reveal/toolbar action has replaced the Set, and
result.root is the currently published root. The page owns returning its current
Svelte proxy root after tick; the old captured root is not the success target.
Only committed UUIDs are added or removed, and the virtual root is always kept.
Older responses cannot overwrite a newer request or newer local expansion.
The main implementation owns IPC admission, persistence, rollback and root
publication. This layer reads no entry values and logs or persists no passwords
or vault keys.

Theme-token review reuses ContextMenu/MenuItem chrome, existing chevron glyphs,
localized labels, keyboard/access-key handling, bounded viewport placement,
scrolling and focus restoration. Both existing component style blocks retain
their baseline bytes. No CSS, token, palette, spacing, font or row metric is
added. Existing menu selection behavior, tree toggles, reveal and toolbar
behavior remain in their owning code.

The owned three-file commit starts at Root 44b1532c in an isolated worktree for
cherry-pick integration. Shared references/TODO and utility/native/service/page
changes belong to the main task. Only static source/diff review and owned Git
whitespace checks are performed here. No product check, build, test, Cargo,
formatter, rendering or official-client execution is run. Existing frozen
acceptance batches do not expand to this later unit.

The sole verifier should cover root/ordinary/bin/inside-bin groups, empty and
leaf trees, malformed contexts, read-only availability and property exceptions;
fixed/disabled/foreign/parent/nested IDs; old context/root/group/session/owner
replacement and late/disconnected/renaming holds; reverse request completion,
callback rejection/null, destruction, returned raw versus current proxy root and
later toggle/reveal/toolbar Set replacement. Verify source-plus-descendant UUIDs,
root retention, no dirty-content mutation, selection/reveal stability and no
programmatic scrolling. Actual components need both locales, all themes,
maximum configured text, desktop/320px and short windows, keyboard activation,
menu scrolling and focus restoration. VM fixtures need current expansion
metadata/resolver/context/derived leaves and async completion seams while
preserving production handlers and ownership assertions. No broad TODO or
visual/runtime acceptance is claimed here.
