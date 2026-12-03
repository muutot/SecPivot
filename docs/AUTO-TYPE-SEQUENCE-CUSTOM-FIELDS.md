# Auto-Type custom-field catalog231–232 (bounded acceptance231–239)

The pinned official EditAutoTypeItemForm guide lists custom string names as
`{S:Name}` placeholders. The existing native compiler already resolves this
form case-insensitively for ASCII names, refusing missing/ambiguous fields and
inserting their values as terminal text. This continuation exposes that existing
capability in the shared guide without adding a value read or IPC command.

buildAutoTypeCustomFieldInsertions accepts a names-only array and returns approved
unparameterized customFields items. It preserves accepted spelling/order and
deduplicates exact names. Blank names, invalid UTF-16, braces, ASCII controls and
names over4096 UTF-8 bytes are omitted. Standard-field case variants and distinct
names colliding under native ASCII case folding are omitted because their S:
lookup can be ambiguous. Unicode casing is not folded beyond native ASCII rules.
Inputs above4096 items or a1MiB accepted-name budget suppress the entire catalog.
No field values, protection flags or resolver enter this utility.

The entry editor captures visible custom-field names when opening a source-bound
default/association sequence draft. It applies the existing Save name trimming
at that boundary, keeping internal whitespace. The hidden KPRPC field remains
outside the visible-name projection. Editing the sequence does not mutate field
names/values. Creating an entry can list its unsaved custom-field names too;
their values become available only after the surrounding entry is saved.

The optional names prop is passed with the keyed draft and original source/view/
revision/template/association guards. The guide snapshots only approved items,
so late prop changes cannot replace the active catalog. Group callers default to
an empty names list. A conditional customFields category follows entry fields,
using the existing category/token selectors and full-row readonly literal preview.
It has no numeric or modifier controls. Dynamic S: identifiers never enter the
fixed-catalog builder; preview and Insert use the same approved sequence.
See AUTO-TYPE-SEQUENCE-CUSTOM-FIELDS-LAYOUT.md for layout and interaction scope.

Bounded batch231–239 acceptance on2026-12-03 is recorded in
GROUP-AUTOTYPE-231-239-VERIFICATION.md. The sole full gate retains its original
RED result; all29 canonical stages now have composed PASS evidence, including
only affected/unexecuted continuation, actual compiled component rendering and
bounded complete-method official comparison. Native WebView/IME/real input and
full client parity remain open. No broad TODO has been checked.
