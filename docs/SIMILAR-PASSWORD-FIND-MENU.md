# Similar-password Find menu — development, acceptance pending

The existing Search submenu adds two fixed direct leaves after
`find-password-quality` and before `search-tags`:

- `find-similar-password-pairs` selects the `similarPairs` report. Its normal
  icon is the existing `copy`; the active report uses `check`.
- `find-similar-password-clusters` selects the `similarClusters` report. Its
  normal icon is the existing `shield`; the active report uses `check`.

Both retain the corresponding accessible `checked` state.
`ToolbarMenuInput.canFindSimilarPasswords` is optional and defaults to `false`.
Each leaf is disabled by `!canSearch || busy || !canFindSimilarPasswords`,
independent of duplicate or quality-report capability. `selectedEntryReport`
adds `similarPairs` and `similarClusters` to the existing last-modified, large,
duplicate and quality kinds and retains its `null` default. The existing Search
parent availability, other child ordering, tag separator, toolbar filtering and
legacy similar-password shortcut remain unchanged.

## Bilingual report metadata

Both dictionaries add exactly these ten `similarPasswordFind.*` keys:

- `pairsTitle`, `pairsPending`, `pairsFailed`: pair menu/report label and generic
  pending/failure feedback.
- `clustersTitle`, `clustersPending`, `clustersFailed`: corresponding cluster
  mode feedback.
- `pairGroup`: ordinal `number` and formatted numeric `similarity`, without an
  incoming percent suffix. The localized label supplies `%`.
- `clusterGroup`: `number`, total `count`, and strict threshold counts `above90`,
  `above70`, `above50`. Counts are displayed independently and include their
  threshold labels; the overlapping-cluster membership is owned by the report.
- `column`: the compact Similarity / 相似度 column label.
- `center`: the Center / 中心条目 label for a cluster center row.

The labels contain only ordinal, similarity and aggregate count metadata. The
menu builder reads only capability and selected-report flags. It performs no
password comparison, secret read, result sorting, IPC or persistence. No old
`similar.*`, toolbar or settings preference key is modified.

## Theme and integration gate

This adds two rows to the current Search cascade, using existing menu and glyph
primitives. It adds no dialog, surface, CSS, theme token, spacing or font metric.
ContextMenu continues to own viewport clamping, independent cascade scrolling,
keyboard/focus movement, selected/disabled styling and touch activation. Actual
rendering and reachability still require delegated acceptance, especially for a
long Search menu at 320px and in a short window.

The layout agent owns only `menu-items.ts`, `en.ts`, `zh-CN.ts` and this document.
Root owns service/native admission, exact enabled Search/direct-leaf dispatch,
Page source/revision/filter cancellation, repeated report-row identities, compact
group separators and temporary similarity column. Root will add matching shared
references in the same cherry-pick integration commit; stable workflow rules and
SKILL routing need no change.

Prepared from Root baseline `88a51071efdfffd1bc94eca823781d9d60bb42f8` on
2026-12-04. Static source/staged-diff and Git whitespace review were performed.
No product check, test, build, formatter or renderer ran on this layout agent.
The sole verifier owns the next assembled milestone, outside frozen287–307;
no product success or complete KeePass parity is asserted and no TODO is closed.
