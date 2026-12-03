# Compact sequence insertion layout (development, unverified)

AutoTypeSequenceDialog keeps its single editable sequence and one active guide
panel. The insertion panel now places the generated literal and explicit Insert
action in the same row on wide windows, removing the previous dedicated action
row. Shared TextField control and Button field variants retain their 30px
metrics and align at the bottom of their own layout wrappers.

For repeatable keys, the existing Ctrl/Alt/Shift RadioGroup and repeat count
occupy a two-to-one row before the preview. Both original modifier/repetition
notes remain complete and full-width in a six-pixel-spaced group; long localized
instructions are not squeezed into the count column. Millisecond tokens place
their parameter, preview and action in one row, with one-to-two shrinking
parameter/preview tracks and the natural action width. Their complete delay note
still follows that row. Unparameterized fixed tokens and approved custom-field
literals use the preview/action row without numeric or modifier controls.

The existing 480px breakpoint stacks category/token, modifiers/count and
parameter/preview/action rows into one column. DOM and keyboard order remain
category, token, optional modifiers, optional parameter, selectable preview,
explicit Insert. No CSS order, extra Tab stop, hidden instruction or alternate
button is introduced. Whole modifier choices and action groups retain their
shared wrapping behavior. The ordinary preview stays selectable and preserves
the complete literal rather than truncating the inserted content.

All script code is unchanged. Initial mode/inherited sequence/custom draft and
the names-only custom catalog retain their captured lifetime. Category/token
membership, raw integer parsing, dormant modifier state, custom literal handling,
UTF-8/UTF-16 selection replacement, source-focus/request/caret restoration,
connection/disposal/busy guards and Apply/Cancel behavior retain their existing
owners. Preview does not execute Auto-Type; Insert remains the only explicit
guide action that edits the main local draft. Parent source guards, native
resolution and persistence contracts are unchanged by this layout unit.

Theme-token review reused the current settings labels/notes and shared
RadioGroup/Select/TextField/Button/ModalShell controls. Local CSS owns only
shrinking grid tracks, bottom alignment, existing 10px/6px gaps and the existing
480px responsive boundary. No theme variable, palette literal, font, control
dimension or child-control override is added. ModalShell continues to own body
scrolling, short-height fallback, natural header/footer, focus outlines, Tab
trapping and nested Escape ownership. Recipes and suggestions retain their
existing layouts.

The read-only Clipboard comparison used
`B:/Program/Project/Open/clipboard/src/lib/styles/settings-shared.css`
(`.dir-input-row`) and its common ColorField component: compact inputs shrink
beside natural-width explicit actions, semantic control chrome stays shared,
and component wrappers own arrangement. SecPivot uses its existing template
components rather than copying Clipboard's older raw input/button styles.

Only static source/diff review and owned-file Git whitespace checks belong to
this unit. Product tests, type/build checks, formatter, Cargo and rendered
acceptance are delegated to the sole verifier on the final assembled batch.
That combined acceptance should cover:

- Both locales and five themes at desktop, 481px, 480px and 320px widths;
  maximum configured text sizes and short windows; complete notes, selectable
  previews, visible focus and reachable Insert/Apply/Cancel controls.
- Repeat/value/timing/custom/literal-symbol/CLEARFIELD switching, zero and
  invalid raw parameters, dormant modifiers and unchanged draft/selection.
- Normal and wrapped modifier rows; pointer/keyboard activation and original
  Tab/arrow/Space/Escape ownership through nested parent editors.
- Busy, stale, disconnected or source-focus-changed requests; Apply/Cancel,
  recipes and suggestions after insertion-panel layout changes.

No TODO completion or rendered/platform acceptance is claimed. Root owns the
shared reference/TODO currency update and commit cherry-pick integration.
