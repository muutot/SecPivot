# Auto-Type custom-field catalog231–232 (development, unverified)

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

Root performed source/Git review only; product/format/build/render checks belong
to the next combined batch after210–230. Required coverage includes Unicode and
colon/internal-space names, exact duplicates/ASCII ambiguities/standard names,
malformed runtime arrays and UTF-16, control/brace injection and byte/count budgets,
new/existing/default/association drafts, names-only access without values/IPC,
source/template/close changes, inherited/custom mode, preview/selection equality,
and existing modifier/parameter behavior. Native S: resolution/terminal symbol
regressions need complete native fixtures; real WebView/platform parity remains
open. No broad TODO is checked.
