# Duplicate-password Find menu

The existing Search submenu gains one fixed direct leaf,
`find-duplicate-passwords`, immediately after the metadata reports and before
`search-tags`. It uses `duplicatePasswordFind.title`, with the existing `copy`
icon normally and `check` when the selected report is `duplicates`. The
`checked` property retains the corresponding accessible menu state.

`ToolbarMenuInput.canFindDuplicatePasswords` is optional and defaults to
`false`. The leaf is disabled by
`!canSearch || busy || !canFindDuplicatePasswords`. `selectedEntryReport` now
accepts `"lastModified" | "large" | "duplicates" | null` and still defaults to
`null`. The other report leaves, expiry hierarchy, tag/profile ordering,
separators and toolbar filtering remain unchanged.

## Bilingual labels

Both locale dictionaries add the same four keys:

- `duplicatePasswordFind.title`: the compact menu/report label.
- `duplicatePasswordFind.group`: `Group {number} ({count} entries)` in English
  and `第 {number} 组（{count} 个条目）` in Chinese. Both placeholders are retained
  for the primary agent's existing group separators.
- `duplicatePasswordFind.pending`: generic in-progress feedback.
- `duplicatePasswordFind.failed`: generic failure/retry feedback.

Labels and status text contain no password, password hash or comparison token.
The menu builder reads only availability and selected-report flags; it performs
no password comparison, secret access, sorting, persistence or IPC.

## Layout and integration boundary

This adds one child row to the existing Search surface and no top-level menu,
dialog, setting, new block, CSS, theme token, icon or spacing rule. Existing
ContextMenu scrolling, clamping, keyboard focus, label wrapping and selected
icon patterns are reused. Actual appearance and touch reachability are not
proven by these source properties.

The layout commit owns only `menu-items.ts`, both locale dictionaries and this
document. The primary agent owns Page admission, captured sources, native
duplicate comparison, grouped results, types and shared references. The assembled
Page authorizes the exact enabled Search parent/direct terminal leaf and reuses
the group separator with ordinal/count metadata. Shared references include
this menu contract in the cherry-pick integration commit.

On 2026-12-04, the change was prepared from Root baseline
`60eb14f51e594cdde65a22c70badbd849d95deb6` and received static source/staged-diff
and Git whitespace review. No product check, formatter, build, test or renderer
ran on this layout agent. Unified acceptance belongs to the sole verifier.
Frozen earlier gates remain untouched, and no broad TODO is closed.
