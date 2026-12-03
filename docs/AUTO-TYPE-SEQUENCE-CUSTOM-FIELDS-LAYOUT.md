# Custom field sequence insertions (233 development, unverified)

AutoTypeSequenceDialog accepts optional customFieldNames, defaulting to an empty
readonly array. Its existing initial untrack snapshot calls the shared
buildAutoTypeCustomFieldInsertions helper and keeps only the admitted insertion
items. The helper owns safe-name filtering, deduplication and bounds. Later
prop/name updates do not replace that snapshot or reset the sequence draft.
The component receives no field values, protection flags or vault object and
does not fetch names or issue IPC.

When at least one safe item exists, Custom fields appears immediately after
Entry fields in the category Select. Otherwise that category is absent. The
exported fixed-category order remains unchanged; the component extends its
local Category type and adds only the conditional custom category. A combined
fixed/snapshot catalog drives category/token membership guards and selection.
Only the active category's token options are shown.

The existing token Select and full-row readonly literal TextField show each
approved custom item's sequence. A shared local literal helper returns that
sequence directly for custom items, and calls buildAutoTypeSequenceInsertion
only for fixed items. Preview and explicit insertion share this helper, so a
dynamic custom identifier can never enter the fixed-catalog builder. Insertion
retains the shared literal/UTF-8/surrogate/selection checks and replaces the
actual editable textarea selection only after an explicit action.

Custom items declare parameterKind=none. They have no repetition, delay or
modifier controls and use a full-width preview. Previously selected modifiers
remain dormant and restore when returning to a repeatable category; they do not
prefix custom tokens. Invalid dormant numeric input does not prevent inserting
an admitted custom item. Category/token changes still preserve the main draft
and restore numeric defaults, and Apply/Cancel retain their local draft contract.

One settings-note appears only in the custom category: only field names are
listed and values are resolved when Auto-Type runs. The component does not
expand a custom value, inspect its protection, cache credentials or execute
input. The native command and parent source/busy/read-only guards own later
resolution, authorization, execution and persistence. The custom insertion
snapshot has the same component lifetime as the initial mode/inheritance/draft.

No CSS, palette, token, control metric, all-field button table or extra modal is
added. The two existing category/token Select controls, shared TextField/Button,
six/ten-pixel field/section spacing and minmax-zero responsive grids remain.
Below480px controls stack into one column. Long name/token labels use the shared
Select's bounded ellipsis; the full readonly TextField retains the complete
selectable literal. ModalShell owns scroll regions, footer and short-height
fallback. Existing request/connected/busy/source-focus/focus-success/caret and
keyboard/Escape guards remain.

Only static source review and owned-file whitespace checks were performed.
Product tests/check/build/Cargo, formatter and rendering belong to the sole
verifier on the final assembled batch, including:

- Empty/all-refused names hide the custom category; safe names show it directly
  after fields while fixed categories preserve order, tokens and behavior.
- Helper filtering/deduplication/bounds and long/localized/Unicode field names;
  only names/literals reach options and no value/protection data is read.
- Original names-array mutation or prop replacement after mounting does not
  change the captured safe catalog, selected token or local draft.
- Preview and inserted custom literal agree, dynamic IDs never reach the fixed
  builder, and actual UTF-16 selection/UTF-8 limits remain enforced.
- Repeat/value/timing/custom switching omits custom numeric/modifier controls,
  retains dormant choices and preserves main Apply, Cancel and source guards.
- Busy/stale/disconnected/focus-changed requests and nested keyboard ownership;
  five themes, both locales, maximum text, desktop/320px and short heights.

No broad TODO is checked and no native/platform/custom-field-resolution
acceptance is claimed. Root owns utility/i18n/parent/reference currency and Git;
this change owns only the shared dialog and this layout note.
