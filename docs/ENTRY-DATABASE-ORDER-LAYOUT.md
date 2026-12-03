# Entry database-order menu layout

Development unit 264 adds one fixed checkbox leaf, `toggle-database-order`,
inside the existing toolbar **View** cascade immediately after List grouping.
It reuses the `database` icon and the new bilingual `menu.databaseOrder` label
supplied by the primary task. The existing `ContextMenu` owns checked-state
semantics, compact row chrome, keyboard/focus behavior and viewport overflow.
No component markup, CSS declaration, theme token, font or metric changes.

`ToolbarMenuInput.databaseOrder` and `canSetEntryOrder` are optional and default
to `false`. The leaf's `checked` value reflects `databaseOrder`, including when
the leaf is disabled. It is disabled while busy or when the page has not
admitted an order change. The builder supplies menu data only; it does not
sort entries, change database contents or infer current-session eligibility.

The primary task owns page state, exact View/leaf dispatch authorization and
source guards. Enabling the view displays saved KDBX entry order; disabling it
restores the existing column-sort state. Entry right-click menus, toolbar
pinning/order rules, list grouping and the other View leaves keep their current
structure around this single insertion. No native command, state persistence
or credential access is added by this unit.

## Evidence and unified verification

Source review confirms the unique fixed leaf and its position, optional false
defaults, checked-state propagation and `!canSetEntryOrder || busy` condition.
Owned-file Git whitespace checks are the only local checks. Product tests,
builds, formatters, sorting behavior and actual component acceptance belong to
the primary task's consolidated verification. No TODO is checked here.

Integrated checks should cover omitted/false/true flags and busy combinations,
an enabled exact View leaf, source replacement, repeated toggle transitions
and restoration of prior column sorting. Actual menus should cover both
languages, themes, narrow/short windows, checkbox semantics, keyboard scrolling
and focus return. Saved-order behavior and view-state lifecycle require the
integrated page implementation's verification.
