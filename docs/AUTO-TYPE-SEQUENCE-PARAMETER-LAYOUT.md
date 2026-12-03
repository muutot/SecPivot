# Sequence insertion parameters (225 development, unverified)

The sequence editor's single insertion panel now exposes one parameter for the
selected token. Special/function/numeric-keypad keys and fixed ASCII characters
use repetitions from zero through 4096, initially one. Timing tokens use
milliseconds from zero through 2147483647; choosing DELAY 1000 starts at 1000
and choosing DELAY=200 starts at 200. Selecting a token restores its initial parameter. Value tokens have no
parameter control and call the fixed-catalog builder with undefined. The current
catalog's parameterKind declares none, repeat or milliseconds; the UI uses that
contract independently of the category name.

Parameter input uses the shared compact TextField as a text field, preserving
the original string rather than browser number normalization. Only nonempty
ASCII decimal digits followed by safe-integer/range validation are accepted.
Empty, whitespace-padded, signed, fractional, exponential, nonnumeric and
out-of-range text is retained and rejected; no trim, fallback or clamp is used.
Leading zeroes remain in the input while the builder emits the corresponding
integer. Zero is valid. Editing a parameter does not alter the main sequence,
mode, captured inheritance or dormant custom draft.

A labelled readonly monospace TextField previews the complete generated literal.
buildAutoTypeSequenceInsertion validates the fixed catalog identifier and the
token's parameterKind contract. Count one retains the ordinary {KEY}; other
counts, including zero, use {KEY N}. Repeat tokens additionally accept the local
Control/Alt/Shift mask; value/delay tokens omit modifiers. Timing preserves the
chosen {DELAY N} or {DELAY=N} form. Invalid input produces a generic translated
error, an empty
preview and a disabled Insert button. Main draft Apply remains governed only
by its existing mode-aware literal validation, so an invalid insertion parameter
does not prevent applying a valid draft.

Explicit insertion repeats raw parameter validation and invokes the builder
before replacing the actual editable textarea selection with the generated
literal. Its existing surrogate/UTF-8/size and request/connected/busy/source-focus
guards remain. Parameter edits invalidate pending focus requests. The component
does not evaluate placeholders, execute keys, obtain credentials or issue IPC.
Cancel and inherited/custom mode behavior retain their existing draft contract.

The two existing category/token selectors remain above the parameter/preview
row. Both rows use the existing two-column minmax-zero grid and ten-pixel gap;
field labels use six-pixel spacing. Below the existing 480px breakpoint each
row becomes a single column. Value-token previews occupy the full row at all
widths. One concise parameter hint follows the row; there is no all-token table
or extra modal. Shared TextField/Button, note/error tokens and wrapping action
rows retain their established chrome and typography. No theme token, palette,
control metric or child-internal CSS is introduced. ModalShell owns scrolling,
the footer and its short-window fallback.

Only source review and git whitespace checks were performed. This agent did
not run product tests, check/build/Cargo, formatting or rendered inspection.
The sole verifier must exercise the assembled 223–225 sources, including:

- Every key category with zero/one/two/4096, and timing tokens at zero and the
  signed-32-bit maximum; exact preview and inserted literal must agree.
- Empty, decimal, exponent, signs, whitespace, Unicode digits, unsafe integer
  and both range-overflow inputs remain visible, disable insertion and preserve
  main-draft Apply; leading-zero text is preserved.
- Switching categories/tokens restores defaults and removes value parameters;
  inheritance/custom, existing recipes/suggestions and Cancel remain intact.
- Replacement of a real selection, repeated insertion, busy/disconnected/source
  focus changes and superseded requests retain prior ownership/caret guards.
- Five themes, both locales, maximum configured text, desktop/320px widths and
  short heights; stacked fields, complete selectable preview, error wrapping,
  focus outlines and reachable actions remain usable.

No broad TODO is checked. Native WebView/platform execution and complete official
sequence semantics remain separate evidence. Root owns utility/i18n/reference
currency and integration; only this dialog and this layout note changed here.
