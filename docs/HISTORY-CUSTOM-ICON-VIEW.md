# History custom-icon metadata and preview (prepared)

HistoryVersionDialog previously classified a version carrying both customIcon
and its independent builtin icon as builtin. Custom UUID now takes precedence:
the short bilingual label identifies the custom icon and, when present, its
recorded fallback number. The complete UUID is retained in the label's title,
so distinct custom identities with equal fallbacks remain inspectable without
expanding the compact row. A builtin zero is an explicit value; a missing
fallback remains distinct from zero.

EntryDetail forwards its existing active-source customIcons metadata into the
same history view as the entry/version. The dialog uses only a nonempty own
string property at the selected UUID; missing, inherited, empty or malformed
image slots fall back without changing the recorded label or UUID. This is an
optional display prop, with no extra vault command, image read or secret request.
The existing detail/source/history-selection lifecycle owns the containing
view. No new async catalogue operation or catalogue mutation is introduced.

The existing current/history toggle selects the complete icon pair, including
UUID, builtin fallback, label, title and image. HistoryIconPreview occupies one
12px nonshrinking slot and uses keepassIconName for missing/failed images.
Only the failed current URL is retired, so a different image can render later.
The surrounding dialog and detail CSS remain byte-identical: 6px gaps, 30px
minimum rows, existing text ellipsis and swap controls retain their metrics.
The layout companion is docs/HISTORY-ICON-PREVIEW-LAYOUT.md.

Three added groups extend the complete history-times fixture, retaining all
20 prior groups and their original test bodies. They cover both locales and
all 69 fallback numbers, full historical/current UUID/image/title swaps with
no IPC, and missing/inherited/malformed/replaced catalogs. Complete production
scripts still compile only in the verifier; the exact updated props seam
refuses unknown source shapes. Three more groups execute the complete preview
script across current-image failure, different-URL recovery, A/B/A element
replacement, stale callbacks and disconnected targets. DOM binding and props
are explicit fixture seams; actual image dispatch still requires the UI scenes.
These six groups are prepared, not accepted results.

Root reviewed source, unchanged existing CSS and TypeScript syntax only.
The layout agent owns the focused preview component; Root owns the history
integration, locales, fixtures and shared reference currency. Product checks,
formatting and actual current/history, broken-image, long-label, 320px,
short-height and theme/locale scenes join a later combined source snapshot.
The frozen template/multi/settings batch remains separate. No broad custom-icon
or history TODO is checked from this bounded display enhancement.
