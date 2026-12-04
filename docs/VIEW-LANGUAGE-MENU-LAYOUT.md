# View language menu layout

One Change language submenu is the first direct View child. Its fixed direct
choices are `view-language-zh-CN` and `view-language-en`, in that order, using
the existing `settings.language.zh` and `.en` labels: 中文 and English in both
locales. The current `ToolbarMenuInput.locale` supplies each check and check/globe
icon; no separate draft preference or temporary detail state supplies it.

`canChangeLanguage` is optional and defaults to `false`. Both the submenu and
its two terminal leaves are disabled while busy or without that capability.
The static parent label uses `menu.changeLanguage`, added by Root alongside
Page/helper integration. View remains reachable with any toolbar pin/order
configuration, including the folded toolbar recovery menu.

The theme gate reuses existing ContextMenu/MenuItem cascade positioning,
scrolling, compact checkable rows, focus and globe/check icons. This menu-data
unit changes no component markup, CSS, theme token, font, row metric, control,
dialog or language-pack download/execution behavior. Existing View siblings
keep their order and the existing overflow filtering/sorting retains its code.

## Direct official source evidence

The pinned local archive under
`.workbuddy/todo-verification/xml-official-source/KeePass2.x-VS2022` was read
directly. `MainForm.Designer.cs` puts `m_menuChangeLanguage` first in View and
wires it to `OnMenuChangeLanguage`. The complete MainForm handler opens
LanguageForm and, after an accepted language selection, offers a restart and
sets `m_bRestart` before exiting if confirmed. SecPivot retains its existing
two-language immediate application as an enhancement; it does not reproduce
the official language-pack or restart flow.

Read-only source SHA-256 identities:

- `KeePass/Forms/MainForm.cs`:
  `0487d4339a241bae4c360b964f14d2367a778f479b6dd855affb229811a65153`
- `KeePass/Forms/MainForm.Designer.cs`:
  `d0246926b5e7fbbf0b7fb9c0f282129cdfcc37054724e2e8805878c094f0a93e`

## Ownership and deferred verification

This independent worktree starts at Main
`291cfae1fa0287817d94c513cc133c564c2d9bb0`. The layout agent owns only
menu-items, the independent `view-language-menu.test.mjs` fixture and this
document. Earlier completed worktrees and commits remain preserved.

Root owns exact enabled View/submenu/terminal admission, captured source,
session/epoch/root/preference ownership, the existing `general.language` update,
the bilingual parent label, shared references and prior fixed View-ID fixtures.
The documentation currency gate identifies the new optional input and menu
hierarchy; Root updates the matching shared references in the integration batch.
Stable skill/workflow rules and semantic style ownership remain unchanged.

Three prepared groups import the complete real menu builder and inspect its
complete source AST: both locales with default/false/true capability and busy
admission; pinning, toolbar folding/order and temporary detail-state matrices;
and unique complete declarations, exact first View ancestry and the fixed
two-language map catalog. No substitute builder or external language pack is
used.

Only source/Git whitespace/diff review runs locally. No parser, compiler,
product test, formatter, check, build, Cargo or UI executes here. This feature
is after the current Columns gate and must join a later assembled source batch;
if the detail/toolbar freeze is already sealed, it belongs to the following
batch. It must never change frozen verification sources. The sole verifier
should cover helper/Page ownership, actual immediate/persisted language changes
and existing keyboard/narrow/theme/focus behavior. No broad TODO is checked.
