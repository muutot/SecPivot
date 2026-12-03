# Entry move-to-group layout

The entry `entry-rearrange` cascade adds one fixed direct
`entry-move-to-group` leaf after previous-parent in the existing separated
transfer section. It reuses `folder` and the new `entryMoveGroup.title` label.
`EntryMenuInput.canMoveToGroup` is optional with a false default; its desktop
eligibility is independent of reorder and previous-parent. The parent enables
when any of its direct leaves is enabled. No dynamic target cascade is built.

`EntryMoveGroupDialog` receives only admitted `{ uuid, name, path }` metadata,
an explicit locale, busy/error state and move/close callbacks. It captures
initial metadata copies and intersects them with currently admitted UUIDs.
New targets from a later publication do not enter the original invocation;
withdrawn UUIDs cannot be selected or submitted. Root labels and eligible
non-recycle-bin targets are supplied by the page, not inferred from vault data.

## Compact chooser and theme gate

The medium scrollable `ModalShell`, compact `TextField`, existing portaled
`Select`, shared `Button` footer and settings label/note/warn classes own all
chrome. Component-owned single-column minmax-zero grids reuse the approved
8px/6px gaps, zero margins and wrapping from existing XML/property dialogs.
No existing CSS values, theme token, font, control metric or primitive is
modified. Grid stretching bounds the shared Select to the modal body; the
existing trigger ellipsis and option scroll surface contain long path labels.

Search matches only normalized, case-folded names and paths. All admitted
targets remain in the searchable metadata index, while at most the first 100
matches are displayed in Select. More matches produce the localized
`entryMoveGroup.moreMatches` prompt to narrow the search; no admitted target
is silently discarded. Selection starts empty. Only a currently displayed,
admitted UUID can be chosen or submitted; filtering a selected target outside
the displayed subset disables Move until it is visible again or replaced.

The selected target's complete path is available in a shared readonly
two-row multiline TextField for selection and scrolling, including at narrow
widths. The shared Select retains Arrow/Home/End/Enter/Space/typeahead/Escape
navigation and focus ownership. Search does not submit on Enter. Busy state
disables search, selection, Move, Cancel and modal Escape. Errors remain visible
without clearing the choice, allowing a retry when the page clears busy state.
No empty/no-match list can submit. The page owns stale dialog/invocation and
session guards, actual moves and completion/error lifecycle.

## Documentation and verification

The documentation currency gate identifies new component, menu input, direct
leaf and chooser/source contracts. Root owns and updates shared skill
references in the same integration batch; stable workflow rules do not change.
No freeze, main checkout, page, locale, native/service/helper/type or existing
primitive is edited by this unit, and no vault/entry/credential data is read.

Source and owned-file Git whitespace review are the only local checks.
No product test, check, build, formatter or renderer is run; no TODO is checked.
The sole integrated verifier should cover capability and independently enabled
menu leaves, initial option capture/current UUID admission, search beyond the
first 100 targets, overflow hints, hidden/withdrawn targets, empty/no matches,
busy/error retry and stale-owner callbacks. Actual-component scenes should
cover both locales, themes, long paths, narrow/short windows, keyboard focus,
Select navigation and complete readonly path access. Native move semantics,
state publication, session lifecycle and final correctness belong to the
integrated primary implementation and consolidated verification.
