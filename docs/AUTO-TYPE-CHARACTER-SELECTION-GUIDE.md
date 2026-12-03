# Auto-Type character selection guide239 (development, unverified)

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
Older14-category notes describe the previous catalog. PICKFIELD and general
macro execution are not offered by this guide.

The pinned official navigation source is
KeePass/Forms/EditAutoTypeItemForm.cs:204 in the existing
`xml-official-source/KeePass2.x-VS2022` verification archive. Static source/Git
review is complete; the sole verifier owns next-batch combined checks for
fixed literal/parameter admission, native preparation/picker scope compatibility,
preview/selection equality and category switching across locales/themes/narrow
windows. Native input/WebView/IME and full official client parity remain open;
no broad TODO is checked.
