# Compact group name sorting menu (unit 249, development, unverified)

GroupTree and each recursive GroupNode accept and forward optional
onsort(uuid, scope: GroupSort, sourceRoot). They reuse the single
GroupReorderContext built for the current root. The main implementation supplies
sortAvailable and the fixed GROUP_SORT_ACTIONS metadata; menu construction does
not traverse each node's subtree. Availability distinguishes sortable ordinary
direct children from any sortable ordinary descendants, while excluding bin
subtrees and allowing the database root.

Normal group menus and the root menu add one sort-groups cascade with the
localized groupnode.sortGroups label and existing chevrons-down icon. Its two
fixed leaves use sort-children/groupnode.sortChildren and
sort-recursive/groupnode.sortRecursive. Missing callback omits the entire
cascade. Read-only state or unavailable scope disables a leaf, and no enabled
leaf disables the parent. Bin and inside-bin menus omit sorting. No extra
top-level row is added for the second scope, and no sorting dialog is introduced.

The existing menu and long-press source guards remain intact. Nodes capture
group, read-only state, reorder context and its separate root object; the tree
root captures root/session/read-only/context. Owner replacement, source
replacement, rename, disconnected rows, late holds and destruction retain their
existing cleanup and dispatch checks. New sorting actions use the captured
source root, never a subsequently selected group or replacement tree.

Only resolveGroupSortAction's two fixed IDs enter sorting authorization. Each
branch checks the current exact sort-groups parent, its enabled exact leaf,
callback, captured scope availability and bin exclusions before dispatching
once. The root branch additionally rejects read-only state and a context whose
root no longer matches the captured root object. The four fixed reorder leaves
retain their existing separate authorization. Ordinary node actions and root
change-icon/meta/Auto-Type actions still require enabled top-level leaves;
unknown IDs, parent IDs and dangerous nested ordinary IDs gain no recursive
authorization. Read-only property-inspection exceptions remain available.

Theme-token review reuses ContextMenu children, shared MenuItem chrome, bounded
viewport-flipped cascades, access keys, child focus and keyboard/scrolling
ownership. Both existing component style blocks remain unchanged. No new CSS,
token, palette, spacing, font, row metric, raw control or modal is introduced.
The main implementation owns native name comparison and sort policy, current
vault/root admission, rollback, persistence and refreshed-tree publication.
This interface neither changes group arrays nor reads, logs or persists entry
values, passwords or vault keys.

Only static source/diff review and owned-file Git whitespace checks are run for
unit 249. Product checks, tests, builds, Cargo, formatter and rendering are left
to a later unified verifier. Frozen units 231–239, 240–244 and 245–247 are not
expanded and do not establish acceptance for this later feature. Shared
reference/TODO currency belongs to the main integration task.

The later verifier should cover root and ordinary nodes, zero/one/many ordinary
children, sorting only in descendants, bin/subtree exclusions, missing callbacks,
disabled parent and leaves, read-only property exceptions and unchanged ordinary
root actions. It should exercise fixed/foreign/parent/dangerous nested IDs,
repeated dispatch, stale context/root/group/session/owner replacement before
reactive cleanup and late/disconnected/renaming holds. Both locales and all
themes need long text, maximum text settings, 320px and short windows, pointer
and Shift+F10/context-key entry, child navigation, Escape/focus restoration and
scrolling coverage. VM menu fixtures need the new fixed sorting metadata,
resolver, derived leaves and current context availability while preserving full
production handlers and ownership assertions. No product or visual acceptance
is claimed by this layout commit.
