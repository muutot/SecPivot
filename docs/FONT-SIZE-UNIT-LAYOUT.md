# Font size unit settings layout

`FontSizeSettings.svelte` supplies shared px/pt controls for attachment text and
standard/password display fonts. Props carry the saved size/unit, pixel cap,
existing size label, optional contextual accessible label and one callback that
publishes size and unit together. Pixel mode retains the original default zero
option and every integer from 8 through 32 for attachment text or 20 for display.
The new unit selector uses the existing Select and translated unit labels.

Point mode uses the existing full-width numeric TextField, a zero-follows-UI
note and an explicit Apply button. Input remains a local string draft. Its
0.25 step controls stepping; it does not restrict accepted values to quarters.
Apply calls the complete shared point parser and validity helper, accepting zero
or any admitted decimal between 6 and 24pt for attachment text or 15pt for
display. Root's parser enforces the 32-character plain-decimal and finite-value
rules, including rejection of signs, exponents, hex and controls. Invalid touched
drafts show the existing warning note and control ring without saving.

Unit selection converts the saved size through `convertFontSizeUnit` and
publishes one pair, discarding unapplied point text. Zero remains zero;
px-to-pt uses 3/4 and pt-to-px uses nearest integer with the appropriate pixel
cap. Size/unit/pixel-cap source changes replace the point draft and clear its
warning. A cap change restores the same saved point value only when it remains
valid at that cap; otherwise the field becomes an untouched empty draft. This
dependency also handles equal saved size/unit values and retains arbitrary
legal decimals rather than rounding them to quarters.
An ordinary source snapshot compares the size, unit and cap before replacing
the draft. Equal source values retain draft text and touched/warning state even
when a shared parent object invalidates the actual `$props` effect after family,
bold or italic changes. The snapshot reads no local draft state. Unit-specific
callbacks refuse after the corresponding input becomes hidden, and the
destruction callback retires every handler on unmount.

Both font controls remain under the existing explicit fontReset keys; display
controls also retain their kind key. No size/unit value is added to a key, so
size changes preserve the existing unapplied local font-name draft. Reset and
standard/password replacement retire both controls. Parent changeSize callbacks
normalize and publish the complete font object once, preserving family/name,
weight, italic and enabled fields. Existing sample and default display rules
remain unchanged.

The theme-token gate reuses setting-row, settings-label, settings-note, Select,
control-size TextField and action Button. Point input has a unique associated
label; unit/size accessible names preserve each font's contextual title prefix.
Invalid feedback uses role=status. Full-width point input avoids a fixed narrow
column. No CSS, inline style, token, color or settings-shell rule is introduced.

Eight prepared complete-production-script groups cover all original pixel options,
saved-value conversion, arbitrary decimal/zero Apply, invalid/range recovery,
source updates versus unrelated fields, hidden/disposed callbacks and equal
size/unit cap-change retirement and recovery. The original seven bodies and
their complete fixture prefix remain unchanged. Props, language and unique ID
are the only original binding seams; handlers,
effects, destruction and validation calls remain complete and import Root's
actual size helper.
The eighth group separately compiles the complete production script as a
component with its actual `$props` declaration. All incoming getters share one
parent object source, so an equal size/unit/cap tuple still invalidates the
production effect after unrelated writes. A wrapper counts actual `user_effect`
executions without changing the body or reading draft state. It checks that the
same ID and live instance preserve valid and invalid drafts, while actual
size/unit/cap changes retire them. Language and the unique ID are this fixture's
only production binding substitutions; no markup or DOM is added.
These fixtures are preparation rather than rendered component acceptance.

The sole verifier should include all three font kinds, both attachment settings
entries, px/pt/zero/non-quarter decimals and both range caps in the later batch.
Actual scenes should cover name-draft retention across size/unit changes,
point-draft retention across family/weight changes, Reset/kind/close retirement,
same-size/unit cap changes and invalid-at-new-cap recovery,
equal-value parent object invalidation while point drafts are valid or invalid,
keyboard focus, English/Chinese, dark/light/custom, 320px and short windows.
Native number-input stepping must still allow arbitrary legal decimals on Apply.

This independent unit starts at Main
`dcced3f27f122429d57a65249969e6d1517a283b`. Only source/Git review and
`git diff --check` are performed here. Tests, compiler/parser, formatter, builds
and actual UI remain with the sole verifier's later combined batch. This feature
is outside the earlier local-font-family freeze. Root owns types, helpers, Rust,
rendering, locales, shared references and TODO; no full font/editor parity is
claimed.

The cap-dependency correction starts at source
`788cbd2a8cd11fbe091f341536bb15f7adee4c02` and changes only the draft effect,
adds one complete-script group and updates this document. Shared reference
currency for the cap-owned draft remains with Root's integration commit.

The source-snapshot correction starts at
`38bd5027a4b50e39fdd26367e8f052fdf52bf27a`. It changes only the draft effect
and its ordinary snapshot, adds the eighth group and updates this document.
Shared reference currency remains with Root's integration commit.

## Compact layout currency

Within `DataEditorSettings`, the shared size controls participate in the
`.font-controls` layout described in `docs/SETTINGS-TOOLBAR-GROUPING.md`: font
family, size unit and pixel size share a responsive first row, and point mode
renders its detail as a flex item after the unit field with label, numeric
input and Apply on one line and helper/warning notes below in DOM order; it
shares a row with family/unit when space allows. Fields wrap and stack without
horizontal overflow at narrow and modal widths and no CSS `order` moves a
focusable control across another. `DisplayFontSettings` retains its original
stacked point input/Apply rows with the shared detail spacing guards. The
earlier no-CSS/full-width statements describe the original rows; conversion,
draft retention and callback behavior are unchanged.
