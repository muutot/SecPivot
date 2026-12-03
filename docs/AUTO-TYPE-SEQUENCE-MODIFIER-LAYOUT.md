# Sequence insertion modifiers (230 development, unverified)

Repeatable sequence tokens now expose one compact Control/Alt/Shift checkbox
group. It uses the existing RadioGroup multiple mode, with shared compact
choice chrome, role=checkbox/aria-checked semantics, wrapping and roving keyboard
focus. No replacement checkbox template, palette, token, control metric or CSS
is introduced. The group is shown only for parameterKind=repeat tokens: special
keys, function keys, numeric-keypad keys and the fixed ASCII character category.

The character category contains 26 lowercase ASCII letters and ten digits. It
uses the existing category/token Select controls, repetition field and generated
literal preview; all 36 characters are not laid out as a button grid. Category
order continues to follow AUTO_TYPE_SEQUENCE_CATEGORIES. The 43 fixed value
placeholders retain their unparameterized full-width previews.

modifierMask starts at zero and uses Shift=1, Control=2 and Alt=4. Choices follow
the exported modifier catalog's labels and flags. The guarded handler rejects
unknown identifiers and admits only masks from zero through seven. The builder
owns canonical prefix order: Control (^), Alt (%) then Shift (+). Examples are
^{a} and ^+{TAB 2}. Preview and explicit Insert use the same builder invocation;
the complete generated text remains selectable in the readonly TextField.

Selections persist across repeatable tokens/categories. Selecting a value or
timing token hides the modifier group and entirely omits the builder's third
argument; returning to a repeatable token restores the remembered local choices.
The shared roving focus cursor is retained separately from the checked mask;
keyboard focus movement does not toggle the selected modifiers.
Modifiers therefore cannot leak into none/milliseconds tokens. Category/token
changes continue to restore their numeric defaults. Modifier changes update
only the insertion preview, leave the main/inherited/custom draft intact and
invalidate pending focus requests. The main Apply still depends solely on its
mode-aware literal validity; invalid numeric input only blocks insertion.

The modifier group sits between the two category/token selectors and the
parameter/preview row, with the existing six-pixel field and ten-pixel section
gaps. Its three naturally sized choices wrap with shared RadioGroup behavior,
and one concise settings-note explains that only Insert changes the draft.
The existing 480px grid breakpoint stacks numeric fields/previews. There is no
all-catalog table or additional modal; ModalShell owns content scrolling,
canonical footer actions and the short-height fallback.

Existing actual selection, literal/surrogate/UTF-8 limits, busy/liveness,
request/connected/source-focus/focus-success and caret restoration guards remain.
Apply/Cancel, inherited/custom mode, recipes and suggestions retain their draft
contract. This component neither parses grouped modifier syntax nor executes
shortcuts, reads values, obtains credentials, consumes OTP or issues IPC. Backend
group syntax and later key execution are Root-owned work in the separate batch.

Only source review and owned-file whitespace checks were performed. This unit
was not run through tests/check/build/Cargo, formatter or rendered inspection.
Final-interface source review matched the exported 13-category order, 36
characters, modifier labels/flags and strict three-argument builder contract;
the same repeat-only branch drives preview and insertion.
The sole verifier must exercise the final assembled batch, including:

- Every mask from zero through seven with special/function/numeric-keypad and
  all 36 character tokens; canonical literal prefix order and count zero/one/two.
- Modifier toggling changes only preview, explicit Insert replaces the actual
  selection and generated preview equals inserted text; invalid counts block
  insertion while main-draft Apply remains available.
- Repeat-to-value/timing switching hides choices and omits modifiers, then
  repeat returns the retained choices; numeric defaults and OTP hints remain.
- Checkbox keyboard/Tab/Shift+Tab ownership, busy and stale callbacks, changed
  focus, superseded tick work and destruction preserve existing guards.
- Both locales, five themes, maximum configured text, desktop/320px widths and
  short heights; wrapping choices, contained preview and reachable actions.

No broad TODO is checked and no native/platform/group-syntax acceptance is
claimed. Root owns builder/catalog/i18n/backend/reference currency and Git;
this change owns the dialog, this note and precise current category/modifier
wording in the earlier parameter and value-catalog notes.
