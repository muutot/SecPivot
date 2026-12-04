# History event icon preview

History event rows now reuse `HistoryIconPreview.svelte` for their existing
current-entry icon metadata. They pass `index={row.entry.icon}`,
`imageUrl={row.iconUrl}` and `size={16}`. A failed custom image can therefore
fall back to the existing built-in glyph in the same 16px column. History
version rows omit size and retain the default 12px preview.

The component accepts only 12 or 16 for size. Its intrinsic image dimensions,
fixed nonshrinking square slot and `AppIcon` size follow the same value. The
existing URL key, captured source and exact bound image-element checks remain
unchanged: only an error owned by the current URL and current element records
a failure. A different URL may recover; delayed errors from replaced images,
including an old A element after A/B/A replacement, cannot hide the new image.
The existing glyph mapping supplies missing or unknown built-in fallback values.

The event dialog retains its original 16px icon wrapper, grid columns, font
sizes, spacing, pagination, scrolling and all handlers. Only the raw image and
its dedicated unused CSS are removed. The shared component adds no colors,
theme variables, controls or row-height rules. Root separately owns source-bound
image admission, display-row helpers, Page wiring and shared reference updates.

The existing event-dialog fixture retains all six complete test groups and
every non-icon assertion. Its icon assertion now checks the actual shared
component's index, image URL and explicit event size. No mirrored geometry test
is added for this small layout extension.

The sole verifier should include these scenes in the later composed history
batch, using the actual components:

| Scene                    | Expected observation                                                                                                             |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------------------- |
| Version and event rows   | Version previews stay 12px; event previews stay 16px for custom images and built-in fallbacks.                                   |
| Broken image             | Both sizes fall back without a browser broken-image placeholder or row shift.                                                    |
| Recovery and replacement | Valid B displays after failed A; delayed A errors cannot hide B, and an old A element cannot hide the new A after A/B/A.         |
| 320px and long labels    | English and Chinese retain the icon column, wrapping change labels and reachable row actions.                                    |
| Short window and themes  | At 320px by 240px, scrolling keeps footer actions reachable; dark, light and custom themes retain existing spacing and contrast. |

The independent worktree starts at Main
`76a389090fc22045b86fb39f6ea75f5b11d70717`. Only source/Git review and
`git diff --check` are performed here. Tests, check, build, Cargo, compiler,
parser, formatter and rendered UI remain with the sole verifier's later
latest-Main batch. This document is preparation evidence, not runtime acceptance
or TODO completion.

Root integration also extends the existing complete-script fixture props seam
with size=12 default and prop updates. All three original preview test bodies
and their failure/recovery/stale-element assertions are unchanged; no extra
geometry-mirroring group is added. Source AST parsing is static review only.
