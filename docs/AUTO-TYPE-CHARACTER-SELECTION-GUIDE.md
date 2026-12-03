# Auto-Type character selection guide239 (bounded acceptance231–239)

The fixed sequence guide adds the two native-supported modern entries displayed
by the pinned official EditAutoTypeItemForm: `{PICKCHARS}` and
`{PICKCHARS:Password:C=3}`. The first allows the existing native prompt's default
selection count; the second requires three selected UTF-16 positions. Both use
the existing password source by default. This guide unit changes neither prompt
construction nor selected-value resolution and adds no new executable command.

An existing category/token Select pair presents Character selection after OTP,
with localized labels and one note explaining that the prompt opens during
execution. The category is a pair of fixed literal examples, with parameterKind
none. It therefore hides numeric/modifier controls and refuses numeric builder
arguments/nonzero masks. Editing only constructs configuration text; no value
is read, code generated, native prompt opened or input sent. Users can edit
the inserted literal in the existing sequence field.

The current shared dialog keeps its compact preview/Insert row, dormant modifier
state and captured catalog. Preview and explicit insertion use the same fixed
literal; selecting an item never replaces the main draft. Existing selection,
Unicode/byte limits, busy/source/request/focus guards and Apply/Cancel remain.
There are now15 fixed categories, plus conditional customFields after fields.
The literal-symbol note reflects this assembled15-category catalog. PICKFIELD and general
macro execution are not offered by this guide.

The pinned official navigation source is
KeePass/Forms/EditAutoTypeItemForm.cs:204 in the existing
`xml-official-source/KeePass2.x-VS2022` verification archive.

Bounded batch231–239 acceptance on2026-12-03 is recorded in
GROUP-AUTOTYPE-231-239-VERIFICATION.md. The sole full gate retains its original
RED result; all29 canonical stages now have composed PASS evidence, including
only affected/unexecuted continuation, actual compiled component rendering and
bounded complete-method official comparison. Native WebView/IME/real input and
full client parity remain open. No broad TODO has been checked.
