# Group Find and saved-search menu layout

Development unit 256 composes the existing `ContextMenu` in `GroupNode` and
`GroupTree`. The only new top-level rows are **Find in this group** and
**Saved searches**. The latter opens a profile-name cascade; each profile opens
the four existing Find/Open actions for the database or invocation group. A
separator before the Open pair distinguishes execution from editable queries
without adding more top-level rows. Empty catalogs retain a disabled parent.

The existing viewport menu owns sizing, clamping, scrolling, keyboard focus,
cascade navigation and compact row chrome. Both group component style blocks
remain unchanged. No CSS declaration, theme token, font, metric, modal or
settings primitive is introduced. Profile labels use their exact names;
localized command labels use the existing search keys, `search.savedTitle`
and the new `groupnode.findInGroup` key supplied by unit 255.

## Capability and source contract

- `GroupTree` derives one `GroupSearchContext` per root, raw saved-search
  publication and language, passing the actual `isTauriRuntime()` capability
  to the shared builder. The raw publication comes from `get(appSettings)`
  and is replaced in the existing settings subscription, avoiding comparisons
  between settings proxies and the immutable publication used by the page.
- Every rendered descendant receives the same search context and optional
  `onsearch(uuid, id, context)` callback. Missing callbacks keep the rows
  displayed but disabled. Helper-provided disabled flags prevent invalid or
  unsupported direct Find actions while allowing editable Open actions.
- Search is available for root, ordinary, recycle-bin and inside-bin menus,
  including read-only databases. The only read-only search exception is an
  enabled exact fixed leaf admitted by the shared resolver and its intended
  menu scope. Profile leaves additionally require both enabled ancestors:
  `search-profiles` and `group-search-profile:${JSON.stringify(name)}`. Names
  remain case-sensitive and preserve lone UTF-16 surrogates through JSON.
- Menu and long-press snapshots capture the context identity and its root
  pointer separately. Source replacements retire both holds and menus;
  dispatch rejects stale identities even before reactive cleanup. Root menus
  additionally retain their existing session and root checks. Search dispatch
  passes the captured invocation UUID/context without an additional selection
  action; existing right-click selection behavior remains intact.
- Previous-parent, reorder, sort, duplication, properties, subtree expansion,
  menu ownership and expansion request completion guards retain their existing
  scopes. Search authorization does not admit arbitrary descendants.
- Components display profile names and command labels only. This change adds
  no entry-value or credential reads, persistence, logging or transmission.

## Evidence and unified verification

This implementation was reviewed from source and owned-file Git whitespace
checks only. Product checks, builds, formatters, Rust commands and rendered
acceptance are delegated to the primary task's consolidated verification.
No TODO is checked by this development unit.

Unified verification should cover:

1. Root, normal, empty, bin, inside-bin and read-only menus, callback absence,
   empty and malformed catalogs, invalid queries and native-only direct Find.
2. Exact profile identities with case variants, separators, punctuation and
   lone surrogates; disabled ancestors/leaves and forged or misplaced IDs.
3. Profile/root/session replacement during an open menu and pending long
   press, including dispatch before cleanup; captured invocation scope and
   existing selection behavior.
4. Three-level keyboard, pointer and touch navigation in both languages,
   dark/light/custom themes, 320px width and short windows. Confirm menu
   scrolling, edge flipping, focus return and no horizontal overflow using
   the actual existing `ContextMenu` component.
5. Regression coverage for previous-parent, reordering, sorting, duplication,
   read-only properties and subtree expansion. Page/query execution and dialog
   cancellation semantics belong to the integrated unit 255 implementation.
