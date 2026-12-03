# Fixed sequence value catalog (226 development, unverified)

The sequence editor's insertion category Select now follows the exported
AUTO_TYPE_SEQUENCE_CATEGORIES order. Fixed value placeholders are grouped into
entry fields, identity, group, local date, UTC date, URL parts, paths and OTP,
followed by special/function/numeric-keypad/ASCII-character/timing categories.
The expanded catalog contains 43 fixed value placeholders matching capabilities
already implemented by the native compiler. This unit adds literal UI access;
it does not add a value resolver or change native execution.

| Value category | Fixed placeholders |
| -------------- | -----------------: |
| Entry fields   |                  5 |
| Identity       |                  1 |
| Group          |                  3 |
| Local date     |                  7 |
| UTC date       |                  7 |
| URL parts      |                  9 |
| Paths          |                  9 |
| OTP            |                  2 |

Only the selected category's token options are exposed. The existing category
and token Select controls remain above one full-width literal preview for all
value categories. The entire catalog is not rendered as buttons or forms.
The preview shows the fixed placeholder, never an entry field value, OTP code,
expanded path or date. Choosing a category/token does not modify the main draft;
the existing explicit Insert action replaces its actual textarea selection.

Each catalog item declares parameterKind: none, repeat or milliseconds. The
component derives parameter visibility, parsing, range and hint from that
declaration rather than treating only fields as unparameterized. All value
tokens pass undefined to buildAutoTypeSequenceInsertion and show no numeric
input or modifier controls. Repeat-key/ASCII-character modifiers remain local
and are omitted from the builder for every value/delay token. Key/delay raw-text
validation, range limits, defaults and generated literal previews retain the
225 behavior. An invalid dormant parameter draft
cannot block a value-token insertion or the main draft Apply.

Only the OTP category adds a concise existing-style note: editing does not
generate codes, while execution of HMACOTP advances its counter. The component
does not generate TIMEOTP/HMACOTP, inspect credentials, consume counters, read
vault data or issue IPC. Other value categories add no explanatory rows.
Fixed tokens remain literal through selection, preview and insertion; the
native command owns later resolution, approval and execution behavior.

The exported category order also drives the category guard and translated
options. The current parameterKind type comes from the catalog entries. Existing
selection/surrogate/UTF-8-size, request/connected/busy/source-focus/caret,
inherited/custom, Apply/Cancel and recipe/suggestion guards remain. Raw numeric
parameter state stays local and resets to the token default upon switching.

Existing shared Select/TextField/Button and ModalShell own all control, focus
and surface styles. Component minmax-zero grids retain ten/six-pixel spacing,
full-width unparameterized previews and single-column stacking below480px.
OTP notes use settings-note and wrap with existing metadata. This change adds
no CSS, theme token, palette, control metric or all-catalog table to the UI.

Only source review and owned-file whitespace checks were performed. Product
tests/check/build/Cargo, formatting and rendering belong to the sole verifier
on the final assembled sources, including:

- All 13 category options in exported order and all 43 fixed value tokens;
  preview and explicit inserted literal agree, with no expanded values.
- Value categories omit parameters and occupy a full-width preview even after
  invalid key/delay input; key/delay ranges/defaults and main Apply remain intact.
- OTP notes appear only in that category; selecting/inserting tokens performs
  no code generation, counter consumption, credential read or IPC.
- Actual selection replacement, Unicode/UTF-8 bounds, pending focus ownership,
  busy/disconnected/source replacement and inherited/custom cancellation flows.
- Five themes, both locales, enlarged text, desktop/320px and short heights;
  category menus, longest tokens, note wrapping and actions stay usable.

No broad TODO is checked. Native WebView/platform execution and complete official
value-resolution semantics remain separate evidence. Root owns utility/i18n,
references and integration; this agent owns the dialog, this note and precise
value/parameterKind wording updates in the earlier parameter layout note.
