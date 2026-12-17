# Local font family settings layout

`FontFamilySettings.svelte` is shared by attachment data-editor fonts and the
standard/password display-font cards. It accepts the saved `family` and
`customFamily`, visible/default labels, an optional contextual accessible label
and one callback carrying both saved fields. The four existing default, mono,
sans and serif choices retain their labels and behavior. A fifth custom choice
reveals a local font-name field, local-device help and an explicit Apply action.

Typing changes only the component draft. Apply calls the shared
`normalizeLocalFontFamily` and `isLocalFontFamilyName` helpers and publishes one
nonempty normalized name together with `family="custom"`. A saved empty name
is allowed to wait for input without an initial warning. A touched empty or
invalid draft shows the existing warning note and invalid text-field ring;
Apply remains disabled. The field caps raw input at 128 UTF-16 units and disables
spell checking and autocomplete. Root owns the helper's raw-length, control,
separator and surrogate admission rules and the quoted local CSS-family output.
No component enumerates, reads, downloads or installs fonts.

The shared effect replaces draft/touched state only when the selected family or
saved custom name changes. Size, bold and italic updates retain an unapplied
name. Each parent gives explicit Reset its own component key; display cards also
key by standard/password kind. Reset, kind replacement and settings unmount
therefore discard old drafts even when saved family/name values are equal. The
component's production destruction callback retires old input, selection and
Apply handlers. Parent callbacks normalize and publish the complete font object
once, preserving the other saved fields.

The theme-token gate reuses `setting-row`, `settings-label`, `settings-note`,
`Select`, `TextField` at control size and action `Button`. The name uses the
existing full-width field pattern, so it needs no fixed-width input column at
320px or in the standalone attachment-font dialog. Visible labels bind to a
unique input ID; display fonts preserve their title-prefixed accessible labels.
The invalid note uses `role="status"`. No CSS, inline style, theme token, color,
control-height or settings-shell rule is added. Existing word wrap, size limits,
toggles, samples and reset defaults remain with their original owners.

Five prepared complete-production-script fixture groups cover all five family
choices, local drafts and one normalized Apply pair, empty/invalid recovery,
source changes versus unrelated updates and retired/preset-only callbacks.
Only props, language and unique-ID bindings are injected; every production
handler, effect, validation call and destruction callback remains complete.
The fixture imports Root's real local-name helper. It does not replace that
helper or claim actual component lifecycle or rendered-layout acceptance.

The sole verifier should exercise the assembled component after Root's type,
normalizer, CSS-family, persistence and locale integration:

| Scene                       | Expected observation                                                                                                                                                               |
| --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Default/mono/sans/serif     | Existing attachment and enabled standard/password behavior and default labels remain.                                                                                              |
| Custom draft and Apply      | Typing does not save; a valid trimmed name saves once and updates only the chosen font. Empty and invalid names remain unapplied with appropriate feedback.                        |
| Draft lifetime              | Size/bold/italic changes retain the draft; family switches, explicit Reset, settings close/reopen and standard/password kind replacement discard it. Old callbacks cannot publish. |
| Both attachment entries     | Settings and standalone attachment-font dialog share the same saved fields; attachment bytes remain unchanged.                                                                     |
| Compact windows and locales | At 320px and short heights, English/Chinese name, help, warning, Apply and reset controls remain reachable with existing scrolling and keyboard focus.                             |
| Themes and fallback         | Dark/light/custom retain control contrast; installed names render locally and missing names use Root's system fallback without network requests.                                   |

This independent worktree starts at Main
`b4dbdccf0d1a5510d74e89ac8dec6383077fd659`. Source/Git review and
`git diff --check` are the only checks performed here. Tests, compiler/parser,
formatter, build and actual UI remain with the sole verifier's next composed
batch. The current history batch freeze excludes this later font feature.
Root owns types, helpers, Rust persistence, locales, shared references and TODO;
this document records preparation rather than runtime acceptance or completion
of full font/editor parity.

## Compact layout currency

Within `DataEditorSettings`, the custom family detail participates in the
shared `.font-controls` layout described in `docs/SETTINGS-TOOLBAR-GROUPING.md`:
the wide detail sits beside the family field when width allows and wraps below
when space is tight. Within it, the name field shares the line
with the Apply and installed-font actions when width allows (the actions wrap
beneath otherwise), and helper/warning notes sit below in DOM order. Narrow and
modal layouts wrap fields without horizontal overflow, and no CSS `order` moves
a focusable control across another. The
earlier full-width/no-CSS statements describe the original layout; labels,
validation, draft lifetime, callbacks and accessibility bindings are
unchanged. `DisplayFontSettings` retains its stacked rows with the shared
spacing guards.
