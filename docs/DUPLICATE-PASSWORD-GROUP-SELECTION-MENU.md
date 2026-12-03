# Duplicate-password group selection menu

`EntryMenuInput.duplicatePasswordGroupCount` is optional and defaults to `0`.
The entry context-menu builder inserts one direct terminal leaf,
`select-duplicate-password-group`, only when this count is a safe integer
between `2` and `100000`, inclusive. Omitted, fractional, nonfinite, negative,
singleton and oversized counts leave the leaf absent.

The leaf sits immediately after `entry-rearrange` and before `duplicate`,
using the existing `check` icon. Its localized label is
`duplicatePasswordFind.selectGroup`: `Select same-password entries ({count})`
in English and `选中同密码条目（{count}）` in Chinese. Both labels retain the
`{count}` placeholder. Selection does not need writable or desktop capability.

The count is non-secret display metadata, not execution authorization. The
primary agent supplies it only for a current admitted duplicate report/menu
source and provides `0` for stale or busy state. Page execution must revalidate
the captured source, report identity, selection and unique enabled direct leaf.
A menu from an earlier report must not select members from a replacement
report. The builder performs no password comparison, secret access, sorting,
persistence or IPC.

## Layout and ownership

This adds one contextual row within the existing entry menu. It reuses current
ContextMenu scrolling, clamping, keyboard focus and label wrapping, with no new
separator, block, dialog, setting, CSS, theme token, icon or shared primitive.
The menu disappears outside valid report groups, keeping ordinary entry menus
at their existing size. Source structure alone does not prove actual narrow,
theme, keyboard or touch appearance.

The layout commit owns only `menu-items.ts`, both locale dictionaries and this
document. The primary agent owns Page/source/report/selection execution guards,
helpers, types, EntryTable and shared references. The shared-reference contract
is completed in the primary agent's cherry-pick integration commit.

On 2026-12-04, this change was prepared from Root baseline
`aee1fdecaee2a8faeb41309ce259194f5d3e6071`. Static source/staged-diff and Git
whitespace review are the local evidence. No product check, formatter, build,
test or renderer ran on this layout agent. The assembled result remains queued
for the sole verifier's unified acceptance, and no broad TODO is closed.
