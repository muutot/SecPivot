# Auto-Type clear field guide236 (development, unverified)

The fixed insertion guide exposes `{CLEARFIELD}` after the named keys, in the
existing keys category. It expands natively to the official Home, Shift+End,
Backspace and50ms delay sequence described in `AUTO-TYPE-CLEAR-FIELD.md`.
It is an explicit parameterless item: the strict builder refuses numeric
arguments and nonzero modifier masks, while preserving normal named-key repeat
and modifier behavior. No category or translated UI label is added.

The shared dialog's existing parameterKind none branch hides parameter and
modifier controls, keeps dormant modifier choices for the next repeatable item,
and presents a readonly literal preview. Preview and explicit Insert use the
same fixed literal; selecting this item writes nothing to the main draft.
Insertion retains its existing textarea selection, scalar/byte bounds, busy,
request and focus guards. No field value lookup, native input or persisted
setting occurs while editing.

Static source/Git review is complete; all product/format/rendered checks remain
delegated to the next combined batch after210–230. Required coverage includes
the exact item/parameter contract, insertion/selection equality, switching among
repeat keys, CLEARFIELD, literals and custom fields, and native canonical
planning with terminal-value protection. No broad TODO is checked.
