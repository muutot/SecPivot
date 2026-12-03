# Compact field transformation guide241 (development, unverified)

AutoTypeSequenceDialog extends240's names-only T-CONV builder with one conditional
two-column source/conversion row. Source options come only from its already
captured insertionCatalog entries whose categories are fields or customFields.
The five standard fields and previously admitted custom names use their literal
placeholder labels; no field value, protection flag, live names prop or vault
object is read to populate this row. The captured catalog does not change when
the original names array mutates or a parent replaces its props.

Source and conversion have independent local state, initially USERNAME and u.
Leaving the transformation category, opening another guide panel, or changing
the category/token does not reset those choices. Eight conversion options use
AUTO_TYPE_SEQUENCE_TEXT_TRANSFORMS and their existing localized labels. Locale
changes relabel modes without changing their IDs, source selection or main draft.
The fixed token selector shows T-CONV instead of the catalog's default username/
uppercase example, so it cannot contradict the generated selected-source preview.

Both selection handlers refuse busy/disposed calls, a different active panel or
selected-token category, and values outside their respective captured/fixed
catalogs. Accepted choices advance the existing request generation and change
only the local source or mode. They never edit, resolve or persist the main
sequence. The shared insertionLiteral helper handles transformation items by
rechecking source membership and calling buildAutoTypeSequenceTransformInsertion
with only source and fixed mode IDs. Preview and explicit Insert use that same
helper; custom-field IDs do not enter the fixed-token builder. The utility owns
safe-name/mode/separator admission and final literal bounds.

An invalid transformation preview shows sequenceEditor.transformInvalid and
disables Insert, preserving the main draft's independent Apply validation.
Other categories retain their existing integer-parameter warning. One complete
transformHint explains names-only editing, execution-time literal conversion and
decoder input requirements. No decoded value or password preview is displayed.

Transformation tokens remain parameterKind=none. Numeric/repetition/modifier
controls stay absent in this category, and dormant modifier/count choices keep
their existing behavior.237's preview/Insert row, its timed-row arrangement and
the existing 480px single-column stacking remain. The new row uses the same
sequence-selectors/sequence-field wrappers, 10px/6px gaps, shared Select controls,
settings labels and full-width note. Source and mode have instance-scoped IDs
and matching localized label/ARIA names.

No CSS, theme token, palette, typography, control dimension, raw select, alternate
modal or child-control override is added. The previously reviewed Clipboard
compact input/action conventions and SecPivot's shared control ownership still
apply. Select owns its portal, guarded deferred focus, keyboard prefix/reveal,
stale-choice refusal and inner Escape scope. ModalShell retains scrolling,
short-height fallback, footer, focus trap and outer Escape ownership. Main draft,
inheritance, literal UTF-8/UTF-16 selection replacement, source-focus/request/
caret/liveness/busy guards and Apply/Cancel callbacks retain their existing code.

Only static source/diff review and owned-file Git whitespace checks are performed
here. Product tests, type/build checks, formatter, Cargo and rendering belong to
the sole verifier.240–241 queue after the frozen231–239 batch and do not expand
that earlier source freeze. Subsequent combined acceptance should cover:

- All eight modes, five standard fields and admitted custom names; default
  USERNAME/u, exact punctuation/Unicode names, separator fallback and bounds.
- Source/mode/category/panel/locale switching, captured-name mutation/replacement,
  dormant modifiers, invalid runtime choices and preview/Insert agreement.
- Explicit insertion at actual selections, invalid main/generated literals,
  stale/disconnected/busy/source-focus-changed requests and Apply/Cancel.
- Both locales/five themes at desktop,481/480/320px, maximum secondary text size
  and short heights; complete notes, selectable preview, label/ARIA names and
  nested Select/ModalShell keyboard/focus ownership.

Root owns utility/i18n/shared reference/TODO currency and cherry-pick integration.
No broad TODO, decoded-value/native execution or rendered/platform acceptance is
claimed by this layout unit.
