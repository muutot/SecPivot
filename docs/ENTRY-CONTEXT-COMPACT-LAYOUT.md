# Compact entry context menu (277)

`buildEntryMenuItems` groups related entry actions into two fixed parents:

- `entry-copy-values` uses `menu.copyValues` and the existing `copy` icon.
  Its children retain the IDs, labels and icons of `copy-username`,
  `copy-password` and `copy-url`, in that order.
- `entry-autotype-menu` uses the existing `menu.autotype` label and `keyboard`
  icon. Its children are `autotype`, `autotype-password`, the conditional
  `autotype-advanced` submenu, and `tcato`, in that order. The default
  `autotype` leaf uses `menu.autotypeDefault` to distinguish it from its parent.

Each parent is disabled only when every direct child is disabled. Advanced
Auto-Type retains its existing visibility, IDs, icons, command ordering and
OTP/HOTP eligibility. TCATO remains independently admitted from ordinary
Auto-Type, so an eligible TCATO leaf can enable its parent when ordinary
Auto-Type is unavailable.

Two optional `EntryMenuInput` capabilities let the Page apply current captured
source and operation state without changing compatibility defaults:

- `canCopyValues` defaults to `true`. Each copy leaf is disabled when this
  capability is false or its original field/platform condition disables it.
  Desktop password copying still does not require a frontend password value.
- `canTcato` defaults to `isDesktop`. TCATO is disabled when `isDesktop` is
  false or this capability is false. Page supplies desktop, mobile, busy,
  reload, close and captured-source eligibility at integration.

Data Exchange remains a separate top-level submenu. Editing, Quick Edit, tags,
favicon download, favorite, rearrangement, duplication and deletion retain
their top-level order and existing capabilities. No CSS, theme token, menu
primitive or layout spacing changes are introduced.

The source structure reduces top-level entry rows as follows:

| Selection | Advanced Auto-Type | Before | After | Removed rows |
| --------- | ------------------ | -----: | ----: | -----------: |
| Single    | Hidden             |     16 |    12 |            4 |
| Single    | Visible            |     17 |    12 |            5 |
| Multiple  | Hidden             |     19 |    15 |            4 |
| Multiple  | Visible            |     20 |    15 |            5 |

## Integration and verification boundary

The layout commit owns only the pure menu builder and this document. The
primary agent supplies the two bilingual labels, Page capability inputs and
action admission. Copy and Auto-Type actions must validate the captured raw
source, epoch, revision, primary UUID and selected IDs, then find a unique
enabled parent and direct leaf; advanced commands require the additional
enabled advanced parent. Shared references are updated by the primary agent
in the assembled integration commit.

On 2026-12-04, the layout change received static diff and Git whitespace review.
The row counts above are source-structure counts, not rendered or runtime
evidence. Product check, build, tests, formatting and theme/narrow-window
verification are deferred to the designated verifier after batch integration.
This preparation does not close broad UI, platform or interoperability TODOs.
