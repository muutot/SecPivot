# Readable automatic entry columns

The actual `light-zh-CN-320-550-table-auto.png` from the frozen 274–286 receipt
shows title, username, modified, size and path columns reduced to 43px each.
Dates appear as `99…`, sizes as `9,…`, and paths as `Ro…`. The receipt records
`34px 43px 43px 43px 43px 43px 70px` for the 320px automatic grid, compared with
the stored grid's `34px 110px 110px 190px 110px 110px 70px`. This is direct
evidence of the earlier layout's limited readability, not acceptance of this
new change.

The inspected image is under
`.workbuddy/todo-verification/entry-batch-274-286-gate-20261204-v1/entry-batch-ui-results-v1/`.
The receipt records the image SHA-256 as
`c6cad18abb161dd59697674c0d0628762a6330bb94b5d11be307ae8853c9ea21`.

## Automatic width policy

EntryTable now calls the dedicated pure `readableAutoEntryGrid` helper with
visible column IDs and viewport width. It starts with semantic readable
floors rather than the earlier uniform 30px floor. The screenshot's five
columns have floors of 140/110/190/110/160px respectively. Other built-ins use
their own compact floors; unknown or custom columns use 140px. Date/time
columns use 190px, TOTP 96px, count columns 80px and UUID 240px.

The helper reserves the existing 34px icon track, 70px actions track and
one-pixel viewport allowance. It pins columns whose minimum exceeds the
current equal share, then redistributes the remaining width equally among
the others. Any integer remainder goes to the first unpinned column.

When the viewport cannot fit the minimum total, the existing common table
scroller exposes the overflow. For the same five-column 320px input, static
calculation yields `34px 140px 110px 190px 110px 160px 70px` (814px content).
At 1280px the same columns retain the prior five equal 235px tracks.
Longer content still uses existing ellipsis and cell titles; a minimum does
not guarantee complete arbitrary values, large fonts or every locale fit.

This policy does not inspect cell contents, password values, hashes, labels or
saved widths. It performs no vault access, persistence, measurement, secret
reveal or IPC. No previously stored column preference is rewritten.

## Column explanations

`EntryTableColumn.hint` is an optional non-secret header explanation. When it
is a nonblank string of at most 2048 characters without ASCII control
characters, the existing header title becomes `hint — action`, retaining the
localized sort-cycle or reorder-only action text. Missing, empty or invalid
hints retain the original action title. Existing ARIA labels remain intact.

Page supplies `passwordQualityFind.estimateHint` for its temporary
`quality-estimate` column; this column uses the 140px fallback floor. The
layout component does not construct the report or reuse the entropy column.

## Layout and integration boundary

The existing `manualGridCols ?? autoGridCols ?? entryGridCols` precedence stays
in place. Auto mode remains conditional on the existing desktop/full-mobile
grid predicate. Compact mobile summary mode, stored grid widths, drag resize
limits (30–400px), pointer cancellation, temporary-report save refusal and
column owner/reset behavior retain their current paths.

Header and rows already share `--entry-cols`, max-content width and the same
`overflow: auto` container. The header title attribute gains the optional hint;
no CSS or structural markup changes are needed. The
28px header, density-derived rows, narrow 36px row floor, spacing, theme
variables, scrollbar chrome, focus and shared primitives are unchanged.

This layout commit owns only EntryTable, `entry-column-widths.ts` and this
document. Page, menu, service, native, shared references and TODO ownership
remain with the primary agent. Shared references must describe the new helper
and automatic display policy in the cherry-pick integration commit.

On 2026-12-04, the change was prepared from the committed Root baseline
`65bf73681b040694b3fe00b9bbc7745afe63d2f4`, without copying uncommitted work.
Evidence here is prior actual screenshot/receipt inspection, current source,
static algorithm/staged-diff review and Git whitespace review. No product
check, formatter, build, test or renderer ran on this layout agent. This is
new development queued for the sole verifier's later unified acceptance;
the frozen 274–286 result is not upgraded and no TODO is closed.
