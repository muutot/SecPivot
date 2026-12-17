# View menu order and grouping

View now follows the official order for the existing supported actions. Shared
ContextMenu dividers separate language, window layout, topmost, list configuration,
subgroup browsing and the final SecPivot enhancement group:

| Group                 | Direct actions in order                               |
| --------------------- | ----------------------------------------------------- |
| Language              | `change-language`                                     |
| Window layout         | `toggle-toolbar`, `toggle-detail`, `detail-position`  |
| Topmost               | `toggle-always-on-top`                                |
| List configuration    | `configure-columns`, `entry-sorting`, `list-grouping` |
| Subgroup browsing     | `toggle-subgroup-entries`                             |
| SecPivot enhancements | `toggle-hide-passwords`, `toggle-database-order`      |

Only the first action after a group boundary has `separatorBefore: true`: toolbar,
topmost, configure columns, subgroup entries and hide passwords. The first View
action has no divider. Sorting retains its existing internal direction divider.
Language, placement and grouping retain their complete existing choices.

The product change moves existing menu objects and adds five direct separators.
IDs, labels, icons, checks, capability/busy expressions, nested menus, top-level
pin filtering and folded-toolbar recovery retain their previous behavior. In
particular, grouping/subgroup actions do not gain a busy guard and the
password visibility action retains its independent password capability.
Later overflow grouping supersedes the earlier toolbar-order ranking of the
top-level list (`docs/SETTINGS-TOOLBAR-GROUPING.md`); View's own children and
separators are unchanged.

## Direct official evidence

The pinned local source was read at
`B:/Program/Project/Open/SecPivot/.workbuddy/todo-verification/xml-official-source/KeePass2.x-VS2022/KeePass/Forms/MainForm.Designer.cs`.
The complete View `DropDownItems.AddRange` is at lines 1711-1725. It puts language
first, then a separator before toolbar/details/window layout, a separator before
Always on top, a separator before Configure columns/Sort by/TAN options/List
grouping, and a separator before Show entries of subgroups. Source SHA-256:

```text
d0246926b5e7fbbf0b7fb9c0f282129cdfcc37054724e2e8805878c094f0a93e
```

SecPivot omits TAN View Options according to the existing explicit exclusion in
TODO.md. The final two actions are existing SecPivot enhancements and get their
own group; they are not attributed to this official View list.

## Theme and documentation currency gates

The theme gate reuses ContextMenu's existing `separatorBefore` renderer,
`submenu-divider` and compact checkable/cascade rows. No component markup, CSS,
semantic theme token, control metric, dialog or toolbar button is changed.
Rendered locale/theme/short-window and keyboard acceptance remains delegated.

This order supersedes the historical sibling-order descriptions in
VIEW-LANGUAGE-MENU-LAYOUT.md, DETAIL-VISIBILITY-VIEW-MENU.md and
TOOLBAR-VISIBILITY.md. Root owns the matching shared reference updates, including
the old CSS reference descriptions that place toolbar after detail and detail
after placement. This layout agent does not edit shared refs, Page, CSS or TODO.

## Independent commit and deferred verification

This worktree starts at exact Main `1eb701b32ee86e602befab9d02e19be199266053`,
after the detail/toolbar/language source freeze. It cannot amend that frozen
verification source or its receipts. Root integrates this complete logical unit
with `cherry-pick -x`; the designated verifier accepts it in a later assembled
latest-Main batch, following the user's final-composition correctness preference.

The existing three language and five detail menu groups keep every original
assertion and complete AST gate; only their expected sibling arrays change.
Three new prepared layout groups import the full actual builder and cover both
locales, toolbar pin/order/folded modes, unchanged availability/check states and
complete nested choices. The full-source AST group checks unique direct View
ancestry, exact order/separators and retained checked/disabled expressions.

Only source and Git diff/whitespace review run here. No test, parser, compiler,
formatter, check, build, Cargo or UI was executed. No TODO is checked.
