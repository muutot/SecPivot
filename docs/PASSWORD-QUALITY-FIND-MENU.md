# Password-quality Find menu

The existing Search submenu gains one fixed direct leaf,
`find-password-quality`, immediately after `find-duplicate-passwords` and before
`search-tags`. Its compact label is `passwordQualityFind.menu`. It reuses the
existing `shield` icon, switching to `check` when `selectedEntryReport` is
`quality`; `checked` carries the matching accessible state.

`ToolbarMenuInput.canFindPasswordQuality` is optional and defaults to `false`.
The leaf is disabled by `!canSearch || busy || !canFindPasswordQuality`.
`selectedEntryReport` now accepts
`"lastModified" | "large" | "duplicates" | "quality" | null` and still defaults
to `null`. The primary agent supplies native capability and current source
admission. The pure menu builder does not infer native support or perform
password reads, quality estimation, sorting, persistence or IPC.

## Bilingual report wording

Both locale dictionaries add the same eight keys:

- `passwordQualityFind.title`: `Estimated password quality` / `密码质量估算`.
- `passwordQualityFind.menu`: `Password quality` / `密码质量`.
- `passwordQualityFind.empty`: `No entries to estimate.` / `没有可估算的条目。`.
- `passwordQualityFind.pending`: `Estimating password quality…` /
  `正在估算密码质量…`.
- `passwordQualityFind.failed`: generic estimation failure and retry feedback.
- `passwordQualityFind.column`: `Estimated quality` / `估算质量`, a dedicated
  temporary report column heading.
- `passwordQualityFind.score`: `Estimated quality: {bits} bit` /
  `估算质量 {bits} bit`. Both preserve `{bits}`.
- `passwordQualityFind.estimateHint`: SecPivot estimates quality from common
  passwords, repetition and sequence patterns; this is not equivalent to
  KeePass's official estimate. The Chinese wording states the same limit.
  Page uses this explanation as the temporary quality-column label tooltip.

The title, score and explanatory text identify the new report as SecPivot's
own estimate. These labels do not claim full KeePass scoring parity. Only
non-secret estimate metadata is used in display wording; no password, hash,
comparison token or master key is included.

## Layout and integration boundary

This adds one child row inside the current Search surface. It reuses existing
ContextMenu chrome, semantic tokens, separators, clamping, scrolling, focus and
label wrapping. There is no new top-level menu, block, dialog, setting, CSS,
theme token, icon, spacing rule or shared primitive. Actual narrow, theme,
keyboard and touch behavior still require integrated runtime evidence.

The layout commit owns only `menu-items.ts`, both locale dictionaries and this
document. The primary agent owns Page dispatch/source capture, native report,
service/types, report rendering and shared references. The primary agent must
admit the exact enabled Search parent/direct terminal leaf against the current
native source and complete shared-reference currency in its cherry-pick
integration commit. No TODO is closed by this menu change.

On 2026-12-04, the change was prepared from Root baseline
`194fb3dab61ba9a80adb88aa43e135d83a2d0e85`. Static source/staged-diff and Git
whitespace review are the local evidence. No product check, formatter, build,
test or renderer ran on this layout agent. Unified verification belongs to the
sole verifier after integration.
