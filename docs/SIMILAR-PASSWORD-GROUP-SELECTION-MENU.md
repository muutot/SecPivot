# Similar-password group selection menu — development, acceptance pending

`EntryMenuInput.similarPasswordGroupCount` is optional and defaults to `0`.
The entry context menu adds the unique direct terminal
`select-similar-password-group` only when this count is a safe integer between
`2` and `2000`, inclusive. Omitted, singleton, fractional, nonfinite, negative
and oversized counts leave the leaf absent. The count describes the complete
pair or cluster occurrence, including its center for clusters.

The leaf follows the conditional `select-duplicate-password-group` row and
precedes `duplicate`. It reuses the existing `check` icon, without a separator
or nested submenu. The bilingual `menu.selectSimilarPasswordGroup` label keeps
`{count}`: Select similar-password group ({count}) / 选中同组相似密码条目（{count}）.
Selection remains available independently of native or writable capability.
The builder reads only display count metadata and performs no secret read,
comparison, sorting, persistence or IPC.

The count does not authorize execution. Root supplies it only for the exact
clicked occurrence within a complete current admitted similar-password report.
Overlapping clusters or repeated UUIDs must not accidentally select another
occurrence. Pending, stale, missing or busy sources supply `0`. Page must repeat
raw source/report/view/revision ownership, primary and selection identity/version
guards, and unique enabled direct-leaf admission before selecting copied IDs.

## Theme and integration gate

One conditional row reuses the existing ContextMenu surface, compact item metrics,
selected glyph, scrolling, viewport clamping, keyboard/focus and label wrapping.
No CSS, color, font, spacing, theme token, primitive, dialog or setting is added.
The ordinary menu has no new row outside a complete admitted pair/cluster.
Actual dark/light/narrow/short-window and keyboard/touch acceptance is delegated;
source properties alone do not prove rendered reachability.

This layout commit owns only `menu-items.ts`, both locale dictionaries and this
document. Root owns Page/entry-row/report identity, group copying, source and
selection guards, EntryTable and shared references. Root will add the matching
shared-reference contract in the same cherry-pick integration commit. Stable
workflow rules and skill routing require no change.

Prepared from menu baseline `f69c9c47103521e6e864708ce004444194b6f3dc` on
2026-12-04. Static source/staged-diff and Git whitespace review are the local
evidence. No product check, test, build, formatter or renderer ran on this
layout agent. The final combined result remains queued for the sole verifier,
outside frozen287–307; no TODO is closed.
